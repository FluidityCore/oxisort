//! Local Steam library artwork; no network requests or game-specific paths.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy)]
pub enum ArtKind {
    Hero,
    Logo,
}

impl ArtKind {
    fn filename(self) -> &'static str {
        match self {
            Self::Hero => "library_hero.jpg",
            Self::Logo => "logo.png",
        }
    }
}

/// Finds artwork in the app's hash folders, its app folder, or the old flat cache.
pub fn library_art(root: &Path, app_id: u32, kind: ArtKind) -> Option<PathBuf> {
    let cache = root.join("appcache/librarycache");
    let app = cache.join(app_id.to_string());
    let mut folders: Vec<PathBuf> = fs::read_dir(&app)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    folders.push(app);
    folders
        .into_iter()
        .map(|folder| folder.join(kind.filename()))
        .chain(std::iter::once(
            cache.join(format!("{app_id}_{}", kind.filename())),
        ))
        .find(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("oxisort-art-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("appcache/librarycache")).unwrap();
        root
    }

    #[test]
    fn finds_hero_and_logo_in_separate_hash_folders() {
        let root = fixture("hash");
        let app = root.join("appcache/librarycache/123");
        for (hash, file) in [("abc", "library_hero.jpg"), ("def", "logo.png")] {
            fs::create_dir_all(app.join(hash)).unwrap();
            fs::write(app.join(hash).join(file), b"image").unwrap();
        }
        assert_eq!(
            library_art(&root, 123, ArtKind::Hero),
            Some(app.join("abc/library_hero.jpg"))
        );
        assert_eq!(
            library_art(&root, 123, ArtKind::Logo),
            Some(app.join("def/logo.png"))
        );
        assert_eq!(library_art(&root, 456, ArtKind::Hero), None);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn finds_flat_cache_and_returns_none_for_absent_apps() {
        let root = fixture("flat");
        let cache = root.join("appcache/librarycache");
        for (kind, file) in [
            (ArtKind::Hero, "123_library_hero.jpg"),
            (ArtKind::Logo, "123_logo.png"),
        ] {
            let path = cache.join(file);
            fs::write(&path, b"image").unwrap();
            assert_eq!(library_art(&root, 123, kind), Some(path));
        }
        assert_eq!(library_art(&root, 456, ArtKind::Logo), None);
        fs::remove_dir_all(root).unwrap();
    }
}
