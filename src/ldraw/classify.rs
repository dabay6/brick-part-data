//! What kind each file in `parts/` is, by its header: plain parts and plain assemblies, which are
//! always converted, and prints, stickers, helper files and renames, which are converted only when
//! NAM-2a selects them (CNV-2, KND-2, KND-2a); whether a file is obsolete (KND-1); and a print's plain
//! name (KND-3).

use crate::ldraw::file::Header;

/// What kind of file a file in `parts/` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A plain part: type `Part`.
    Plain,
    /// A plain assembly: type `Shortcut`.
    Assembly,
    /// A printed part: its description says "pattern" (KND-2a).
    Printed,
    /// A sticker: its description says "sticker" (KND-2a).
    Sticker,
    /// A helper file: its description starts with `~`, and it is no redirect, sticker or print.
    Helper,
    /// A redirect: its description starts with `~Moved to`.
    Redirect,
    /// `Part Alias` or `Shortcut Alias`: the same part under a second number.
    Alias,
    /// `Part Physical_Colour` or `Shortcut Physical_Colour`: a part fixed in one color.
    PhysicalColor,
    /// `Part Flexible_Section`: a piece of a bendable part.
    FlexibleSection,
    /// Any other type, or none.
    Other,
}

impl Kind {
    /// The kind of a file, from its header: its whole `!LDRAW_ORG` type, then, for a `Part` or a
    /// `Shortcut`, its description, in this order: a redirect, a sticker, a print, a helper file, else
    /// a plain part or assembly by its type (KND-2).
    #[must_use]
    pub fn of(header: &Header) -> Self {
        let description = header.description.as_str();
        match header.file_type.as_str() {
            "Part" | "Shortcut" if description.starts_with("~Moved to") => Self::Redirect,
            "Part" | "Shortcut" if says(description, "sticker") => Self::Sticker,
            "Part" | "Shortcut" if says(description, "pattern") => Self::Printed,
            "Part" | "Shortcut" if description.starts_with('~') => Self::Helper,
            "Part" => Self::Plain,
            "Shortcut" => Self::Assembly,
            "Part Alias" | "Shortcut Alias" => Self::Alias,
            "Part Physical_Colour" | "Shortcut Physical_Colour" => Self::PhysicalColor,
            "Part Flexible_Section" => Self::FlexibleSection,
            _ => Self::Other,
        }
    }

    /// Whether files of this kind are always converted: plain parts and plain assemblies. A file of
    /// any other kind is converted only when NAM-2a selects it.
    #[must_use]
    pub fn is_converted(self) -> bool {
        matches!(self, Self::Plain | Self::Assembly)
    }
}

/// Whether `description` says `word`, case ignored, anywhere but right after "without " or "no ",
/// where "no" starts a word (KND-2a). "Patterned" says "pattern"; "without Pattern" does not;
/// "Piano Pattern" does.
fn says(description: &str, word: &str) -> bool {
    let lower = description.to_lowercase();
    lower.match_indices(word).any(|(at, _)| {
        let before = &lower[..at];
        !["without ", "no "].into_iter().any(|negation| {
            before
                .strip_suffix(negation)
                .is_some_and(|rest| !rest.chars().next_back().is_some_and(char::is_alphanumeric))
        })
    })
}

/// Whether a description marks its file obsolete: it contains "(Obsolete)", case ignored (KND-1).
#[must_use]
pub fn is_obsolete(description: &str) -> bool {
    description.to_lowercase().contains("(obsolete)")
}

/// The plain name of a part name that carries a print code: the name with its print code removed
/// and any assembly suffix kept, such as `3001` for `3001p01` and `u9496c01` for `u9496p01c01`; none
/// when the name carries no print code (KND-3). A print code is `p` and 2 to 4 letters or digits at
/// the end of the name, or right before an assembly suffix, `c` and two digits; where several `p`s
/// could start one, the last does.
#[must_use]
pub fn plain_name(name: &str) -> Option<String> {
    if !name.is_ascii() {
        return None;
    }
    let with_suffix = name
        .len()
        .checked_sub(3)
        .map(|at| name.split_at(at))
        .filter(|(_, suffix)| {
            suffix
                .strip_prefix('c')
                .is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))
        })
        .and_then(|(stem, suffix)| without_print_code(stem).map(|plain| format!("{plain}{suffix}")));
    with_suffix.or_else(|| without_print_code(name).map(str::to_owned))
}

/// `stem` without the print code that ends it, when one does and something is left.
fn without_print_code(stem: &str) -> Option<&str> {
    (3..=5)
        .filter_map(|length| stem.len().checked_sub(length))
        .find_map(|at| {
            let (plain, code) = stem.split_at(at);
            let rest = code.strip_prefix('p')?;
            (!plain.is_empty() && rest.bytes().all(|byte| byte.is_ascii_alphanumeric())).then_some(plain)
        })
}
