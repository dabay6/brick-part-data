//! The tables: the renames table, leading every renamed, aliased or fixed-color LDraw file to the part
//! it stands for, and the catalog table, from the catalog's part and color numbers to LDraw's (TBL-1
//! to TBL-5).

pub mod catalog;
pub mod renames;
