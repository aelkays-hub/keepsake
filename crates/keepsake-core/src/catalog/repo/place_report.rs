//! The location report (Tools → Report → Location, ADR-095): how many photos
//! and videos were taken in each country, city and place, from the
//! `Place|Country|…`, `Place|City|…` and `Place|Name|…` keywords (ADR-092),
//! and at which spot within it (`Place|Spot|…`, ADR-106).
//! Read-only, from the catalog alone.

use serde::{Deserialize, Serialize};

use super::{define_repo, u64_col};
use crate::catalog::error::CatalogError;
use crate::catalog::{AssetId, GpsPoint};

define_repo!(
    /// The location report's queries (read-only).
    PlaceReport
);

/// The items of one country, city, place name and spot together; `None` where they
/// do not say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceRow {
    pub country: Option<String>,
    pub city: Option<String>,
    pub name: Option<String>,
    pub spot: Option<String>,
    pub photos: u64,
    pub videos: u64,
    /// The first and last day (`YYYY-MM-DD`), of those with a date.
    pub first: Option<String>,
    pub last: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Places {
    /// By country, city, place name and spot; where one is missing, last.
    pub rows: Vec<PlaceRow>,
    /// Items with no location at all.
    pub no_place_photos: u64,
    pub no_place_videos: u64,
}

/// Where one item was taken, by its keywords, and its location.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedItem {
    pub id: AssetId,
    pub country: Option<String>,
    pub city: Option<String>,
    pub name: Option<String>,
    pub spot: Option<String>,
    pub gps: Option<GpsPoint>,
}

/// `at(id, country, city, name, spot)`: the items with a place. An item has one
/// of each (ADR-092). Should a sidecar have given it two, it still counts
/// once, under the last by name.
fn at_cte() -> String {
    format!(
        "{}, place(id, kind, name) AS (
           SELECT id, 1, substr(path, 15) FROM tag_paths WHERE path LIKE 'Place|Country|_%'
           UNION ALL
           SELECT id, 2, substr(path, 12) FROM tag_paths WHERE path LIKE 'Place|City|_%'
           UNION ALL
           SELECT id, 3, substr(path, 12) FROM tag_paths WHERE path LIKE 'Place|Name|_%'
           UNION ALL
           SELECT id, 4, substr(path, 12) FROM tag_paths WHERE path LIKE 'Place|Spot|_%'),
         at AS MATERIALIZED (
           SELECT x.asset_id AS id,
                  max(CASE WHEN p.kind = 1 THEN p.name END) AS country,
                  max(CASE WHEN p.kind = 2 THEN p.name END) AS city,
                  max(CASE WHEN p.kind = 3 THEN p.name END) AS name,
                  max(CASE WHEN p.kind = 4 THEN p.name END) AS spot
             FROM place p JOIN asset_tags x ON x.tag_id = p.id
            GROUP BY x.asset_id
           HAVING min(p.kind) < 4)",
        super::tags::PATHS_CTE
    )
}

impl<M> PlaceReport<'_, M> {
    /// Every item with a place, and its location (ADR-103).
    pub fn placed(&self) -> Result<Vec<PlacedItem>, CatalogError> {
        let sql = format!(
            "{} SELECT a.id, at.country, at.city, at.name, at.spot, a.gps_lat, a.gps_lon, a.gps_alt_m
                  FROM at JOIN assets a ON a.id = at.id",
            at_cte()
        );
        let mut st = self.conn.prepare(&sql)?;
        let rows = st
            .query_map([], |r| {
                Ok(PlacedItem {
                    id: r.get(0)?,
                    country: r.get(1)?,
                    city: r.get(2)?,
                    name: r.get(3)?,
                    spot: r.get(4)?,
                    gps: match (r.get(5)?, r.get(6)?) {
                        (Some(lat), Some(lon)) => Some(GpsPoint {
                            lat,
                            lon,
                            alt_m: r.get(7)?,
                        }),
                        _ => None,
                    },
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    pub fn places(&self) -> Result<Places, CatalogError> {
        let sql = format!(
            "{}
             SELECT at.country, at.city, at.name, at.spot,
                    sum(a.media_kind = 'photo'), sum(a.media_kind = 'video'),
                    min(a.capture_local_date), max(a.capture_local_date)
               FROM at JOIN assets a ON a.id = at.id
              GROUP BY 1, 2, 3, 4
              ORDER BY at.country IS NULL, at.country COLLATE NOCASE,
                       at.city IS NULL, at.city COLLATE NOCASE,
                       at.name IS NULL, at.name COLLATE NOCASE,
                       at.spot IS NULL, at.spot COLLATE NOCASE",
            at_cte()
        );
        let mut st = self.conn.prepare(&sql)?;
        let rows = st
            .query_map([], |r| {
                Ok(PlaceRow {
                    country: r.get(0)?,
                    city: r.get(1)?,
                    name: r.get(2)?,
                    spot: r.get(3)?,
                    photos: u64_col(r, 4)?,
                    videos: u64_col(r, 5)?,
                    first: r.get(6)?,
                    last: r.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let (photos, videos) = self.conn.query_row(
            "SELECT ifnull(sum(media_kind = 'photo'), 0), ifnull(sum(media_kind = 'video'), 0)
               FROM assets NOT INDEXED",
            [],
            |r| Ok((u64_col(r, 0)?, u64_col(r, 1)?)),
        )?;
        let sum = |of: fn(&PlaceRow) -> u64| rows.iter().map(of).sum::<u64>();
        Ok(Places {
            no_place_photos: photos.saturating_sub(sum(|r| r.photos)),
            no_place_videos: videos.saturating_sub(sum(|r| r.videos)),
            rows,
        })
    }
}
