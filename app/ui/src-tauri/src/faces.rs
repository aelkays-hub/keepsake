//! Faces for the UI (ADR-040, step 2): turning Recognise faces on (which
//! downloads the two face models on a background thread, `faces://install`)
//! or off, its status, searching every photo now, stopping, and deleting
//! all face data. The work is in `keepsake_core::ai::faces`; searching runs
//! in the render service.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use keepsake_core::ai::faces::strangers::{self, Strangers};
use keepsake_core::ai::faces::{install, known, people, primary, report, scan, split};
use keepsake_core::ai::install as ai_install;
use keepsake_core::catalog::{AssetId, Catalog, FaceRow, FaceState, SearchQuery};
use keepsake_core::render::{source, Cache, Variant};
use keepsake_core::settings::Settings;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::api::{
    AiInstallProgress, FaceDto, FaceGroupsDto, FaceReportDto, FaceReportPersonDto, FaceSplitDto,
    FacesStatus, KnownFacesDto, KnownPersonDto, NameFacesDto, NameTreeMonth, NameTreeNode,
    NameTreeYear, PersonDto, PhotoFacesDto, Query, SubjectGroupDto, SuggestDto,
};
use crate::convert;
use crate::state::{err, AppState, CmdResult, Open};

/// What the face worker and the download last said.
#[derive(Default)]
pub struct FacesState {
    /// Where the face models run, once the face worker loaded them.
    accel: Mutex<Option<String>>,
    /// Why the face worker did not start.
    problem: Mutex<Option<String>>,
    /// The running download: its stop flag and bytes so far.
    install: Mutex<Option<(Arc<AtomicBool>, u64)>>,
}

fn set<T>(m: &Mutex<T>, v: T) {
    if let Ok(mut g) = m.lock() {
        *g = v;
    }
}

fn get<T: Clone>(m: &Mutex<T>) -> Option<T> {
    m.lock().ok().map(|g| g.clone())
}

impl FacesState {
    /// The render service loaded the face models (`accel`) or could not
    /// (`problem`).
    pub fn note(&self, accel: Option<String>, problem: Option<String>) {
        set(&self.accel, accel);
        set(&self.problem, problem);
    }
}

#[tauri::command(async)]
pub fn faces_status(state: State<'_, AppState>) -> CmdResult<FacesStatus> {
    let settings = Settings::load().map_err(err)?;
    let counts = match state.try_open() {
        Some(open) => {
            let cat = open.cat()?;
            scan::status(&cat).map_err(err)?
        }
        None => Default::default(),
    };
    let on = settings.ai.enabled && settings.ai.faces;
    let st = &state.faces;
    Ok(FacesStatus {
        enabled: settings.ai.faces,
        ai_enabled: settings.ai.enabled,
        models_installed: install::installed(),
        models_bytes: install::TOTAL_BYTES,
        runtime_found: ai_install::find_runtime().is_some(),
        accel: get(&st.accel).flatten().filter(|_| on),
        problem: get(&st.problem).flatten().filter(|_| on),
        installing: get(&st.install).flatten().map(|(_, done)| done),
        photos: counts.photos,
        scanned: counts.scanned,
        with_faces: counts.with_faces,
        faces: counts.faces,
        people: counts.people,
        pending: counts.pending,
        failed: counts.failed,
    })
}

fn save_and_restart(app: &AppHandle, enabled: bool) -> CmdResult<()> {
    let mut s = Settings::load().map_err(err)?;
    s.ai.faces = enabled;
    s.save().map_err(err)?;
    let state = app.state::<AppState>();
    state.faces.note(None, None);
    if state.try_open().is_some() {
        state.reload_settings()?;
        crate::render::restart_service(app)?;
    }
    let _ = app.emit("faces://status", ());
    Ok(())
}

