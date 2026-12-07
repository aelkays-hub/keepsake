//! Ask in plain English (ADR-064) for the UI: the question is understood
//! by `keepsake_core::ask`, on this computer first, else by the AI the user
//! set up for Tag with AI (its key and model). Only the question and the
//! library's tag, camera and lens names are sent, never a photo.
//!
//! One short request, answered while the user waits, so it runs in an
//! async command (off the UI thread), not on the job queue.

use keepsake_core::ai::cloud::{Provider, UreqHttp};
use keepsake_core::ask::{self, By, CloudTranslator, Translator, Vocab};
use keepsake_core::catalog::MediaKind;
use keepsake_core::settings::Settings;
use std::sync::Arc;
use tauri::State;

use crate::api::{AskAnswer, KindFilter, Query};
use crate::state::{err, AppState, CmdResult};

/// The AI to ask: the one offered first if it has a key, else the first
/// that has one; none without a key.
fn provider() -> Option<Provider> {
    let has = |p: Provider| {
        keepsake_platform::secrets::api_key(p.id())
            .ok()
            .flatten()
            .is_some()
    };
    let first = Settings::load()
        .map(|s| s.ai.cloud_provider())
        .unwrap_or_default();
    std::iter::once(first)
        .chain(Provider::ALL)
        .find(|p| has(*p))
}

fn translator() -> CloudTranslator {
    CloudTranslator::new(
        Arc::new(UreqHttp::new()),
        Arc::new(|p: Provider| keepsake_platform::secrets::api_key(p.id()).ok().flatten()),
        Arc::new(|p: Provider| {
            Settings::load()
                .map(|s| s.ai.cloud_model(p))
                .unwrap_or_else(|_| p.default_model())
        }),
    )
}

/// The answer for the UI.
pub fn answer_dto(a: &ask::Answer) -> AskAnswer {
    let q = &a.query;
    let list = |v: &Vec<String>| (!v.is_empty()).then(|| v.clone());
    AskAnswer {
        query: Query {
            text: q.text.clone(),
            from: q.from.clone(),
            to: q.to.clone(),
            camera: q.camera.clone(),
            lens: q.lens.clone(),
            kind: q.kind.map(|k| match k {
                MediaKind::Photo => KindFilter::Photo,
                MediaKind::Video => KindFilter::Video,
            }),
            min_rating: q.min_rating,
            undated: q.undated,
            tags: list(&q.tags),
            without_tags: list(&q.without_tags),
            aircraft: q.aircraft.then_some(true),
            ..Default::default()
        },
        understood: a.understood.clone(),
        by: match a.by {
            By::Device => "this computer".to_owned(),
            By::Ai(p) => p.name().to_owned(),
        },
        note: a.note.clone(),
    }
}

/// Ask a question about the catalogue: the search it means, in words.
#[tauri::command(async)]
pub fn ask(state: State<'_, AppState>, question: String) -> CmdResult<AskAnswer> {
    let question = question.trim();
    if question.is_empty() {
        return Err("type a question first".into());
    }
    let vocab = {
        let open = state.open()?;
        let cat = open.cat()?;
        Vocab::from_catalog(&cat).map_err(err)?
    };
    let today = chrono::Local::now().date_naive();
    let t = translator();
    let ai = provider().map(|p| (&t as &dyn Translator, p));
    Ok(answer_dto(&ask::ask(question, &vocab, today, ai)))
}
