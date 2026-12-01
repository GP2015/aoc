use common::PartAnswer;
use core::hint;

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let mut iter = input.iter().map(|&c| if c == b'(' { 1 } else { -1 });

    let mut floor: isize = 0;
    let mut pos = 0;

    loop {
        let step = floor.cast_unsigned() + 1;

        floor += iter.by_ref().take(step).sum::<isize>();
        pos += step;

        if floor < 0 {
            hint::cold_path();
            break;
        }
    }

    floor += iter.sum::<isize>();

    [floor.into(), pos.into()]
}
