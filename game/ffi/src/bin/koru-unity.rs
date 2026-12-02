//! `cargo run -p koru-ffi --bin koru-unity`: writes the Unity project (game/unity) from
//! the Rust generator (koru::unity).

fn main() -> std::io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../unity");
    for (path, content) in koru::unity::files() {
        let file = root.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&file, content)?;
        println!("game/unity/{path}");
    }
    println!("Unity {}", koru::unity::UNITY_VERSION);
    Ok(())
}
