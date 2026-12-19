//! Send to Camera Raw (ADR-070): the slider values of the edit suggestions
//! the user ticks, written where Adobe Camera Raw reads them, so Photoshop
//! opens the photo with those sliders already set.
//!
//! - A **RAW** file: Camera Raw's own sidecar `<stem>.xmp` beside it
//!   (`DSC00001.xmp` for `DSC00001.ARW`), only when there is none yet or
//!   the one there is Keepsake's and untouched since. Settings made in
//!   Camera Raw or Lightroom are never overwritten.
//! - Anything else (JPEG, HEIC, TIFF; Camera Raw keeps their settings
//!   inside the file, which Keepsake never changes), a RAW whose sidecar
//!   is someone else's, or a RAW on a card that cannot be written to: one
//!   Camera Raw **preset**, `Keepsake suggestion`, in Adobe's presets
//!   folder, replaced each time. A preset only moves the sliders it names.
//!
//! Several photos at once (up to [`MAX_PHOTOS`], ADR-076): each RAW its own
//! sidecar as above, and each other photo its own preset,
//! `Keepsake - <file name>`, in the same group. The presets of the last
//! batch are removed first, so the group holds only the latest.
//!
//! The original is never opened for writing.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::xmp::{ns, sidecar, XmpError, XmpPacket};

/// The preset's name in Camera Raw, and its group.
pub const PRESET_NAME: &str = "Keepsake suggestion";
pub const PRESET_GROUP: &str = "Keepsake";
/// The preset's file, under Camera Raw's `Settings` folder.
pub const PRESET_FILE: &str = "Keepsake/Keepsake suggestion.xmp";
/// The same id every time, so Camera Raw sees the one preset replaced,
/// not a new one.
const PRESET_UUID: &str = "6B1E3C2A9D4F4E7A8C0B5D2F1A3E7C94";
/// A batch's presets are named `Keepsake - DSC00001.JPG`.
pub const BATCH_PREFIX: &str = "Keepsake - ";
/// The most photos sent to Camera Raw (and given suggestions) at once.
pub const MAX_PHOTOS: usize = 10;

/// What Keepsake writes in its own sidecar, so it knows the file is its own.
const MARK: &str = "CameraRawFrom";
const MARK_VALUE: &str = "Edit suggestions";

/// The Camera Raw process the slider names belong to (the 2012 sliders,
/// current since Camera Raw 11).
const PROCESS_VERSION: &str = "11.0";
const VERSION: &str = "17.0";

/// Slider values for Camera Raw; `None` leaves a slider as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraRaw {
    /// Stops, -5 to +5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exposure: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contrast: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlights: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadows: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whites: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blacks: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dehaze: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vibrance: Option<i32>,
    /// Manual Noise Reduction: Luminance, 0 to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luminance_nr: Option<i32>,
    /// Manual Noise Reduction: Color, 0 to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_nr: Option<i32>,
}

/// The whole-number sliders: label, Camera Raw name, lowest, highest.
type IntSlider = (
    &'static str,
    &'static str,
    i32,
    i32,
    fn(&CameraRaw) -> Option<i32>,
    fn(&mut CameraRaw) -> &mut Option<i32>,
);

const INT_SLIDERS: [IntSlider; 9] = [
    (
        "Contrast",
        "Contrast2012",
        -100,
        100,
        |c| c.contrast,
        |c| &mut c.contrast,
    ),
    (
        "Highlights",
        "Highlights2012",
        -100,
        100,
        |c| c.highlights,
        |c| &mut c.highlights,
    ),
    (
        "Shadows",
        "Shadows2012",
        -100,
        100,
        |c| c.shadows,
        |c| &mut c.shadows,
    ),
    (
        "Whites",
        "Whites2012",
        -100,
        100,
        |c| c.whites,
        |c| &mut c.whites,
    ),
    (
        "Blacks",
        "Blacks2012",
        -100,
        100,
        |c| c.blacks,
        |c| &mut c.blacks,
    ),
    (
        "Dehaze",
        "Dehaze",
        -100,
        100,
        |c| c.dehaze,
        |c| &mut c.dehaze,
    ),
    (
        "Vibrance",
        "Vibrance",
        -100,
        100,
        |c| c.vibrance,
        |c| &mut c.vibrance,
    ),
    (
        "Luminance noise",
        "LuminanceSmoothing",
        0,
        100,
        |c| c.luminance_nr,
        |c| &mut c.luminance_nr,
    ),
    (
        "Color noise",
        "ColorNoiseReduction",
        0,
        100,
        |c| c.color_nr,
        |c| &mut c.color_nr,
    ),
];
const EXPOSURE: &str = "Exposure2012";

