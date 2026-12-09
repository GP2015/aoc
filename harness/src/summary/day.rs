use crate::data::Answers;
use core::{
    fmt::{self, Display, Formatter},
    time::Duration,
};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DaySummary {
    pub day: usize,
    pub time: Duration,
    pub provided_answers: Answers,
    pub correct_answers: Answers,
}

impl DaySummary {
    #[must_use]
    pub fn is_correct(&self) -> bool {
        self.provided_answers == self.correct_answers
    }
}

impl Display for DaySummary {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.is_correct() {
            write!(
                f,
                "Day {} - {:?} - {}",
                self.day, self.time, self.correct_answers
            )
        } else {
            write!(
                f,
                "Incorrect answer for Day {}! Expected {}, received {}",
                self.day, self.correct_answers, self.provided_answers
            )
        }
    }
}
