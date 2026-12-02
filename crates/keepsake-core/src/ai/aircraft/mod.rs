//! Reading aircraft, on this computer (ADR-041): the registration and the
//! airline painted on a plane, and its type.
//!
//! - [`ocr`]: the text in a picture, found and read by PP-OCR's two models
//!   with the ONNX Runtime the other AI features use.
//! - [`marks`]: what that text says: which words are a registration, which
//!   an airline (`airlines.tsv`), which a type spelt out by the door.
//! - [`types`]: the type a picture looks like, from its SigLIP 2 embedding
//!   and a list of types (`aircraft-types.tsv`), when no type is painted.
//! - [`planes`]: where the aircraft are in a picture (YOLOX-s), so that
//!   only the text on them is read.
//! - [`install`]: where the text models and the aircraft finder are, and
//!   downloading them.
//! - [`built`]: when an aircraft was built (OpenSky's database, or typed),
//!   for its age.
//! - [`near`]: a registration read one look-alike letter off a known
//!   aircraft, offered as that one.
//! - [`route`]: the flight a photo shows (OpenSky's flight history), for
//!   Add route.
//! - [`cloud_read`]: Read aircraft with AI: one hard photo sent to
//!   Claude, ChatGPT or Gemini, its answer offered for review (ADR-060,
//!   ADR-061); [`worked_out`]: the registrations worked out from it.
//! - [`scan`]: the `ai.aircraft` job: one item's picture in, its
//!   `Aircraft|…` keywords out. Originals are only read.

pub mod built;
pub mod cloud_read;
pub mod complete;
pub mod fins;
pub mod fr24;
pub mod install;
pub mod lookup;
pub mod marks;
pub mod near;
pub mod ocr;
pub mod planes;
pub mod register;
pub mod route;
pub mod scan;
pub mod types;
pub mod worked_out;

pub use scan::{JOB_AI_AIRCRAFT, SOURCE, SOURCE_NAME};

/// The reader's id, logged with each item read. Bump the version after
/// `@` when the models, the lists or the rules change.
pub const MODEL_ID: &str = "ppocr-v5-server-det+en-rec@2";