/// Turn Recognise faces on or off. On: downloads the two face models first
/// if needed (progress on `faces://install`). Needs On-device AI on.
#[tauri::command(async)]
pub fn faces_enable(app: AppHandle, enabled: bool) -> CmdResult<()> {
    if enabled && !Settings::load().map_err(err)?.ai.enabled {
        return Err("Turn on On-device AI first (just above).".into());
    }
    if !enabled || install::installed() {
        return save_and_restart(&app, enabled);
    }
    let state = app.state::<AppState>();
    let cancel = {
        let mut slot = state
            .faces
            .install
            .lock()
            .map_err(|_| "faces state poisoned")?;
        if slot.is_some() {
            return Ok(()); // already downloading
        }
        let c = Arc::new(AtomicBool::new(false));
        *slot = Some((Arc::clone(&c), 0));
        c
    };
    let app2 = app.clone();
    std::thread::Builder::new()
        .name("faces-install".into())
        .spawn(move || {
            let st = app2.state::<AppState>();
            let r = install::install(&cancel, &mut |done, total| {
                if let Ok(mut s) = st.faces.install.lock() {
                    if let Some(slot) = s.as_mut() {
                        slot.1 = done;
                    }
                }
                let _ = app2.emit(
                    "faces://install",
                    AiInstallProgress {
                        done,
                        total,
                        finished: false,
                        error: None,
                    },
                );
            });
            set(&st.faces.install, None);
            let error = match r {
                Ok(()) => save_and_restart(&app2, true).err(),
                Err(keepsake_core::ai::AiError::Cancelled) => Some("cancelled".to_owned()),
                Err(e) => Some(e.to_string()),
            };
            let _ = app2.emit(
                "faces://install",
                AiInstallProgress {
                    done: 0,
                    total: install::TOTAL_BYTES,
                    finished: true,
                    error,
                },
            );
        })
        .map_err(err)?;
    Ok(())
}

#[tauri::command(async)]
pub fn faces_install_cancel(state: State<'_, AppState>) -> CmdResult<()> {
    if let Some((c, _)) = get(&state.faces.install).flatten() {
        c.store(true, Ordering::SeqCst);
    }
    Ok(())
}

/// Search every photo not yet searched, in the background. Returns how
/// many were queued.
#[tauri::command(async)]
pub fn faces_scan_all(app: AppHandle, state: State<'_, AppState>) -> CmdResult<u64> {
    let s = Settings::load().map_err(err)?;
    if !(s.ai.enabled && s.ai.faces) {
        return Err("Turn on Recognise faces first.".into());
    }
    let open = state.open()?;
    let n = {
        let mut cat = open.writer()?;
        scan::enqueue_unscanned(&mut cat).map_err(err)?
    };
    crate::render::start_service(&app)?;
    Ok(n)
}

/// Stop searching: the photos not searched yet are not; what was found
/// stays.
#[tauri::command(async)]
pub fn faces_stop(state: State<'_, AppState>) -> CmdResult<u64> {
    let open = state.open()?;
    let mut cat = open.writer()?;
    scan::stop(&mut cat).map_err(err)
}

/// Delete all face data: every face, person and decision, and the queued
/// searches. Originals and the face models are not touched. Returns how
/// many faces there were.
#[tauri::command(async)]
pub fn faces_delete_all(app: AppHandle, state: State<'_, AppState>) -> CmdResult<u64> {
    let open = state.open()?;
    let n = {
        let mut cat = open.writer()?;
        scan::delete_all(&open.lib, &mut cat).map_err(err)?
    };
    let _ = app.emit("faces://status", ());
    Ok(n)
}

/// Turn Recognise faces off and delete the downloaded face models. Face
/// data stays (Delete all face data removes it).
#[tauri::command(async)]
pub fn faces_remove_models(app: AppHandle) -> CmdResult<bool> {
    save_and_restart(&app, false)?;
    install::remove().map_err(err)
}

// ── Name and find (ADR-040, step 3) ────────────────────────────────────────

fn faces_on() -> CmdResult<()> {
    let s = Settings::load().map_err(err)?;
    if s.ai.enabled && s.ai.faces {
        Ok(())
    } else {
        Err("Turn on Recognise faces first (Settings).".into())
    }
}

fn thumb(cat: &Catalog, cache: &Cache, asset: AssetId) -> Option<String> {
    let hash = source::source_hash(cat, asset).ok()??;
    convert::cached(cache, Some(&hash), Variant::Thumb1024)
        .or_else(|| convert::cached(cache, Some(&hash), Variant::Thumb256))
}