/// Every Camera Raw property Keepsake writes in its own sidecar.
const OURS: [&str; 15] = [
    "Version",
    "ProcessVersion",
    "HasSettings",
    "WhiteBalance",
    EXPOSURE,
    "Contrast2012",
    "Highlights2012",
    "Shadows2012",
    "Whites2012",
    "Blacks2012",
    "Dehaze",
    "Vibrance",
    "LuminanceSmoothing",
    "ColorNoiseReduction",
    "AlreadyApplied",
];

fn signed(v: i32) -> String {
    if v == 0 {
        "0".to_owned()
    } else {
        format!("{v:+}")
    }
}

fn stops(v: f32) -> String {
    if v == 0.0 {
        "0.00".to_owned()
    } else {
        format!("{v:+.2}")
    }
}

impl CameraRaw {
    /// No slider is set.
    pub fn is_empty(&self) -> bool {
        self.exposure.is_none() && INT_SLIDERS.iter().all(|s| (s.4)(self).is_none())
    }

    /// Kept within Camera Raw's ranges; a value that is not a number is
    /// dropped.
    pub fn clamped(mut self) -> Self {
        self.exposure = self
            .exposure
            .filter(|e| e.is_finite())
            .map(|e| ((e.clamp(-5.0, 5.0) * 100.0).round()) / 100.0);
        for (_, _, lo, hi, _, field) in INT_SLIDERS {
            let f = field(&mut self);
            *f = f.map(|v| v.clamp(lo, hi));
        }
        self
    }

    /// The sliders of several suggestions together. Two that move the same
    /// slider: the bigger move wins (Brighten's Shadows +20 and Open up
    /// the shadows' +40 give +40), not their sum.
    pub fn merge<'a>(all: impl IntoIterator<Item = &'a CameraRaw>) -> CameraRaw {
        fn bigger<T: PartialOrd + Copy>(a: Option<T>, b: Option<T>, abs: fn(T) -> T) -> Option<T> {
            match (a, b) {
                (Some(x), Some(y)) => Some(if abs(y) > abs(x) { y } else { x }),
                (x, y) => x.or(y),
            }
        }
        let mut out = CameraRaw::default();
        for c in all {
            let c = c.clamped();
            out.exposure = bigger(out.exposure, c.exposure, f32::abs);
            for (_, _, _, _, get, field) in INT_SLIDERS {
                let v = get(&c);
                let f = field(&mut out);
                *f = bigger(*f, v, i32::abs);
            }
        }
        out
    }

    /// `(Camera Raw name, value)` for each slider set, as Camera Raw writes
    /// them (`+0.40`, `-60`, `25`).
    pub fn properties(&self) -> Vec<(&'static str, String)> {
        let c = self.clamped();
        let mut out = Vec::new();
        if let Some(e) = c.exposure {
            out.push((EXPOSURE, stops(e)));
        }
        for (_, name, lo, _, get, _) in INT_SLIDERS {
            if let Some(v) = get(&c) {
                out.push((name, if lo < 0 { signed(v) } else { v.to_string() }));
            }
        }
        out
    }

    /// For people: `Exposure +0.40, Shadows +20`.
    pub fn describe(&self) -> String {
        let c = self.clamped();
        let mut out = Vec::new();
        if let Some(e) = c.exposure {
            out.push(format!("Exposure {}", stops(e)));
        }
        for (label, _, lo, _, get, _) in INT_SLIDERS {
            if let Some(v) = get(&c) {
                out.push(format!(
                    "{label} {}",
                    if lo < 0 { signed(v) } else { v.to_string() }
                ));
            }
        }
        out.join(", ")
    }
}

