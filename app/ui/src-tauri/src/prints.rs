//! Pictures of pictures for the UI (ADR-080): the report's three lists, one
//! photo's answer for the Inspector, and saving answers. The work is in
//! `keepsake_core::ai::prints`.

use keepsake_core::ai::prints::{self, Answer, Answers, Taken};
use keepsake_core::catalog::{AssetId, Catalog};
use keepsake_core::render::{source, Cache, Variant};
use tauri::State;

use crate::api::{PrintAnswerDto, PrintPhotoDto, PrintsDto};
use crate::convert;
use crate::state::{err, AppState, CmdResult};

fn photo_dto(
    cat: &Catalog,
    cache: &Cache,
    id: AssetId,
    answer: Option<&Answer>,
) -> CmdResult<Option<PrintPhotoDto>> {
    // Answered, and no longer in the library.
    let Some(a) = cat.read(|tx| tx.assets().get(id)).map_err(err)? else {
        return Ok(None);
    };
    let thumb = source::source_hash(cat, id).ok().flatten().and_then(|h| {
        convert::cached(cache, Some(&h), Variant::Thumb256)
            .or_else(|| convert::cached(cache, Some(&h), Variant::Thumb1024))
    });
    Ok(Some(PrintPhotoDto {
        photo: id.to_string(),
        name: cat.read(|tx| tx.ai().photo_name(id)).map_err(err)?,
        thumb,
        scanner: a.camera_model.filter(|c| prints::is_scanner(c)),
        date: a
            .capture
            .and_then(|c| {
                let local = c.utc_ms + i64::from(c.utc_offset_min.unwrap_or(0)) * 60_000;
                chrono::DateTime::from_timestamp_millis(local)
            })
            .map(|d| d.format("%Y-%m-%d").to_string()),
        taken: answer.and_then(|a| a.taken.clone()),
    }))
}

/// Tools → Report → Pictures of pictures: those likely to be one, those
/// that are, and those that are not.
#[tauri::command(async)]
pub fn prints_report(state: State<'_, AppState>) -> CmdResult<PrintsDto> {
    let open = state.open()?;
    let answers = Answers::load(&open.lib).map_err(err)?;
    let cat = open.cat()?;
    let mut out = PrintsDto {
        likely: Vec::new(),
        prints: Vec::new(),
        not: Vec::new(),
    };
    for l in prints::likely(&cat, &answers).map_err(err)? {
        out.likely
            .extend(photo_dto(&cat, &open.cache, l.photo, None)?);
    }
    for (id, a) in &answers.photos {
        let Ok(id) = id.parse() else { continue };
        let list = if a.print {
            &mut out.prints
        } else {
            &mut out.not
        };
        list.extend(photo_dto(&cat, &open.cache, id, Some(a))?);
    }
    // By when the original was taken; those with no date first, to fill in.
    out.prints
        .sort_by(|a, b| (&a.taken, &a.name).cmp(&(&b.taken, &b.name)));
    out.not.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// What the user said about one photo.
#[tauri::command(async)]
pub fn prints_of_photo(state: State<'_, AppState>, id: String) -> CmdResult<PrintAnswerDto> {
    let open = state.open()?;
    let id: AssetId = id.parse().map_err(err)?;
    let answers = Answers::load(&open.lib).map_err(err)?;
    let a = answers.of(id);
    Ok(PrintAnswerDto {
        print: a.map(|a| a.print),
        taken: a.and_then(|a| a.taken.clone()),
    })
}

/// These photos are pictures of pictures (`print` true), are not (false),
/// or are not answered (null). `taken`: when the originals were taken; ""
/// for not known; null leaves it as it is.
#[tauri::command(async)]
pub fn prints_answer(
    state: State<'_, AppState>,
    ids: Vec<String>,
    print: Option<bool>,
    taken: Option<String>,
) -> CmdResult<()> {
    let open = state.open()?;
    let ids = ids
        .iter()
        .map(|i| i.parse::<AssetId>().map_err(err))
        .collect::<Result<Vec<_>, _>>()?;
    let taken = match taken {
        None => Taken::Keep,
        Some(t) if t.trim().is_empty() => Taken::Clear,
        Some(t) => Taken::Set(t),
    };
    let today = chrono::Local::now().date_naive();
    prints::answer(&open.lib, &ids, print, &taken, today).map_err(err)
}
