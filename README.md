# RayKit by Epsilon

[![Netlify Status](https://api.netlify.com/api/v1/badges/7b83f33c-cf37-4eed-a744-fa5b99f213ab/deploy-status)](https://app.netlify.com/projects/raykit/deploys) [![Rust](https://github.com/epsilon-records/raykit/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/epsilon-records/raykit/actions/workflows/rust.yml) [![License: MITNC-1.0](https://img.shields.io/badge/license-MITNC--1.0-blue)](LICENSE)

![Epsilon — The Cathedral of Light, with a crystal suspended between gilded arches](docs/images/epsilon.jpg)

**Epsilon — The Cathedral of Light** · [Full 3840 × 2160 JPEG](images/epsilon.jpg) · [Scene source](render/render_epsilon.rs)

A native Rust renderer built from a Python implementation of Jamis Buck’s *The Ray Tracer Challenge*. The camera follows the nave past paired bronze spheres toward a refracting crystal. The arches, layered dial and orbiting beads are procedural. The floor reflects the scene through recursive rays.

## Documentation

The complete reference lives at **[raykit.co/docs/](https://raykit.co/docs/)** (repository source: [`docs/index.html`](docs/index.html)): architecture, the CLI, the scene and OBJ contract, the materials and lighting model, benchmarks and hardware notes, the Rust, Python, REST and MCP APIs, examples, contributing and the licence. Deeper notes: [reference and OBJ contract](docs/reference.md) · [scenario coverage](docs/coverage.md) · [Night Signals methods](docs/noir.md) · [Day Studies lighting](docs/day-studies.md) · [bonus chapters](docs/bonus/README.md) · [measurements](docs/measurements.md).

## Local interfaces

From a checkout with stable Rust and Python 3.11+, install both packages into your local environment. Keep the Cargo bin directory on PATH. The Python package runs the matching trusted `ray-tracer` executable locally.

```sh
cargo install --locked --path . --bin ray-tracer
python3 -m venv .venv
. .venv/bin/activate
python -m pip install '.[servers]'
ray-tracer scenes
ray-tracer preview sphere 160 90 > preview.jpg
raykit-tui
```

The terminal gallery prompts for a scene number and dimensions and saves a new JPEG in the current directory. Enter `q` at scene selection to quit. The existing `render` and `bench` commands remain available for full local control.

### SDKs

For Rust, add the checkout with `cargo add --path /path/to/raykit`. Use `ray_tracer::preview::scenes()` to iterate IDs and `ray_tracer::preview::render("sphere", 160, 90)?` for validated JPEG bytes. See [Rust example](examples/preview.rs). The library uses the caller's Rayon pool and has no process timeout.

For Python, `python -m pip install .` suffices after installing the CLI. [Python example](examples/preview.py) uses `raykit.scenes()` and `raykit.render("sphere", 160, 90)`. Errors raise `raykit.RenderError`.

For TypeScript, the [client in `sdk/typescript`](sdk/typescript/README.md) calls a running `raykit-api` server over HTTP.

### REST and MCP

Run `raykit-api` and use a second terminal. The [OpenAPI contract](docs/openapi.json) is served at `/openapi.json`. Paths start with `/v1`. The original `/scenes` and `/render` still work but are deprecated and end on 24 December 2027. See the [versioning policy](docs/api-versioning.md).

```sh
curl -f http://127.0.0.1:8000/v1/scenes
curl -f http://127.0.0.1:8000/v1/render -H 'Content-Type: application/json' \
  -d '{"scene":"sphere","width":160,"height":90}' -o sphere.jpg
```

Open <http://127.0.0.1:8000/docs> to read the reference and send requests from the browser.

To require a key, set `RAYKIT_API_KEY` before starting the server and send it as `Authorization: Bearer`. A missing or wrong key returns `{"error":"unauthorized"}` (401). `/v1/version`, `/openapi.json` and `/docs` stay open. The reference page has a password field for the key and keeps it only in that tab's memory. The server sends no CORS headers, so pages on other sites cannot read its responses.

```sh
export RAYKIT_API_KEY="$(openssl rand -hex 32)"
raykit-api &
# Once the server has started:
curl -H "Authorization: Bearer $RAYKIT_API_KEY" http://127.0.0.1:8000/v1/scenes
```

Run `echo "$RAYKIT_API_KEY"` in that shell to copy the key into the reference page or another client.

For MCP, configure a stdio client to launch the installed executable with Cargo on its PATH. Example client configuration follows.

```json
{"mcpServers":{"raykit":{"command":"/absolute/path/to/.venv/bin/raykit-mcp"}}}
```

Call `list_scenes` with `{}` for a JSON array in text content. Call `render` with the same object as HTTP for JPEG image content. Tool errors set `isError`.

Preview dimensions are integers from 1 through 512, defaulting to 160 × 90 in Python and both servers. Previews use one sample, depth four and quality 98. Only bundled scene IDs are accepted. Servers accept no file paths or extra fields. Python allows one active render per process with two renderer threads and a 30-second deadline. HTTP accepts JSON up to 4096 bytes. Request errors return `{"error":"invalid_request"}` (413, 415 or 422). Render errors use the same envelope with `busy` or `renderer_unavailable` (503) or `timeout` (504). The loopback server needs no key by default. Keep it private and use trusted MCP clients.

To verify a checkout, install `'.[servers,test]'` with pip and run `python tests/interfaces.py` from the repository root, then `cargo test --locked`.

Run `make check` for every formatter, linter and type check that CI runs. The [Makefile](Makefile) lists the tools to install first.

## Day Studies

Nine scenes use sampled sky light, a diffuse bounce and a thin lens. Blue Divide layers procedural ridges and tree silhouettes. [Compare native-resolution crops](docs/day-studies-crops.jpg).

[Contact sheet](docs/day-studies.jpg) · [Scene definitions](src/folio/mod.rs) · [Rendering notes and measurements](docs/day-studies.md)

**Blue Divide** | **Meridian**
--- | ---
[![Mist settles between ridges at sunrise.](docs/images/folio/blue-divide.jpg)](images/folio/blue-divide.jpg) | [![Slatted light crosses a gallery staircase.](docs/images/folio/meridian.jpg)](images/folio/meridian.jpg)

**Rosso** | **Pressure**
--- | ---
[![A crimson concept coupe on a polished floor.](docs/images/folio/rosso.jpg)](images/folio/rosso.jpg) | [![Copper pipes cross a corridor of steel tanks.](docs/images/folio/pressure.jpg)](images/folio/pressure.jpg)

**Outer Mark** | **Fern House**
--- | ---
[![A white beacon stands on an offshore rock.](docs/images/folio/outer-mark.jpg)](images/folio/outer-mark.jpg) | [![Greenery fills a pitched garden enclosure.](docs/images/folio/fern-house.jpg)](images/folio/fern-house.jpg)

**Westward** | **Bitter Orange**
--- | ---
[![A tower canyon opens into haze.](docs/images/folio/westward.jpg)](images/folio/westward.jpg) | [![Three citrus fruits rest on wood.](docs/images/folio/bitter-orange.jpg)](images/folio/bitter-orange.jpg)

**Coil** | **Trade Winds**
--- | ---
[![A bronze spiral rises from the plaza.](docs/images/folio/coil.jpg)](images/folio/coil.jpg) | [![Turbines recede into sea mist.](docs/images/folio/trade-winds.jpg)](images/folio/trade-winds.jpg)

## Night Signals

~~~sh
git clone https://github.com/epsilon-records/raykit.git
cd raykit
~~~

[Open the gallery](index.html) after cloning, or run `python3 -m http.server 8000 --bind 127.0.0.1` from the repository root and visit <http://127.0.0.1:8000/>. Choose a preview below for the 3840 × 2160 original. [Scene notes and reproduction commands](docs/noir.md) · [Static site files](web/README.md) · [humans.txt](humans.txt)

| Night Signals | 4K gallery |
|---|---|
| **01 · Last Exit**<br>[![A red coupe waits at the last fuel stop under a striped sunset.](docs/images/noir/last-exit.jpg)](images/noir/last-exit.jpg) | **02 · Ghost Frequency**<br>[![Twin reels turn above a glowing waveform and a bank of faders.](docs/images/noir/ghost-frequency.jpg)](images/noir/ghost-frequency.jpg) |
| **03 · Floodline**<br>[![Train headlights cut across the water below the numbered gates.](docs/images/noir/floodline.jpg)](images/noir/floodline.jpg) | **04 · Seed Vault**<br>[![Violet tendrils cradle a green seed behind a glass lens.](docs/images/noir/seed-vault.jpg)](images/noir/seed-vault.jpg) |
| **05 · Aphelion**<br>[![Blue thrusters light the pad beneath a ringed planet.](docs/images/noir/aphelion.jpg)](images/noir/aphelion.jpg) | **06 · Spin Cycle**<br>[![An abandoned cart catches the blue glow of the washer doors.](docs/images/noir/spin-cycle.jpg)](images/noir/spin-cycle.jpg) |
| **07 · Night Shift**<br>[![Paper lanterns light the empty stools at a late-night noodle counter.](docs/images/noir/night-shift.jpg)](images/noir/night-shift.jpg) | **08 · Iris Assembly**<br>[![Two robotic arms reach toward the pupil of an enormous camera.](docs/images/noir/iris-assembly.jpg)](images/noir/iris-assembly.jpg) |
| **09 · Mirage Club**<br>[![Striped floats drift through a neon reflection in the hotel pool.](docs/images/noir/mirage-club.jpg)](images/noir/mirage-club.jpg) | **10 · Polar Relay**<br>[![Red dishes scan the aurora beyond a cabin on the ice.](docs/images/noir/polar-relay.jpg)](images/noir/polar-relay.jpg) |

## Render locally

Install stable Rust with [rustup](https://rustup.rs/). Run from the repository root. Cargo fetches dependencies using the committed lockfile. No Python runtime or image converter is required.

```sh
cargo build --locked --release
cargo run --release -- render teapot --width 1600 --height 800 --samples 4 --output images/teapot.jpg
cargo run --release -- render epsilon --width 3840 --height 2160 --samples 4 --depth 3 --gamma --quality 98 --progress --output images/epsilon.jpg
```

For a quick composition check, use `cargo run --release -- render epsilon --width 400 --height 225 --depth 3 --gamma --output composition.preview.jpg`.

| Argument | Behavior |
|---|---|
| `render NAME` or `bench NAME` | Render saves a JPEG. Bench times the same pipeline through decode without writing. |
| `--width W --height H` | Default 800 × 400. Each dimension is a positive 16-bit integer. Allow 24 bytes per pixel for the frame plus encoding buffers. |
| `--samples N` | Default one center ray. Use square counts such as 4 or 9 for a regular grid. Sampling is deterministic with no random seed. |
| `--depth N` | Secondary ray limit, default 4, range 0–32. |
| `--quality Q --output PATH` | Quality 1–100, default 98. Defaults to `images/NAME.jpg`. Use a pre-existing directory. Existing files are replaced. |
| `--gamma --tone` | Independent opt-ins. Reinhard compression precedes a power of 1/2.2 when both are enabled. |
| `--threads N --brute --progress` | Rayon chooses its thread count by default. Brute disables the BVH. Progress prints completed rows as a percentage and an ETA. |
| `--obj FILE` | Replace the mesh in the teapot scene. Uses the same Z-up orientation and 0.1 scale. |

## Gallery

![Jade ceramic teapot](docs/images/teapot.jpg)

| Geometry | Light | Studies |
|---|---|---|
| ![Cones](docs/images/cones.jpg) | ![Reflections](docs/images/reflections.jpg) | ![Patterns](docs/images/patterns.jpg) |
| ![Cubes](docs/images/cubes.jpg) | ![Refractions](docs/images/refractions.jpg) | ![Stripes](docs/images/stripes.jpg) |
| ![Groups](docs/images/groups.jpg) | ![Shadows](docs/images/shawdows.jpg) | ![Planes](docs/images/planes.jpg) |
| ![Sphere](docs/images/sphere.jpg) | ![Scene](docs/images/scene.jpg) | ![Circle](docs/images/circle.jpg) |
| [![Clock](docs/images/clock.png)](docs/images/clock.jpg) | [![Projectile](docs/images/projectile.png)](docs/images/projectile.jpg) | |

Use the exact scene names below. The historical spelling `shawdows` is intentional. The original scene and shadows scripts build the same world with the current lighting model. The stripes definition was recovered from `d11ffd9:render_patterns.py`. Clock and projectile plot points directly into the framebuffer.

```sh
for scene in cones cubes groups patterns planes reflections refractions scene shawdows stripes; do
  cargo run --release -- render "$scene"
done
for scene in circle sphere; do
  cargo run --release -- render "$scene" --width 400 --height 400
done
cargo run --release -- render clock --width 600 --height 600
cargo run --release -- render projectile --width 900 --height 550
cp images/*.jpg docs/images/
```

## From scene to JPEG

1. Compose affine group transforms, cache inverse and inverse-transpose matrices, and precompute triangle edges. Finite world-space boxes form a median-split BVH. Infinite objects are tested separately.
2. Rayon schedules independent scanlines. The camera casts perspective rays. Shadow traversal stops at an occluder. Transparent hits collect sorted intersections to track changes of refractive index.
3. Phong shading evaluates transformed stripes, gradients, rings and checkers. Reflection and refraction use geometric offsets, total internal reflection and Schlick weighting.
4. Linear RGB stays in double precision until export. After optional display transforms, channels are clamped and rounded. The Rust encoder writes 4:4:4 JPEG directly from RGB8. The CLI decodes and checks dimensions before saving.

Both parsers handle indexed positions, normals, texture coordinates, groups, objects, smoothing and projected ear clipping. Smooth normals use `(1-u-v)N1 + uN2 + vN3`. UVs are metadata. Material libraries and UV texture shading are unsupported. See [the OBJ contract and Python reference](docs/reference.md). The CLI enables warped-quad compatibility mode. Library callers can use `obj::parse(text, false)` for strict planarity.

## Measurement and validation

### One frame from launch to file

Median milliseconds across five runs after warmup on a shared four-vCPU
Intel VM. Both scenes use 96 × 96 pixels, one sample per pixel and hard
shadows. Python 2021 runs Nate Houk’s code at `293eee0`.

| Renderer | One sphere | Three spheres |
|---|---:|---:|
| Python 2021 | 1,447.57 | 3,881.10 |
| Python corrected | 1,263.07 | 4,312.71 |
| RayKit · 1 thread | 11.73 | 21.62 |
| RayKit · 4 threads | 13.90 | 23.25 |
| Tachyon · 1 thread | 4.67 | 7.30 |
| POV-Ray · 1 thread | 771.31 | 715.42 |

All silhouettes matched and RGB differed by at most 1/255. Startup, file
formats and CPU contention matter at this size. These times do not predict
4K throughput. See [frames, variability and reproduction steps](benchmarks/)
and [raw trials](benchmarks/results.json).

### Larger frames, meshes and secondary rays

At 1,440 × 1,440, median launch-to-file times were 1,007 ms for RayKit on one thread, 569 ms on four, 422 ms for Tachyon and 4,099 ms for POV-Ray. On a separate 4,608-triangle mesh at 96 × 96, a BVH reduced RayKit’s one-thread time from 3,743 to 64 ms and four-thread time from 973 to 35 ms with identical pixels.

Both Python versions matched RayKit exactly on the smaller mirror, glass and triangle scenes. All silhouettes agreed. POV-Ray glass differed by up to 42 channel levels and the large external renders by up to 144. Tachyon skipped refraction. Three timed runs followed one warmup per case. CPU pressure reached 87% on the large scene, so treat these as shared-host measurements.

[Second suite frames and methods](benchmarks/extended/) · [Raw trials](benchmarks/extended/results.json)

## Bonus chapters

Explore seven original Rust renders with [reproduction commands and coverage](docs/bonus/).

### [Soft shadows](docs/bonus/#soft-shadows)

[![Small source with hard-edged shadows](docs/bonus/compact.jpg)](docs/bonus/compact.jpg)<br>
A compact light casts sharp shadows

[![Wide regular grid with visible bands](docs/bonus/grid.jpg)](docs/bonus/grid.jpg)<br>
Nine regular samples leave shadow bands

[![Wide jittered light with smooth shadows](docs/bonus/soft.jpg)](docs/bonus/soft.jpg)<br>
49 jittered samples soften the edges

### [Bounding boxes and hierarchies](docs/bonus/#bounding-boxes-and-hierarchies)

[![One thousand spheres in ten layers](docs/bonus/lattice.jpg)](docs/bonus/lattice.jpg)<br>
A lattice of 1,000 spheres

[![Two original teapot meshes on a tabletop](docs/bonus/tea.jpg)](docs/bonus/tea.jpg)<br>
Two teapots built from subdivided meshes

### [Texture mapping](docs/bonus/#texture-mapping)

[![Spherical and cylindrical checks, planar floor and cube corner markers](docs/bonus/projections.jpg)](docs/bonus/projections.jpg)<br>
Checker projections and cube alignment

[![Image sphere and mirrored carved cube against a six-image sky](docs/bonus/sky.jpg)](docs/bonus/sky.jpg)<br>
Image textures and a six-face skybox

### Earlier teapot measurements

With the previous 240-triangle model on four DO-Premium-Intel logical CPUs, the Python teapot took 15.91 s in the final run and 34.04 s in the initial run to trace at 320 × 160. Rust took 60.86 ms on one thread and 16.88 ms on four with acceleration. These individual measurements exclude serialization. See [the run report](docs/measurements.md) for settings, limitations, timings and Epsilon feature coverage.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo bench --bench trace -- --quick
cargo run --release -- bench teapot --width 320 --height 160 --threads 1 --brute
```

The Python modules at repository root and `render/*.py` remain the mathematical reference. Historical and regenerated `images/*.ppm` are Python outputs. Run `python3 tests/reference_pixels.py` to refresh linear RGB fixtures. Rust integration tests compare nine scenes at absolute tolerance 1e-8 per channel, independently of JPEG compression.

## Credits

© 2020 Nate Houk. First-party work is source-available under the [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE). See [scope and third-party notices](#license-scope-and-third-party-material). The [documentation page](https://raykit.co/docs/) is maintained by Nate Houk, asked by Nate via Pepper Quill.

[Scenario coverage](docs/coverage.md) maps all 288 Behave cases to 284 named Rust checks and four PPM-only Python checks.

## License scope and third-party material

The [root license](LICENSE) covers original first-party work for which the project holds the necessary rights. It uses [MIT + NO CLAUDE License 1.0](https://github.com/the-shop/mitnc/blob/c60939f0d38bcd3368c16680de33d2cf96adb87a/LICENSE) with the existing copyright attribution. It is source-available. The custom identifier is `LicenseRef-MITNC-1.0`.

Both original OBJ assets are dedicated under [CC0 1.0](files/README.md).

Third-party material retains its existing terms and notices. This includes the following material identified in the project history at `dfa02e9` and corresponding excerpts in later tests and documentation.

- Book scenarios in `features/*.feature` and `tmp/*.feature` and third-party excerpts in `features/steps/` draw on Jamis Buck’s *The Ray Tracer Challenge*. The coverage index and Rust fixtures quote scenario names and example values.
- Barlow Condensed is bundled under the [SIL Open Font License](web/fonts/OFL.txt).
- Cargo and Python dependencies retain their respective licenses.