/// Camera Raw's own sidecar for a RAW file: `<stem>.xmp` beside it.
pub fn sidecar_path(raw: &Path) -> PathBuf {
    raw.with_extension(sidecar::EXT)
}

/// The preset file under Camera Raw's `Settings` folder.
pub fn preset_path(presets_dir: &Path) -> PathBuf {
    presets_dir.join(PRESET_FILE)
}

fn header(p: &mut XmpPacket) {
    p.set_simple(ns::CRS, "Version", VERSION);
    p.set_simple(ns::CRS, "ProcessVersion", PROCESS_VERSION);
}

/// Camera Raw's sidecar for a RAW file, holding `settings`.
pub fn sidecar_packet(settings: &CameraRaw) -> XmpPacket {
    let mut p = XmpPacket::new();
    p.set_simple(ns::KEEPSAKE, MARK, MARK_VALUE);
    header(&mut p);
    p.set_simple(ns::CRS, "WhiteBalance", "As Shot");
    for (name, value) in settings.properties() {
        p.set_simple(ns::CRS, name, &value);
    }
    p.set_simple(ns::CRS, "HasSettings", "True");
    p
}

/// The `Keepsake suggestion` preset, holding `settings` and nothing else.
pub fn preset_packet(settings: &CameraRaw) -> XmpPacket {
    named_preset_packet(
        settings,
        PRESET_NAME,
        PRESET_UUID,
        "The edit suggestions last sent from Keepsake.",
    )
}

fn named_preset_packet(settings: &CameraRaw, name: &str, uuid: &str, about: &str) -> XmpPacket {
    let mut p = XmpPacket::new();
    p.set_simple(ns::CRS, "PresetType", "Normal");
    p.set_simple(ns::CRS, "Cluster", "");
    p.set_simple(ns::CRS, "UUID", uuid);
    p.set_simple(ns::CRS, "SupportsAmount", "False");
    p.set_simple(ns::CRS, "SupportsColor", "True");
    p.set_simple(ns::CRS, "SupportsMonochrome", "True");
    p.set_simple(ns::CRS, "SupportsHighDynamicRange", "True");
    p.set_simple(ns::CRS, "SupportsNormalDynamicRange", "True");
    p.set_simple(ns::CRS, "SupportsSceneReferred", "True");
    p.set_simple(ns::CRS, "SupportsOutputReferred", "True");
    p.set_simple(ns::CRS, "CameraModelRestriction", "");
    p.set_simple(ns::CRS, "Copyright", "");
    p.set_simple(ns::CRS, "ContactInfo", "");
    p.set_lang_alt_default(ns::CRS, "Name", Some(name));
    p.set_lang_alt_default(ns::CRS, "Group", Some(PRESET_GROUP));
    p.set_lang_alt_default(ns::CRS, "Description", Some(about));
    header(&mut p);
    for (name, value) in settings.properties() {
        p.set_simple(ns::CRS, name, &value);
    }
    p.set_simple(ns::CRS, "HasSettings", "True");
    p
}

/// A batch preset's name for a photo: `Keepsake - DSC00001.JPG`.
pub fn batch_preset_name(file: &Path) -> String {
    format!("{BATCH_PREFIX}{}", file_name(file))
}

/// The preset file for a batch preset named `name`, under Camera Raw's
/// `Settings` folder. Characters a file name cannot hold become `_`.
pub fn batch_preset_path(presets_dir: &Path, name: &str) -> PathBuf {
    let safe: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    presets_dir
        .join(PRESET_GROUP)
        .join(format!("{safe}.{}", sidecar::EXT))
}

