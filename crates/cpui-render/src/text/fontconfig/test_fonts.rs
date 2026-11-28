//! An isolated fontconfig environment for tests, with generated minimal fonts.
//!
//! The configuration is fixed at first initialization, so such tests rerun themselves in a child
//! process with `FONTCONFIG_FILE` set. The parent writes the files and reports the child's result.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

/// Temporary directory passed to the child.
const DIR_ENV: &str = "CPUI_TEST_FONTCONFIG_DIR";
/// The same for the configuration without fonts.
const EMPTY_ENV: &str = "CPUI_TEST_EMPTY_FONTCONFIG_DIR";

pub(crate) const DEFAULT: &str = "Cpui Default";
pub(crate) const TARGET: &str = "Cpui Target";
pub(crate) const STYLE: &str = "Cpui Style";
pub(crate) const ITALIC: &str = "Cpui Italic";
pub(crate) const LITERAL: &str = "Cpui Literal:Test,Back\\slash=A";
pub(crate) const OPTION: &str = "-Cpui Option";
/// Excluded by the configuration.
pub(crate) const EXCLUDED: &str = "Cpui Excluded";
/// Family of a `.ttc` collection with regular and bold faces.
pub(crate) const COLLECTION: &str = "Cpui Collection";

/// First of the `monospace` chain: this, [`CHAIN_REPEAT`], [`CHAIN_NEXT`].
pub(crate) const CHAIN_FIRST: &str = "Cpui Chain First";
/// Adds nothing to [`CHAIN_FIRST`], so fallback skips it.
pub(crate) const CHAIN_REPEAT: &str = "Cpui Chain Repeat";
/// Has [`CHAIN_SYMBOL`], which [`CHAIN_FIRST`] lacks.
pub(crate) const CHAIN_NEXT: &str = "Cpui Chain Next";
/// Only in [`CHAIN_NEXT`]; a private-use Nerd Font icon.
pub(crate) const CHAIN_SYMBOL: char = '\u{e62b}';

/// Alias whose target equals the fallback for unknown names.
pub(crate) const ALIAS: &str = "Cpui Alias";
/// Alias of another family.
pub(crate) const OTHER_ALIAS: &str = "Cpui Other Alias";
/// Alias of an uninstalled family; must not resolve to a fallback.
pub(crate) const MISSING_ALIAS: &str = "Cpui Missing Alias";
pub(crate) const MISSING_TARGET: &str = "Cpui Uninstalled Target";

/// An isolated environment; dropping it removes the directory.
pub(crate) struct Isolated {
    dir: PathBuf,
    /// Fallback the configuration gives unknown names.
    fallback: PathBuf,
}

impl Isolated {
    /// Returns the environment in the child. The parent sets it up, reruns the current test and
    /// returns `None`.
    ///
    /// [`STYLE`] is appended to every pattern, so unknown names fall back to its regular face.
    pub(crate) fn new() -> Option<Isolated> {
        let dir = isolated_dir(DIR_ENV, |dir| {
            let fonts = dir.join("fonts");
            std::fs::create_dir_all(&fonts).unwrap();
            std::fs::create_dir_all(dir.join("cache")).unwrap();
            write_fonts(&fonts);
            let config = dir.join("fonts.conf");
            write_config(
                &config,
                dir,
                &[
                    (ALIAS, STYLE),
                    (OTHER_ALIAS, DEFAULT),
                    (MISSING_ALIAS, MISSING_TARGET),
                ],
            )
            .unwrap();
            config
        })?;
        let fallback = dir.join("fonts").join(file_name(STYLE, "Regular"));
        Some(Isolated { dir, fallback })
    }