fn face_dto(cat: &Catalog, cache: &Cache, f: &FaceRow) -> CmdResult<FaceDto> {
    let person = match f.person {
        Some(p) => cat
            .read(|tx| tx.faces().person(p))
            .map_err(err)?
            .map(|p| p.name),
        None => None,
    };
    let (pw, ph) = cat
        .read(|tx| tx.faces().scan(f.asset_id))
        .map_err(err)?
        .map_or((1024, 768), |s| (s.width, s.height));
    Ok(FaceDto {
        id: f.id,
        photo: f.asset_id.to_string(),
        thumb: thumb(cat, cache, f.asset_id),
        pw,
        ph,
        x: f.face.x,
        y: f.face.y,
        w: f.face.w,
        h: f.face.h,
        person,
        person_id: f.person,
        state: f.state.as_str().to_owned(),
        likeness: f
            .likeness
            .map(|l| (l.clamp(0.0, 1.0) * 100.0).round() as u8),
        date: f
            .capture_ms
            .and_then(chrono::DateTime::from_timestamp_millis)
            .map(|d| d.format("%Y-%m-%d").to_string()),
    })
}

fn suggest_dto(o: people::SuggestOutcome, match_pct: u8) -> SuggestDto {
    SuggestDto {
        added: o.added,
        waiting: o.waiting,
        confirmed: o.confirmed,
        from_year: o.from_year,
        to_year: o.to_year,
        match_pct,
    }
}

/// The face cut-off in the settings, as a cosine and in percent.
fn face_match() -> CmdResult<(f32, u8)> {
    let s = Settings::load().map_err(err)?;
    let m = s.ai.face_match();
    Ok((m, (m * 100.0).round() as u8))
}

/// The faces in a photo (not those hidden as "not a face"). One not
/// searched yet is searched now, ahead of the rest (`searched` false until
/// it is: ask again), unless `search` is false (the Inspector, the viewer).
#[tauri::command(async)]
pub fn faces_of_photo(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    search: Option<bool>,
) -> CmdResult<PhotoFacesDto> {
    faces_on()?;
    let open = state.open()?;
    let asset: AssetId = convert::id(&id, "asset")?;
    let (searched, rows) = {
        let cat = open.cat()?;
        let searched = cat
            .read(|tx| tx.faces().scan(asset))
            .map_err(err)?
            .is_some_and(|s| s.model == keepsake_core::ai::faces::MODEL_ID);
        (
            searched,
            cat.read(|tx| tx.faces().for_asset(asset)).map_err(err)?,
        )
    };
    if !searched && search.unwrap_or(true) {
        {
            let mut cat = open.writer()?;
            scan::search_now(&mut cat, asset).map_err(err)?;
        }
        crate::render::start_service(&app)?;
    }
    let cat = open.cat()?;
    let strangers = Strangers::load(&open.lib).map_err(err)?;
    let unknown: Vec<i64> = rows
        .iter()
        .filter(|f| strangers.is(f))
        .map(|f| f.id)
        .collect();
    let rows = strangers.reveal(rows);
    let faces = rows
        .iter()
        .map(|f| {
            let mut d = face_dto(&cat, &open.cache, f)?;
            if unknown.contains(&f.id) {
                d.state = "stranger".into();
            }
            Ok(d)
        })
        .collect::<CmdResult<_>>()?;
    let choice = primary::Choices::load(&open.lib).map_err(err)?.of(asset);
    Ok(PhotoFacesDto {
        searched,
        faces,
        primary: primary::primary(&rows, choice),
        primary_chosen: choice.is_some(),
    })
}

/// The search `q` asks for, with a person's primary photos looked up.
pub fn query(open: &Open, q: &Query) -> CmdResult<SearchQuery> {
    let mut out = convert::query(q)?;
    if let Some(name) = q.primary_person.as_deref() {
        let cat = open.cat()?;
        out.only = Some(primary::photos_of(&open.lib, &cat, name).map_err(err)?);
    }
    Ok(out)
}

/// Whose photo it is (ADR-078): `face` is the primary one, none: no face
/// is; `automatic`: worked out again.
#[tauri::command(async)]
pub fn faces_set_primary(
    state: State<'_, AppState>,
    photo: String,
    face: Option<i64>,
    automatic: bool,
) -> CmdResult<()> {
    let open = state.open()?;
    let asset: AssetId = convert::id(&photo, "asset")?;
    // The writer: one change to the saved choices at a time.
    let cat = open.writer()?;
    if automatic {
        primary::automatic(&open.lib, asset)
    } else {
        primary::choose(&open.lib, &cat, asset, face)
    }
    .map_err(err)
}

