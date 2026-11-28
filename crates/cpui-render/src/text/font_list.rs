//! Installed fonts: family listing and lenient lookup by name.
//!
//! macOS asks CoreText; other platforms read the name tables of font files.

use std::sync::OnceLock;

use swash::FontRef;
#[cfg(any(not(target_vendor = "apple"), all(test, target_os = "macos")))]
use swash::{Style, Weight};

use super::font::{load, select};
use super::font_path::{FontFile, normalize};

/// An installed font family.
///
/// # Examples
///
/// ```
/// let mono: Vec<&str> = cpui_render::installed_fonts()
///     .iter()
///     .filter(|family| family.monospaced)
///     .map(|family| family.name.as_str())
///     .collect();
/// println!("{mono:?}");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FontFamily {
    /// The family name, usable as [`FontSpec::Name`](crate::FontSpec::Name).
    pub name: String,
    /// Whether the family is monospaced.
    pub monospaced: bool,
    /// File of the regular face.
    pub(crate) file: FontFile,
}

/// Returns the installed font families, sorted by name ignoring case.
///
/// The first call reads font files and can be slow, so make it on a background thread. The result
/// is cached: fonts installed while running appear after a restart. On Linux with fontconfig,
/// only the fonts it lists appear.
///
/// # Examples
///
/// ```
/// // Fill a font menu in the background.
/// std::thread::spawn(|| {
///     let names: Vec<String> =
///         cpui_render::installed_fonts().iter().map(|family| family.name.clone()).collect();
///     names.len()
/// });
/// ```
pub fn installed_fonts() -> &'static [FontFamily] {
    static FONTS: OnceLock<Vec<FontFamily>> = OnceLock::new();
    FONTS.get_or_init(|| sorted(list()))
}

/// Returns the family whose [`normalize`]d name equals that of `name`.
pub(crate) fn find_family(name: &str) -> Option<&'static FontFamily> {
    let target = normalize(name);
    if target.is_empty() {
        return None;
    }
    installed_fonts().iter().find(|family| normalize(&family.name) == target)
}

/// Sorts by name, keeping one of each normalized name.
fn sorted(mut families: Vec<FontFamily>) -> Vec<FontFamily> {
    families.sort_by_cached_key(|family| (family.name.to_lowercase(), family.name.clone()));
    families.dedup_by_key(|family| normalize(&family.name));
    families
}

/// Returns CoreText's families plus system fonts it omits but accepts by name, excluding
/// reserved names starting with `.`.
#[cfg(target_vendor = "apple")]
fn list() -> Vec<FontFamily> {
    use super::font_path::{apple_families, exact_font};

    apple_families()
        .into_iter()
        .chain(["SF Mono".to_owned(), "SF Pro".to_owned()])
        .filter(|name| !name.starts_with('.'))
        .filter_map(|name| {
            let file = exact_font(&name)?;
            let monospaced = file_is_monospace(&file);
            Some(FontFamily {
                name,
                monospaced,
                file,
            })
        })
        .collect()
}

/// Returns whether `file` is monospaced; `false` if unreadable.
#[cfg(target_vendor = "apple")]
fn file_is_monospace(file: &FontFile) -> bool {
    let Some(data) = load(&file.path) else {
        return false;
    };
    select(&data, file.postscript.as_deref(), file.index)
        .is_some_and(|selected| is_monospace(&selected.font))
}

/// Returns families from font files: those fontconfig lists (honoring its exclusions), else those
/// in the usual font directories.
#[cfg(not(target_vendor = "apple"))]
pub(super) fn list() -> Vec<FontFamily> {
    match super::fontconfig::files() {
        Some(paths) => scan(paths.iter()),
        None => scan(super::font_path::font_index().iter().map(|(_, path)| path)),
    }
}

/// Returns the families in `paths`, each with its face nearest regular. Skips non-fonts and fonts
/// without drawable glyphs.
#[cfg(any(not(target_vendor = "apple"), all(test, target_os = "macos")))]
fn scan<'a>(paths: impl Iterator<Item = &'a std::path::PathBuf>) -> Vec<FontFamily> {
    use std::collections::HashMap;

    let mut found: HashMap<String, (u32, FontFamily)> = HashMap::new();
    for path in paths {
        let is_font = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            ["ttf", "otf", "ttc", "otc"].iter().any(|known| e.eq_ignore_ascii_case(known))
        });
        if !is_font {
            continue;
        }
        let Some(data) = load(path) else {
            continue;
        };
        let count = swash::FontDataRef::new(&data).map_or(0, |d| d.len());
        for (index, font) in
            (0..count).filter_map(|i| FontRef::from_index(&data, i).map(|font| (i, font)))
        {
            let Some(name) = family_name(&font).filter(|n| !n.starts_with('.')) else {
                continue;
            };
            let postscript = super::font::postscript_name(&font);
            let index = (count > 1).then_some(index as u32);
            let usable = select(&data, postscript.as_deref(), index).is_some();
            if !usable {
                continue;
            }
            let distance = distance_from_regular(&font);
            let family = FontFamily {
                name: name.clone(),
                monospaced: is_monospace(&font),
                file: FontFile {
                    path: path.clone(),
                    postscript,
                    index,
                },
            };
            let key = normalize(&name);
            let closer = found.get(&key).is_none_or(|(best, _)| distance < *best);
            if closer {
                found.insert(key, (distance, family));
            }
        }
    }
    found.into_values().map(|(_, family)| family).collect()
}

/// Returns the family name, preferring the typographic one that groups all weights.
#[cfg(any(not(target_vendor = "apple"), all(test, target_os = "macos")))]
fn family_name(font: &FontRef) -> Option<String> {
    let strings = font.localized_strings();
    let name = strings
        .find_by_id(swash::StringId::TypographicFamily, None)
        .or_else(|| strings.find_by_id(swash::StringId::Family, None))?;
    let name: String = name.chars().collect();
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// Returns the distance from regular; italic outweighs any weight difference.
#[cfg(any(not(target_vendor = "apple"), all(test, target_os = "macos")))]
fn distance_from_regular(font: &FontRef) -> u32 {
    let (_, weight, style) = font.attributes().parts();
    let weight = u32::from(weight.0.abs_diff(Weight::NORMAL.0));
    match style {
        Style::Normal => weight,
        _ => weight + 1000,
    }
}

/// Returns whether the font is monospaced.
///
/// Monospaced CJK fonts often lack the flag, so narrow and wide letter advances are compared too.
fn is_monospace(font: &FontRef) -> bool {
    if font.metrics(&[]).is_monospace {
        return true;
    }
    let charmap = font.charmap();
    let glyphs = font.glyph_metrics(&[]);
    let [narrow, wide] = ['i', 'W'].map(|c| glyphs.advance_width(charmap.map(c)));
    charmap.map('i') != 0 && charmap.map('W') != 0 && narrow > 0.0 && narrow == wide
}

#[cfg(test)]
mod tests;
