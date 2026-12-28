//! The game kept on the phone, in Godot's folder for the app (`user://`): never half
//! written, never written over when it cannot be read (it is put aside instead), as the
//! iOS kit (`KoruSaveFile`) does.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use koru_core::Game;

/// The save's name in the app's folder.
pub const FILE: &str = "koru-save.json";

/// Opens the game saved at `path`, or a new one (`seed`). A save that cannot be read
/// (damaged, or from a newer version) is moved aside, next to it, and its new name given
/// back: a new game never writes over it.
pub fn open(path: &Path, seed: u64, stamp: &str) -> (Game, Option<PathBuf>) {
    let Ok(text) = fs::read_to_string(path) else {
        return (Game::begin(seed), None);
    };
    if text.trim().is_empty() {
        return (Game::begin(seed), None);
    }
    match Game::load(&text) {
        Ok(game) => (game, None),
        Err(_) => (Game::begin(seed), keep_aside(path, stamp)),
    }
}

/// Moves an unreadable save aside: `koru-save-kept-<stamp>.json`, next to it.
pub fn keep_aside(path: &Path, stamp: &str) -> Option<PathBuf> {
    let aside = path.with_file_name(format!("koru-save-kept-{stamp}.json"));
    fs::rename(path, &aside).ok()?;
    Some(aside)
}

/// Writes the game at once: next to the save first, then in its place, so that an app
/// closed while writing never leaves half a game.
pub fn write(game: &Game, path: &Path) -> std::io::Result<()> {
    let next = path.with_extension("json.next");
    {
        let mut file = fs::File::create(&next)?;
        file.write_all(game.save().as_bytes())?;
        file.sync_all()?;
    }
    fs::rename(&next, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("koru-godot-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a folder");
        dir
    }

    #[test]
    fn a_game_comes_back_as_it_was_saved() {
        let dir = folder("back");
        let path = dir.join(FILE);
        let (mut game, kept) = open(&path, 7, "x");
        assert!(kept.is_none());
        let first = game.actions()[0].clone();
        game.apply(first).expect("the first button plays");
        write(&game, &path).expect("written");
        assert!(!path.with_extension("json.next").exists());
        let (again, _) = open(&path, 99, "x");
        assert_eq!(again.save(), game.save());
    }

    #[test]
    fn an_unreadable_save_is_put_aside_not_written_over() {
        let dir = folder("aside");
        let path = dir.join(FILE);
        fs::write(&path, "{ not a game").expect("written");
        let (game, kept) = open(&path, 7, "20261214-101500");
        let kept = kept.expect("put aside");
        assert_eq!(
            kept.file_name().and_then(|n| n.to_str()),
            Some("koru-save-kept-20261214-101500.json")
        );
        assert_eq!(fs::read_to_string(&kept).expect("kept"), "{ not a game");
        assert!(!path.exists());
        write(&game, &path).expect("a new game");
        assert_eq!(
            fs::read_to_string(&kept).expect("still kept"),
            "{ not a game"
        );
    }
}
