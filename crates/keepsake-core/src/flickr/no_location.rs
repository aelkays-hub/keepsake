//! A photo's bytes without where it was taken (ADR-109), for one taken at a
//! private place: Flickr shows the location a camera wrote in the file. Only
//! the copy in memory is changed, never the original.

/// `photo` without its GPS data, nor the XMP and IPTC blocks that name an
/// exact location. The picture and the rest of its data stay as they are.
/// `None`: it may hold a location that cannot be taken out here.
pub fn without_location(mut photo: Vec<u8>) -> Option<Vec<u8>> {
    if photo.starts_with(&[0xFF, 0xD8]) {
        return jpeg(&photo);
    }
    if photo.starts_with(b"II*\0") || photo.starts_with(b"MM\0*") {
        tiff(&mut photo)?;
    }
    let tells = says(&photo) || find(&photo, b"eXIf");
    (!tells).then_some(photo)
}

fn find(all: &[u8], what: &[u8]) -> bool {
    all.windows(what.len()).any(|w| w == what)
}

/// XMP that says where: coordinates, or a street or building.
fn says(xmp: &[u8]) -> bool {
    [
        &b"GPSLatitude"[..],
        b"GPSLongitude",
        b"Sublocation",
        b"CiAdrExtadr",
        b"Iptc4xmpCore:Location",
    ]
    .iter()
    .any(|w| find(xmp, w))
}

/// Segment by segment up to the picture itself.
fn jpeg(b: &[u8]) -> Option<Vec<u8>> {
    let mut out = b[..2].to_vec();
    let mut i = 2;
    loop {
        // Any number of FF may come before a marker.
        while b.get(i) == Some(&0xFF) && b.get(i + 1) == Some(&0xFF) {
            i += 1;
        }
        if b.get(i) != Some(&0xFF) {
            return None;
        }
        let marker = *b.get(i + 1)?;
        // The picture: from here to the end.
        if marker == 0xDA {
            let rest = &b[i..];
            // A second picture after it can have data of its own.
            if find(rest, b"Exif\0\0") || says(rest) {
                return None;
            }
            out.extend_from_slice(rest);
            return Some(out);
        }
        let len = usize::from(u16::from_be_bytes([*b.get(i + 2)?, *b.get(i + 3)?]));
        let seg = b.get(i..i + 2 + len.max(2))?;
        let data = seg.get(4..)?;
        i += seg.len();
        match marker {
            0xE1 if data.starts_with(b"Exif\0\0") => {
                let mut seg = seg.to_vec();
                tiff(&mut seg[10..])?;
                out.extend_from_slice(&seg);
            }
            // XMP, also in pieces.
            0xE1 if says(data) => {}
            // IPTC's sub-location.
            0xED if find(data, &[0x1C, 2, 92]) => {}
            _ => out.extend_from_slice(seg),
        }
    }
}

