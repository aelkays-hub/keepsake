//! Typed repositories. Read methods are available on every transaction; write
//! methods only on repositories from a [`super::WriteTx`].

mod ai;
mod aircraft_photos;
mod aircraft_report;
mod assets;
mod browse;
mod derivations;
mod events;
mod face_tree;
mod faces;
mod files;
mod flickr;
mod flight_match;
mod flight_report;
mod imports;
mod jobs;
mod labels;
mod meta;
mod name_tree;
mod place_report;
mod recipes;
mod renditions;
mod report;
mod search;
mod sequences;
mod sidecars;
mod subject_tree;
mod tags;
mod volumes;

pub use ai::{
    Ai, AiCounts, AircraftReadRow, DayItem, EditAdviceRow, FinRow, RangeItem, RegisterRow,
    RegisterSource,
};
pub use aircraft_photos::{AircraftOf, AircraftPhoto, Unused};
pub use aircraft_report::{
    AircraftGroup, AircraftReport, AircraftReportRepo, AircraftRow, AircraftTotals, AircraftYear,
    FLIGHT_KINDS, NO_FLIGHT_FROM,
};
pub use assets::{Assets, DayCount};
pub use browse::{
    Browse, BrowseRow, CalendarBucket, CalendarLevel, EditFields, Facet, FacetColumn, Shared, Sort,
    SortField,
};
pub use derivations::{Derivation, Derivations, FROM_RAW};
pub use events::{EventSpan, Events};
pub use faces::{
    box_iou, name_key, FaceCounts, FaceRow, FaceScan, FaceState, Faces, NewFace, Person,
    PersonPhoto, OTHER_FACE_SHARE, RESTORED_MODEL, SAME_FACE_IOU,
};
pub use files::Files;
pub use flickr::{FlickrQueued, FlickrRepo, FlickrUpload};
pub use flight_match::{
    ExportAsset, ExportFile, FlightFields, FlightMatch, FlightMatchListed, FlightMatchRepo,
    MatchCounts, MatchFilter, NamedPhoto,
};
pub use flight_report::{FlightReport, FlightReportRepo, FlightRow};
pub use imports::Imports;
pub use jobs::{Job, JobCounts, JobState, Jobs, NewJob, Priority};
pub use labels::Labels;
pub use meta::Meta;
pub use name_tree::{NameTreeMonth, NameTreeNode, NameTreeYear};
pub use place_report::{PlaceReport, PlaceRow, PlacedItem, Places};
pub use recipes::Recipes;
pub use renditions::Renditions;
pub use report::{DriveRow, LibraryReport, Report, ReportRow, UNKNOWN};
pub use search::{Search, SearchQuery};
pub use sequences::{Sequences, Shot};
pub use sidecars::Sidecars;
pub use subject_tree::{SubjectGroup, NOT_SURE, NO_SUBJECT, OWN_KEYWORDS};
pub use tags::Tags;
pub use volumes::Volumes;

use super::error::CatalogError;
use crate::relpath::RelPath;

macro_rules! define_repo {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        pub struct $name<'a, M> {
            pub(crate) conn: &'a rusqlite::Connection,
            _mode: std::marker::PhantomData<M>,
        }

        impl<'a, M> $name<'a, M> {
            pub(crate) fn new(conn: &'a rusqlite::Connection) -> Self {
                Self { conn, _mode: std::marker::PhantomData }
            }
        }
    };
}
pub(crate) use define_repo;

pub(crate) fn to_i64(v: u64, what: &str) -> Result<i64, CatalogError> {
    i64::try_from(v).map_err(|_| CatalogError::Invalid(format!("{what} {v} exceeds i64")))
}

pub(crate) fn to_u64(v: i64, what: &str) -> Result<u64, CatalogError> {
    u64::try_from(v).map_err(|_| CatalogError::Invalid(format!("negative {what}: {v}")))
}

/// Parse a stored path, mapping failures to a rusqlite conversion error so it
/// can be used inside row-mapping closures.
pub(crate) fn rel_path_col(row: &rusqlite::Row<'_>, idx: usize) -> rusqlite::Result<RelPath> {
    let s: String = row.get(idx)?;
    RelPath::parse(&s).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, Box::new(e))
    })
}

pub(crate) fn u64_col(row: &rusqlite::Row<'_>, idx: usize) -> rusqlite::Result<u64> {
    let v: i64 = row.get(idx)?;
    u64::try_from(v).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Integer, Box::new(e))
    })
}
