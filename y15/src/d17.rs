use alloc::vec::Vec;
use common::{FromUnsigned, PartAnswer};
use itertools::Itertools;

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let containers: Vec<_> = input
        .split(|&c| c == b'\n')
        .map(u8::from_unsigned)
        .sorted_unstable()
        .collect();

    let mut max = 0;
    let mut comb_len_max = 0;
    for (idx, &val) in containers.iter().enumerate() {
        max += u16::from(val);

        if max > 150 {
            comb_len_max = idx;
            break;
        }
    }

    let mut a = 0;

    let mut min = usize::MAX;
    let mut b = 0;

    for comb_len in 1..=comb_len_max {
        let count = containers
            .iter()
            .combinations(comb_len)
            .filter(|items: &_| items.iter().map(|&&n| u16::from(n)).sum::<u16>() == 150)
            .count();

        a += count;

        if count > 0 && comb_len < min {
            min = comb_len;
            b = count;
        }
    }

    [a.into(), b.into()]
}
