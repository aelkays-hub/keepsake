//! Flight matching (ADR-075): export the aviation photos for a process
//! outside Keepsake that matches them against historical flight data, and
//! import what it sends back.
//!
//! - [`export`]: one CSV row per photo, its capture time exactly as the
//!   camera wrote it, read from the original file.
//! - [`import`]: a dry run, then (after a catalog copy) each photo's match
//!   kept in `flight_matches`, never in the user's own keywords or comment.
//! - [`blanks`]: the photos with a flight detail missing, as a CSV file,
//!   and filling the blanks from it (ADR-099).
//! - [`review`]: accept a candidate or reject them, and on request add the
//!   route keywords Add route gives.
//!
//! No capture time is changed anywhere: camera clock corrections are the
//! matching process's, recorded per match (`camera_offset_applied_minutes`).

pub mod blanks;
pub mod csv;
pub mod exif;
pub mod export;
pub mod import;
pub mod review;

use thiserror::Error;

/// Errors from flight matching.
#[derive(Debug, Error)]
pub enum FlightsError {
    #[error(transparent)]
    Catalog(#[from] crate::catalog::CatalogError),
    #[error(transparent)]
    Library(#[from] crate::library::LibraryError),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("the CSV file could not be read: {0}")]
    Csv(String),
    #[error("{0}")]
    Invalid(String),
    #[error("the file changed after the preview; preview it again")]
    Changed,
    #[error("stopped before finishing")]
    Cancelled,
}
