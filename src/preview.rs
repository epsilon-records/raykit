//! Built-in scene discovery and bounded in-memory JPEG rendering.
//!
//! The Python package, HTTP API, terminal menu and MCP server all reach the renderer through the
//! `scenes` and `preview` commands, which call this module.
use crate::*;
use std::error::Error;

/// Stable CLI identifiers, including the original spelling of shawdows.
pub fn scenes() -> impl Iterator<Item = &'static str> {
    [
        "teapot",
        "epsilon",
        "stripes",
        "cones",
        "cubes",
        "groups",
        "patterns",
        "planes",
        "reflections",
        "refractions",
        "scene",
        "shawdows",
        "sphere",
        "circle",
        "clock",
        "projectile",
    ]
    .into_iter()
    // Day Studies are not listed: they have their own renderer and binary.
    .chain(noir::TITLES.iter().map(|entry| entry.0))
}

/// Build a scene by name, without its BVH.
///
/// `model` is OBJ text that replaces the bundled mesh. Only `teapot` uses it.
///
/// # Errors
///
/// Fails for unknown names and invalid models.
pub fn build(scene: &str, model: Option<&str>) -> Result<(World, Camera), String> {
    match scene {
        "teapot" => teapot(model.unwrap_or(include_str!("../files/teapot-low.obj"))),
        "epsilon" => epsilon::epsilon(),
        _ => noir::scene(scene)
            .map(Ok)
            .unwrap_or_else(|| gallery::gallery(scene)),
    }
}

/// Render one sample per pixel at depth four. Each dimension must be 1..=512.
///
/// The output is linear, without gamma or tone mapping, at quality 98. The limits keep a request from
/// an untrusted client small.
///
/// # Errors
///
/// Fails for unknown scenes and dimensions out of range, before doing any work.
///
/// ```
/// let bytes = ray_tracer::preview::render("sphere", 32, 16).unwrap();
/// assert!(bytes.starts_with(&[255,216]));
/// ```
pub fn render(scene: &str, width: u16, height: u16) -> Result<Vec<u8>, Box<dyn Error>> {
    if !scenes().any(|id| id == scene)
        || !(1..=512).contains(&width)
        || !(1..=512).contains(&height)
    {
        return Err("invalid scene or dimensions (1..=512)".into());
    }
    let (mut world, camera) = build(scene, None)?;
    world.accelerate();
    // These two are drawn point by point and have no geometry to trace.
    let mut frame = if matches!(scene, "clock" | "projectile") {
        gallery::plot(scene, width.into(), height.into())
    } else {
        camera.render(&world, width.into(), height.into(), 1, 4)
    };
    if world.air.is_some() {
        noir::diffuse(&mut frame, width.into());
    }
    let bytes = jpeg(&frame, width, height, 98, false, false)?;
    validate_jpeg(&bytes, width, height)?;
    Ok(bytes)
}
