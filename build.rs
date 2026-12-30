#[path = "src/icon.rs"]
mod icon;

use std::{env, fs, path::PathBuf};

fn u16le(out: &mut Vec<u8>, value: u16) { out.extend(value.to_le_bytes()); }
fn u32le(out: &mut Vec<u8>, value: u32) { out.extend(value.to_le_bytes()); }

fn dib(size: u32) -> Vec<u8> {
    let rgba = icon::rgba(size);
    let stride = ((size + 31) / 32 * 4) as usize;
    let mut out = Vec::new();
    u32le(&mut out, 40); // BITMAPINFOHEADER
    u32le(&mut out, size);
    u32le(&mut out, size * 2); // XOR and AND bitmaps
    u16le(&mut out, 1);
    u16le(&mut out, 32);
    u32le(&mut out, 0); // BI_RGB
    u32le(&mut out, size * size * 4);
    for _ in 0..4 { u32le(&mut out, 0); }
    for y in (0..size).rev() {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            out.extend_from_slice(&[rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
        }
    }
    for y in (0..size).rev() {
        let mut row = vec![0u8; stride];
        for x in 0..size {
            if rgba[((y * size + x) * 4 + 3) as usize] == 0 {
                row[(x / 8) as usize] |= 0x80u8 >> (x % 8);
            }
        }
        out.extend(row);
    }
    out
}

fn ico() -> Vec<u8> {
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let images: Vec<_> = sizes.iter().map(|&s| dib(s)).collect();
    let mut out = Vec::new();
    u16le(&mut out, 0);
    u16le(&mut out, 1); // ICO
    u16le(&mut out, sizes.len() as u16);
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (&size, image) in sizes.iter().zip(&images) {
        out.extend_from_slice(&[size as u8, size as u8, 0, 0]); // 0 encodes 256
        u16le(&mut out, 1);
        u16le(&mut out, 32);
        u32le(&mut out, image.len() as u32);
        u32le(&mut out, offset);
        offset += image.len() as u32;
    }
    for image in images { out.extend(image); }
    out
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let path = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("YouTubeMusic.ico");
    fs::write(&path, ico()).expect("write icon");
    winresource::WindowsResource::new()
        .set_icon(path.to_str().expect("UTF-8 icon path"))
        .set("FileDescription", "YouTube Music Desktop (unofficial)")
        .set("ProductName", "YouTube Music Desktop")
        .set("OriginalFilename", "YouTubeMusic.exe")
        .set_manifest(r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>"#)
        .compile()
        .expect("compile Windows resources");
}
