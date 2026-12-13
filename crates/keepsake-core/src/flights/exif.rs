//! The EXIF the flight export needs, read from the original files (JPEG,
//! Sony `.ARW` and the rest) through ExifTool. Only reads: the files are
//! never written.
//!
//! The capture time is DateTimeOriginal exactly as the camera stored it,
//! only written `2019-06-01 14:02:33` in place of `2019:06:01 14:02:33`:
//! no offset is applied and no time zone converted.

use std::path::Path;

use serde_json::{Map, Value};

use crate::probe::ExifTool;

/// The tags read (ExifTool arguments). `#`: the number, not the text
/// ExifTool would print (`200`, not `200.0 mm`). SubSecTimeOriginal is
/// read as text so `05` keeps its zero.
pub const TAGS: &[&str] = &[
    "-DateTimeOriginal",
    "-SubSecTimeOriginal",
    "-OffsetTimeOriginal",
    "-Make",
    "-Model",
    // EXIF BodySerialNumber (0xA431): ExifTool calls it SerialNumber.
    "-SerialNumber",
    // Sony's own, when the body wrote no EXIF serial number.
    "-InternalSerialNumber",
    "-LensModel",
    "-LensID",
    "-FocalLength#",
    "-Composite:GPSLatitude#",
    "-Composite:GPSLongitude#",
];

/// What one file's EXIF gives. Blank values are `None`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CaptureExif {
    /// `2019-06-01 14:02:33`, as the camera's clock read.
    pub datetime_raw: Option<String>,
    pub subsec: Option<String>,
    pub offset: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub lens: Option<String>,
    /// `200`, `70.5`.
    pub focal_length_mm: Option<String>,
    pub gps_lat: Option<f64>,
    pub gps_lon: Option<f64>,
}

