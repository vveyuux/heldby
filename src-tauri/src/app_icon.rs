//! The picture that the system has for an app.

use base64::{prelude::BASE64_STANDARD, Engine};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// As a data URL. None = the system has none.
pub fn get(exe: &Path) -> Option<String> {
    static KNOWN: Mutex<Option<HashMap<PathBuf, Option<String>>>> = Mutex::new(None);
    let known = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(icon) = known().get_or_insert_default().get(exe) {
        return icon.clone();
    }
    let url = |(kind, bytes)| format!("data:image/{kind};base64,{}", BASE64_STANDARD.encode(bytes));
    let icon = read(exe).map(url);
    known()
        .get_or_insert_default()
        .insert(exe.into(), icon.clone());
    icon
}

/// The kind of picture, and what is in its file.
#[cfg(target_os = "macos")]
fn read(exe: &Path) -> Option<(&'static str, Vec<u8>)> {
    use objc2::{rc::autoreleasepool, AllocAnyThread};
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
    use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};
    // the outer one: a helper is an app inside of the app
    let folders = exe.ancestors();
    let app = folders.filter(|folder| folder.extension().is_some_and(|e| e == "app"));
    let app = app.last()?.to_string_lossy();
    autoreleasepool(|_| {
        let icon = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(&app));
        let mut size = NSRect::new(NSPoint::ZERO, NSSize::new(128.0, 128.0));
        // SAFETY: `size` lives until the end, and there are no hints
        let icon = unsafe { icon.CGImageForProposedRect_context_hints(&mut size, None, None) }?;
        let icon = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &icon);
        let none = NSDictionary::new();
        // SAFETY: a PNG needs no properties
        let png =
            unsafe { icon.representationUsingType_properties(NSBitmapImageFileType::PNG, &none) }?;
        Some(("png", png.to_vec()))
    })
}

#[cfg(target_os = "linux")]
fn read(exe: &Path) -> Option<(&'static str, Vec<u8>)> {
    use crate::scan::{data, folders};
    find(exe, &data(), &folders("PATH", "/usr/bin:/bin"))
}

/// The icon of the .desktop file that opens this program.
#[cfg(target_os = "linux")]
fn find(exe: &Path, data: &[PathBuf], bins: &[PathBuf]) -> Option<(&'static str, Vec<u8>)> {
    use crate::scan::{beside, desktops, launches};
    const SIZES: &[&str] = &[
        "128x128", "256x256", "scalable", "512x512", "64x64", "48x48",
    ];
    let opens = |text: &str| {
        launches(text).is_some_and(|program| {
            Path::new(program).file_name() == exe.file_name()
                || beside(program, bins).is_some_and(|folder| exe.parent() == Some(&folder))
        })
    };
    let text = desktops(data).find(|text| opens(text))?;
    let name = text.lines().find_map(|l| l.strip_prefix("Icon="))?.trim();
    let sizes = SIZES
        .iter()
        .map(|size| format!("icons/hicolor/{size}/apps"));
    let places: Vec<String> = sizes.chain(["pixmaps".into()]).collect();
    let named = data.iter().flat_map(|data| {
        let files = places.iter().map(|place| data.join(place));
        files.flat_map(|place| ["png", "svg"].map(|kind| place.join(format!("{name}.{kind}"))))
    });
    // it can also be the path of a file
    let mut files = [PathBuf::from(name)].into_iter().chain(named);
    // a picture for a whole screen is too much for the page
    let fits = |file: &PathBuf| file.metadata().is_ok_and(|m| m.len() <= 1 << 20);
    files.find_map(|file| {
        let kind = match file.extension()?.to_str()? {
            "png" => "png",
            "svg" => "svg+xml",
            _ => return None,
        };
        // without a root it would be looked up in the folder of HeldBy
        let ours = file.has_root() && fits(&file);
        let bytes = ours.then(|| std::fs::read(&file))?;
        Some((kind, bytes.ok()?))
    })
}

#[cfg(windows)]
fn read(exe: &Path) -> Option<(&'static str, Vec<u8>)> {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    // the shell needs it on every thread that asks
    let ready = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let icon = shell(exe);
    if ready.is_ok() {
        unsafe { CoUninitialize() };
    }
    Some(("png", icon?))
}

