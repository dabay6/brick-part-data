//! Which files are converted: plain parts and plain assemblies, by their header (CNV-2).

use crate::ldraw::file::Header;

/// What kind of file a file in `parts/` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A plain part: type `Part`, converted.
    Plain,
    /// A plain assembly: type `Shortcut`, converted.
    Assembly,
    /// A printed part: its description contains "Pattern".
    Printed,
    /// A sticker: its description contains "Sticker".
    Sticker,
    /// A helper file: its description starts with `~`.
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
    /// The kind of a file, from its header: its whole `!LDRAW_ORG` type, then its description, case
    /// ignored for "Sticker" and "Pattern".
    #[must_use]
    pub fn of(header: &Header) -> Self {
        let description = header.description.as_str();
        let lower = description.to_lowercase();
        match header.file_type.as_str() {
            "Part" | "Shortcut" if description.starts_with("~Moved to") => Self::Redirect,
            "Part" | "Shortcut" if description.starts_with('~') => Self::Helper,
            "Part" | "Shortcut" if lower.contains("sticker") => Self::Sticker,
            "Part" | "Shortcut" if lower.contains("pattern") => Self::Printed,
            "Part" => Self::Plain,
            "Shortcut" => Self::Assembly,
            "Part Alias" | "Shortcut Alias" => Self::Alias,
            "Part Physical_Colour" | "Shortcut Physical_Colour" => Self::PhysicalColor,
            "Part Flexible_Section" => Self::FlexibleSection,
            _ => Self::Other,
        }
    }

    /// Whether files of this kind are converted: plain parts and plain assemblies.
    #[must_use]
    pub fn is_converted(self) -> bool {
        matches!(self, Self::Plain | Self::Assembly)
    }
}
