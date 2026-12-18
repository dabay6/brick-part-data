//! The tables: the renames table, leading every renamed, aliased or fixed-color LDraw file to the part
//! it stands for, the catalog table, from the catalog's part and color numbers to LDraw's (TBL-1 to
//! TBL-5), and where every name a design can use ends (NAM-1 to NAM-3).

pub mod catalog;
pub mod names;
pub mod renames;
