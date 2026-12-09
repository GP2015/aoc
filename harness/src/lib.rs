#![no_std]
#![allow(clippy::fallible_impl_from, clippy::missing_panics_doc)]
extern crate alloc;
extern crate std;

mod data;
mod summary;

use crate::data::Input;
use alloc::boxed::Box;
use common::PartAnswer;
use std::time::SystemTime;

pub use crate::{
    data::Answers,
    summary::{day::DaySummary, year::YearSummary},
};

pub type DayFn = fn(input: &[u8]) -> [PartAnswer; 2];

#[macro_export]
macro_rules! day_mods {
    ($($module:ident),+ $(,)?) => {
        $(pub mod $module;)+
    };
}

#[macro_export]
macro_rules! day_runs {
    ($($module:ident),+ $(,)?) => {
        [$($module::run),+]
    };
}

pub fn run_year(data_dir: &str, day_fns: &[DayFn]) -> YearSummary {
    day_fns
        .iter()
        .enumerate()
        .map(|(day_index, day_fn)| {
            let day = day_index + 1;
            let input = Input::load(data_dir, day);
            let timer = SystemTime::now();
            let output_raw = day_fn(&input);
            let time = timer.elapsed().unwrap();

            DaySummary {
                day,
                time,
                provided_answers: Answers::from(output_raw),
                correct_answers: Answers::load_correct(data_dir, day),
            }
        })
        .collect::<Box<_>>()
        .into()
}
