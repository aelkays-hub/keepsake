//! On-device AI (ADR-035): content tags and same-day duplicates.
//!
//! - [`model`]: the SigLIP 2 image encoder, run with ONNX Runtime (loaded at
//!   run time from `vendor/` or the app's resources, never linked), on the
//!   GPU where it can (DirectML on Windows, CoreML on macOS), else the CPU.
//! - [`install`]: where the model and runtime are, and downloading the model
//!   into the user's cache folder (checked by BLAKE3).
//! - [`embedding`]: unit image vectors, stored as int8.
//! - [`dhash`]: a 64-bit difference hash, for exact and near-exact copies.
//! - [`labels`]: the built-in tag list and its text vectors (made once by
//!   `scripts/make-label-vectors.py`), and scoring an image against it.
//! - [`analyze`]: the `ai.analyze` job: one asset's thumbnail in, its
//!   embedding, hash and AI tags out. Originals are never read or changed.
//! - [`duplicates`]: groups of near-identical items within one day.
//! - [`aircraft`]: Read aircraft (ADR-041): the registration, airline and
//!   type of the planes in the photos the user picks, read on this
//!   computer.
//! - [`cloud`]: Tag with AI (ADR-036, ADR-038): photos the user picks are
//!   sent to Claude, ChatGPT or Gemini, and what it gives becomes their
//!   keywords.
//! - [`prints`]: pictures of pictures (ADR-080): scans and photographed
//!   prints, and when the original was taken.
//! - [`suggest`]: edit suggestions (ADR-042) for one photo, for Photoshop
//!   and Topaz Photo: measured here, and an AI asked when the user wants.
//!
//! The user's decisions (removed AI tags, keepers) are kept by
//! [`crate::metadata::MetadataService`], in the catalog and XMP sidecars.

pub mod aircraft;
pub mod analyze;
pub mod cloud;
pub mod dhash;
pub mod duplicates;
pub mod embedding;
pub mod faces;
pub mod install;
pub mod labels;
pub mod model;
pub mod prints;
pub mod suggest;
pub mod undated;

use std::path::PathBuf;

use thiserror::Error;

use crate::catalog::CatalogError;
use crate::render::RenderError;

pub use aircraft::JOB_AI_AIRCRAFT;
pub use analyze::{
    analyze_asset, enqueue_range, enqueue_target, range_status, stop_target, target_status,
    AnalyzeOutcome, Purpose, Target,
};
pub use cloud::{CloudModel, Provider, CLOUD_JOBS, JOB_AI_CLAUDE, JOB_AI_GEMINI, JOB_AI_OPENAI};
pub use duplicates::{DuplicateGroup, DuplicateMember, DuplicateSummary};
pub use embedding::Embedding;
pub use faces::scan::JOB_AI_FACES;
pub use labels::LabelSet;
pub use model::{Accel, ImageModel};

/// The job kind that analyses one asset to find duplicates (no tags).
pub const JOB_AI: &str = "ai.analyze";
/// The job kind that gives one asset its AI tags.
pub const JOB_AI_TAG: &str = "ai.tag";

/// Model id stored with each analysis. Bump the version after `@` when the
/// model file or preprocessing changes: every asset is then analysed again.
pub const MODEL_ID: &str = "siglip2-b16-224@1";

/// Who can be recorded as having given a keyword (ADR-039): the id as it
/// is stored, for an id this version knows. The cloud AIs and the aircraft
/// reader (ADR-041).
pub fn tag_source_id(id: &str) -> Option<&'static str> {
    let id = id.trim();
    if id == aircraft::SOURCE {
        return Some(aircraft::SOURCE);
    }
    cloud::Provider::parse(id).map(cloud::Provider::id)
}

/// Every keyword source, as (id, name for people), in the order shown.
pub fn tag_sources() -> Vec<(&'static str, &'static str)> {
    cloud::Provider::ALL
        .into_iter()
        .map(|p| (p.id(), p.name()))
        .chain(std::iter::once((aircraft::SOURCE, aircraft::SOURCE_NAME)))
        .collect()
}

/// Errors from the AI features.
#[derive(Debug, Error)]
pub enum AiError {
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error(transparent)]
    Render(#[from] RenderError),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// The model file is not installed.
    #[error("the AI model is not installed (looked for {0})")]
    ModelMissing(PathBuf),
    /// ONNX Runtime is missing or could not be loaded.
    #[error("ONNX Runtime could not be loaded: {0}")]
    Runtime(String),
    #[error("inference failed: {0}")]
    Inference(String),
    /// The graphics card hung or was reset: every model loaded on it is of
    /// no more use. Load them again, on the processor (ADR-094).
    #[error("the graphics card stopped responding: {0}")]
    GpuLost(String),
    #[error("image: {0}")]
    Image(String),
    /// The asset has no thumbnail yet (the job waits for it).
    #[error("no thumbnail yet")]
    NoThumbnail,
    #[error("label vectors: {0}")]
    Labels(String),
    #[error("model download failed: {0}")]
    Download(String),
    #[error("cancelled")]
    Cancelled,
    /// Tag with AI: no API key is saved for this provider.
    #[error("no {0} API key: add one in Settings")]
    NoApiKey(cloud::Provider),
    /// Tag with AI: the request failed; `retry` if trying again later
    /// may help.
    #[error("{message}")]
    Cloud { message: String, retry: bool },
    /// The service refuses for now and says until when (Unix ms): the job
    /// waits until then, its attempt not counted.
    #[error("{message}")]
    Later { message: String, until_ms: i64 },
    /// What is asked for cannot be known before then (Unix ms): only this
    /// job waits until then, its attempt not counted.
    #[error("{message}")]
    NotYet { message: String, until_ms: i64 },
}

impl AiError {
    pub fn is_busy(&self) -> bool {
        match self {
            AiError::Catalog(e) => e.is_busy(),
            AiError::Render(e) => e.is_busy(),
            _ => false,
        }
    }
}

impl From<image::ImageError> for AiError {
    fn from(e: image::ImageError) -> Self {
        AiError::Image(e.to_string())
    }
}
