//! Solid grids: each part's shape filled in as a grid of 1 LDU cubes, for the overlap check (OUT-5,
//! OUT-5a, OUT-2a), and whether two placed grids share a cube (CHK-6, CHK-7).

pub mod convert;
pub mod fill;
pub mod overlap;
