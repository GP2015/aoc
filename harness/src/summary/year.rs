use crate::summary::day::DaySummary;
use alloc::boxed::Box;
use core::{
    fmt::{self, Display, Formatter},
    time::Duration,
};
use derive_more::{Deref, DerefMut, From};

#[derive(Clone, Debug, Deref, DerefMut, Eq, From, Hash, PartialEq)]
pub struct YearSummary(pub Box<[DaySummary]>);

impl YearSummary {
    #[must_use]
    pub fn total_time(&self) -> Duration {
        self.iter().map(|d| d.time).sum()
    }
}

impl Display for YearSummary {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for day in self.iter() {
            writeln!(f, "{day}")?;
        }

        write!(f, "Total - {:?}", self.total_time())
    }
}
