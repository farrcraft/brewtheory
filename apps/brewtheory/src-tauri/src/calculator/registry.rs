//! The calculators the app offers.

use super::{Calculator, Group};

/// Every calculator, in the order of the home screen.
#[derive(Debug, Clone)]
pub struct Registry {
    calculators: Vec<&'static Calculator>,
}

impl Registry {
    /// Collects `calculators` and sorts them by group. Within a group they keep their order.
    #[must_use]
    pub fn new(mut calculators: Vec<&'static Calculator>) -> Self {
        calculators.sort_by_key(|calculator| calculator.group);
        Self { calculators }
    }

    /// Every calculator, group by group. A group without any doesn't appear.
    pub fn calculators(&self) -> impl Iterator<Item = &'static Calculator> + '_ {
        self.calculators.iter().copied()
    }

    /// The groups that have calculators, each with its own (SPEC-0002 R-1).
    pub fn groups(&self) -> impl Iterator<Item = (Group, &[&'static Calculator])> {
        self.calculators
            .chunk_by(|a, b| a.group == b.group)
            .filter_map(|group| group.first().map(|first| (first.group, group)))
    }

    /// The calculator with this id.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&'static Calculator> {
        self.calculators().find(|calculator| calculator.id == id)
    }
}
