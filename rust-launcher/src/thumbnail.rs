//! Small pictures for the capture gallery.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

const MAX_SIDE: u32 = 16_384;

/// Shrink a PNG so that no side is longer than `max_side`. Rows are read one at a time, so even a
/// huge picture needs little memory.
pub fn png_thumbnail(path: &Path, max_side: u32) -> Result<Vec<u8>, String> {
    let unreadable = |_| "Image illisible.".to_string();
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(unreadable)?;
    let (width, height, interlaced) = {
        let info = reader.info();
        (info.width, info.height, info.interlaced)
    };
    // Minecraft never writes interlaced pictures; their rows do not come in order.
    if interlaced || width > MAX_SIDE || height > MAX_SIDE {
        return Err("Image non prise en charge.".to_string());
    }
    let channels = reader.output_color_type().0.samples();
    let step = width.max(height).div_ceil(max_side).max(1);
    let (out_w, out_h) = ((width / step).max(1), (height / step).max(1));
    let columns = (out_w * step).min(width) as usize;

    let mut pixels = Vec::with_capacity((out_w * out_h * 3) as usize);
    let mut sums = vec![[0u32; 4]; out_w as usize];
    for y in 0..(out_h * step).min(height) {
        let row = reader.next_row().map_err(unreadable)?.ok_or("Image illisible.")?;
        for (x, px) in row.data().chunks_exact(channels).take(columns).enumerate() {
            // Gray pictures have one channel (two with transparency), the others three or four.
            let rgb = if channels < 3 { [px[0]; 3] } else { [px[0], px[1], px[2]] };
            let sum = &mut sums[x / step as usize];
            for i in 0..3 {
                sum[i] += rgb[i] as u32;
            }
            sum[3] += 1;
        }
        if (y + 1) % step == 0 || y + 1 == height {
            for sum in sums.iter_mut() {
                let count = sum[3].max(1);
                pixels.extend([(sum[0] / count) as u8, (sum[1] / count) as u8, (sum[2] / count) as u8]);
                *sum = [0; 4];
            }
        }
    }

    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, out_w, out_h);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&pixels).map_err(|e| e.to_string())?;
    drop(writer);
    Ok(out)
}