    pub(crate) fn alias(&self) -> &'static str {
        STYLE
    }

    pub(crate) fn other_alias(&self) -> &'static str {
        DEFAULT
    }

    pub(crate) fn fallback(&self) -> &Path {
        &self.fallback
    }

    pub(crate) fn regular(&self, family: &str) -> PathBuf {
        if family == COLLECTION {
            self.dir.join("fonts").join("collection.ttc")
        } else {
            self.dir.join("fonts").join(file_name(family, "Regular"))
        }
    }

    pub(crate) fn bold(&self, family: &str) -> PathBuf {
        self.dir.join("fonts").join(file_name(family, "Bold"))
    }

    pub(crate) fn italic(&self, family: &str) -> PathBuf {
        self.dir.join("fonts").join(file_name(family, "Italic"))
    }

    pub(crate) fn excluded(&self) -> PathBuf {
        self.dir.join("fonts").join("excluded").join(file_name(EXCLUDED, "Regular"))
    }
}

impl Drop for Isolated {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// An isolated configuration without fonts, so fontconfig returns an empty set.
pub(crate) struct EmptyConfig;

impl EmptyConfig {
    /// Returns the marker in the child; `None` in the parent, as [`Isolated::new`].
    pub(crate) fn new() -> Option<EmptyConfig> {
        isolated_dir(EMPTY_ENV, |dir| {
            std::fs::create_dir_all(dir.join("fonts")).unwrap();
            std::fs::create_dir_all(dir.join("cache")).unwrap();
            let config = dir.join("fonts.conf");
            write_empty_config(&config, dir).unwrap();
            config
        })?;
        Some(EmptyConfig)
    }
}

/// Returns the directory in the child. The parent prepares it, reruns the test and returns
/// `None`; also `None` without libfontconfig.
fn isolated_dir(dir_env: &str, setup: impl FnOnce(&Path) -> PathBuf) -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(dir_env) {
        return Some(PathBuf::from(dir));
    }
    // Only the parent needs this check.
    if !super::available() {
        return None;
    }

    let dir = temp_dir();
    let config = setup(&dir);
    // The test thread is named after the test's full path.
    let test = std::thread::current().name().expect("the test thread has a name").to_owned();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &test, "--quiet"])
        .env(dir_env, &dir)
        .env("FONTCONFIG_FILE", &config)
        .status()
        .expect("spawn the isolated fontconfig test process");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(status.success(), "isolated fontconfig test failed: {test}");
    None
}

/// Returns a fresh temporary directory path, removing leftovers.
fn temp_dir() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cpui-fontconfig-{}-{id}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn write_fonts(fonts: &Path) {
    for (family, subfamily, weight, italic) in [
        (DEFAULT, "Regular", 400, false),
        (TARGET, "Regular", 400, false),
        (TARGET, "Bold", 700, false),
        (STYLE, "Regular", 400, false),
        (ITALIC, "Regular", 400, false),
        (ITALIC, "Italic", 400, true),
        (LITERAL, "Regular", 400, false),
        (OPTION, "Regular", 400, false),
    ] {
        std::fs::write(
            fonts.join(file_name(family, subfamily)),
            font(family, subfamily, weight, italic),
        )
        .unwrap();
    }
    for (family, chars) in [
        (CHAIN_FIRST, &['a', 'b'][..]),
        (CHAIN_REPEAT, &['a'][..]),
        (CHAIN_NEXT, &['a', CHAIN_SYMBOL][..]),
    ] {
        std::fs::write(
            fonts.join(file_name(family, "Regular")),
            font_covering(family, "Regular", 400, false, chars),
        )
        .unwrap();
    }
    let excluded = fonts.join("excluded");
    std::fs::create_dir_all(&excluded).unwrap();
    std::fs::write(
        excluded.join(file_name(EXCLUDED, "Regular")),
        font(EXCLUDED, "Regular", 400, false),
    )
    .unwrap();
    std::fs::write(
        fonts.join("collection.ttc"),
        collection(&[
            (COLLECTION, "Regular", 400, false),
            (COLLECTION, "Bold", 700, false),
        ]),
    )
    .unwrap();
}