/// The icon that the Explorer shows, as a PNG.
#[cfg(windows)]
fn shell(exe: &Path) -> Option<Vec<u8>> {
    use windows::core::HSTRING;
    use windows::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, DIB_RGB_COLORS,
    };
    use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
    use windows::Win32::UI::Controls::{IImageList, ILD_TRANSPARENT};
    use windows::Win32::UI::Shell::{
        SHGetFileInfoW, SHGetImageList, SHFILEINFOW, SHGFI_SYSICONINDEX, SHIL_EXTRALARGE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};
    let (width, height, mut pixels) = unsafe {
        let mut file = SHFILEINFOW::default();
        let size = size_of::<SHFILEINFOW>() as u32;
        let none = FILE_FLAGS_AND_ATTRIBUTES(0);
        if SHGetFileInfoW(
            &HSTRING::from(exe),
            none,
            Some(&mut file),
            size,
            SHGFI_SYSICONINDEX,
        ) == 0
        {
            return None;
        }
        // 48 pixels: the 32 of a normal one are too few at 150 %
        let all: IImageList = SHGetImageList(SHIL_EXTRALARGE as i32).ok()?;
        let handle = all.GetIcon(file.iIcon, ILD_TRANSPARENT.0).ok()?;
        let mut icon = ICONINFO::default();
        let found = GetIconInfo(handle, &mut icon);
        let _ = DestroyIcon(handle);
        found.ok()?;
        let mut bitmap = BITMAP::default();
        let size = size_of::<BITMAP>() as i32;
        GetObjectW(icon.hbmColor.into(), size, Some((&raw mut bitmap).cast()));
        let (width, height) = (bitmap.bmWidth, bitmap.bmHeight);
        let mut pixels = vec![0u8; (width * height * 4) as usize];
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height, // from the top
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let screen = GetDC(None);
        let to = Some(pixels.as_mut_ptr().cast());
        let rows = height as u32;
        let read = GetDIBits(
            screen,
            icon.hbmColor,
            0,
            rows,
            to,
            &mut info,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, screen);
        let _ = DeleteObject(icon.hbmColor.into());
        let _ = DeleteObject(icon.hbmMask.into());
        if read == 0 {
            return None;
        }
        (width as u32, rows, pixels)
    };
    // an old icon has no alpha at all
    let solid = pixels.chunks(4).all(|p| p[3] == 0);
    for p in pixels.chunks_mut(4) {
        p.swap(0, 2); // from blue first
        if solid {
            p[3] = 255;
        }
    }
    let mut out = vec![];
    let mut png = png::Encoder::new(&mut out, width, height);
    png.set_color(png::ColorType::Rgba);
    png.write_header().ok()?.write_image_data(&pixels).ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_or_none() {
        assert_eq!(get(Path::new("/heldby-none/x")), None);
        #[cfg(target_os = "macos")]
        {
            let app = "/System/Applications/Calculator.app/Contents/MacOS/Calculator";
            let icon = get(Path::new(app)).unwrap();
            let png = icon.strip_prefix("data:image/png;base64,").unwrap();
            let png = BASE64_STANDARD.decode(png).unwrap();
            let png = png::Decoder::new(std::io::Cursor::new(png));
            let png = png.read_info().unwrap();
            assert!((128..=256).contains(&png.info().width));
        }
        #[cfg(windows)]
        assert!(get(Path::new(r"C:\Windows\explorer.exe")).is_some());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_icon_of_a_desktop_file() {
        let dir = tempfile::tempdir().unwrap();
        let data = [dir.path().to_path_buf()];
        let write = |name: &str, text: &str| {
            let file = dir.path().join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        let icon = |exe: &str| find(Path::new(exe), &data, &[]);
        write(
            "applications/a.desktop",
            "[Desktop Entry]\nExec=/opt/a/paint %U\nIcon=paint",
        );
        assert!(icon("/opt/a/paint").is_none());
        write("pixmaps/paint.svg", "<svg/>");
        assert_eq!(icon("/opt/a/paint"), Some(("svg+xml", b"<svg/>".to_vec())));
        write(
            "icons/hicolor/128x128/apps/paint.png",
            &"x".repeat((1 << 20) + 1),
        );
        assert_eq!(icon("/opt/a/paint").unwrap().0, "svg+xml");
        write("icons/hicolor/128x128/apps/paint.png", "png");
        assert_eq!(icon("/opt/a/paint"), Some(("png", b"png".to_vec())));
        assert!(icon("/opt/a/other").is_none());
        let file = dir.path().join("pixmaps/paint.svg");
        let text = format!("[Desktop Entry]\nExec=other\nIcon={}", file.display());
        write("applications/b.desktop", &text);
        assert_eq!(icon("/opt/a/other").unwrap().0, "svg+xml");
    }
}