/// The same id for the same name, so sending a photo again replaces its
/// preset in Camera Raw rather than adding one.
fn batch_uuid(name: &str) -> String {
    let h = blake3::hash(name.as_bytes());
    h.as_bytes()[..16]
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect()
}

/// The sidecar is Keepsake's and Camera Raw has not saved into it since:
/// it carries Keepsake's mark and no Camera Raw setting Keepsake does not
/// write (Camera Raw writes dozens when it saves).
pub fn is_ours(p: &XmpPacket) -> bool {
    p.simple(ns::KEEPSAKE, MARK).as_deref() == Some(MARK_VALUE)
        && p.property_names(ns::CRS)
            .iter()
            .all(|n| OURS.contains(&n.as_str()))
}

/// Where the settings went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sent {
    /// Camera Raw's sidecar beside the RAW: opening the RAW applies them.
    Sidecar(PathBuf),
    /// A preset (`Keepsake suggestion`, or a batch's `Keepsake - <file>`);
    /// `why` says why not the sidecar, for a RAW file.
    Preset {
        path: PathBuf,
        name: String,
        why: Option<String>,
    },
}

impl Sent {
    /// One line for the user.
    pub fn line(&self) -> String {
        match self {
            Sent::Sidecar(p) => format!(
                "Camera Raw settings saved as {}: Photoshop opens the photo with them.",
                file_name(p)
            ),
            Sent::Preset { why, name, .. } => {
                let how = format!(
                    "In Camera Raw, open Presets and click {PRESET_GROUP} > {name} (restart Photoshop if it is not listed)."
                );
                match why {
                    Some(w) => format!("{w} The settings are in a preset instead. {how}"),
                    None => format!("The settings are in a preset. {how}"),
                }
            }
        }
    }
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Where a photo's preset goes, when it needs one.
struct PresetSlot<'a> {
    dir: &'a Path,
    /// `None`: the one shared `Keepsake suggestion`.
    name: Option<String>,
}

impl PresetSlot<'_> {
    fn write(&self, settings: &CameraRaw, why: Option<String>) -> Result<Sent, XmpError> {
        let (path, name, packet) = match &self.name {
            None => (
                preset_path(self.dir),
                PRESET_NAME.to_owned(),
                preset_packet(settings),
            ),
            Some(n) => (
                batch_preset_path(self.dir, n),
                n.clone(),
                named_preset_packet(
                    settings,
                    n,
                    &batch_uuid(n),
                    "Edit suggestions sent from Keepsake for this photo.",
                ),
            ),
        };
        sidecar::write_atomic(&path, &packet)?;
        Ok(Sent::Preset { path, name, why })
    }
}

/// Write `settings` for `file` (the file Photoshop is to open): Camera
/// Raw's sidecar beside it when it is a RAW file and that sidecar is free
/// or Keepsake's own, else the preset in `presets_dir`. `file` itself is
/// never written.
pub fn send(
    settings: &CameraRaw,
    file: &Path,
    is_raw: bool,
    presets_dir: &Path,
) -> Result<Sent, XmpError> {
    send_to(
        settings,
        file,
        is_raw,
        &PresetSlot {
            dir: presets_dir,
            name: None,
        },
    )
}

fn send_to(
    settings: &CameraRaw,
    file: &Path,
    is_raw: bool,
    preset: &PresetSlot<'_>,
) -> Result<Sent, XmpError> {
    if !is_raw {
        return preset.write(settings, None);
    }
    let path = sidecar_path(file);
    if path == file {
        return preset.write(settings, None);
    }
    let why = match sidecar::read(&path) {
        Ok(None) => None,
        Ok(Some(l)) if is_ours(&l.packet) => None,
        Ok(Some(_)) | Err(XmpError::Parse(_)) => Some(format!(
            "{} already holds settings from Camera Raw or Lightroom, so Keepsake left it alone.",
            file_name(&path)
        )),
        Err(e) => return Err(e),
    };
    if let Some(why) = why {
        return preset.write(settings, Some(why));
    }
    match sidecar::write_atomic(&path, &sidecar_packet(settings)) {
        Ok(_) => Ok(Sent::Sidecar(path)),
        Err(XmpError::Io(e)) => {
            tracing::info!(path = %path.display(), "camera raw sidecar not written: {e}");
            preset.write(
                settings,
                Some(format!(
                    "{} could not be written beside the photo ({e}).",
                    file_name(&path)
                )),
            )
        }
        Err(e) => Err(e),
    }
}