fn write_config(path: &Path, dir: &Path, aliases: &[(&str, &str)]) -> std::io::Result<()> {
    let fonts = xml(&dir.join("fonts").display().to_string());
    let cache = xml(&dir.join("cache").display().to_string());
    let excluded = xml(&dir.join("fonts/excluded/*").display().to_string());
    let mut rules = String::new();
    for (name, target) in aliases {
        rules.push_str(&format!(
            r#"  <alias binding="same">
    <family>{}</family>
    <prefer><family>{}</family></prefer>
  </alias>
"#,
            xml(name),
            xml(target)
        ));
    }
    // A common user setup: `monospace` lists fonts, later ones filling gaps.
    rules.push_str(&format!(
        r#"  <alias>
    <family>monospace</family>
    <prefer><family>{}</family><family>{}</family><family>{}</family></prefer>
  </alias>
"#,
        xml(CHAIN_FIRST),
        xml(CHAIN_REPEAT),
        xml(CHAIN_NEXT)
    ));
    // Real configurations append generic fallbacks, which aliases must be told apart from.
    let fallback = xml(STYLE);
    std::fs::write(
        path,
        format!(
            r#"<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig>
  <dir>{fonts}</dir>
  <cachedir>{cache}</cachedir>
  <selectfont>
    <rejectfont><glob>{excluded}</glob></rejectfont>
  </selectfont>
{rules}  <match target="pattern">
    <edit name="family" mode="append" binding="weak"><string>{fallback}</string></edit>
  </match>
</fontconfig>
"#
        ),
    )
}

/// Writes a configuration without font directories: `FcFontList` returns an empty set.
fn write_empty_config(path: &Path, dir: &Path) -> std::io::Result<()> {
    let fonts = xml(&dir.join("fonts").display().to_string());
    let cache = xml(&dir.join("cache").display().to_string());
    std::fs::write(
        path,
        format!(
            r#"<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig>
  <dir>{fonts}</dir>
  <cachedir>{cache}</cachedir>
</fontconfig>
"#
        ),
    )
}

fn xml(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn file_name(family: &str, subfamily: &str) -> String {
    let family: String = family
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("{family}-{subfamily}.ttf")
}

/// Writes a minimal regular font to `path`.
pub(crate) fn write_font(path: &Path, family: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, font(family, "Regular", 400, false)).unwrap();
}

/// Returns a minimal TrueType font without characters.
fn font(family: &str, subfamily: &str, weight: u16, italic: bool) -> Vec<u8> {
    font_covering(family, subfamily, weight, italic, &[])
}

/// Like [`font`], mapping each of `chars` to a blank glyph.
fn font_covering(
    family: &str,
    subfamily: &str,
    weight: u16,
    italic: bool,
    chars: &[char],
) -> Vec<u8> {
    let bold = weight >= 600;
    // `.notdef`, then one glyph per character.
    let glyphs = chars.len() as u16 + 1;
    let mut tables: Vec<(&[u8; 4], Vec<u8>)> = vec![
        (b"OS/2", os2(weight, bold, italic)),
        (b"cmap", cmap(chars)),
        (b"glyf", Vec::new()),
        (b"head", head(bold, italic)),
        (b"hhea", hhea(glyphs)),
        (b"hmtx", hmtx(glyphs)),
        (b"loca", loca(glyphs)),
        (b"maxp", maxp(glyphs)),
        (b"name", name(family, subfamily)),
        (b"post", post()),
    ];
    tables.sort_by_key(|(tag, _)| *tag);

    let count = tables.len() as u16;
    let mut power = 1u16;
    while power * 2 <= count {
        power *= 2;
    }
    let mut out = Vec::new();
    be32(&mut out, 0x0001_0000);
    be16(&mut out, count);
    be16(&mut out, power * 16);
    be16(&mut out, power.trailing_zeros() as u16);
    be16(&mut out, count * 16 - power * 16);

    let mut offset = 12 + 16 * u32::from(count);
    let mut body = Vec::new();
    for (tag, data) in &tables {
        out.extend_from_slice(*tag);
        be32(&mut out, checksum(data));
        be32(&mut out, offset);
        be32(&mut out, data.len() as u32);
        body.extend_from_slice(data);
        let padded = (data.len() + 3) & !3;
        body.resize(body.len() + padded - data.len(), 0);
        offset += padded as u32;
    }
    out.extend_from_slice(&body);
    out
}

