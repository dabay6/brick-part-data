//! The LDraw parts library: finding its files, reading them, telling which parts are converted, and
//! resolving a part into the triangles and lines it draws (CNV-2 to CNV-5, LIC-2a).

pub mod classify;
pub mod file;
pub mod library;
pub mod resolve;
