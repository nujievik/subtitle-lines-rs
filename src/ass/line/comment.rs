use crate::byte_helpers;

bytes_field_struct!(Comment, prefix: CommentPrefix, text: &'a [u8]);

#[derive(Debug, PartialEq)]
pub enum CommentPrefix {
    /// `;`
    Semicolon,
    /// `!:`
    ExclamationPointWithColon,
}

impl<'a> Comment<'a> {
    #[inline]
    pub const fn prefix(&self) -> &'a [u8] {
        match self.prefix {
            CommentPrefix::Semicolon => b"; ",
            CommentPrefix::ExclamationPointWithColon => b"!: ",
        }
    }

    #[inline]
    pub const fn text(&self) -> &'a [u8] {
        self.text
    }

    // requires non-empty line
    pub(crate) fn get_new(line: &'a [u8]) -> Option<Self> {
        let x = Self::new(line);
        if x.text.len() != x.bytes.len() {
            Some(x)
        } else {
            None
        }
    }

    // requires non-empty line
    pub(crate) fn new(line: &'a [u8]) -> Self {
        let (text, prefix) = if matches!(line[0], b';') {
            let text = if line.len() > 1 { &line[1..] } else { b"" };
            (text, CommentPrefix::Semicolon)
        } else {
            (
                byte_helpers::trim_prefix(line, "!:"),
                CommentPrefix::ExclamationPointWithColon,
            )
        };

        Self::new_with(line, byte_helpers::trim_start(text), prefix)
    }

    pub(crate) fn new_with(bytes: &'a [u8], text: &'a [u8], prefix: CommentPrefix) -> Self {
        Self {
            bytes,
            text,
            prefix,
        }
    }

    pub(crate) fn to_vtt(&self) -> crate::vtt::line::Comment<'a> {
        crate::vtt::line::Comment::new(&[], self.text, true)
    }
}