fn text(m: &Map<String, Value>, k: &str) -> Option<String> {
    match m.get(k)? {
        Value::String(s) => Some(s.trim().to_owned()).filter(|s| !s.is_empty()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn number(m: &Map<String, Value>, k: &str) -> Option<f64> {
    match m.get(k)? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// `2019:06:01 14:02:33` → `2019-06-01 14:02:33`. Anything else (a
/// camera with no clock set writes `0000:00:00 00:00:00`; some write only
/// spaces) is `None`. Characters after the seconds (a few cameras append
/// an offset or fraction) are not part of DateTimeOriginal's format and
/// are left out.
pub fn raw_datetime(s: &str) -> Option<String> {
    let s = s.trim();
    let b = s.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    let shape = digits(0..4)
        && matches!(b[4], b':' | b'-')
        && digits(5..7)
        && matches!(b[7], b':' | b'-')
        && digits(8..10)
        && matches!(b[10], b' ' | b'T')
        && digits(11..13)
        && b[13] == b':'
        && digits(14..16)
        && b[16] == b':'
        && digits(17..19);
    if !shape || &s[0..4] == "0000" || &s[5..7] == "00" || &s[8..10] == "00" {
        return None;
    }
    Some(format!(
        "{}-{}-{} {}",
        &s[0..4],
        &s[5..7],
        &s[8..10],
        &s[11..19]
    ))
}

/// `200.0` → `200`, `70.5` → `70.5`.
pub fn focal_text(mm: f64) -> Option<String> {
    if !mm.is_finite() || mm <= 0.0 {
        return None;
    }
    let s = format!("{mm:.2}");
    Some(s.trim_end_matches('0').trim_end_matches('.').to_owned())
}

impl CaptureExif {
    /// From one ExifTool JSON object (as [`TAGS`] gives it).
    pub fn from_json(m: &Map<String, Value>) -> Self {
        let lat = number(m, "GPSLatitude");
        let lon = number(m, "GPSLongitude");
        let gps_ok = matches!((lat, lon), (Some(a), Some(o))
            if (-90.0..=90.0).contains(&a) && (-180.0..=180.0).contains(&o) && !(a == 0.0 && o == 0.0));
        Self {
            datetime_raw: text(m, "DateTimeOriginal").and_then(|s| raw_datetime(&s)),
            subsec: text(m, "SubSecTimeOriginal"),
            offset: text(m, "OffsetTimeOriginal"),
            make: text(m, "Make"),
            model: text(m, "Model"),
            serial: text(m, "SerialNumber").or_else(|| text(m, "InternalSerialNumber")),
            lens: text(m, "LensModel").or_else(|| text(m, "LensID")),
            focal_length_mm: number(m, "FocalLength").and_then(focal_text),
            gps_lat: lat.filter(|_| gps_ok),
            gps_lon: lon.filter(|_| gps_ok),
        }
    }

    /// Each value of `self`, else `other`'s (a RAW companion's).
    pub fn or(self, other: CaptureExif) -> Self {
        // The capture time and its sub-seconds and offset come from one file.
        let time_from_other = self.datetime_raw.is_none() && other.datetime_raw.is_some();
        let (datetime_raw, subsec, offset) = if time_from_other {
            (other.datetime_raw, other.subsec, other.offset)
        } else {
            (self.datetime_raw, self.subsec, self.offset)
        };
        let (gps_lat, gps_lon) = if self.gps_lat.is_some() {
            (self.gps_lat, self.gps_lon)
        } else {
            (other.gps_lat, other.gps_lon)
        };
        Self {
            datetime_raw,
            subsec,
            offset,
            make: self.make.or(other.make),
            model: self.model.or(other.model),
            serial: self.serial.or(other.serial),
            lens: self.lens.or(other.lens),
            focal_length_mm: self.focal_length_mm.or(other.focal_length_mm),
            gps_lat,
            gps_lon,
        }
    }

    /// Something the export wants is missing (worth reading the RAW too).
    pub fn incomplete(&self) -> bool {
        self.datetime_raw.is_none() || self.serial.is_none() || self.focal_length_mm.is_none()
    }
}

/// Reads EXIF from files (ExifTool in the app; recorded answers in tests).
pub trait ExifReader {
    /// One answer per path, in order: `None` for a file that could not be
    /// read.
    fn read(&self, paths: &[&Path]) -> Vec<Option<Map<String, Value>>>;
}

impl ExifReader for ExifTool {
    fn read(&self, paths: &[&Path]) -> Vec<Option<Map<String, Value>>> {
        match self.read_tag_list(paths, TAGS) {
            Ok(maps) => maps
                .into_iter()
                .map(|m| Some(m).filter(|m| !m.is_empty()))
                .collect(),
            // One bad file fails the request: read them one by one.
            Err(_) if paths.len() > 1 => paths
                .iter()
                .map(|p| {
                    self.read_tag_list(&[*p], TAGS)
                        .ok()
                        .and_then(|mut v| v.pop())
                        .filter(|m| !m.is_empty())
                })
                .collect(),
            Err(e) => {
                tracing::warn!("exiftool: {e}");
                vec![None]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(s: &str) -> Map<String, Value> {
        match serde_json::from_str(s).unwrap() {
            Value::Object(m) => m,
            _ => panic!("not an object"),
        }
    }

    #[test]
    fn datetime_is_kept_as_the_camera_wrote_it() {
        assert_eq!(
            raw_datetime("2019:06:01 14:02:33").as_deref(),
            Some("2019-06-01 14:02:33")
        );
        assert_eq!(
            raw_datetime("2019:06:01 14:02:33+02:00").as_deref(),
            Some("2019-06-01 14:02:33"),
            "no offset applied"
        );
        assert_eq!(raw_datetime("0000:00:00 00:00:00"), None);
        assert_eq!(raw_datetime("    :  :     :  :  "), None);
        assert_eq!(raw_datetime("2019:06:01"), None);
    }

    #[test]
    fn focal_lengths() {
        assert_eq!(focal_text(200.0).as_deref(), Some("200"));
        assert_eq!(focal_text(70.5).as_deref(), Some("70.5"));
        assert_eq!(focal_text(0.0), None);
    }

    /// ExifTool's answer for a Sony ILCE-7M3 `.ARW` (values made up; the
    /// shape is ExifTool 13's for `-j` with [`TAGS`]).
    const ARW: &str = r#"{
        "SourceFile": "D:/cards/A7III/DSC01234.ARW",
        "DateTimeOriginal": "2019:06:01 14:02:33",
        "SubSecTimeOriginal": "05",
        "OffsetTimeOriginal": "-04:00",
        "Make": "SONY",
        "Model": "ILCE-7M3",
        "SerialNumber": "03712345",
        "LensModel": "FE 100-400mm F4.5-5.6 GM OSS",
        "FocalLength": 400.0,
        "GPSLatitude": 43.6777,
        "GPSLongitude": -79.6248
    }"#;

    #[test]
    fn arw_answer() {
        let e = CaptureExif::from_json(&json(ARW));
        assert_eq!(e.datetime_raw.as_deref(), Some("2019-06-01 14:02:33"));
        assert_eq!(e.subsec.as_deref(), Some("05"), "leading zero kept");
        assert_eq!(e.offset.as_deref(), Some("-04:00"));
        assert_eq!(e.model.as_deref(), Some("ILCE-7M3"));
        assert_eq!(e.serial.as_deref(), Some("03712345"));
        assert_eq!(e.focal_length_mm.as_deref(), Some("400"));
        assert_eq!(e.gps_lon, Some(-79.6248));
    }

    #[test]
    fn older_sony_without_offset_or_body_serial() {
        // An ILCE-6000 writes no OffsetTimeOriginal and no EXIF serial.
        let e = CaptureExif::from_json(&json(
            r#"{"DateTimeOriginal":"2016:08:20 09:15:00","Model":"ILCE-6000",
                "InternalSerialNumber":"a1b2c3d4e5f6","FocalLength":"210.0",
                "GPSLatitude":0,"GPSLongitude":0}"#,
        ));
        assert_eq!(e.offset, None);
        assert_eq!(e.subsec, None);
        assert_eq!(e.serial.as_deref(), Some("a1b2c3d4e5f6"));
        assert_eq!(e.focal_length_mm.as_deref(), Some("210"));
        assert_eq!((e.gps_lat, e.gps_lon), (None, None), "0,0 is no position");
    }

    #[test]
    fn raw_fills_what_the_jpeg_lacks() {
        let jpg = CaptureExif {
            make: Some("SONY".into()),
            model: Some("ILCE-7M3".into()),
            ..Default::default()
        };
        let raw = CaptureExif::from_json(&json(ARW));
        let both = jpg.or(raw);
        assert_eq!(both.datetime_raw.as_deref(), Some("2019-06-01 14:02:33"));
        assert_eq!(
            both.subsec.as_deref(),
            Some("05"),
            "time parts from one file"
        );
        assert_eq!(both.serial.as_deref(), Some("03712345"));
        assert!(!both.incomplete());
    }
}
