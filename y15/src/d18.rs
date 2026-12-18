use alloc::vec::Vec;
use common::PartAnswer;
use core::{array, iter, mem};
use derive_more::{Deref, DerefMut};
use itertools::Itertools;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

const GRID_SIZE: usize = 100;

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

    pub fn step(&mut self, buf: &mut [bool; GRID_SIZE * GRID_SIZE]) {
        *buf = (0..GRID_SIZE * GRID_SIZE)
            .into_par_iter()
            .map(|idx| {
                let pos = [idx / GRID_SIZE, idx % GRID_SIZE];

                let count = NEIGHBOURS
                    .iter()
                    .filter(|&diff| {
                        let n_pos: [_; 2] = array::from_fn(|i| {
                            (pos[i].cast_signed() + isize::from(diff[i])).cast_unsigned()
                        });

                        n_pos.iter().all(|p| (0..GRID_SIZE).contains(p))
                            && self[n_pos[0] * GRID_SIZE + n_pos[1]]
                    })
                    .count();

                count == 3 || (self[idx] && count == 2)
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();

        mem::swap(&mut self.0, buf);
    }

    pub fn stick_corners(&mut self) {
        self[0] = true;
        self[GRID_SIZE - 1] = true;
        self[GRID_SIZE * (GRID_SIZE - 1)] = true;
        self[GRID_SIZE * GRID_SIZE - 1] = true;
    }

    pub fn light_count(&self) -> usize {
        self.iter().filter(|&&b| b).count()
    }
}

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let [mut grid_a, mut grid_b] = array::from_fn(|_| Grid::new(input));
    let mut buf = [false; _];

    grid_b.stick_corners();

    for _ in 0..100 {
        for grid in [&mut grid_a, &mut grid_b] {
            grid.step(&mut buf);
        }
        grid_b.stick_corners();
    }

    [&grid_a, &grid_b].map(|g| g.light_count().into())
}
