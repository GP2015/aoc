use alloc::{boxed::Box, vec::Vec};
use common::PartAnswer;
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

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let line_count = 1 + bytecount::count(input, b'\n');
    let mut lines = input.split(|&c| c == b'\n');

    let convs: Box<_> = lines
        .by_ref()
        .take(line_count - 2)
        .map(|line| {
            let [from_raw, _, to_raw] = line.split(|&c| c == b' ').collect_array().unwrap();
            Conversion {
                from_elem: from_raw.into(),
                to_mol: to_raw.into(),
            }
        })
        .collect();

    let mol_raw = lines.nth(1).unwrap();
    let mut mol = Molecule::from(mol_raw);

    let mut mols = FxHashSet::default();

    for idx in 0..mol.len() {
        for conv in &convs {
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

        let changed = mol.clone();
    }

    [0.into(), 0.into()]
}
