#[path = "../src/icon.rs"]
mod icon;

use std::{fs, path::Path};

use anyhow::Result;

fn main() -> Result<()> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons");
    fs::create_dir_all(&directory)?;

    for size in [16, 32, 48, 64, 128, 256, 512, 1024] {
        fs::write(
            directory.join(format!("vnkey-{size}.png")),
            encode_png(size)?,
        )?;
    }

    let sizes = [16, 24, 32, 48, 64, 256];
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut offset = 6 + 16 * sizes.len() as u32;
    let mut images = Vec::new();
    for size in sizes {
        let image = encode_png(size)?;
        let dimension = (size % 256) as u8; // ICO stores 256 as 0.
        let length = image.len() as u32;
        ico.extend([dimension, dimension, 0, 0, 1, 0, 32, 0]);
        ico.extend(length.to_le_bytes());
        ico.extend(offset.to_le_bytes());
        images.extend(image);
        offset += length;
    }
    ico.extend(images);
    fs::write(directory.join("vnkey.ico"), ico)?;
    Ok(())
}

fn encode_png(size: u32) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, size, size);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&icon::mode_icon_rgba(true, size))?;
    writer.finish()?;
    Ok(bytes)
}
