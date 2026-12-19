//! Connection points: each part's points from the LDCad Shadow Library, gathered through every file
//! the part references, and those placed by hand where it has none, checked against its shape and
//! written apart from the shapes (OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, PNT-2).

pub mod by_hand;
pub mod check;
pub mod convert;
pub mod inherit;
pub mod meta;
