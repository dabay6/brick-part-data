//! The checks of a whole build: the solid grids on real set models (CHK-7), whether each print sits
//! on the plain part it stands in as (CHK-13), the results a later build compares against (OUT-1b,
//! CHK-8), the run report (RUN-3), and the owner's review page and the sample it shows (CHK-9).

pub mod fits;
pub mod joints;
pub mod models;
pub mod overlap;
pub mod prints;
pub mod report;
pub mod results;
pub mod review;
pub mod sample;
