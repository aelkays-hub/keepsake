//! Lines of text drawn by macOS itself (ADR-090): the FFmpeg shipped on a
//! Mac has no subtitle filter. CoreText and CoreGraphics are part of the
//! system and are called through hand-written declarations, as in
//! `keepsake-platform` (ADR-020).

use std::ffi::c_void;
use std::ptr::null;

type Ref = *const c_void;

const UTF8: u32 = 0x0800_0100;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFBooleanTrue: Ref;
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
    fn CFRelease(cf: Ref);
    fn CFStringCreateWithBytes(
        alloc: Ref,
        bytes: *const u8,
        len: isize,
        encoding: u32,
        external: u8,
    ) -> Ref;
    fn CFDictionaryCreate(
        alloc: Ref,
        keys: *const Ref,
        values: *const Ref,
        n: isize,
        key_calls: *const c_void,
        value_calls: *const c_void,
    ) -> Ref;
    fn CFAttributedStringCreate(alloc: Ref, string: Ref, attributes: Ref) -> Ref;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGColorSpaceCreateDeviceGray() -> Ref;
    fn CGBitmapContextCreate(
        data: *mut c_void,
        w: usize,
        h: usize,
        bits: usize,
        bytes_per_row: usize,
        space: Ref,
        info: u32,
    ) -> Ref;
    fn CGContextSetGrayFillColor(c: Ref, gray: f64, alpha: f64);
    fn CGContextSetShouldSmoothFonts(c: Ref, on: bool);
    fn CGContextSetTextPosition(c: Ref, x: f64, y: f64);
}

#[link(name = "CoreText", kind = "framework")]
extern "C" {
    static kCTFontAttributeName: Ref;
    static kCTForegroundColorFromContextAttributeName: Ref;
    fn CTFontCreateWithName(name: Ref, size: f64, matrix: *const c_void) -> Ref;
    fn CTLineCreateWithAttributedString(s: Ref) -> Ref;
    fn CTLineDraw(line: Ref, c: Ref);
}

/// Something the system made for us, released on drop.
struct Owned(Ref);

impl Owned {
    fn new(r: Ref) -> Option<Self> {
        (!r.is_null()).then_some(Self(r))
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: a non-null object from a Create function, released once.
        unsafe { CFRelease(self.0) }
    }
}

fn string(s: &str) -> Option<Owned> {
    // SAFETY: `s` is valid UTF-8 of that length, copied by the call.
    Owned::new(unsafe { CFStringCreateWithBytes(null(), s.as_ptr(), s.len() as isize, UTF8, 0) })
}

/// `text` in bold letters of `size` pixels, its left end and baseline at
/// (`x`, `up` from the bottom), on a strip of `w` by `h`: how much of each
/// pixel is letter, from the top row down.
pub fn letters(text: &str, size: f64, (x, up): (f64, f64), (w, h): (u32, u32)) -> Option<Vec<u8>> {
    let (w, h) = (w as usize, h as usize);
    let mut px = vec![0u8; w * h];
    let name = string("HelveticaNeue-Bold")?;
    let text = string(text)?;
    // SAFETY: every object passed is alive (held by an `Owned` or a system
    // constant) and of the type the call asks for; the arrays have the two
    // entries stated; `px` has `h` rows of `w` bytes and outlives the
    // context, which is dropped at the end of the block.
    unsafe {
        let font = Owned::new(CTFontCreateWithName(name.0, size, null()))?;
        let keys = [
            kCTFontAttributeName,
            kCTForegroundColorFromContextAttributeName,
        ];
        let values = [font.0, kCFBooleanTrue];
        let how = Owned::new(CFDictionaryCreate(
            null(),
            keys.as_ptr(),
            values.as_ptr(),
            2,
            &raw const kCFTypeDictionaryKeyCallBacks,
            &raw const kCFTypeDictionaryValueCallBacks,
        ))?;
        let styled = Owned::new(CFAttributedStringCreate(null(), text.0, how.0))?;
        let line = Owned::new(CTLineCreateWithAttributedString(styled.0))?;
        let gray = Owned::new(CGColorSpaceCreateDeviceGray())?;
        // 8 bits a pixel, no alpha (0).
        let c = Owned::new(CGBitmapContextCreate(
            px.as_mut_ptr().cast(),
            w,
            h,
            8,
            w,
            gray.0,
            0,
        ))?;
        CGContextSetShouldSmoothFonts(c.0, false);
        CGContextSetGrayFillColor(c.0, 1.0, 1.0);
        CGContextSetTextPosition(c.0, x, up);
        CTLineDraw(line.0, c.0);
    }
    Some(px)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_the_right_way_up_and_in_their_place() {
        let (w, h) = (200usize, 60usize);
        let px = letters("L", 40.0, (20.0, 10.0), (w as u32, h as u32)).unwrap();
        let on: Vec<(usize, usize)> = (0..w * h)
            .filter(|i| px[*i] > 128)
            .map(|i| (i % w, i / w))
            .collect();
        assert!(on.len() > 100, "{} pixels", on.len());
        let row = |y: usize| on.iter().filter(|p| p.1 == y).count();
        let top = on.iter().map(|p| p.1).min().unwrap();
        let foot = on.iter().map(|p| p.1).max().unwrap();
        // The foot of an L is its widest part, and stands on the baseline.
        assert!(row(foot - 1) > row(top + 1), "upside down");
        assert!((48..=50).contains(&foot), "foot at {foot}");
        assert!(on.iter().all(|p| (20..60).contains(&p.0)));
    }
}
