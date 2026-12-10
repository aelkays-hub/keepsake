//! Where a derivative's metadata came from (ADR-069): an edited JPG saved
//! beside its RAW took the RAW's keywords, rating, label and comment.

use rusqlite::{params, OptionalExtension};

use super::define_repo;
use crate::catalog::error::CatalogError;
use crate::catalog::{AssetId, Rw};

define_repo!(
    /// Derivations: which asset took its metadata from which RAW.
    Derivations
);

/// One asset's derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derivation {
    pub asset_id: AssetId,
    /// How: `from-raw`.
    pub kind: String,
    /// The RAW's file name (`A7405195.ARW`).
    pub source_name: String,
    /// The RAW's asset, when known.
    pub source_id: Option<AssetId>,
    pub made_ms: i64,
}

/// The one kind of derivation so far: keywords and the rest copied from
/// the RAW beside the file.
pub const FROM_RAW: &str = "from-raw";

impl<M> Derivations<'_, M> {
    pub fn get(&self, asset: AssetId) -> Result<Option<Derivation>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT asset_id, kind, source_name, source_id, made_ms
                   FROM asset_derivations WHERE asset_id = ?1",
                [asset],
                |r| {
                    Ok(Derivation {
                        asset_id: r.get(0)?,
                        kind: r.get(1)?,
                        source_name: r.get(2)?,
                        source_id: r.get(3)?,
                        made_ms: r.get(4)?,
                    })
                },
            )
            .optional()?)
    }

    /// The assets made from `source` (`from-raw`): the edited JPGs its
    /// later edits are passed on to (ADR-072).
    pub fn made_from(&self, source: AssetId) -> Result<Vec<AssetId>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT asset_id FROM asset_derivations
              WHERE source_id = ?1 AND kind = ?2 ORDER BY asset_id",
        )?;
        let rows = st
            .query_map(params![source, FROM_RAW], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }
}

impl Derivations<'_, Rw> {
    /// Record (or replace) the asset's derivation. A source asset that is
    /// not in the catalog is left out.
    pub fn put(&self, d: &Derivation) -> Result<(), CatalogError> {
        let source = match d.source_id {
            Some(s) => self
                .conn
                .query_row("SELECT 1 FROM assets WHERE id = ?1", [s], |_| Ok(()))
                .optional()?
                .map(|_| s),
            None => None,
        };
        self.conn.execute(
            "INSERT INTO asset_derivations (asset_id, kind, source_name, source_id, made_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(asset_id) DO UPDATE SET kind = excluded.kind,
               source_name = excluded.source_name, source_id = excluded.source_id,
               made_ms = excluded.made_ms",
            params![d.asset_id, d.kind, d.source_name, source, d.made_ms],
        )?;
        Ok(())
    }
}
