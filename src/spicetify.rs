//! Spicetify colour schemes as Lantern Music palettes.
//!
//! A Spicetify theme keeps its colour schemes in a `color.ini`: one section
//! per scheme, and `key = RRGGBB` lines that name the colours of Spotify's
//! own client (`main`, `text`, `button`, …). Lantern Music cannot run a theme's
//! CSS or extensions, but its colours map onto [`crate::theme::Palette`], so
//! `lantern-music import-spicetify color.ini` writes one palette file per scheme
//! into the themes folder, where the Theme setting lists it.
//!
//! The file is only read for colours: nothing in it is run, values that are
//! not plain hex (such as `${xrdb:…}`) are left out, and its size, the number
//! of schemes and their names are bounded.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The largest `color.ini` read; real ones are a few kilobytes.
pub const MAX_INI_BYTES: u64 = 256 * 1024;
/// The most schemes taken from one file.
pub const MAX_SCHEMES: usize = 64;
/// The longest theme or scheme name kept in a file name.
const MAX_NAME_CHARS: usize = 48;

/// One `[section]` of a `color.ini`: its name and the colours it sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scheme {
    pub name: String,
    pub colors: BTreeMap<String, [u8; 3]>,
}

/// Reads the schemes of a `color.ini`, in file order. Lines that are not a
/// section, a comment or a `key = hex` colour are ignored, as Spicetify
/// ignores them; a scheme without `main` and `text` cannot make a palette and
/// is left out.
pub fn parse_color_ini(text: &str) -> Vec<Scheme> {
    let mut schemes: Vec<Scheme> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            if schemes.len() == MAX_SCHEMES {
                break;
            }
            schemes.push(Scheme {
                name: name.trim().to_owned(),
                colors: BTreeMap::new(),
            });
            continue;
        }
        let (Some(scheme), Some((key, value))) = (schemes.last_mut(), line.split_once('=')) else {
            continue;
        };
        // A trailing comment after the value, as some themes write.
        let value = value.split([';', ' ', '\t']).find(|part| !part.is_empty());
        if let Some(rgb) = value.and_then(parse_hex) {
            scheme.colors.insert(key.trim().to_ascii_lowercase(), rgb);
        }
    }
    schemes
        .retain(|scheme| scheme.colors.contains_key("main") && scheme.colors.contains_key("text"));
    schemes
}

fn parse_hex(value: &str) -> Option<[u8; 3]> {
    let hex = value.strip_prefix('#').unwrap_or(value);
    if hex.len() != 6 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

fn mix(from: [u8; 3], to: [u8; 3], amount: f32) -> [u8; 3] {
    let mut out = [0; 3];
    for i in 0..3 {
        let value = f32::from(from[i]) + (f32::from(to[i]) - f32::from(from[i])) * amount;
        out[i] = value.round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// Relative luminance, as WCAG defines it.
fn luminance(rgb: [u8; 3]) -> f32 {
    let linear = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
}

fn contrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

/// The palette file for a scheme, in the format the themes folder reads.
/// Colours Spicetify has no counterpart for keep the base palette's.
pub fn palette_json(scheme: &Scheme) -> String {
    let get = |key: &str| scheme.colors.get(key).copied();
    let first = |keys: &[&str]| keys.iter().find_map(|key| get(key));
    // `parse_color_ini` keeps only schemes that have both.
    let window = get("main").unwrap_or_default();
    let text = get("text").unwrap_or_default();
    let secondary = get("subtext").unwrap_or_else(|| mix(window, text, 0.7));

    let mut colors: Vec<(&str, String)> = vec![
        ("window", hex(window)),
        ("panel", hex(first(&["sidebar"]).unwrap_or(window))),
        (
            "surface",
            hex(first(&["main-elevated", "card"]).unwrap_or_else(|| mix(window, text, 0.08))),
        ),
        (
            "surface_hover",
            hex(first(&["highlight", "highlight-elevated", "tab-active"])
                .unwrap_or_else(|| mix(window, text, 0.12))),
        ),
        // Spicetify draws the selected row as a faint wash of this colour.
        (
            "surface_active",
            hex(get("selected-row")
                .map_or_else(|| mix(window, text, 0.18), |row| mix(window, row, 0.3))),
        ),
        ("outline", hex(mix(window, secondary, 0.25))),
        ("text", hex(text)),
        ("secondary", hex(secondary)),
        (
            "dim",
            hex(get("button-disabled").unwrap_or_else(|| mix(window, secondary, 0.6))),
        ),
    ];
    if let Some(accent) = first(&["button", "button-active"]) {
        let hover = get("button-active")
            .filter(|active| *active != accent)
            .unwrap_or_else(|| mix(accent, text, 0.15));
        let on_accent = if contrast(accent, window) >= contrast(accent, text) {
            window
        } else {
            text
        };
        colors.extend([
            ("accent", hex(accent)),
            ("accent_hover", hex(hover)),
            ("on_accent", hex(on_accent)),
        ]);
    }
    if let Some(error) = get("notification-error") {
        colors.push(("danger", hex(error)));
    }
    if let Some(shadow) = get("shadow") {
        colors.push(("shadow", format!("{}80", hex(shadow))));
    }

    let base = if luminance(window) < 0.18 {
        "dark"
    } else {
        "light"
    };
    let colors: serde_json::Map<String, serde_json::Value> = colors
        .into_iter()
        .map(|(key, value)| (key.to_owned(), serde_json::Value::String(value)))
        .collect();
    let file = serde_json::json!({ "base": base, "colors": colors });
    serde_json::to_string_pretty(&file).unwrap_or_default() + "\n"
}

/// A name cut down to letters, digits, spaces, `-` and `_`, so it cannot
/// leave the themes folder or clash with the file system's reserved names.
fn clean_name(name: &str) -> String {
    let kept: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                ' '
            }
        })
        .collect();
    let words: Vec<&str> = kept.split_whitespace().collect();
    words
        .join(" ")
        .chars()
        .take(MAX_NAME_CHARS)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The palette's file name: `Spicetify Sleek Nord.json` for the `Nord` scheme
/// of the `Sleek` theme. The Theme setting shows it without `.json`.
pub fn file_name(theme: &str, scheme: &str) -> String {
    let theme = clean_name(theme);
    let scheme = clean_name(scheme);
    let mut name = String::from("Spicetify");
    for part in [theme, scheme] {
        if !part.is_empty() {
            name.push(' ');
            name.push_str(&part);
        }
    }
    name + ".json"
}

/// What one import wrote and left alone.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Imported {
    pub written: Vec<PathBuf>,
    /// Palettes already in the folder, kept because `replace` was off.
    pub kept: Vec<PathBuf>,
}

