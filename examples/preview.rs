//! Lists every scene that the preview service offers and renders one of them to `sphere.jpg`.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ray_tracer::preview::{render, scenes};
    for id in scenes() {
        println!("{id}");
    }
    std::fs::write("sphere.jpg", render("sphere", 160, 90)?)?;
    Ok(())
}
