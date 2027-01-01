use bytemuck::{Pod, Zeroable};
use common::{PartAnswer, md5};
use core::fmt::NumBuffer;
use derive_more::{Deref, DerefMut};
use rayon::iter::{IndexedParallelIterator, IntoParallelIterator, ParallelIterator};

#[repr(C, align(4))]
#[derive(Copy, Clone, Debug, Deref, DerefMut, Eq, Hash, PartialEq, Pod, Zeroable)]
pub struct PaddedMessage([u8; 64]);

#[allow(clippy::many_single_char_names)]
fn hash_start(mut padded: PaddedMessage, num: u32) -> [u8; 3] {
    let mut num_buf = NumBuffer::new();
    let num_str = num.format_into(&mut num_buf);
    let append = num_str.as_bytes();

    let total_len = 8 + append.len();

    padded[8..total_len].copy_from_slice(append);
    padded[total_len] = 0x80;
    padded[56..64].copy_from_slice(&(total_len as u64 * 8).to_le_bytes());

    let m: &[u32; 16] = bytemuck::cast_ref(&padded);

    let mut a = md5::A0_INITIAL;
    let mut b = md5::B0_INITIAL;
    let mut c = md5::C0_INITIAL;
    let mut d = md5::D0_INITIAL;

    macro_rules! w_add {
        ($first:expr $(, $rest:expr)* $(,)?) => {
            $first $(.wrapping_add($rest))*
        };
    }

    macro_rules! steps {
        ($range:expr, $f:expr, $g:expr) => {
            for i in $range {
                let f = w_add!($f(i), a, md5::K[i], m[$g(i)]);
                a = d;
                d = c;
                c = b;
                b = f.rotate_left(md5::S[i]).wrapping_add(b);
            }
        };
    }
    steps!(0..16, |_| (b & c) | (!b & d), |i| i);
    steps!(16..32, |_| (d & b) | (!d & c), |i| (5 * i + 1) % 16);
    steps!(32..48, |_| b ^ c ^ d, |i| (3 * i + 5) % 16);
    steps!(48..64, |_| c ^ (b | !d), |i| (7 * i) % 16);

    *md5::A0_INITIAL
        .wrapping_add(a)
        .to_le_bytes()
        .first_chunk()
        .unwrap()
}

pub fn run(input: &[u8]) -> [PartAnswer; 2] {
    let mut partial_padded = PaddedMessage([0; 64]);
    partial_padded[..8].copy_from_slice(input);

    let a_num = (0..u32::MAX)
        .into_par_iter()
        .by_exponential_blocks()
        .find_first(|&n| {
            let hash = hash_start(partial_padded, n);
            hash[0] == 0 && hash[1] == 0 && hash[2] < 0x10
        })
        .unwrap();

    let b = (a_num..u32::MAX)
        .into_par_iter()
        .by_exponential_blocks()
        .find_first(|&n| {
            let hash = hash_start(partial_padded, n);
            hash[0] == 0 && hash[1] == 0 && hash[2] == 0
        })
        .unwrap()
        .into();

    [a_num.into(), b]
}
