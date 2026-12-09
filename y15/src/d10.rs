use alloc::vec::Vec;
use common::PartAnswer;
use core::mem;
use derive_more::{Deref, DerefMut};

#[derive(Clone, Debug, Deref, DerefMut, Hash, Eq, PartialEq)]
struct Sequence(Vec<u8>);

impl Sequence {
    fn next_seq(&mut self, buf: &mut Vec<u8>) {
        buf.clear();
        buf.reserve(self.len() * 2);

        let mut dig = self[0];
        let mut len = 1;
        let mut idx = 1;

        while idx < self.len() {
            if self[idx] != dig {
                buf.push(len);
                buf.push(dig);

                dig = self[idx];
                len = 0;
            }

            len += 1;
            idx += 1;
        }

        buf.push(len);
        buf.push(dig);

        mem::swap(&mut self.0, buf);
    }
}

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let mut seq = Sequence(input.iter().map(|&c| c - b'0').collect());
    let mut buf = Vec::new();

    for _ in 0..40 {
        seq.next_seq(&mut buf);
    }

    let a = seq.len().into();

    for _ in 0..10 {
        seq.next_seq(&mut buf);
    }

    [a, seq.len().into()]
}