/// Everyone named, by name.
/// The sidebar's tree by face: each named person A to Z, then the photos
/// with a face that has no name, by year and month (ADR-053).
#[tauri::command(async)]
pub fn faces_tree(state: State<'_, AppState>) -> CmdResult<Vec<NameTreeNode>> {
    let open = state.open()?;
    let cat = open.cat()?;
    let t = cat.read(|tx| tx.faces().tree()).map_err(err)?;
    Ok(t.iter().map(tree_node).collect())
}

/// The sidebar's tree by subject (ADR-091): what shows no aircraft and no
/// people, by what it shows, then by year and month.
#[tauri::command(async)]
pub fn subjects_tree(state: State<'_, AppState>) -> CmdResult<Vec<SubjectGroupDto>> {
    let open = state.open()?;
    let cat = open.cat()?;
    let t = cat.read(|tx| tx.tags().subject_tree()).map_err(err)?;
    Ok(t.into_iter()
        .map(|g| SubjectGroupDto {
            name: g.name,
            photos: g.photos,
            subjects: g.subjects.iter().map(tree_node).collect(),
            years: g.years.iter().map(tree_year).collect(),
            all: g.all,
        })
        .collect())
}

fn tree_node(n: &keepsake_core::catalog::NameTreeNode) -> NameTreeNode {
    NameTreeNode {
        name: n.name.clone(),
        photos: n.photos,
        years: n.years.iter().map(tree_year).collect(),
    }
}

fn tree_year(y: &keepsake_core::catalog::NameTreeYear) -> NameTreeYear {
    NameTreeYear {
        year: y.year,
        photos: y.photos,
        months: y
            .months
            .iter()
            .map(|m| NameTreeMonth {
                month: m.month,
                photos: m.photos,
            })
            .collect(),
    }
}

#[tauri::command(async)]
pub fn faces_people(state: State<'_, AppState>) -> CmdResult<Vec<PersonDto>> {
    let open = state.open()?;
    // Suggestions made with older matching (or another cut-off) are scored
    // again: those no longer alike enough are taken off.
    {
        let (cut, _) = face_match()?;
        let mut cat = open.writer()?;
        people::rescore_all(&mut cat, cut).map_err(err)?;
    }
    let cat = open.cat()?;
    let list = cat.read(|tx| tx.faces().people()).map_err(err)?;
    list.into_iter()
        .map(|p| {
            let confirmed = cat
                .read(|tx| tx.faces().of_person(p.id, FaceState::Confirmed))
                .map_err(err)?
                .len() as u64;
            Ok(PersonDto {
                id: p.id,
                name: p.name,
                confirmed,
            })
        })
        .collect()
}

/// Photos dropped on a person in the sidebar's face tree: they are that
/// person's and nobody else's (`people::tag_person`). Up to 50 photos are
/// done before this returns; more on a thread that reports with
/// `edit://progress`.
#[tauri::command(async)]
pub fn faces_tag_person(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: crate::api::Selection,
    name: String,
) -> CmdResult<crate::api::EditResult> {
    if name.trim().is_empty() {
        return Err("a person needs a name".into());
    }
    let ids = crate::edit::resolve(&state, &selection)?;
    let open = state.open()?;
    let total = ids.len() as u64;
    if ids.len() <= 50 {
        let mut cat = open.writer()?;
        let out = people::tag_person(
            &open.lib,
            &mut cat,
            &ids,
            &name,
            keepsake_core::jobs::now_ms(),
        )
        .map_err(err)?;
        if let Some((id, e)) = out.failed.into_iter().next() {
            return Err(format!("{id}: {e}"));
        }
        return Ok(crate::api::EditResult {
            changed: total,
            background: false,
        });
    }
    std::thread::Builder::new()
        .name("faces-tag-person".into())
        .spawn(move || {
            let Ok(mut cat) = open.lib.open_catalog() else {
                return;
            };
            let mut errors: Vec<String> = Vec::new();
            let mut done = 0u64;
            for chunk in ids.chunks(200) {
                match people::tag_person(
                    &open.lib,
                    &mut cat,
                    chunk,
                    &name,
                    keepsake_core::jobs::now_ms(),
                ) {
                    Ok(out) => {
                        for (id, e) in out.failed {
                            if errors.len() < 20 {
                                errors.push(format!("{id}: {e}"));
                            }
                        }
                    }
                    Err(e) => {
                        if errors.len() < 20 {
                            errors.push(e.to_string());
                        }
                    }
                }
                done += chunk.len() as u64;
                let _ = app.emit(
                    "edit://progress",
                    crate::api::EditProgress {
                        done,
                        total,
                        finished: done == total,
                        errors: errors.clone(),
                    },
                );
            }
        })
        .map_err(err)?;
    Ok(crate::api::EditResult {
        changed: total,
        background: true,
    })
}

