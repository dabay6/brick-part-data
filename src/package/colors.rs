//! The color table: every color LDraw's `LDConfig.ldr` defines, by its number, with its name, its
//! color, its edge color, its alpha and its finish, so a reader can draw the shapes without the LDraw
//! library (OUT-6).

use std::fs;
use std::path::Path;
use std::str::FromStr;

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::ldraw::file::Color;
use crate::package::find;

/// The file in the LDraw library's folder that defines its colors.
pub const CONFIG_FILE: &str = "LDConfig.ldr";
/// The color table, inside the output folder.
pub const COLORS_FILE: &str = "colors.json";
/// The finishes a color definition names by one word.
const FINISHES: [&str; 5] = ["CHROME", "PEARLESCENT", "RUBBER", "MATTE_METALLIC", "METAL"];

/// One LDraw color.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LdrawColor {
    /// Its number, as the shapes name it.
    pub code: Color,
    /// Its name, such as `Bright_Green`.
    pub name: String,
    /// Its color, `#RRGGBB`.
    pub value: String,
    /// The color of its edge lines, `#RRGGBB`.
    pub edge: String,
    /// How opaque it is, from 0 to 255; 255 unless the definition says otherwise.
    pub alpha: u8,
    /// How much light it gives off, from 0 to 255, when the definition says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luminance: Option<u8>,
    /// Its finish: `solid`, or the finish the definition names in lower case, such as `chrome`,
    /// `metal`, `rubber` or a material such as `glitter`.
    pub finish: String,
}

/// Reads every color from the `LDConfig.ldr` in the LDraw library's folder, `root`.
///
/// # Errors
///
/// Fails when the file is missing or cannot be read, or as [`parse`] does.
pub fn read(root: &Path) -> Result<Vec<LdrawColor>> {
    let path = find(root, CONFIG_FILE)?;
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    parse(&String::from_utf8_lossy(&bytes))
}

/// Every color the `!COLOUR` lines of an `LDConfig.ldr` define, sorted by number.
///
/// # Errors
///
/// Fails when a definition lacks its number, color or edge color, holds a word it should not or a
/// value that does not read, naming the line; or when two define the same number.
pub fn parse(text: &str) -> Result<Vec<LdrawColor>> {
    let mut colors = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let mut words = line.split_whitespace();
        if words.next() == Some("0") && words.next() == Some("!COLOUR") {
            colors.push(definition(words).with_context(|| format!("line {} of {CONFIG_FILE}", number + 1))?);
        }
    }
    colors.sort_by_key(|color: &LdrawColor| color.code);
    if let Some(pair) = colors.windows(2).find(|pair| pair[0].code == pair[1].code) {
        bail!("{CONFIG_FILE} defines color {} twice", pair[0].code);
    }
    Ok(colors)
}

/// Writes the color table as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(colors: &[LdrawColor], out: &Path) -> Result<()> {
    let path = out.join(COLORS_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "colors": colors }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// One color from the words of its line after `!COLOUR`. A material's own words, after `MATERIAL`
/// and its kind, are not read: its kind is the finish.
fn definition<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<LdrawColor> {
    let name = words.next().context("it names no color")?.to_owned();
    let (mut code, mut value, mut edge, mut luminance) = (None, None, None, None);
    let mut alpha = u8::MAX;
    let mut finish = "solid".to_owned();
    while let Some(word) = words.next() {
        match word {
            "CODE" => code = Some(number(after(&mut words, word)?)?),
            "VALUE" => value = Some(hex(after(&mut words, word)?)?),
            "EDGE" => edge = Some(hex(after(&mut words, word)?)?),
            "ALPHA" => alpha = number(after(&mut words, word)?)?,
            "LUMINANCE" => luminance = Some(number(after(&mut words, word)?)?),
            "MATERIAL" => {
                finish = after(&mut words, word)?.to_lowercase();
                break;
            }
            _ if FINISHES.contains(&word) => finish = word.to_lowercase(),
            _ => bail!("`{word}` is not a word of a color definition"),
        }
    }
    Ok(LdrawColor {
        code: code.context("it has no CODE")?,
        name,
        value: value.context("it has no VALUE")?,
        edge: edge.context("it has no EDGE")?,
        alpha,
        luminance,
        finish,
    })
}

fn after<'a>(words: &mut impl Iterator<Item = &'a str>, word: &str) -> Result<&'a str> {
    words.next().with_context(|| format!("{word} has no value"))
}

fn number<T: FromStr>(text: &str) -> Result<T> {
    text.parse()
        .ok()
        .with_context(|| format!("`{text}` is not a number in range"))
}

/// A color written `#RRGGBB`, in upper case.
fn hex(text: &str) -> Result<String> {
    match text.strip_prefix('#') {
        Some(digits) if digits.len() == 6 && digits.chars().all(|digit| digit.is_ascii_hexdigit()) => {
            Ok(text.to_uppercase())
        }
        _ => bail!("`{text}` is not a color written #RRGGBB"),
    }
}
