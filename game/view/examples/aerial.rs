//! `cargo run --release -p koru-view --example aerial -- <png>`: the open world from above.
fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "aerial.png".into());
    let world = koru_view::open::open_world();
    let image = koru_view::render::aerial_image(&world, 900, 1200);
    std::fs::write(&out, image.to_png()).unwrap();
}