/// Name a face: it is that person's (a new name adds a person).
#[tauri::command(async)]
pub fn faces_name(state: State<'_, AppState>, face: i64, name: String) -> CmdResult<PersonDto> {
    let open = state.open()?;
    let mut cat = open.writer()?;
    let id = people::name_face(
        &open.lib,
        &mut cat,
        face,
        &name,
        keepsake_core::jobs::now_ms(),
    )
    .map_err(err)?;
    let p = cat
        .read(|tx| tx.faces().person(id))
        .map_err(err)?
        .ok_or("the person was not saved")?;
    let confirmed = cat
        .read(|tx| tx.faces().of_person(id, FaceState::Confirmed))
        .map_err(err)?
        .len() as u64;
    Ok(PersonDto {
        id,
        name: p.name,
        confirmed,
    })
}

/// Find: search every photo not searched yet (in the background) so the
/// person can be looked for in all of them. Returns how many were queued;
/// follow it with `faces_status`, then `faces_suggest`.
#[tauri::command(async)]
pub fn faces_find(app: AppHandle, state: State<'_, AppState>) -> CmdResult<u64> {
    faces_on()?;
    let open = state.open()?;
    let n = {
        let mut cat = open.writer()?;
        scan::enqueue_unscanned(&mut cat).map_err(err)?
    };
    if n > 0 {
        crate::render::start_service(&app)?;
    }
    Ok(n)
}

/// Suggest the person's faces among the faces found so far (Find more:
/// again, with the faces confirmed since).
/// `match_pct`: a new cut-off (the stricter/looser control), kept for next
/// time; the waiting suggestions are scored again with it.
#[tauri::command(async)]
pub fn faces_suggest(
    state: State<'_, AppState>,
    person: i64,
    match_pct: Option<u8>,
) -> CmdResult<SuggestDto> {
    if let Some(p) = match_pct {
        let mut s = Settings::load().map_err(err)?;
        s.ai.face_match_pct = p;
        s.save().map_err(err)?;
    }
    let (cut, pct) = face_match()?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    Ok(suggest_dto(
        people::suggest(&mut cat, person, cut).map_err(err)?,
        pct,
    ))
}

/// A person's confirmed faces, least like the others first (with how
/// alike, 0–100): to find mistakes.
#[tauri::command(async)]
pub fn faces_check(state: State<'_, AppState>, person: i64) -> CmdResult<Vec<FaceDto>> {
    let open = state.open()?;
    let cat = open.cat()?;
    people::check(&cat, person)
        .map_err(err)?
        .iter()
        .map(|(f, like)| {
            let mut d = face_dto(&cat, &open.cache, f)?;
            d.likeness = Some((like.clamp(0.0, 1.0) * 100.0).round() as u8);
            Ok(d)
        })
        .collect()
}

/// The person's suggestions waiting for an answer, best first.
#[tauri::command(async)]
pub fn faces_review(state: State<'_, AppState>, person: i64) -> CmdResult<Vec<FaceDto>> {
    let open = state.open()?;
    let cat = open.cat()?;
    people::review(&cat, person)
        .map_err(err)?
        .iter()
        .map(|f| face_dto(&cat, &open.cache, f))
        .collect()
}

