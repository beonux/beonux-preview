// SPDX-License-Identifier: GPL-3.0-or-later
//! Photos of phones (HEIC) and AVIF, unpacked by libheif.
//!
//! The library and its decoders are large, so they are loaded for such a photo only, by a
//! process that is already locked in.
#![allow(unsafe_code)]

use std::ffi::{CStr, c_char, c_int, c_void};
use std::mem::{size_of, transmute_copy};
use std::ptr::{null, null_mut};

use beonux_preview_core::ask::Trouble;
use beonux_preview_core::photo::{About, POINTS, Photo, about_tags};
use cairo::{Format, ImageSurface};

unsafe extern "C" {
    fn dlopen(name: *const c_char, how: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// Find everything that the library needs at once (`RTLD_NOW`).
const NOW: c_int = 2;
/// Red, green, blue and cover for each point, in one piece.
const RGB: c_int = 1;
const RGBA: c_int = 11;
const IN_ONE: c_int = 10;
/// The most bytes that a camera writes about a photo.
const TAGS: usize = 1 << 20;

/// How each call of libheif ends. Nothing is wrong when the first number is zero.
#[repr(C)]
struct Answer {
    code: c_int,
    detail: c_int,
    words: *const c_char,
}

/// The beginning of `heif_security_limits`, which later versions only make longer.
#[repr(C)]
struct Limits {
    version: u8,
    points: u64,
}

type Thing = *mut c_void;
type Free = unsafe extern "C" fn(Thing);

/// The library, loaded.
#[derive(Clone, Copy)]
struct Heif(Thing);

impl Heif {
    fn load() -> Option<Self> {
        // SAFETY: the name ends with a zero. The library stays loaded until the process ends.
        let library = unsafe { dlopen(c"libheif.so.1".as_ptr(), NOW) };
        (!library.is_null()).then_some(Self(library))
    }

    /// A function of the library.
    ///
    /// # Safety
    ///
    /// `F` is a pointer to a function, with the types that `libheif/heif.h` gives this name.
    unsafe fn call<F: Copy>(self, name: &CStr) -> Result<F, Trouble> {
        const { assert!(size_of::<F>() == size_of::<Thing>()) };
        // SAFETY: the library is loaded, and the name ends with a zero.
        let found = unsafe { dlsym(self.0, name.as_ptr()) };
        // SAFETY: both have the size of a pointer, and the caller answers for the type.
        let call = || unsafe { transmute_copy(&found) };
        (!found.is_null()).then(call).ok_or(Trouble::Broken)
    }
}

/// Something of the library that is given back at the end.
struct Held {
    thing: Thing,
    free: Free,
}

impl Drop for Held {
    fn drop(&mut self) {
        // SAFETY: it came from the library, is not null and is given back once.
        unsafe { (self.free)(self.thing) }
    }
}

/// Keep what a call has made, or say that the file is broken.
fn held(answer: &Answer, thing: Thing, free: Free) -> Result<Held, Trouble> {
    if answer.code == 0 && !thing.is_null() {
        Ok(Held { thing, free })
    } else {
        Err(Trouble::Broken)
    }
}

/// Unpack the main photo of a file. The library turns it upright by itself.
pub fn unpack(bytes: &[u8]) -> Result<(ImageSurface, Photo, About), Trouble> {
    let heif = Heif::load().ok_or(Trouble::Broken)?;
    let context = read(heif, bytes)?;
    // SAFETY: the types are those of `heif.h`.
    let (first, free): (unsafe extern "C" fn(Thing, *mut Thing) -> Answer, Free) = unsafe {
        (
            heif.call(c"heif_context_get_primary_image_handle")?,
            heif.call(c"heif_image_handle_release")?,
        )
    };
    let mut photo = null_mut();
    // SAFETY: the context is alive, and the second place is ours.
    let answer = unsafe { first(context.thing, &raw mut photo) };
    let photo = held(&answer, photo, free)?;
    let head = head(heif, &photo)?;
    let about = about_tags(&tags(heif, &photo)?);
    Ok((points(heif, &photo)?, head, about))
}

/// The file as the library sees it. It holds the bytes only as long as they live.
fn read(heif: Heif, bytes: &[u8]) -> Result<Held, Trouble> {
    type Start = unsafe extern "C" fn(*const c_void) -> Answer;
    type Read = unsafe extern "C" fn(Thing, *const c_void, usize, *const c_void) -> Answer;
    // SAFETY: the types are those of `heif.h`. The limits belong to the context, and the bytes
    // outlive it, as `unpack` drops it before it ends.
    unsafe {
        let start: Start = heif.call(c"heif_init")?;
        let make: unsafe extern "C" fn() -> Thing = heif.call(c"heif_context_alloc")?;
        // Older ones than 1.19 have limits that cannot be changed. The size is looked at below as well.
        let limits: Option<unsafe extern "C" fn(Thing) -> *mut Limits> =
            heif.call(c"heif_context_get_security_limits").ok();
        let read: Read = heif.call(c"heif_context_read_from_memory_without_copy")?;
        // It complains when one of its decoders cannot be loaded, and the others still work. What really is missing
        // shows itself at the photo.
        start(null());
        let context = make();
        let context = (!context.is_null()).then_some(context).ok_or(Trouble::Broken)?;
        let context = Held {
            thing: context,
            free: heif.call(c"heif_context_free")?,
        };
        lower(limits.and_then(|limits| limits(context.thing).as_mut()));
        let answer = read(context.thing, bytes.as_ptr().cast(), bytes.len(), null());
        (answer.code == 0).then_some(context).ok_or(Trouble::Broken)
    }
}

/// Let the library make room for no more points than we do, where it can be told.
fn lower(limits: Option<&mut Limits>) {
    if let Some(limits) = limits {
        limits.points = POINTS;
    }
}

/// How large it is, before anything makes room for it.
fn head(heif: Heif, photo: &Held) -> Result<Photo, Trouble> {
    type Side = unsafe extern "C" fn(Thing) -> c_int;
    // SAFETY: the types are those of `heif.h`, and the photo is alive.
    let sides = unsafe {
        let width: Side = heif.call(c"heif_image_handle_get_width")?;
        let height: Side = heif.call(c"heif_image_handle_get_height")?;
        [width(photo.thing), height(photo.thing)]
    };
    let photo = upright(sides)?;
    if photo.is_too_large() {
        return Err(Trouble::Large);
    }
    Ok(photo)
}

fn upright(sides: [c_int; 2]) -> Result<Photo, Trouble> {
    let [width, height] = sides.map(|side| u32::try_from(side).unwrap_or(0));
    Photo::upright(width, height).ok_or(Trouble::Broken)
}

/// What the camera wrote: a length, words and then the tags of a TIFF. Often nothing.
fn tags(heif: Heif, photo: &Held) -> Result<Vec<u8>, Trouble> {
    type List = unsafe extern "C" fn(Thing, *const c_char, *mut u32, c_int) -> c_int;
    type Length = unsafe extern "C" fn(Thing, u32) -> usize;
    type Copy = unsafe extern "C" fn(Thing, u32, *mut c_void) -> Answer;
    let mut number = 0;
    // SAFETY: the types are those of `heif.h`. There is room for the one number that is asked
    // for, and for as many bytes as the library has said.
    unsafe {
        let list: List = heif.call(c"heif_image_handle_get_list_of_metadata_block_IDs")?;
        let length: Length = heif.call(c"heif_image_handle_get_metadata_size")?;
        let copy: Copy = heif.call(c"heif_image_handle_get_metadata")?;
        if list(photo.thing, c"Exif".as_ptr(), &raw mut number, 1) != 1 {
            return Ok(Vec::new());
        }
        let length = length(photo.thing, number);
        let mut tags = vec![0; if length > TAGS { 0 } else { length }];
        let copied = !tags.is_empty() && copy(photo.thing, number, tags.as_mut_ptr().cast()).code == 0;
        Ok(if copied { tags } else { Vec::new() })
    }
}

/// The points themselves, as cairo has them.
fn points(heif: Heif, photo: &Held) -> Result<ImageSurface, Trouble> {
    type Decode = unsafe extern "C" fn(Thing, *mut Thing, c_int, c_int, *const c_void) -> Answer;
    type Side = unsafe extern "C" fn(Thing, c_int) -> c_int;
    type Plane = unsafe extern "C" fn(Thing, c_int, *mut c_int) -> *const u8;
    let mut picture = null_mut();
    let mut row: c_int = 0;
    // SAFETY: the types are those of `heif.h`, the photo is alive, and both places are ours.
    let (picture, sides, first) = unsafe {
        let decode: Decode = heif.call(c"heif_decode_image")?;
        let width: Side = heif.call(c"heif_image_get_width")?;
        let height: Side = heif.call(c"heif_image_get_height")?;
        let plane: Plane = heif.call(c"heif_image_get_plane_readonly")?;
        let answer = decode(photo.thing, &raw mut picture, RGB, RGBA, null());
        let picture = held(&answer, picture, heif.call(c"heif_image_release")?)?;
        let sides = [width(picture.thing, IN_ONE), height(picture.thing, IN_ONE)];
        let first = plane(picture.thing, IN_ONE, &raw mut row);
        (picture, sides, first)
    };
    let row = usize::try_from(row).unwrap_or(0);
    let length = length(sides, row).filter(|_| !first.is_null()).ok_or(Trouble::Broken)?;
    // SAFETY: the plane has this many rows of `row` bytes each. The last may end after its points.
    let all = unsafe { std::slice::from_raw_parts(first, length) };
    let surface = paint(all, row, sides).map_err(|_| Trouble::Large);
    drop(picture);
    surface
}

/// The bytes of a picture with these sides and so many bytes in a row. What was unpacked counts, not what the head has
/// promised. Nothing when it is too large, or when a row is too short for its points.
fn length(sides: [c_int; 2], row: usize) -> Option<usize> {
    let real = upright(sides).ok()?;
    let wide = real.width as usize * 4;
    let whole = !real.is_too_large() && row >= wide;
    whole.then(|| row * (real.height as usize - 1) + wide)
}

/// From red, green, blue and cover to what cairo keeps: one number, with the colours already
/// weakened by the cover.
fn paint(from: &[u8], row: usize, [width, height]: [c_int; 2]) -> Result<ImageSurface, cairo::Error> {
    let mut surface = ImageSurface::create(Format::ARgb32, width, height)?;
    let stride = surface.stride() as usize;
    {
        let mut to = surface.data().map_err(|_| cairo::Error::NoMemory)?;
        for (from, to) in from.chunks(row).zip(to.chunks_mut(stride)) {
            let from = from[..width as usize * 4].as_chunks::<4>().0;
            for (&[red, green, blue, cover], to) in from.iter().zip(to.as_chunks_mut::<4>().0) {
                let weak = |colour: u8| ((u32::from(colour) * u32::from(cover) + 127) / 255) as u8;
                *to = u32::from_be_bytes([cover, weak(red), weak(green), weak(blue)]).to_ne_bytes();
            }
        }
    }
    Ok(surface)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::process::Command;

    use super::{Limits, POINTS, lower, unpack};

    /// The other test runs this one in a process of its own, with a decoder that cannot be loaded.
    #[test]
    fn a_photo_is_unpacked() {
        let (points, photo, _) = unpack(include_bytes!("../tests/files/photo.avif")).ok().unwrap();
        assert_eq!((points.width(), points.height()), (40, 30));
        assert_eq!((photo.width, photo.height), (40, 30));
    }

    /// The folders where a distribution keeps the decoders of libheif. On Debian all of them are such files.
    fn decoders() -> impl Iterator<Item = PathBuf> {
        let kept = ["/usr/lib", "/usr/lib64"].map(PathBuf::from);
        let below = std::fs::read_dir("/usr/lib")
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path());
        let folders = kept
            .into_iter()
            .chain(below)
            .flat_map(|folder| ["libheif", "libheif/plugins"].map(|name| folder.join(name)));
        let files = folders
            .filter_map(|folder| std::fs::read_dir(folder).ok())
            .flatten()
            .flatten();
        files
            .map(|entry| entry.path())
            .filter(|file| file.extension().is_some_and(|end| end == "so"))
    }

    /// On Arch Linux libheif has decoders whose libraries are not always there. It says so at its start, and the
    /// others still work.
    #[test]
    fn a_decoder_that_cannot_be_loaded_keeps_no_photo_closed() {
        let folder = std::env::temp_dir().join(format!("beonux-preview-decoders-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for file in decoders() {
            let link = folder.join(file.file_name().unwrap());
            // One folder can have two names, as /usr/lib64 often is /usr/lib.
            if !link.exists() {
                std::os::unix::fs::symlink(file, link).unwrap();
            }
        }
        std::fs::write(folder.join("libheif-broken.so"), "no library").unwrap();
        let mut again = Command::new(std::env::current_exe().unwrap());
        again.args(["--exact", "heif::tests::a_photo_is_unpacked"]);
        let said = again.env("LIBHEIF_PLUGIN_PATH", &folder).output().unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        let words = String::from_utf8_lossy(&said.stdout);
        assert!(words.contains("1 passed"), "{words}");
    }

    #[test]
    fn a_library_that_can_be_told_makes_room_for_no_more_than_we_do() {
        let mut limits = Limits {
            version: 1,
            points: u64::MAX,
        };
        lower(None);
        assert_eq!(limits.points, u64::MAX);
        lower(Some(&mut limits));
        assert_eq!((limits.version, limits.points), (1, POINTS));
    }
}
