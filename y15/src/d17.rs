use alloc::boxed::Box;
use common::{FromUnsigned, PartAnswer};
use itertools::Itertools;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let mut containers: Box<_> = input
        .split(|&c| c == b'\n')
        .map(u8::from_unsigned)
        .collect();
    containers.sort_unstable();

    let mut max = 0;
    let mut comb_len_max = 0;
    for (idx, &val) in containers.iter().enumerate() {
        max += u16::from(val);

        if max > 150 {
            comb_len_max = idx;
            break;
        }
    }

    let get_count = |comb_len| {
        containers
            .iter()
            .combinations(comb_len)
            .filter(|items| items.iter().map(|&&n| u16::from(n)).sum::<u16>() == 150)
            .count()
    };

    let a = (1..=comb_len_max)
        .into_par_iter()
        .map(get_count)
        .sum::<usize>()
        .into();

    let b = (1..=comb_len_max)
        .find_map(|comb_len| {
            let count = get_count(comb_len);
            if count > 0 { Some(count) } else { None }
        })
        .unwrap()
        .into();

    [a, b]
}