/// The user's answers on suggestions: `confirm` are the person's, `reject`
/// are not. Returns `[confirmed, rejected]`.
#[tauri::command(async)]
pub fn faces_decide(
    state: State<'_, AppState>,
    person: i64,
    confirm: Vec<i64>,
    reject: Vec<i64>,
) -> CmdResult<[u64; 2]> {
    let open = state.open()?;
    let mut cat = open.writer()?;
    let (c, r) = people::decide(&open.lib, &mut cat, person, &confirm, &reject).map_err(err)?;
    Ok([c, r])
}

/// "Not this person" on a face (the viewer's face menu). Returns whether it
/// had a person.
#[tauri::command(async)]
pub fn faces_not_person(state: State<'_, AppState>, face: i64) -> CmdResult<bool> {
    let open = state.open()?;
    let mut cat = open.writer()?;
    people::not_this_person(&open.lib, &mut cat, face).map_err(err)
}

/// "Not a face": hidden for good.
#[tauri::command(async)]
pub fn faces_not_face(state: State<'_, AppState>, face: i64) -> CmdResult<()> {
    let open = state.open()?;
    let mut cat = open.writer()?;
    people::not_a_face(&open.lib, &mut cat, face).map_err(err)
}

// ── The Face report (ADR-068) ──────────────────────────────────────────────

/// Tools → Report → Faces: who is named and in how many photos, and the
/// faces with no name yet. Read-only.
#[tauri::command(async)]
pub fn faces_report(state: State<'_, AppState>) -> CmdResult<FaceReportDto> {
    let open = state.open()?;
    let cat = open.cat()?;
    let r = report::report(&cat).map_err(err)?;
    Ok(FaceReportDto {
        people: r
            .people
            .into_iter()
            .map(|p| FaceReportPersonDto {
                name: p.name,
                photos: p.photos,
                faces: p.faces,
            })
            .collect(),
        unnamed_photos: r.unnamed_photos,
        unnamed_faces: r.unnamed_faces,
    })
}

/// The unnamed faces in groups that look alike (with the Name and find
/// cut-off), to name a group at once. Read-only.
#[tauri::command(async)]
pub fn faces_unnamed_groups(state: State<'_, AppState>) -> CmdResult<FaceGroupsDto> {
    let (cut, _) = face_match()?;
    let open = state.open()?;
    let cat = open.cat()?;
    let g = report::unnamed_groups(&cat, cut).map_err(err)?;
    groups_dto(&cat, &open.cache, &g, report::group_match(cut))
}

fn groups_dto(
    cat: &Catalog,
    cache: &Cache,
    g: &report::FaceGroups,
    alike: f32,
) -> CmdResult<FaceGroupsDto> {
    let dtos = |v: &[FaceRow]| -> CmdResult<Vec<FaceDto>> {
        v.iter().map(|f| face_dto(cat, cache, f)).collect()
    };
    Ok(FaceGroupsDto {
        groups: g.groups.iter().map(|v| dtos(v)).collect::<CmdResult<_>>()?,
        alone: dtos(&g.alone)?,
        match_pct: (alike * 100.0).round() as u8,
    })
}

fn known_dtos(
    cat: &Catalog,
    cache: &Cache,
    people: &[known::KnownPerson],
) -> CmdResult<Vec<KnownPersonDto>> {
    people
        .iter()
        .map(|p| {
            Ok(KnownPersonDto {
                person: PersonDto {
                    id: p.person.id,
                    name: p.person.name.clone(),
                    confirmed: p.confirmed,
                },
                faces: p
                    .faces
                    .iter()
                    .map(|f| face_dto(cat, cache, f))
                    .collect::<CmdResult<_>>()?,
            })
        })
        .collect()
}

/// The faces under one name sorted into the people they look like (Split
/// into people, ADR-100); `alike_pct`: how alike a group is. Read-only.
#[tauri::command(async)]
pub fn faces_split(
    state: State<'_, AppState>,
    name: String,
    alike_pct: Option<u8>,
) -> CmdResult<FaceSplitDto> {
    let (cut, _) = face_match()?;
    let alike = alike_pct.map_or(split::DEFAULT_ALIKE, |p| f32::from(p) / 100.0);
    let open = state.open()?;
    let cat = open.cat()?;
    let s = split::split(&cat, &name, cut, alike)
        .map_err(err)?
        .ok_or_else(|| format!("no face is named {name}"))?;
    let pct = |v: f32| (v * 100.0).round() as u8;
    Ok(FaceSplitDto {
        like: known_dtos(&cat, &open.cache, &s.like)?,
        rest: groups_dto(&cat, &open.cache, &s.rest, s.alike)?,
        person: PersonDto {
            id: s.person.id,
            name: s.person.name,
            confirmed: s.faces,
        },
        photos: s.photos,
        min_pct: pct(split::ALIKE_RANGE.0),
        max_pct: pct(split::ALIKE_RANGE.1),
    })
}

