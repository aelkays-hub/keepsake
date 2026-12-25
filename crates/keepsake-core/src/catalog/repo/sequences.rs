use rusqlite::{params, OptionalExtension};

use super::define_repo;
use crate::catalog::error::CatalogError;
use crate::catalog::{AssetId, Rw, SequenceId, SequenceKind, StillSequence, VolumeId};

define_repo!(
    /// Burst, bracket and interval runs of stills.
    Sequences
);

/// A photo with its time, to find bursts by ([`crate::bursts`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub id: AssetId,
    pub time_ms: i64,
    /// The capture day, local to where it was taken (`YYYY-MM-DD`).
    pub date: Option<String>,
    pub camera: Option<String>,
    pub name: String,
    pub raw: bool,
    /// An aircraft was read in it.
    pub aircraft: bool,
    /// It has a face.
    pub faces: bool,
}

impl<M> Sequences<'_, M> {
    /// Every photo with a time, by camera, time and name.
    pub fn shots(&self) -> Result<Vec<Shot>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT a.id, a.capture_ts_ms, a.capture_local_date, a.camera_model,
                    coalesce(a.primary_name, ''), a.is_raw,
                    EXISTS (SELECT 1 FROM aircraft_reads r WHERE r.asset_id = a.id),
                    EXISTS (SELECT 1 FROM faces f WHERE f.asset_id = a.id AND f.state <> 'hidden')
               FROM assets a
              WHERE a.media_kind = 'photo' AND a.capture_ts_ms IS NOT NULL
              ORDER BY a.camera_model, a.capture_ts_ms, a.primary_name, a.id",
        )?;
        let v = st
            .query_map([], |r| {
                Ok(Shot {
                    id: r.get(0)?,
                    time_ms: r.get(1)?,
                    date: r.get(2)?,
                    camera: r.get(3)?,
                    name: r.get(4)?,
                    raw: r.get::<_, Option<bool>>(5)?.unwrap_or(false),
                    aircraft: r.get(6)?,
                    faces: r.get(7)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    pub fn get(&self, id: SequenceId) -> Result<Option<StillSequence>, CatalogError> {
        let head: Option<(VolumeId, SequenceKind)> = self
            .conn
            .query_row(
                "SELECT volume_id, kind FROM sequences WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((volume_id, kind)) = head else {
            return Ok(None);
        };
        let mut st = self.conn.prepare(
            "SELECT asset_id FROM asset_sequences WHERE sequence_id = ?1 ORDER BY position",
        )?;
        let members = st
            .query_map([id], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(Some(StillSequence {
            id,
            volume_id,
            kind,
            members,
        }))
    }

    /// The sequence an asset belongs to, with its position.
    pub fn for_asset(&self, asset: AssetId) -> Result<Option<(StillSequence, u32)>, CatalogError> {
        let row: Option<(SequenceId, u32)> = self
            .conn
            .query_row(
                "SELECT sequence_id, position FROM asset_sequences WHERE asset_id = ?1",
                [asset],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match row {
            Some((id, pos)) => Ok(self.get(id)?.map(|s| (s, pos))),
            None => Ok(None),
        }
    }

    pub fn list(&self) -> Result<Vec<StillSequence>, CatalogError> {
        let mut st = self.conn.prepare("SELECT id FROM sequences ORDER BY id")?;
        let ids: Vec<SequenceId> = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(s) = self.get(id)? {
                out.push(s);
            }
        }
        Ok(out)
    }
}

impl Sequences<'_, Rw> {
    /// Insert or replace a sequence and its membership. Members leave any
    /// other sequence they were in.
    pub fn upsert(&self, s: &StillSequence) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO sequences (id, volume_id, kind) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET volume_id = excluded.volume_id, kind = excluded.kind",
            params![s.id, s.volume_id, s.kind],
        )?;
        self.conn
            .execute("DELETE FROM asset_sequences WHERE sequence_id = ?1", [s.id])?;
        for (pos, a) in s.members.iter().enumerate() {
            self.conn
                .execute("DELETE FROM asset_sequences WHERE asset_id = ?1", [a])?;
            self.conn.execute(
                "INSERT INTO asset_sequences (asset_id, sequence_id, position) VALUES (?1, ?2, ?3)",
                params![a, s.id, pos as i64],
            )?;
        }
        Ok(())
    }

    /// Remove sequences left with fewer than two members.
    pub fn delete_small(&self) -> Result<u64, CatalogError> {
        let n = self.conn.execute(
            "DELETE FROM sequences WHERE (SELECT count(*) FROM asset_sequences m WHERE m.sequence_id = sequences.id) < 2",
            [],
        )?;
        Ok(n as u64)
    }

    pub fn delete_for_volume(&self, volume: VolumeId) -> Result<(), CatalogError> {
        self.conn
            .execute("DELETE FROM sequences WHERE volume_id = ?1", [volume])?;
        Ok(())
    }
}
