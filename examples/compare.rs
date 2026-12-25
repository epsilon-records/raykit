//! Pair native pixel crops from two Day Studies directories in gallery order.
//!
//! Each row shows one study, old on the left and new on the right, without scaling. Both directories must
//! hold all ten pictures at 3840 by 2160 pixels.
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use std::{env, fs::File, io::BufReader, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    assert_eq!(
        args.len(),
        3,
        "compare OLD_DIRECTORY NEW_DIRECTORY OUTPUT.jpg"
    );
    const W: usize = 640;
    const H: usize = 320;
    let mut sheet = vec![0; W * H * 2 * 10 * 3];
    // Left and top edge of a crop with telling detail in each picture.
    for (row, (slug, x, y)) in [
        ("blue-divide", 580, 1370),
        ("meridian", 715, 680),
        ("rosso", 1640, 820),
        ("pressure", 120, 920),
        ("outer-mark", 1510, 300),
        ("fern-house", 510, 1110),
        ("westward", 400, 510),
        ("bitter-orange", 1600, 1120),
        ("coil", 1940, 1220),
        ("trade-winds", 2470, 670),
    ]
    .into_iter()
    .enumerate()
    {
        for (col, root) in args[..2].iter().enumerate() {
            let mut decoder = jpeg_decoder::Decoder::new(BufReader::new(File::open(
                Path::new(root).join(format!("{slug}.jpg")),
            )?));
            let rgb = decoder.decode()?;
            let info = decoder.info().unwrap();
            assert_eq!(
                (info.width, info.height, info.pixel_format),
                (3840, 2160, jpeg_decoder::PixelFormat::RGB24)
            );
            for j in 0..H {
                let start = ((y + j) * 3840 + x) * 3;
                let dest = ((row * H + j) * 2 + col) * W * 3;
                sheet[dest..dest + W * 3].copy_from_slice(&rgb[start..start + W * 3]);
            }
        }
    }
    let mut enc = Encoder::new_file(&args[2], 98)?;
    enc.set_sampling_factor(SamplingFactor::F_1_1);
    enc.encode(&sheet, (W * 2) as u16, (H * 10) as u16, ColorType::Rgb)?;
    Ok(())
}