/// Take the GPS directory out of the TIFF structure `t`: its entry goes, and
/// what it held is zeroed.
fn tiff(t: &mut [u8]) -> Option<()> {
    let little = t.starts_with(b"II");
    if !little && !t.starts_with(b"MM") {
        return None;
    }
    let u16_at = |t: &[u8], i: usize| {
        let b: [u8; 2] = t.get(i..i.checked_add(2)?)?.try_into().ok()?;
        Some(usize::from(if little {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        }))
    };
    let u32_at = |t: &[u8], i: usize| {
        let b: [u8; 4] = t.get(i..i.checked_add(4)?)?.try_into().ok()?;
        usize::try_from(if little {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        })
        .ok()
    };
    let dir = u32_at(t, 4)?;
    let n = u16_at(t, dir)?;
    let entry = |k: usize| dir + 2 + 12 * k;
    let Some(k) = (0..n).find(|&k| u16_at(t, entry(k)) == Some(0x8825)) else {
        return Some(());
    };
    let gps = u32_at(t, entry(k) + 8)?;
    let held = u16_at(t, gps)?;
    for e in (0..held).map(|j| gps + 2 + 12 * j) {
        let size = match u16_at(t, e + 2)? {
            3 | 8 => 2,
            4 | 9 | 11 => 4,
            5 | 10 | 12 => 8,
            _ => 1,
        };
        let bytes = u32_at(t, e + 4)?.checked_mul(size)?;
        if bytes > 4 {
            let from = u32_at(t, e + 8)?;
            t.get_mut(from..from.checked_add(bytes)?)?.fill(0);
        }
    }
    t.get_mut(gps..gps + 2 + 12 * held)?.fill(0);
    // The entries after it, and the link to the next directory, move up.
    let end = entry(n) + 4;
    if end > t.len() {
        return None;
    }
    t.copy_within(entry(k + 1)..end, entry(k));
    t[end - 12..end].fill(0);
    let left = u16::try_from(n - 1).ok()?;
    let left = if little {
        left.to_le_bytes()
    } else {
        left.to_be_bytes()
    };
    t[dir..dir + 2].copy_from_slice(&left);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A maker ("ACME") and a GPS directory with a latitude, as TIFF.
    fn exif(little: bool) -> Vec<u8> {
        let s = |v: u16| {
            if little {
                v.to_le_bytes()
            } else {
                v.to_be_bytes()
            }
        };
        let l = |v: u32| {
            if little {
                v.to_le_bytes()
            } else {
                v.to_be_bytes()
            }
        };
        let mut t = if little {
            b"II*\0".to_vec()
        } else {
            b"MM\0*".to_vec()
        };
        t.extend(l(8));
        t.extend(s(3));
        for (tag, kind, count, value) in [
            (0x010F_u16, 2_u16, 8_u32, 50_u32),
            (0x8825, 4, 1, 58),
            (0x9999, 4, 1, 77),
        ] {
            t.extend(s(tag));
            t.extend(s(kind));
            t.extend(l(count));
            t.extend(l(value));
        }
        t.extend(l(0));
        assert_eq!(t.len(), 50);
        t.extend(b"ACMECAM\0");
        t.extend(s(1));
        t.extend(s(2));
        t.extend(s(5));
        t.extend(l(3));
        t.extend(l(76));
        t.extend(l(0));
        assert_eq!(t.len(), 76);
        for v in [43_u32, 1, 38, 1, 4242, 100] {
            t.extend(l(v));
        }
        t
    }

    fn segment(marker: u8, data: &[u8]) -> Vec<u8> {
        let mut s = vec![0xFF, marker];
        s.extend(u16::try_from(data.len() + 2).unwrap().to_be_bytes());
        s.extend(data);
        s
    }

    fn photo(segments: &[Vec<u8>]) -> Vec<u8> {
        let mut p = vec![0xFF, 0xD8];
        p.extend(segments.concat());
        p.extend([0xFF, 0xDA, 0, 2, 1, 2, 3, 0xFF, 0xD9]);
        p
    }

    #[test]
    fn the_location_goes_and_the_rest_stays() {
        for little in [true, false] {
            let e = [&b"Exif\0\0"[..], &exif(little)].concat();
            let number = if little {
                4242_u32.to_le_bytes()
            } else {
                4242_u32.to_be_bytes()
            };
            let xmp = b"http://ns.adobe.com/xap/1.0/\0<x exif:GPSLatitude='43,38N'/>";
            let plain = b"http://ns.adobe.com/xap/1.0/\0<x dc:rights='mine'/>";
            let was = photo(&[
                segment(0xE1, &e),
                segment(0xE1, xmp),
                segment(0xE1, plain),
                segment(0xED, &[0x1C, 2, 92, 0, 1, b'x']),
            ]);
            assert!(find(&was, &number));
            let now = without_location(was.clone()).unwrap();
            assert!(!find(&now, &number) && !find(&now, b"GPSLatitude"));
            assert!(!find(&now, &[0x1C, 2, 92]));
            assert!(find(&now, b"ACMECAM") && find(&now, b"dc:rights"));
            assert!(now.ends_with(&[1, 2, 3, 0xFF, 0xD9]));
            // Two entries are left, the second where the first ended.
            let t = &now[12..];
            let two = if little { [2, 0] } else { [0, 2] };
            assert_eq!((&t[8..10], &t[22..24]), (&two[..], &[0x99, 0x99][..]));
            // Nothing more to take out.
            assert_eq!(without_location(now.clone()), Some(now));
        }
        let tif = without_location(exif(true)).unwrap();
        assert!(!find(&tif, &4242_u32.to_le_bytes()) && find(&tif, b"ACMECAM"));
    }

    #[test]
    fn what_cannot_be_taken_out_is_not_sent() {
        assert_eq!(without_location(b"\x89PNG....eXIf....".to_vec()), None);
        assert!(without_location(b"\x89PNG....IDAT....".to_vec()).is_some());
        // Cut short, or pointing outside itself.
        assert_eq!(without_location(vec![0xFF, 0xD8, 0xFF, 0xE1, 0]), None);
        let mut bad = exif(true);
        bad[30..34].copy_from_slice(&9_999_u32.to_le_bytes());
        assert_eq!(without_location(bad), None);
        // A second picture with a location of its own.
        let mut two = photo(&[]);
        two.extend(photo(&[segment(0xE1, b"Exif\0\0II")]));
        assert_eq!(without_location(two), None);
    }
}