/// One photo of a batch: its sliders, the file Photoshop is to open, and
/// whether that file is a RAW.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchItem {
    pub settings: CameraRaw,
    pub file: PathBuf,
    pub is_raw: bool,
}

/// Send several photos at once (ADR-076). One photo is sent as [`send`]
/// sends it. With more, the last batch's presets are removed first and
/// each photo that needs a preset gets its own, `Keepsake - <file name>`
/// (`(2)` after a name already used in this batch). Returns what was done
/// for each, in order. No file is ever written beside a photo other than
/// a RAW's `<stem>.xmp`, and no photo is written.
pub fn send_many(items: &[BatchItem], presets_dir: &Path) -> Result<Vec<Sent>, XmpError> {
    if let [one] = items {
        return Ok(vec![send(
            &one.settings,
            &one.file,
            one.is_raw,
            presets_dir,
        )?]);
    }
    remove_batch_presets(presets_dir)?;
    let mut used = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(items.len());
    for it in items {
        let base = batch_preset_name(&it.file);
        let mut name = base.clone();
        let mut n = 2;
        while !used.insert(name.to_lowercase()) {
            name = format!("{base} ({n})");
            n += 1;
        }
        let slot = PresetSlot {
            dir: presets_dir,
            name: Some(name),
        };
        out.push(send_to(&it.settings, &it.file, it.is_raw, &slot)?);
    }
    Ok(out)
}

/// Remove the presets of an earlier batch: the `Keepsake - *.xmp` files in
/// Keepsake's preset group, which only Keepsake writes. The shared
/// `Keepsake suggestion` and anything else there stay.
pub fn remove_batch_presets(presets_dir: &Path) -> Result<usize, XmpError> {
    let dir = presets_dir.join(PRESET_GROUP);
    let entries = match std::fs::read_dir(&dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(XmpError::Io(e)),
    };
    let mut removed = 0;
    for e in entries {
        let e = e.map_err(XmpError::Io)?;
        let name = e.file_name().to_string_lossy().into_owned();
        let ext = format!(".{}", sidecar::EXT);
        if name.starts_with(BATCH_PREFIX)
            && name.to_lowercase().ends_with(&ext)
            && e.file_type().map(|t| t.is_file()).unwrap_or(false)
        {
            std::fs::remove_file(e.path()).map_err(XmpError::Io)?;
            removed += 1;
        }
    }
    Ok(removed)
}

