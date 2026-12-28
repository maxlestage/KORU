//! Lists the forms of the bestiary that look the most alike, to pull them apart:
//! `cargo run --release -p koru-view --example likeness [how many]`.

use koru_view::likeness::{closest, everyone};

fn main() {
    let count = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(30);
    let all = everyone();
    for (whole, outline, a, b) in closest(&all).into_iter().take(count) {
        let name = |k: usize| format!("{} {}", all[k].species.key(), all[k].stage + 1);
        println!(
            "{whole:.3} (outline {outline:.3})  {} / {}",
            name(a),
            name(b)
        );
    }
}
