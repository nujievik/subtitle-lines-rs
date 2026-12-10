pub(crate) mod format;
mod new;
mod ty;

use crate::Milliseconds;
use ty::EventType;

#[derive(Debug, PartialEq)]
pub struct Event<'a> {
    // raw bytes
    pub(crate) bytes: &'a [u8],
    pub(crate) ty: EventType<'a>,
    // Subtitles having different layer number will be ignored during the collusion detection.
    // Higher numbered layers will be drawn over the lower numbered.
    pub layer: u16,
    pub start: Milliseconds,
    pub end: Milliseconds,
    pub style_name: &'a [u8],
    // Character name. This is the name of the character who speaks the dialogue. It is for
    // information only, to make the script is easier to follow when editing/timing.
    pub character_name: &'a [u8],
    pub margin_l: u16,
    pub margin_r: u16,
    pub margin_v: u16,
    pub effect: &'a [u8],
    // Subtitle Text. This is the actual text which will be displayed as a subtitle onscreen.
    // Everything after the 9th comma is treated as the subtitle text, so it can include commas.
    // The text can include \n codes which is a line break, and can include Style Override control
    // codes, which appear between braces { }.
    pub text: &'a [u8],
}

impls_struct_as_bytes!(Event);

impl Event<'_> {
    #[inline(always)]
    pub fn start(&self) -> Milliseconds {
        self.start
    }

    #[inline(always)]
    pub fn end(&self) -> Milliseconds {
        self.end
    }
}
