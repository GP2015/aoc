use common::PartAnswer;
use core::{array, fmt::Display, iter, mem};
use derive_more::{Deref, DerefMut};
use itertools::Itertools;
use std::println;

const GRID_SIZE: usize = 6;

const NEIGHBOURS: [[i8; 2]; 8] = [
    [-1, -1],
    [-1, 0],
    [-1, 1],
    [0, -1],
    [0, 1],
    [1, -1],
    [1, 0],
    [1, 1],
];

#[derive(Clone, Copy, Debug, Deref, DerefMut, Eq, Hash, PartialEq)]
struct Grid([bool; GRID_SIZE * GRID_SIZE]);

impl Display for Grid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for i in 0..GRID_SIZE {
            for j in 0..GRID_SIZE {
                if self[i * GRID_SIZE + j] {
                    write!(f, "#")?;
                } else {
                    write!(f, ".")?;
                }
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

impl Grid {
    pub fn new(input: &[u8]) -> Self {
        let (chunks, rem) = input.as_chunks::<{ GRID_SIZE + 1 }>();

        Self(
            chunks
                .iter()
                .map(|raw| raw[0..GRID_SIZE].try_into().unwrap())
                .chain(iter::once(rem[0..GRID_SIZE].try_into().unwrap()))
                .flat_map(|chunk: &[_; GRID_SIZE]| chunk.iter().map(|&c| c == b'#'))
                .collect_array()
                .unwrap(),
        )
    }

    fn step(&mut self, buf: &mut [bool; GRID_SIZE * GRID_SIZE]) {
        *buf = array::from_fn(|idx| {
            let row = idx;

            let count = NEIGHBOURS
                .iter()
                .filter(|&&diff| {
                    if (0..GRID_SIZE * GRID_SIZE).contains(&neighbour_idx.cast_unsigned()) && () {}

                    (0..GRID_SIZE * GRID_SIZE).contains(&neighbour_idx.cast_unsigned())
                        && self[neighbour_idx.cast_unsigned()]
                })
                .count();

            count == 3 || (self[idx] && count == 2)
        });

        mem::swap(&mut self.0, buf);
    }
}

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let mut grid = Grid::new(input);
    println!("{grid}");
    let mut buf = [false; _];

    for _ in 0..4 {
        grid.step(&mut buf);
        println!("{grid}");
    }

    let a = grid.iter().filter(|&&b| b).count().into();

    [a, 0.into()]
}
