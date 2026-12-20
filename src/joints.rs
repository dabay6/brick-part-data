//! Joints: which finger points of two parts make a hinge and which ball points a ball joint, and where each
//! stops, worked out by turning one part about the hinge's line, or tilting it about the ball's center, until
//! the two meet (JNT-1, JNT-2, JNT-4, JNT-5, STP-1 to STP-8), and what is set by hand about them (FIX-1 to
//! FIX-4).

pub mod ball;
pub mod by_hand;
pub mod convert;
pub mod half;
pub mod hinge;
mod meet;
pub mod pairs;
pub mod row;
pub mod tilts;
