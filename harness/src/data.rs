use alloc::{boxed::Box, format};
use common::PartAnswer;
use core::fmt::{Display, Formatter, Result};
use derive_more::{Deref, From};
use itertools::Itertools;
use std::{fs, path::Path};

#[derive(Clone, Debug, Deref, Eq, From, Hash, PartialEq)]
pub struct Input(Box<[u8]>);

impl Input {
    #[must_use]
    pub fn load(data_dir: &str, day_num: usize) -> Self {
        let name = format!("{day_num:02}.txt");
        let path = Path::new(&data_dir).join("input").join(name);

        let mut read = fs::read(path).unwrap();
        if *read.last().unwrap() == b'\n' {
            read.pop();
        }
        Self(read.into_boxed_slice())
    }
}

#[derive(Clone, Debug, Deref, Eq, From, Hash, PartialEq)]
pub struct Answers([PartAnswer; 2]);

impl Answers {
    #[must_use]
    pub(crate) fn load_correct(data_dir: &str, day_num: usize) -> Self {
        Self(
            fs::read(
                Path::new(&data_dir)
                    .join("output")
                    .join(format!("{day_num:02}.txt")),
            )
            .unwrap()
            .split(|&c| c == b'\n')
            .map(PartAnswer::from)
            .next_array()
            .unwrap(),
        )
    }
}

impl Display for Answers {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "[{}, {}]", self.0[0], self.0[1])
    }
}
