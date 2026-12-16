//! Extract the real icon an .exe ships with, as a PNG data URL.
//!
//! SHGetFileInfo gives us the shell's icon for the path (it already handles
//! embedded icons, .lnk targets, and per-app overrides). We render it to a
//! 32-bit DIB, encode as PNG, and hand the UI a `data:image/png;base64,...`
//! string so the webview never needs filesystem access.

use base64::Engine;

#[cfg(windows)]
pub fn icon_data_url(exe: &str) -> Option<String> {
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
    };
    use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, DrawIconEx, DI_NORMAL};

    const SIZE: i32 = 32;

    let wide: Vec<u16> = exe.encode_utf16().chain(std::iter::once(0)).collect();
    let mut info = SHFILEINFOW::default();
    let ok = unsafe {
        SHGetFileInfoW(
            windows::core::PCWSTR(wide.as_ptr()),
            Default::default(),
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if ok == 0 || info.hIcon.is_invalid() {
        return None;
    }

    unsafe {
        let hdc_screen = windows::Win32::Graphics::Gdi::GetDC(None);
        let hdc = CreateCompatibleDC(Some(hdc_screen));

        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = SIZE;
        bmi.bmiHeader.biHeight = -SIZE; // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;

        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let dib = match CreateDIBSection(Some(hdc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0) {
            Ok(h) => h,
            Err(_) => {
                let _ = DestroyIcon(info.hIcon);
                let _ = DeleteDC(hdc);
                windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc_screen);
                return None;
            }
        };

        let old = SelectObject(hdc, HGDIOBJ(dib.0));
        // Transparent background, then paint the icon normally.
        let _ = windows::Win32::Graphics::Gdi::PatBlt(
            hdc,
            0,
            0,
            SIZE,
            SIZE,
            windows::Win32::Graphics::Gdi::BLACKNESS,
        );
        DrawIconEx(hdc, 0, 0, info.hIcon, SIZE, SIZE, 0, None, DI_NORMAL).ok();

        // BGRX -> RGBA
        let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];
        let src = std::slice::from_raw_parts(bits as *const u8, (SIZE * SIZE * 4) as usize);
        for i in 0..(SIZE * SIZE) as usize {
            let b = src[i * 4];
            let g = src[i * 4 + 1];
            let r = src[i * 4 + 2];
            let a = src[i * 4 + 3];
            rgba[i * 4] = r;
            rgba[i * 4 + 1] = g;
            rgba[i * 4 + 2] = b;
            // Icons drawn on BLACKNESS end up with alpha 0 everywhere; fall back
            // to opaque so the glyph is visible, and treat pure black as clear.
            rgba[i * 4 + 3] = if a == 0 && (r | g | b) != 0 { 255 } else { a };
        }

        SelectObject(hdc, old);
        let _ = DeleteObject(HGDIOBJ(dib.0));
        let _ = DeleteDC(hdc);
        windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc_screen);
        let _ = DestroyIcon(info.hIcon);

        Some(encode_png(&rgba, SIZE as u32, SIZE as u32))
    }
}

#[cfg(not(windows))]
pub fn icon_data_url(_exe: &str) -> Option<String> {
    None
}

/// Minimal PNG encoder (RGBA8, no filtering) so we avoid a codec dependency.
fn encode_png(rgba: &[u8], w: u32, h: u32) -> String {
    fn crc32(data: &[u8]) -> u32 {
        let mut table = [0u32; 256];
        for (i, slot) in table.iter_mut().enumerate() {
            let mut c = i as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
            *slot = c;
        }
        let mut crc = 0xFFFF_FFFFu32;
        for &b in data {
            crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
        }
        crc ^ 0xFFFF_FFFF
    }

    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        let mut with_kind = kind.to_vec();
        with_kind.extend_from_slice(body);
        out.extend_from_slice(&with_kind);
        out.extend_from_slice(&crc32(&with_kind).to_be_bytes());
    }

    let mut raw = Vec::with_capacity((w * h * 4 + h) as usize);
    for y in 0..h {
        raw.push(0u8); // filter: none
        let start = (y * w * 4) as usize;
        raw.extend_from_slice(&rgba[start..start + (w * 4) as usize]);
    }

    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit, RGBA
    chunk(&mut png, b"IHDR", &ihdr);

    // zlib stream: header + stored (uncompressed) deflate blocks + adler32
    let mut z = vec![0x78, 0x01];
    let mut i = 0usize;
    while i < raw.len() {
        let take = (raw.len() - i).min(65_535);
        let last = i + take >= raw.len();
        z.push(if last { 1 } else { 0 });
        z.extend_from_slice(&(take as u16).to_le_bytes());
        z.extend_from_slice(&(!(take as u16)).to_le_bytes());
        z.extend_from_slice(&raw[i..i + take]);
        i += take;
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + byte as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    chunk(&mut png, b"IDAT", &z);
    chunk(&mut png, b"IEND", &[]);

    format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    )
}
