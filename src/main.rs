//! `ray-tracer` command line.
//!
//! * `scenes` prints one scene name per line.
//! * `preview SCENE WIDTH HEIGHT` writes a small JPEG to standard output.
//! * `render SCENE [flags]` writes a JPEG file and prints timings.
//! * `bench SCENE [flags]` does the same work without writing the file.
//!
//! Flags take their value as the next argument: `--width` (800), `--height` (400), `--samples` per
//! pixel (1), `--depth` of recursion (4, at most 32), `--threads` (0, meaning all), `--quality` (98),
//! `--output` (`images/SCENE.jpg`) and `--obj` for a mesh file. The switches are `--gamma`, `--tone`,
//! `--progress` and `--brute`, which skips the BVH for comparison. Any error gives a non-zero exit
//! status. The Python package parses the output of `scenes` and `preview`, so both print nothing else.
use ray_tracer::*;
use std::time::Instant;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().ok_or("expected render or bench")?;
    match mode.as_str() {
        "scenes" => {
            for id in preview::scenes() {
                println!("{id}");
            }
            return Ok(());
        }
        "preview" => {
            use std::io::Write;
            let scene = args.next().ok_or("missing scene")?;
            let width = args.next().ok_or("missing width")?.parse()?;
            let height = args.next().ok_or("missing height")?.parse()?;
            if args.next().is_some() {
                return Err("unexpected argument".into());
            }
            // Servers start one process per request, so a preview must not claim every core.
            rayon::ThreadPoolBuilder::new()
                .num_threads(2)
                .build_global()?;
            std::io::stdout()
                .lock()
                .write_all(&preview::render(&scene, width, height)?)?;
            return Ok(());
        }
        "--help" | "-h" => {
            println!(
                "ray-tracer scenes | preview SCENE WIDTH HEIGHT > image.jpg | render SCENE [flags] | bench SCENE [flags]"
            );
            return Ok(());
        }
        _ => (),
    }
    if !matches!(mode.as_str(), "render" | "bench") {
        return Err("expected render or bench".into());
    }
    let scene = args.next().ok_or("missing scene")?;
    let (mut width, mut height, mut samples, mut depth, mut threads, mut quality) =
        (800u16, 400u16, 1usize, 4u32, 0usize, 98u8);
    let (mut gamma, mut tone, mut brute) = (false, false, false);
    let mut path = format!("images/{scene}.jpg");
    let mut model = None;
    let mut progress = false;
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or("missing flag value");
        match flag.as_str() {
            "--width" => width = value()?.parse()?,
            "--height" => height = value()?.parse()?,
            "--samples" => samples = value()?.parse()?,
            "--depth" => depth = value()?.parse()?,
            "--threads" => threads = value()?.parse()?,
            "--quality" => quality = value()?.parse()?,
            "--output" => path = value()?,
            "--obj" => model = Some(value()?),
            "--gamma" => gamma = true,
            "--tone" => tone = true,
            "--progress" => progress = true,
            "--brute" => brute = true,
            _ => return Err(format!("unknown flag {flag}").into()),
        }
    }
    // Check before the slow part. The depth limit bounds the work, since glass can double the rays
    // at each level.
    if width == 0
        || height == 0
        || samples == 0
        || depth > 32
        || !(1..=100).contains(&quality)
        || !path.ends_with(".jpg")
    {
        return Err("invalid dimensions, samples, depth, quality or extension".into());
    }
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build_global()?;
    let input = model.map(std::fs::read_to_string).transpose()?;
    let start = Instant::now();
    let (mut w, c) = preview::build(&scene, input.as_deref())?;
    let setup = start.elapsed();
    let build = Instant::now();
    if !brute {
        w.accelerate()
    }
    let build = build.elapsed();
    eprintln!(
        "Rendering {scene} at {width}x{height}, {} objects, {} threads, brute={brute}",
        w.objects.len(),
        rayon::current_num_threads()
    );
    let now = Instant::now();
    let mut frame = if matches!(scene.as_str(), "clock" | "projectile") {
        gallery::plot(&scene, width.into(), height.into())
    } else {
        {
            let lines = std::sync::atomic::AtomicUsize::new(0);
            c.render_progress(&w, width.into(), height.into(), samples, depth, |_| {
                if progress {
                    // Rows finish out of order, so count them instead of using the row number.
                    let done = lines.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    let rows = height as usize;
                    if done.is_multiple_of((rows / 20).max(1)) || done == rows {
                        eprintln!(
                            "{}% ETA {:.1}s",
                            done * 100 / rows,
                            now.elapsed().as_secs_f64() * (rows - done) as f64 / done as f64
                        )
                    }
                }
            })
        }
    };
    if w.air.is_some() {
        noir::diffuse(&mut frame, width.into());
    }
    let render = now.elapsed();
    let now = Instant::now();
    let bytes = jpeg(&frame, width, height, quality, gamma, tone)?;
    let encode = now.elapsed();
    // Decode before saving, so a broken file never replaces a good one.
    validate_jpeg(&bytes, width, height)?;
    if mode == "render" {
        std::fs::write(path, &bytes)?
    }
    println!(
        "{scene} setup={setup:?} build={build:?} render={render:?} jpeg={encode:?} total={:?} bytes={}",
        start.elapsed(),
        bytes.len()
    );
    Ok(())
}