/// Returns a minimal TrueType collection.
pub(crate) fn collection(faces: &[(&str, &str, u16, bool)]) -> Vec<u8> {
    let mut fonts: Vec<Vec<u8>> = faces
        .iter()
        .map(|(family, subfamily, weight, italic)| font(family, subfamily, *weight, *italic))
        .collect();
    let header = 12 + 4 * fonts.len() as u32;
    let mut offsets = Vec::new();
    let mut start = header;
    for font in &fonts {
        offsets.push(start);
        start += font.len() as u32;
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"ttcf");
    be32(&mut out, 0x0001_0000);
    be32(&mut out, fonts.len() as u32);
    for offset in &offsets {
        be32(&mut out, *offset);
    }
    for (font, start) in fonts.iter_mut().zip(offsets) {
        // Table offsets in a collection are from the start of the file.
        let count = u16::from_be_bytes([font[4], font[5]]) as usize;
        for index in 0..count {
            let at = 12 + 16 * index + 8;
            let offset = u32::from_be_bytes(font[at..at + 4].try_into().unwrap());
            font[at..at + 4].copy_from_slice(&(start + offset).to_be_bytes());
        }
        out.extend_from_slice(font);
    }
    out
}

/// Sums big-endian 4-byte words, zero-padding the tail.
fn checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    for chunk in data.chunks(4) {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum = sum.wrapping_add(u32::from_be_bytes(word));
    }
    sum
}

fn be16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn be32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes());
}

/// `head` table. Style only sets `macStyle`; fontconfig mainly reads `OS/2`.
fn head(bold: bool, italic: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(54);
    be32(&mut out, 0x0001_0000);
    be32(&mut out, 0x0001_0000);
    be32(&mut out, 0);
    be32(&mut out, 0x5F0F_3CF5);
    be16(&mut out, 0x0003);
    be16(&mut out, 1000);
    out.extend_from_slice(&[0; 16]);
    for value in [0i16, 0, 1000, 1000] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, u16::from(bold) | u16::from(italic) << 1);
    be16(&mut out, 8);
    be16(&mut out, 2);
    be16(&mut out, 0);
    be16(&mut out, 0);
    assert_eq!(out.len(), 54);
    out
}

fn hhea(glyphs: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(36);
    be32(&mut out, 0x0001_0000);
    for value in [800i16, -200, 0] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, 500);
    for value in [0i16, 0, 500] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, 1);
    be16(&mut out, 0);
    be16(&mut out, 0);
    out.extend_from_slice(&[0; 8]);
    be16(&mut out, 0);
    be16(&mut out, glyphs);
    assert_eq!(out.len(), 36);
    out
}

fn maxp(glyphs: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(32);
    be32(&mut out, 0x0001_0000);
    be16(&mut out, glyphs);
    out.extend_from_slice(&[0; 26]);
    assert_eq!(out.len(), 32);
    out
}

fn hmtx(glyphs: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 * usize::from(glyphs));
    for _ in 0..glyphs {
        be16(&mut out, 500);
        be16(&mut out, 0);
    }
    out
}

/// `loca` table (short format) for empty glyphs.
fn loca(glyphs: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 * usize::from(glyphs) + 2);
    for _ in 0..=glyphs {
        be16(&mut out, 0);
    }
    out
}

