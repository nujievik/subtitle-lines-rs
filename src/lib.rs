macro_rules! impl_as_ref_bytes {
    ($t:ident) => {
        impl<'a> AsRef<[u8]> for $t<'a> {
            #[inline]
            fn as_ref(&self) -> &'a [u8] {
                self.as_bytes()
            }
        }
    };
}

macro_rules! impl_deref {
    ($t:ident) => {
        impl<'a> std::ops::Deref for $t<'a> {
            type Target = [u8];

            #[inline]
            fn deref(&self) -> &'a [u8] {
                self.as_bytes()
            }
        }
    };
}

macro_rules! impls_struct_as_bytes {
    ($t:ident) => {
        impl<'a> $t<'a> {
            /// Returns trimmed bytes of the source line.
            #[inline]
            pub fn as_bytes(&self) -> &'a [u8] {
                self.bytes
            }
        }

        impl_as_ref_bytes!($t);
        impl_deref!($t);
    };
}

macro_rules! bytes_field_struct {
    ($struct:ident $(, $field:ident : $ty:ty )* $(,)?) => {
        #[derive(Debug, PartialEq)]
        pub struct $struct<'a> {
            pub(crate) bytes: &'a [u8],
            $(
                pub(crate) $field: $ty,
            )*
        }

        impls_struct_as_bytes!($struct);
    };
}

pub mod ass;
pub mod srt;
pub mod vtt;

mod byte_helpers;
mod byte_lines;
mod error;
mod milliseconds;
mod options;
mod subtitle_lines;
mod traits;

pub use ass::AssLines;
pub use byte_lines::ByteLines;
pub use error::Error;
pub use milliseconds::Milliseconds;
pub use options::WriteOptions;
pub use srt::SrtLines;
pub use subtitle_lines::{SubtitleLines, open_file};
pub use traits::{ConversionLines, FromBytes, FromLines, IntoLines, StreamingIterator, WriteLines};
pub use vtt::VttLines;

pub type Result<T> = std::result::Result<T, Error>;

use ass::{RegularAssLines, line::AssLine};
use srt::{RegularSrtLines, line::SrtLine};
use vtt::{RegularVttLines, line::VttLine};

const BOM: &[u8] = "\u{feff}".as_bytes();
static DEFAULT_OPTIONS: WriteOptions = WriteOptions::new();

#[derive(Debug)]
enum SourceLines<'a, T: std::io::BufRead> {
    Ass(RegularAssLines<'a, T>),
    Srt(RegularSrtLines<'a, T>),
    Vtt(RegularVttLines<'a, T>),
}
