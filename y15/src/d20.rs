use common::{FromUnsigned, PartAnswer};
use rayon::iter::{IndexedParallelIterator, IntoParallelIterator, ParallelIterator};

fn part_a(num: u32) -> PartAnswer {
    let lower_bound = (num / 10).isqrt();
    let upper_bound = num.div_ceil(10);

    (lower_bound..upper_bound + 1)
        .into_par_iter()
        .by_exponential_blocks()
        .find_first(|&n| {
            let total: u32 = (1..=n.isqrt())
                .filter(|&factor| n.is_multiple_of(factor))
                .map(|factor| {
                    let other = n / factor;

                    if factor == other {
                        factor
                    } else {
                        factor + other
                    }
                })
                .sum();

            total >= upper_bound
        })
        .unwrap()
        .into()
}

fn part_b(num: u32) -> PartAnswer {
    let lower_bound = (num / 11).isqrt();
    let upper_bound = num.div_ceil(11);

    (lower_bound..upper_bound + 1)
        .into_par_iter()
        .by_exponential_blocks()
        .find_first(|&n| {
            let total: u32 = (1..=n.isqrt().min(50))
                .filter(|&factor| n.is_multiple_of(factor))
                .map(|factor| {
                    let other = n / factor;

                    if other > 50 {
                        other
                    } else if factor == other {
                        factor
                    } else {
                        factor + other
                    }
                })
                .sum();

            total >= upper_bound
        })
        .unwrap()
        .into()
}

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let num = u32::from_unsigned(input);
    [part_a(num), part_b(num)]
}
