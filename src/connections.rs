//! Connection points: each part's points from the LDCad Shadow Library, gathered through every file
//! the part references, and those placed by hand where it has none, the points of tires, wheels, glass and
//! frames among them, checked against its shape, each ball point with the way it points out of the part, and
//! written apart from the shapes (OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, PNT-2, JNT-3).

pub mod by_hand;
pub mod check;
pub mod convert;
mod direction;
pub mod fits;
pub mod inherit;
pub mod meta;
pub mod tubes;
