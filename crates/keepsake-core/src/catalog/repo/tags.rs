use std::collections::HashMap;

use rusqlite::{params, OptionalExtension};

use super::define_repo;
use crate::catalog::error::CatalogError;
use crate::catalog::{fts, AssetId, AssetTag, Rw, TagPath, TagSource};
use crate::relpath::{path_key, CaseSensitivity};

define_repo!(
    /// Hierarchical tags and their assignment to assets.
    Tags
);

/// Recursive CTE yielding `(tag_id, 'A|B|C')` for every tag.
pub(crate) const PATHS_CTE: &str = "WITH RECURSIVE tag_paths(id, path) AS (
       SELECT id, name FROM tags WHERE parent_id IS NULL
       UNION ALL
       SELECT t.id, tp.path || '|' || t.name FROM tags t JOIN tag_paths tp ON t.parent_id = tp.id
     )";

impl<M> Tags<'_, M> {
    /// Tags on an asset, sorted by source then path.
    pub fn for_asset(&self, asset: AssetId) -> Result<Vec<AssetTag>, CatalogError> {
        // Up from the asset's own tags to the root, not down the whole tree
        // (which took longer the more tags the library had).
        let mut st = self.conn.prepare_cached(
            "WITH RECURSIVE up(source, confidence, parent, path) AS (
               SELECT at.source, at.confidence, t.parent_id, t.name
                 FROM asset_tags at JOIN tags t ON t.id = at.tag_id
                WHERE at.asset_id = ?1
               UNION ALL
               SELECT up.source, up.confidence, p.parent_id, p.name || '|' || up.path
                 FROM up JOIN tags p ON p.id = up.parent
             )
             SELECT path, source, confidence FROM up WHERE parent IS NULL",
        )?;
        let raw: Vec<(String, TagSource, Option<f64>)> = st
            .query_map([asset], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<Result<_, _>>()?;
        let mut out = raw
            .into_iter()
            .map(|(p, source, confidence)| {
                Ok(AssetTag {
                    path: TagPath::parse_lightroom(&p)?,
                    source,
                    confidence,
                })
            })
            .collect::<Result<Vec<_>, CatalogError>>()?;
        out.sort_by(|a, b| (a.source, &a.path).cmp(&(b.source, &b.path)));
        Ok(out)
    }

    /// Every tag path in the catalog, sorted.
    pub fn all_paths(&self) -> Result<Vec<TagPath>, CatalogError> {
        let mut st = self.conn.prepare(&format!(
            "{PATHS_CTE} SELECT path FROM tag_paths ORDER BY path"
        ))?;
        let raw: Vec<String> = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
        raw.iter().map(|p| TagPath::parse_lightroom(p)).collect()
    }

    /// Each user keyword on any of `ids`, with how many of them carry it,
    /// sorted by path. Duplicate ids must be removed first.
    pub fn user_counts(&self, ids: &[AssetId]) -> Result<Vec<(TagPath, u64)>, CatalogError> {
        self.counts_by_source(ids, TagSource::User)
    }

    /// Each on-device AI tag on any of `ids`, with how many of them carry
    /// it, sorted by path. Duplicate ids must be removed first.
    pub fn ai_counts(&self, ids: &[AssetId]) -> Result<Vec<(TagPath, u64)>, CatalogError> {
        self.counts_by_source(ids, TagSource::Ai)
    }

    fn counts_by_source(
        &self,
        ids: &[AssetId],
        source: TagSource,
    ) -> Result<Vec<(TagPath, u64)>, CatalogError> {
        let mut by_tag: std::collections::HashMap<i64, u64> = std::collections::HashMap::new();
        for chunk in ids.chunks(500) {
            let sql = format!(
                "SELECT tag_id, count(*) FROM asset_tags
                  WHERE source = ? AND asset_id IN ({}) GROUP BY tag_id",
                vec!["?"; chunk.len()].join(",")
            );
            let mut st = self.conn.prepare(&sql)?;
            let params = std::iter::once(&source as &dyn rusqlite::ToSql)
                .chain(chunk.iter().map(|id| id as &dyn rusqlite::ToSql));
            let rows = st.query_map(rusqlite::params_from_iter(params), |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            })?;
            for row in rows {
                let (tag, n) = row?;
                *by_tag.entry(tag).or_default() += u64::try_from(n).unwrap_or(0);
            }
        }
        if by_tag.is_empty() {
            return Ok(Vec::new());
        }
        let mut st = self
            .conn
            .prepare(&format!("{PATHS_CTE} SELECT id, path FROM tag_paths"))?;
        let paths: Vec<(i64, String)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        let mut out = Vec::with_capacity(by_tag.len());
        for (id, p) in paths {
            if let Some(n) = by_tag.get(&id) {
                out.push((TagPath::parse_lightroom(&p)?, *n));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(out)
    }

    /// Every tag on at least one asset (keywords and AI tags), with how
    /// many assets carry it or a tag below it, most used first.
    ///
    /// Counted in one pass over `asset_tags` (in asset order) with each
    /// tag's ancestors known: matching every tag's path against every
    /// other's took two minutes at 2,600 tags and 370,000 assignments.
    pub fn counts(&self) -> Result<Vec<(TagPath, u64)>, CatalogError> {
        let tree = TagTree::load(self.conn)?;
        let mut count: HashMap<i64, u64> = HashMap::new();
        let mut st = self
            .conn
            .prepare("SELECT asset_id, tag_id FROM asset_tags ORDER BY asset_id")?;
        let mut rows = st.query([])?;
        let mut current: Option<Vec<u8>> = None;
        let mut seen: Vec<i64> = Vec::new();
        let mut flush = |seen: &mut Vec<i64>| {
            seen.sort_unstable();
            seen.dedup();
            for id in seen.drain(..) {
                *count.entry(id).or_insert(0) += 1;
            }
        };
        while let Some(r) = rows.next()? {
            let asset = r.get_ref(0)?.as_blob().map_err(rusqlite::Error::from)?;
            if current.as_deref() != Some(asset) {
                flush(&mut seen);
                current = Some(asset.to_vec());
            }
            tree.with_ancestors(r.get(1)?, |id| seen.push(id));
        }
        flush(&mut seen);
        let mut out: Vec<(String, u64)> = count
            .into_iter()
            .filter_map(|(id, n)| tree.path(id).map(|p| (p, n)))
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out.truncate(1000);
        out.into_iter()
            .map(|(p, n)| Ok((TagPath::parse_lightroom(&p)?, n)))
            .collect()
    }

    /// The names of the tags right below `parent` that are on at least one
    /// asset as a keyword the user accepted, each with one such asset (the
    /// lowest id), by name.
    pub fn user_children(&self, parent: &TagPath) -> Result<Vec<(String, AssetId)>, CatalogError> {
        let Some(tag) = find_path(self.conn, parent)? else {
            return Ok(Vec::new());
        };
        let mut st = self.conn.prepare(
            "SELECT t.name, min(at.asset_id) FROM tags t
               JOIN asset_tags at ON at.tag_id = t.id AND at.source = 'user'
              WHERE t.parent_id = ?1
              GROUP BY t.id ORDER BY t.name",
        )?;
        let rows = st
            .query_map([tag], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Ids of assets carrying `path` (exactly, not descendants).
    pub fn assets_with(&self, path: &TagPath) -> Result<Vec<AssetId>, CatalogError> {
        let Some(tag) = find_path(self.conn, path)? else {
            return Ok(Vec::new());
        };
        let mut st = self.conn.prepare(
            "SELECT DISTINCT asset_id FROM asset_tags WHERE tag_id = ?1 ORDER BY asset_id",
        )?;
        let rows = st
            .query_map([tag], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }
}

impl Tags<'_, Rw> {
    /// Return the id of the leaf tag of `path`, creating any missing ancestors.
    pub fn ensure_path(&self, path: &TagPath) -> Result<i64, CatalogError> {
        let mut parent: Option<i64> = None;
        for seg in path.segments() {
            let key = path_key(seg, CaseSensitivity::Insensitive);
            let existing: Option<i64> = self
                .conn
                .query_row(
                    "SELECT id FROM tags WHERE ifnull(parent_id, 0) = ifnull(?1, 0) AND name_key = ?2",
                    params![parent, key],
                    |r| r.get(0),
                )
                .optional()?;
            let id = match existing {
                Some(id) => id,
                None => {
                    self.conn.execute(
                        "INSERT INTO tags (parent_id, name, name_key) VALUES (?1, ?2, ?3)",
                        params![parent, seg, key],
                    )?;
                    self.conn.last_insert_rowid()
                }
            };
            parent = Some(id);
        }
        parent.ok_or_else(|| CatalogError::Invalid("empty tag path".into()))
    }

    /// Spell the last part of `path` as it is given, where the tag exists in
    /// another case.
    pub fn respell(&self, path: &TagPath) -> Result<(), CatalogError> {
        if let Some(id) = find_path(self.conn, path)? {
            self.conn.execute(
                "UPDATE tags SET name = ?2 WHERE id = ?1",
                params![id, path.leaf()],
            )?;
        }
        Ok(())
    }

    /// Replace all of an asset's tags from one source.
    pub fn set_for_asset(
        &self,
        asset: AssetId,
        source: TagSource,
        tags: &[AssetTag],
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "DELETE FROM asset_tags WHERE asset_id = ?1 AND source = ?2",
            params![asset, source],
        )?;
        for t in tags {
            if t.source != source {
                return Err(CatalogError::Invalid(format!(
                    "tag {} has source {} but {} was requested",
                    t.path, t.source, source
                )));
            }
            if let Some(c) = t.confidence {
                if !(0.0..=1.0).contains(&c) {
                    return Err(CatalogError::Invalid(format!(
                        "confidence {c} out of range"
                    )));
                }
            }
            let tag = self.ensure_path(&t.path)?;
            self.conn.execute(
                "INSERT INTO asset_tags (asset_id, tag_id, source, confidence) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(asset_id, tag_id, source) DO UPDATE SET confidence = excluded.confidence",
                params![asset, tag, source, t.confidence],
            )?;
        }
        fts::reindex(self.conn, asset)
    }

    /// Delete tags that no asset uses and that have no children. Repeats until
    /// stable so whole unused branches disappear. Returns how many were removed.
    pub fn prune_unused(&self) -> Result<u64, CatalogError> {
        let mut total = 0u64;
        loop {
            let n = self.conn.execute(
                "DELETE FROM tags WHERE
                   NOT EXISTS (SELECT 1 FROM asset_tags at WHERE at.tag_id = tags.id) AND
                   NOT EXISTS (SELECT 1 FROM tags c WHERE c.parent_id = tags.id)",
                [],
            )?;
            if n == 0 {
                return Ok(total);
            }
            total += n as u64;
        }
    }

    /// Delete each of `paths`, and then each tag above it, while no asset
    /// uses it and it has no children: what [`Self::prune_unused`] would
    /// remove after these paths were taken off, without visiting every tag.
    /// Returns how many were removed.
    pub fn prune_paths(&self, paths: &[TagPath]) -> Result<u64, CatalogError> {
        let mut total = 0u64;
        for path in paths {
            let mut at = find_path(self.conn, path)?;
            while let Some(id) = at {
                let unused: bool = self
                    .conn
                    .prepare_cached(
                        "SELECT NOT EXISTS (SELECT 1 FROM asset_tags WHERE tag_id = ?1)
                            AND NOT EXISTS (SELECT 1 FROM tags WHERE parent_id = ?1)",
                    )?
                    .query_row([id], |r| r.get(0))?;
                if !unused {
                    break;
                }
                let parent: Option<i64> = self
                    .conn
                    .prepare_cached("DELETE FROM tags WHERE id = ?1 RETURNING parent_id")?
                    .query_row([id], |r| r.get(0))
                    .optional()?
                    .flatten();
                total += 1;
                at = parent;
            }
        }
        Ok(total)
    }
}

fn find_path(conn: &rusqlite::Connection, path: &TagPath) -> Result<Option<i64>, CatalogError> {
    let mut parent: Option<i64> = None;
    for seg in path.segments() {
        let key = path_key(seg, CaseSensitivity::Insensitive);
        let id: Option<i64> = conn
            .query_row(
                "SELECT id FROM tags WHERE ifnull(parent_id, 0) = ifnull(?1, 0) AND name_key = ?2",
                params![parent, key],
                |r| r.get(0),
            )
            .optional()?;
        match id {
            Some(id) => parent = Some(id),
            None => return Ok(None),
        }
    }
    Ok(parent)
}

/// Every tag's parent and name, held in memory to walk up the tree.
struct TagTree {
    tags: HashMap<i64, (Option<i64>, String)>,
}

impl TagTree {
    fn load(conn: &rusqlite::Connection) -> Result<Self, CatalogError> {
        let mut st = conn.prepare("SELECT id, parent_id, name FROM tags")?;
        let tags = st
            .query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))?
            .collect::<Result<_, _>>()?;
        Ok(Self { tags })
    }

    /// Call `f` with `id` and each tag above it. A broken chain (a parent
    /// that is gone, or a loop) stops the walk.
    fn with_ancestors(&self, id: i64, mut f: impl FnMut(i64)) {
        let mut at = Some(id);
        let mut steps = 0;
        while let Some(id) = at {
            let Some((parent, _)) = self.tags.get(&id) else {
                return;
            };
            f(id);
            steps += 1;
            if steps > self.tags.len() {
                return;
            }
            at = *parent;
        }
    }

    /// `A|B|C` for a tag, or `None` if its chain is broken.
    fn path(&self, id: i64) -> Option<String> {
        let mut names = Vec::new();
        let mut at = Some(id);
        while let Some(id) = at {
            let (parent, name) = self.tags.get(&id)?;
            names.push(name.as_str());
            if names.len() > self.tags.len() {
                return None;
            }
            at = *parent;
        }
        names.reverse();
        Some(names.join("|"))
    }
}