/// Writes a palette for each scheme of the `color.ini` at `ini` into
/// `themes`. The theme's name is the folder the file sits in, as Spicetify
/// names themes, unless `theme` gives one.
pub fn import(
    ini: &Path,
    themes: &Path,
    theme: Option<&str>,
    replace: bool,
) -> Result<Imported, String> {
    use std::io::Read;

    let file = std::fs::File::open(ini)
        .map_err(|error| format!("cannot open {}: {error}", ini.display()))?;
    let mut text = String::new();
    file.take(MAX_INI_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|error| format!("cannot read {}: {error}", ini.display()))?;
    if text.len() as u64 > MAX_INI_BYTES {
        return Err(format!(
            "{} is larger than {} KiB; a color.ini is only a few",
            ini.display(),
            MAX_INI_BYTES / 1024
        ));
    }
    let schemes = parse_color_ini(&text);
    if schemes.is_empty() {
        return Err(format!(
            "{} has no colour scheme with both `main` and `text` colours",
            ini.display()
        ));
    }
    let theme = theme.map(str::to_owned).unwrap_or_else(|| {
        ini.parent()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    write_palettes(&schemes, themes, &theme, replace)
}

/// Writes a palette for each scheme into `themes`, named after `theme` and
/// the scheme, keeping palettes already there unless `replace` is on.
pub fn write_palettes(
    schemes: &[Scheme],
    themes: &Path,
    theme: &str,
    replace: bool,
) -> Result<Imported, String> {
    std::fs::create_dir_all(themes)
        .map_err(|error| format!("cannot create {}: {error}", themes.display()))?;
    let mut imported = Imported::default();
    for scheme in schemes {
        let json = palette_json(scheme);
        // The themes folder must be able to read what is written.
        fastframe_theme::parse_palette::<crate::theme::Palette>(&json)
            .map_err(|error| format!("scheme {}: {error}", scheme.name))?;
        let path = themes.join(file_name(theme, &scheme.name));
        if path.exists() && !replace {
            imported.kept.push(path);
            continue;
        }
        // Written beside it and renamed, so the folder watcher never reads
        // half a file.
        let partial = path.with_extension("json.partial");
        std::fs::write(&partial, json)
            .and_then(|()| std::fs::rename(&partial, &path))
            .map_err(|error| {
                let _ = std::fs::remove_file(&partial);
                format!("cannot write {}: {error}", path.display())
            })?;
        imported.written.push(path);
    }
    Ok(imported)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLEEK: &str = "\
; Sleek
[Nord]
text               = ECEFF4
subtext            = D8DEE9 ; muted
main               = 2E3440
sidebar            = 3B4252
player             = 3B4252
card               = 434C5E
shadow             = 000000
selected-row       = D8DEE9
button             = 88C0D0
button-active      = 8FBCBB
button-disabled    = 4C566A
tab-active         = 434C5E
notification       = 5E81AC
notification-error = BF616A
misc               = 434C5E

[Xresources]
text = ${xrdb:color7:#ffffff}
main = ${xrdb:color0:#000000}

[Paper]
text   = #1b1b1b
main   = fafafa
button = 1db954
";

    #[test]
    fn reads_each_scheme_with_plain_hex_colours() {
        let schemes = parse_color_ini(SLEEK);
        let names: Vec<&str> = schemes.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Nord", "Paper"], "xrdb lookups are not colours");
        assert_eq!(
            schemes[0].colors["subtext"],
            [0xd8, 0xde, 0xe9],
            "comment cut off"
        );
        assert_eq!(
            schemes[1].colors["text"],
            [0x1b, 0x1b, 0x1b],
            "leading # allowed"
        );
    }

    #[test]
    fn every_scheme_becomes_a_palette_the_themes_folder_reads() {
        for scheme in parse_color_ini(SLEEK) {
            let json = palette_json(&scheme);
            let palette: crate::theme::Palette =
                fastframe_theme::parse_palette(&json).unwrap_or_else(|e| panic!("{e}\n{json}"));
            let window = scheme.colors["main"];
            assert_eq!(
                palette.window,
                egui::Color32::from_rgb(window[0], window[1], window[2])
            );
        }
    }

    #[test]
    fn colours_map_onto_the_palette() {
        let nord = &parse_color_ini(SLEEK)[0];
        let palette: crate::theme::Palette =
            fastframe_theme::parse_palette(&palette_json(nord)).unwrap();
        let rgb = |r, g, b| egui::Color32::from_rgb(r, g, b);
        assert!(palette.dark);
        assert_eq!(palette.panel, rgb(0x3b, 0x42, 0x52));
        assert_eq!(palette.surface, rgb(0x43, 0x4c, 0x5e));
        assert_eq!(palette.text, rgb(0xec, 0xef, 0xf4));
        assert_eq!(palette.accent, rgb(0x88, 0xc0, 0xd0));
        assert_eq!(palette.accent_hover, rgb(0x8f, 0xbc, 0xbb));
        assert_eq!(
            palette.on_accent,
            rgb(0x2e, 0x34, 0x40),
            "dark text on a light accent"
        );
        assert_eq!(palette.danger, rgb(0xbf, 0x61, 0x6a));

        let paper = &parse_color_ini(SLEEK)[1];
        let palette: crate::theme::Palette =
            fastframe_theme::parse_palette(&palette_json(paper)).unwrap();
        assert!(!palette.dark, "a light window makes a light palette");
    }

    #[test]
    fn a_scheme_without_main_or_text_is_left_out() {
        assert!(parse_color_ini("[Half]\ntext = ffffff\n").is_empty());
        assert!(
            parse_color_ini("text = ffffff\nmain = 000000\n").is_empty(),
            "no section"
        );
        assert!(parse_color_ini("").is_empty());
    }

    #[test]
    fn scheme_count_is_bounded() {
        let many: String = (0..MAX_SCHEMES + 10)
            .map(|i| format!("[S{i}]\nmain = 000000\ntext = ffffff\n"))
            .collect();
        assert_eq!(parse_color_ini(&many).len(), MAX_SCHEMES);
    }

    #[test]
    fn file_names_stay_in_the_themes_folder() {
        assert_eq!(file_name("Sleek", "Nord"), "Spicetify Sleek Nord.json");
        assert_eq!(
            file_name("../../evil", "a/b\\c:d"),
            "Spicetify evil a b c d.json"
        );
        assert_eq!(file_name("", "..."), "Spicetify.json");
        assert_eq!(
            file_name("Ziro", "rose-pine_moon"),
            "Spicetify Ziro rose-pine_moon.json"
        );
        let long = "x".repeat(500);
        assert!(file_name(&long, &long).len() < 2 * MAX_NAME_CHARS + 20);
    }

    #[test]
    fn import_writes_one_palette_per_scheme_and_keeps_existing_ones() {
        let root =
            std::env::temp_dir().join(format!("lantern-music-spicetify-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let theme_dir = root.join("Sleek");
        std::fs::create_dir_all(&theme_dir).unwrap();
        let ini = theme_dir.join("color.ini");
        std::fs::write(&ini, SLEEK).unwrap();
        let themes = root.join("themes");

        let first = import(&ini, &themes, None, false).unwrap();
        assert_eq!(
            first.written,
            [
                themes.join("Spicetify Sleek Nord.json"),
                themes.join("Spicetify Sleek Paper.json")
            ]
        );
        assert!(first.kept.is_empty());

        std::fs::write(&first.written[0], "{}").unwrap();
        let again = import(&ini, &themes, None, false).unwrap();
        assert_eq!(
            again.kept.len(),
            2,
            "an import does not overwrite on its own"
        );
        assert_eq!(std::fs::read_to_string(&first.written[0]).unwrap(), "{}");

        let replaced = import(&ini, &themes, Some("Mine"), true).unwrap();
        assert_eq!(replaced.written[0], themes.join("Spicetify Mine Nord.json"));
        assert!(!themes.join("Spicetify Mine Nord.json.partial").exists());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn oversized_or_empty_files_are_refused() {
        let root = std::env::temp_dir().join(format!(
            "lantern-music-spicetify-big-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let big = root.join("color.ini");
        std::fs::write(&big, vec![b';'; MAX_INI_BYTES as usize + 1]).unwrap();
        assert!(
            import(&big, &root.join("themes"), None, false)
                .unwrap_err()
                .contains("larger")
        );
        std::fs::write(&big, "[Empty]\n").unwrap();
        assert!(
            import(&big, &root.join("themes"), None, false)
                .unwrap_err()
                .contains("no colour scheme")
        );
        assert!(
            !root.join("themes").exists(),
            "nothing created for a refused file"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
