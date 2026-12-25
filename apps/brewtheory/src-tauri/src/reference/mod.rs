//! Two calculators for testing the shell (SPEC-0002 § Acceptance criteria; PLAN-0004 § Reference calculators). They aren't
//! brewing tools, and release builds don't contain them.

mod gravity;
mod temperature;

use crate::calculator::Calculator;

/// The feature's calculators.
pub const CALCULATORS: &[&Calculator] = &[&temperature::CALCULATOR, &gravity::CALCULATOR];