/// `cmap` table: one format 4 Windows BMP subtable mapping `chars` to glyphs 1 onward.
fn cmap(chars: &[char]) -> Vec<u8> {
    let mut chars: Vec<u16> = chars.iter().map(|&c| c as u16).collect();
    chars.sort_unstable();
    // One segment per character, then the required 0xFFFF segment.
    let segments = chars.len() as u16 + 1;
    let search = 2 * (1u16 << (15 - segments.leading_zeros()));
    let mut table = Vec::new();
    be16(&mut table, 4);
    be16(&mut table, 16 + 8 * segments);
    be16(&mut table, 0);
    be16(&mut table, 2 * segments);
    be16(&mut table, search);
    be16(&mut table, (search / 2).trailing_zeros() as u16);
    be16(&mut table, 2 * segments - search);
    for &c in &chars {
        be16(&mut table, c);
    }
    be16(&mut table, 0xFFFF);
    be16(&mut table, 0);
    for &c in &chars {
        be16(&mut table, c);
    }
    be16(&mut table, 0xFFFF);
    for (glyph, &c) in (1u16..).zip(&chars) {
        be16(&mut table, glyph.wrapping_sub(c));
    }
    be16(&mut table, 1);
    for _ in 0..segments {
        be16(&mut table, 0);
    }

    let mut out = Vec::with_capacity(12 + table.len());
    be16(&mut out, 0);
    be16(&mut out, 1);
    be16(&mut out, 3);
    be16(&mut out, 1);
    be32(&mut out, 12);
    out.extend_from_slice(&table);
    out
}

/// `name` table with Windows Unicode records.
fn name(family: &str, subfamily: &str) -> Vec<u8> {
    let full = format!("{family} {subfamily}");
    let postscript: String = family.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let postscript = format!("{postscript}-{subfamily}");
    let entries = [
        (1u16, family),
        (2, subfamily),
        (4, &full),
        (6, &postscript),
        (16, family),
        (17, subfamily),
    ];

    let mut records = Vec::new();
    let mut storage = Vec::new();
    let mut offset = 0u16;
    for (id, value) in entries {
        let mut bytes = Vec::new();
        for unit in value.encode_utf16() {
            be16(&mut bytes, unit);
        }
        be16(&mut records, 3);
        be16(&mut records, 1);
        be16(&mut records, 0x0409);
        be16(&mut records, id);
        be16(&mut records, bytes.len() as u16);
        be16(&mut records, offset);
        offset += bytes.len() as u16;
        storage.extend_from_slice(&bytes);
    }

    let mut out = Vec::new();
    be16(&mut out, 0);
    be16(&mut out, entries.len() as u16);
    be16(&mut out, 6 + 12 * entries.len() as u16);
    out.extend_from_slice(&records);
    out.extend_from_slice(&storage);
    out
}

/// `OS/2` table, where fontconfig reads weight and slant.
fn os2(weight: u16, bold: bool, italic: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(96);
    be16(&mut out, 4);
    be16(&mut out, 500);
    be16(&mut out, weight);
    be16(&mut out, 5);
    be16(&mut out, 0);
    for value in [650i16, 600, 0, 75] {
        be16(&mut out, value as u16);
    }
    for value in [650i16, 600, 0, 350] {
        be16(&mut out, value as u16);
    }
    for value in [50i16, 250] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, 0);
    out.extend_from_slice(&[0; 10]);
    out.extend_from_slice(&[0; 16]);
    out.extend_from_slice(b"CPUI");
    let mut selection = if bold { 0x20 } else { 0 };
    if italic {
        selection |= 0x01;
    }
    if !bold && !italic {
        selection |= 0x40;
    }
    be16(&mut out, selection);
    be16(&mut out, 0xFFFF);
    be16(&mut out, 0);
    for value in [800i16, -200, 0] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, 800);
    be16(&mut out, 200);
    be32(&mut out, 1);
    be32(&mut out, 0);
    be16(&mut out, 500);
    be16(&mut out, 700);
    be16(&mut out, 0);
    be16(&mut out, 32);
    be16(&mut out, 1);
    assert_eq!(out.len(), 96);
    out
}

/// `post` table, version 3 (no glyph names).
fn post() -> Vec<u8> {
    let mut out = Vec::with_capacity(32);
    be32(&mut out, 0x0003_0000);
    be32(&mut out, 0);
    be16(&mut out, (-100i16) as u16);
    be16(&mut out, 50);
    be32(&mut out, 0);
    for _ in 0..4 {
        be32(&mut out, 0);
    }
    assert_eq!(out.len(), 32);
    out
}
