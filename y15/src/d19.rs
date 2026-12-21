use alloc::{boxed::Box, vec::Vec};
use common::PartAnswer;
use core::cmp::Reverse;
use derive_more::{Deref, DerefMut};
use itertools::Itertools;
use rustc_hash::FxHashSet;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Atom {
    Single(u8),
    Double([u8; 2]),
}

impl From<&[u8]> for Atom {
    fn from(value: &[u8]) -> Self {
        if value.len() == 1 {
            Self::Single(value[0])
        } else {
            Self::Double(value[0..2].try_into().unwrap())
        }
    }
}

#[derive(Clone, Debug, Deref, DerefMut, Eq, Hash, PartialEq)]
struct Molecule(Box<[Atom]>);

impl From<&[u8]> for Molecule {
    fn from(raw: &[u8]) -> Self {
        let mut mol = Vec::new();

        let mut idx = 0;

        while idx < raw.len() {
            let c0 = raw[idx];

            if let Some(&c1) = raw.get(idx + 1)
                && c1.is_ascii_lowercase()
            {
                mol.push(Atom::Double([c0, c1]));
                idx += 2;
            } else {
                mol.push(Atom::Single(c0));
                idx += 1;
            }
        }

        Self(mol.into_boxed_slice())
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Conversion {
    pub from_elem: Atom,
    pub to_mol: Molecule,
}

fn part_a(mol: &Molecule, convs: &[Conversion]) -> PartAnswer {
    let mut mols = FxHashSet::default();

    for idx in 0..mol.len() {
        for conv in convs {
            if mol[idx] == conv.from_elem {
                let capacity = mol.len() + conv.to_mol.len() - 1;
                let mut new_mol = Vec::with_capacity(capacity);
                new_mol.extend_from_slice(&mol[0..idx]);
                new_mol.extend_from_slice(&conv.to_mol);

                if idx != mol.len() - 1 {
                    new_mol.extend_from_slice(&mol[idx + 1..]);
                }

                mols.insert(Molecule(new_mol.into_boxed_slice()));
            }
        }
    }

    mols.len().into()
}

fn recurse(mol: &Molecule, convs: &[Conversion]) -> Option<u32> {
    for conv in convs {
        for (idx, window) in mol.windows(conv.to_mol.len()).enumerate() {
            if conv.to_mol.as_ref() != window {
                continue;
            }

            let capacity = mol.len() - window.len() + 1;
            let mut atoms = Vec::with_capacity(capacity);
            atoms.extend_from_slice(&mol[0..idx]);
            atoms.push(conv.from_elem);

            if idx != mol.len() - window.len() {
                atoms.extend_from_slice(&mol[idx + window.len()..]);
            }

            let new_mol = Molecule(atoms.into_boxed_slice());

            if new_mol.as_ref() == [Atom::Single(b'e')] {
                return Some(1);
            }

            if let Some(steps) = recurse(&new_mol, convs) {
                return Some(steps + 1);
            }
        }
    }

    None
}

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let line_count = 1 + bytecount::count(input, b'\n');
    let mut lines = input.split(|&c| c == b'\n');

    let mut convs: Box<_> = lines
        .by_ref()
        .take(line_count - 2)
        .map(|line| {
            let [from_raw, _, to_raw] = line.split(|&c| c == b' ').next_array().unwrap();
            Conversion {
                from_elem: from_raw.into(),
                to_mol: to_raw.into(),
            }
        })
        .collect();

    convs.sort_unstable_by_key(|conv| Reverse(conv.to_mol.len()));

    let mol = lines.nth(1).unwrap().into();

    let a = part_a(&mol, &convs);
    let b = recurse(&mol, &convs).unwrap().into();

    [a, b]
}
