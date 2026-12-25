//! Build a contact sheet from the untouched UHD gallery. Optional second
//! argument writes half- and quarter-size JPEG previews for the web.
//!
//! Usage: `contact SHEET [PREVIEW_DIRECTORY [folio]]`. With `folio` as the third argument it reads the Day
//! Studies instead of Night Signals. Run it from the repository root.
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use ray_tracer::{folio::TITLES as DAY, noir::TITLES};
use std::{env, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Writes a quality-91 JPEG and reads it back to check it.
fn save(path: &Path, w: u16, h: u16, pixels: &[u8]) -> Result<()> {
    let mut encoder = Encoder::new_file(path, 91)?;
    encoder.set_sampling_factor(SamplingFactor::F_1_1);
    encoder.encode(pixels, w, h, ColorType::Rgb)?;
    ray_tracer::validate_jpeg(&fs::read(path)?, w, h)
}

fn main() -> Result<()> {
    let target = env::args_os().nth(1).ok_or("supply a contact sheet path")?;
    let previews = env::args_os().nth(2);
    if let Some(dir) = &previews {
        fs::create_dir_all(dir)?
    }
    // Two columns and five rows of quarter-size pictures, with a dark gap around each.
    const W: usize = 960;
    const H: usize = 540;
    const GAP: usize = 12;
    const STRIDE: usize = W * 2 + 3 * GAP;
    const ROWS: usize = H * 5 + 6 * GAP;
    let mut sheet = vec![13; 3 * STRIDE * ROWS];
    let (titles, root) = if env::args_os().nth(3).as_deref() == Some(std::ffi::OsStr::new("folio"))
    {
        (&DAY, "images/folio")
    } else {
        (&TITLES, "images/noir")
    };
    for (i, (name, title)) in titles.iter().enumerate() {
        let path = Path::new(root).join(format!("{name}.jpg")).canonicalize()?;
        let data = fs::read(&path)?;
        ray_tracer::validate_jpeg(&data, 3840, 2160)?;
        let mut decoder = jpeg_decoder::Decoder::new(data.as_slice());
        // The decoder can shrink while decoding, which is exact for this factor of four.
        let size = decoder.scale(W as u16, H as u16)?;
        assert_eq!(size, (960, 540));
        let rgb = decoder.decode()?;
        if let Some(dir) = &previews {
            let dir = Path::new(dir);
            save(&dir.join(format!("{name}.jpg")), 960, 540, &rgb)?;
            let mut large = jpeg_decoder::Decoder::new(data.as_slice());
            assert_eq!(large.scale(1920, 1080)?, (1920, 1080));
            save(
                &dir.join(format!("{name}-hd.jpg")),
                1920,
                1080,
                &large.decode()?,
            )?;
        }
        let x = GAP + (i % 2) * (W + GAP);
        let y = GAP + (i / 2) * (H + GAP);
        for (row, line) in rgb.as_chunks::<{ W * 3 }>().0.iter().enumerate() {
            let start = 3 * ((y + row) * STRIDE + x);
            sheet[start..start + line.len()].copy_from_slice(line);
        }
        println!("{title} — {}", path.display());
    }
    save(Path::new(&target), STRIDE as u16, ROWS as u16, &sheet)
}
