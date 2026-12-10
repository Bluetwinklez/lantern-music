//! The palettes this build ships beside fastframe-theme's shared ones.
//!
//! Twenty-two palettes adapted from well-known editor colour schemes
//! (`assets/themes`, credited in `assets/themes/CREDITS.md`). Like the shared
//! palettes, [`install`] writes each into the themes folder once, as an
//! ordinary palette file: from then on it is the user's to change or delete,
//! a deleted one stays deleted, and a palette added in a later version is
//! installed once when it arrives. They work offline; nothing is downloaded.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;

/// The file in the themes folder that lists the palettes [`install`] has
/// already put there, one filename per line. fastframe-theme keeps its own
/// record (`.installed-palettes`) for the shared ones.
pub const INSTALLED: &str = ".installed-bundled-palettes";

macro_rules! palettes {
    ($($name:literal),* $(,)?) => {
        &[$((concat!($name, ".json"), include_str!(concat!("../assets/themes/", $name, ".json")))),*]
    };
}

/// Every bundled palette: its filename and its JSON.
pub const FILES: &[(&str, &str)] = palettes![
    "Ayu Dark",
    "Ayu Light",
    "Ayu Mirage",
    "Cobalt2",
    "Dayfox",
    "Everforest Dark",
    "Everforest Light",
    "GitHub Dark",
    "GitHub Light",
    "Gruvbox Dark",
    "Gruvbox Light",
    "Horizon",
    "Kanagawa",
    "Night Owl",
    "Nightfox",
    "One Dark",
    "One Light",
    "Oxocarbon",
    "Palenight",
    "Solarized Dark",
    "Solarized Light",
    "Synthwave 84",
];

/// Installs the bundled palettes into `directory`, creating it when missing.
/// Each palette not yet recorded in [`INSTALLED`] is written, unless
/// something already has its name, and recorded. Files are written beside
/// their name and renamed, so the folder watcher never reads half a file.
/// Returns how many palettes were written now.
///
/// # Errors
///
/// When the directory, a palette or the record cannot be written.
pub fn install(directory: &Path) -> io::Result<usize> {
    std::fs::create_dir_all(directory)?;
    let record = directory.join(INSTALLED);
    let mut installed: BTreeSet<String> = std::fs::read_to_string(&record)
        .map(|text| text.lines().map(str::to_owned).collect())
        .unwrap_or_default();
    let mut written = 0;
    let before = installed.len();
    for (name, contents) in FILES {
        if installed.contains(*name) {
            continue;
        }
        // Anything already there, even a broken link, is the user's.
        if std::fs::symlink_metadata(directory.join(name)).is_err() {
            write_new(directory, name, contents)?;
            written += 1;
        }
        installed.insert((*name).to_owned());
    }
    if installed.len() != before {
        let list: String = installed.iter().map(|name| format!("{name}\n")).collect();
        write_new(directory, INSTALLED, &list)?;
    }
    Ok(written)
}

fn write_new(directory: &Path, name: &str, contents: &str) -> io::Result<()> {
    let temporary = directory.join(format!(".{name}.tmp"));
    let written = std::fs::write(&temporary, contents)
        .and_then(|()| std::fs::rename(&temporary, directory.join(name)));
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "lantern-music-bundled-themes-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn there_are_at_least_fifteen_and_every_one_reads() {
        assert!(FILES.len() >= 15);
        for (name, text) in FILES {
            let palette = fastframe_theme::parse_palette::<crate::theme::Palette>(text)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            let json: serde_json::Value = serde_json::from_str(text).unwrap();
            let colors = json["colors"].as_object().unwrap();
            // Every base colour is the palette's own, none Lantern Music's.
            for key in fastframe_theme::BASE_COLORS {
                if key == "overlay" || key == "shadow" {
                    continue;
                }
                assert!(colors.contains_key(key), "{name} leaves out {key}");
            }
            assert_eq!(palette.dark, json["base"] == "dark", "{name}");
        }
    }

    #[test]
    fn names_are_unique_and_differ_from_the_shared_palettes() {
        let names: BTreeSet<&str> = FILES.iter().map(|(name, _)| *name).collect();
        assert_eq!(names.len(), FILES.len());
        for (shared, _) in fastframe_theme::presets::FILES {
            assert!(!names.contains(shared), "{shared} is already shared");
        }
    }

    #[test]
    fn text_is_readable_on_every_window() {
        fn luminance(color: egui::Color32) -> f32 {
            let channel = |c: u8| {
                let c = f32::from(c) / 255.0;
                if c <= 0.039_28 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
        }
        fn contrast(a: egui::Color32, b: egui::Color32) -> f32 {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        }
        for (name, text) in FILES {
            let palette = fastframe_theme::parse_palette::<crate::theme::Palette>(text).unwrap();
            assert!(contrast(palette.text, palette.window) >= 4.5, "{name} text");
            assert!(
                contrast(palette.on_accent, palette.accent) >= 4.5,
                "{name} accent"
            );
        }
    }

    #[test]
    fn installs_once_and_a_deleted_palette_stays_deleted() {
        let root = scratch("once");
        assert_eq!(install(&root).unwrap(), FILES.len());
        for (name, text) in FILES {
            assert_eq!(&std::fs::read_to_string(root.join(name)).unwrap(), text);
        }
        let (first, _) = FILES[0];
        std::fs::remove_file(root.join(first)).unwrap();
        assert_eq!(install(&root).unwrap(), 0);
        assert!(!root.join(first).exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_users_own_file_with_the_same_name_is_kept() {
        let root = scratch("kept");
        std::fs::create_dir_all(&root).unwrap();
        let (first, _) = FILES[0];
        std::fs::write(root.join(first), "{\"base\": \"dark\"}").unwrap();
        assert_eq!(install(&root).unwrap(), FILES.len() - 1);
        assert_eq!(
            std::fs::read_to_string(root.join(first)).unwrap(),
            "{\"base\": \"dark\"}"
        );
        let record = std::fs::read_to_string(root.join(INSTALLED)).unwrap();
        assert_eq!(record.lines().count(), FILES.len());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_new_palette_arrives_once() {
        let root = scratch("new");
        install(&root).unwrap();
        // As if this version added the last one: the record lacks it.
        let (last, _) = FILES[FILES.len() - 1];
        std::fs::remove_file(root.join(last)).unwrap();
        let record: String = FILES[..FILES.len() - 1]
            .iter()
            .map(|(name, _)| format!("{name}\n"))
            .collect();
        std::fs::write(root.join(INSTALLED), record).unwrap();
        assert_eq!(install(&root).unwrap(), 1);
        assert!(root.join(last).exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