/// Every face with no name compared with everyone named (Tools → Match
/// faces, ADR-096). Read-only.
#[tauri::command(async)]
pub fn faces_known(state: State<'_, AppState>) -> CmdResult<KnownFacesDto> {
    let (cut, _) = face_match()?;
    let open = state.open()?;
    let cat = open.cat()?;
    let k = known::matches(&cat, cut).map_err(err)?;
    let people = known_dtos(&cat, &open.cache, &k.people)?;
    Ok(KnownFacesDto {
        people,
        unnamed: k.unnamed,
        small: k.small,
    })
}

/// How many faces with no name look like someone named: said once new
/// photos have been searched.
#[tauri::command(async)]
pub fn faces_known_count(state: State<'_, AppState>) -> CmdResult<u64> {
    let (cut, _) = face_match()?;
    let open = state.open()?;
    let cat = open.cat()?;
    let k = known::matches(&cat, cut).map_err(err)?;
    Ok(k.people.iter().map(|p| p.faces.len() as u64).sum())
}

/// The user's answers for one person in Match faces: `confirm` are theirs,
/// `reject` are not. Returns how many faces were named.
#[tauri::command(async)]
pub fn faces_known_answer(
    state: State<'_, AppState>,
    person: i64,
    confirm: Vec<i64>,
    reject: Vec<i64>,
) -> CmdResult<u64> {
    let open = state.open()?;
    let mut cat = open.writer()?;
    known::answer(&open.lib, &mut cat, person, &confirm, &reject).map_err(err)
}

/// Name several faces at once (`people::name_faces`): their photos'
/// sidecars and keywords follow.
#[tauri::command(async)]
pub fn faces_name_many(
    state: State<'_, AppState>,
    faces: Vec<i64>,
    name: String,
) -> CmdResult<NameFacesDto> {
    if name.trim().is_empty() {
        return Err("a person needs a name".into());
    }
    let open = state.open()?;
    let mut cat = open.writer()?;
    let out = people::name_faces(
        &open.lib,
        &mut cat,
        &faces,
        &name,
        keepsake_core::jobs::now_ms(),
    )
    .map_err(err)?;
    let p = cat
        .read(|tx| tx.faces().person(out.person))
        .map_err(err)?
        .ok_or("the person was not saved")?;
    let confirmed = cat
        .read(|tx| tx.faces().of_person(out.person, FaceState::Confirmed))
        .map_err(err)?
        .len() as u64;
    Ok(NameFacesDto {
        person: PersonDto {
            id: out.person,
            name: p.name,
            confirmed,
        },
        faces: out.faces,
        photos: out.photos,
    })
}

/// "Don't know them" on these faces (ADR-079): off the faces with no name.
/// Returns how many.
#[tauri::command(async)]
pub fn faces_dont_know(state: State<'_, AppState>, faces: Vec<i64>) -> CmdResult<u64> {
    let open = state.open()?;
    let mut cat = open.writer()?;
    strangers::dont_know(&open.lib, &mut cat, &faces).map_err(err)
}

/// Put a face marked "Don't know them" back with the faces with no name.
#[tauri::command(async)]
pub fn faces_put_back(state: State<'_, AppState>, face: i64) -> CmdResult<bool> {
    let open = state.open()?;
    let mut cat = open.writer()?;
    strangers::put_back(&open.lib, &mut cat, face).map_err(err)
}

/// "Not a face" on several faces at once. Returns how many were hidden.
#[tauri::command(async)]
pub fn faces_not_faces(state: State<'_, AppState>, faces: Vec<i64>) -> CmdResult<u64> {
    let open = state.open()?;
    let mut cat = open.writer()?;
    people::not_faces(&open.lib, &mut cat, &faces).map_err(err)
}