/// One line for a batch: how many went beside their RAW and how many into
/// presets, and why any RAW got a preset.
pub fn batch_line(sent: &[Sent]) -> String {
    if let [one] = sent {
        return one.line();
    }
    let sidecars = sent
        .iter()
        .filter(|s| matches!(s, Sent::Sidecar(_)))
        .count();
    let presets = sent.len() - sidecars;
    let mut parts = Vec::new();
    if sidecars > 0 {
        parts.push(format!(
            "{sidecars} RAW {} Camera Raw settings saved beside {}: Photoshop opens {} with them.",
            if sidecars == 1 {
                "has its"
            } else {
                "have their"
            },
            if sidecars == 1 { "it" } else { "them" },
            if sidecars == 1 { "it" } else { "them" },
        ));
    }
    if presets > 0 {
        parts.push(format!(
            "{presets} {} {} own preset: in Camera Raw, open Presets > {PRESET_GROUP} and click the one named after the photo (restart Photoshop if they are not listed).",
            if presets == 1 { "photo has" } else { "photos have" },
            if presets == 1 { "its" } else { "their" },
        ));
    }
    for s in sent {
        if let Sent::Preset { why: Some(w), .. } = s {
            parts.push(w.clone());
        }
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_written_as_camera_raw_writes_them() {
        let c = CameraRaw {
            exposure: Some(0.4),
            highlights: Some(-60),
            shadows: Some(0),
            luminance_nr: Some(25),
            ..CameraRaw::default()
        };
        assert_eq!(
            c.properties(),
            [
                ("Exposure2012", "+0.40".to_owned()),
                ("Highlights2012", "-60".to_owned()),
                ("Shadows2012", "0".to_owned()),
                ("LuminanceSmoothing", "25".to_owned()),
            ]
        );
        assert_eq!(
            c.describe(),
            "Exposure +0.40, Highlights -60, Shadows 0, Luminance noise 25"
        );
    }

    #[test]
    fn out_of_range_values_are_clamped_and_nan_dropped() {
        let c = CameraRaw {
            exposure: Some(f32::NAN),
            contrast: Some(250),
            color_nr: Some(-5),
            ..CameraRaw::default()
        }
        .clamped();
        assert_eq!(c.exposure, None);
        assert_eq!(c.contrast, Some(100));
        assert_eq!(c.color_nr, Some(0));
        let e = CameraRaw {
            exposure: Some(9.0),
            ..CameraRaw::default()
        };
        assert_eq!(e.clamped().exposure, Some(5.0));
    }

    #[test]
    fn merging_keeps_the_bigger_move() {
        let a = CameraRaw {
            exposure: Some(0.5),
            shadows: Some(20),
            ..CameraRaw::default()
        };
        let b = CameraRaw {
            shadows: Some(40),
            blacks: Some(10),
            ..CameraRaw::default()
        };
        let c = CameraRaw {
            highlights: Some(-60),
            shadows: Some(-10),
            ..CameraRaw::default()
        };
        let m = CameraRaw::merge([&a, &b, &c]);
        assert_eq!(m.exposure, Some(0.5));
        assert_eq!(m.shadows, Some(40));
        assert_eq!(m.blacks, Some(10));
        assert_eq!(m.highlights, Some(-60));
        assert!(CameraRaw::merge([]).is_empty());
    }

    #[test]
    fn own_sidecar_is_recognised_until_camera_raw_saves_into_it() {
        let c = CameraRaw {
            exposure: Some(-0.3),
            ..CameraRaw::default()
        };
        let p = XmpPacket::parse(&sidecar_packet(&c).to_xml()).unwrap();
        assert!(is_ours(&p));
        assert_eq!(p.simple(ns::CRS, "Exposure2012").as_deref(), Some("-0.30"));
        assert_eq!(
            p.simple(ns::CRS, "WhiteBalance").as_deref(),
            Some("As Shot")
        );
        let mut saved = p.clone();
        saved.set_simple(ns::CRS, "Sharpness", "40");
        assert!(!is_ours(&saved), "Camera Raw saved its own settings");
        assert!(!is_ours(&XmpPacket::new()), "no mark");
    }

    #[test]
    fn preset_names_only_the_sliders_set() {
        let c = CameraRaw {
            vibrance: Some(20),
            ..CameraRaw::default()
        };
        let p = XmpPacket::parse(&preset_packet(&c).to_xml()).unwrap();
        assert_eq!(p.simple(ns::CRS, "Vibrance").as_deref(), Some("+20"));
        assert_eq!(p.simple(ns::CRS, "Exposure2012"), None);
        assert_eq!(p.simple(ns::CRS, "WhiteBalance"), None);
        assert_eq!(
            p.lang_alt_default(ns::CRS, "Name").as_deref(),
            Some(PRESET_NAME)
        );
        assert_eq!(p.simple(ns::CRS, "UUID").as_deref(), Some(PRESET_UUID));
    }

    #[test]
    fn sidecar_path_swaps_the_extension() {
        assert_eq!(
            sidecar_path(Path::new("E:/DCIM/100MSDCF/DSC00001.ARW")),
            Path::new("E:/DCIM/100MSDCF/DSC00001.xmp")
        );
    }
}
