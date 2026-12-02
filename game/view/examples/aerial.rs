//! `cargo run --release -p koru-view --example aerial -- <png>`: the open world from above.
use koru_view::mesh::Place;
use koru_view::model::Model;
use koru_view::render::{Instance, render};
use koru_view::stage::Camera;
fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "aerial.png".into());
    let world = koru_view::open::open_world();
    let env = koru_view::open::environment(koru_core::PlaceId::Meadow);
    let inst = vec![Instance {
        model: &world,
        place: Place::at([0.0; 3]),
        effect: None,
    }];
    let _: Option<&Model> = None;
    let cam = Camera {
        position: [0.0, 95.0, -40.0],
        target: [0.0, 0.0, 62.0],
        fov: 60.0,
    };
    let mut env = env;
    env.fog_start = 400.0;
    env.fog_end = 500.0;
    std::fs::write(&out, render(&env, &cam, &inst, 900, 1200, 1.0).to_png()).unwrap();
}
