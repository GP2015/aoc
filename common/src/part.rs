use alloc::boxed::Box;
use core::fmt::{self, Display, Formatter, NumBuffer};
use derive_more::{Deref, From};

#[must_use]
#[derive(Clone, Debug, Deref, Eq, From, Hash, PartialEq)]
pub struct PartAnswer(Box<[u8]>);

impl From<&[u8]> for PartAnswer {
    fn from(value: &[u8]) -> Self {
        Self(Box::from(value))
    }
}

macro_rules! from_val {
    ($($t:ident),* $(,)?) => {$(
        impl From<$t> for PartAnswer {
            fn from(value: $t) -> Self {
                let mut buf = NumBuffer::new();
                value.format_into(&mut buf).as_bytes().into()
            }
        })*
    };
}
from_val!(u8, u16, u32, usize, i8, i16, i32, isize);

impl Display for PartAnswer {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if let Ok(s) = str::from_utf8(&self.0) {
            write!(f, "{s}")
        } else {
            write!(f, "Non-UTF8 byte string")
        }
    }
}
