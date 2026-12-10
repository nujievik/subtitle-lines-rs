mod comment;
mod event;
mod font;
mod info;
pub(crate) mod mark;

pub use comment::Comment;
pub use event::{
    Event,
    format::{EventFormat, EventFormatPositions},
};
pub use font::{Font, FontName};
pub use info::{ScriptInfo, ScriptType, Title, WrapStyle};
pub use mark::SectionMark;

pub(crate) use comment::CommentPrefix;

use crate::Milliseconds;
use mark::SectionMarkId;

#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub enum AssLine<'a> {
    Blank,
    SectionMark(SectionMark<'a>),
    Comment(Comment<'a>),
    ScriptInfo(ScriptInfo<'a>),
    EventFormat(EventFormat<'a>),
    Event(Event<'a>),
    FontName(FontName<'a>),
    Font(Font<'a>),
    Unrecognized(&'a [u8]),
}

impl<'a> AssLine<'a> {
    /// Returns the source bytes `as is`, correctness is not guaranteed.
    pub fn as_bytes(&self) -> &'a [u8] {
        match self {
            Self::Blank => &[],
            Self::SectionMark(x) => x.as_bytes(),
            Self::Comment(x) => x.as_bytes(),
            Self::ScriptInfo(x) => x.as_bytes(),
            Self::EventFormat(x) => x.as_bytes(),
            Self::Event(x) => x.bytes,
            Self::FontName(x) => x.as_bytes(),
            Self::Font(x) => x.as_bytes(),
            Self::Unrecognized(bytes) => bytes,
        }
    }
}
impl_as_ref_bytes!(AssLine);
impl_deref!(AssLine);

impl AssLine<'_> {
    /// Gets subtitle start time if line is [`AssLine::Event`].
    pub fn get_start(&self) -> Option<Milliseconds> {
        match self {
            AssLine::Event(x) => Some(x.start()),
            _ => None,
        }
    }

    /// Gets subtitle end time if line is [`AssLine::Event`].
    pub fn get_end(&self) -> Option<Milliseconds> {
        match self {
            AssLine::Event(x) => Some(x.end()),
            _ => None,
        }
    }
}

impl<'a> AssLine<'a> {
    pub(crate) fn new_mark(bytes: &'a [u8], id: SectionMarkId) -> AssLine<'a> {
        AssLine::SectionMark(SectionMark { bytes, id })
    }
}
