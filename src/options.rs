use crate::Milliseconds;

/// A subtitles write options.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct WriteOptions {
    /// Write the UTF-8 byte order mark (BOM).
    pub bom: bool,
    /// Write events that a timestamp > `start`. Write all if `start` is None.
    pub start: Option<Milliseconds>,
    /// Write events that a timestamp < `end`. Write all if `end` is None.
    pub end: Option<Milliseconds>,
    /// Offset timestamps in milliseconds.
    pub offset: Option<i32>,
}

impl WriteOptions {
    pub const fn new() -> Self {
        Self {
            bom: false,
            start: None,
            end: None,
            offset: None,
        }
    }

    pub(crate) fn output_time_range(
        &self,
        mut start: Milliseconds,
        mut end: Milliseconds,
    ) -> Option<(Milliseconds, Milliseconds)> {
        if self.start.is_some_and(|ms| end <= ms) {
            return None;
        }

        if self.end.is_some_and(|ms| start >= ms) {
            return None;
        }

        if let Some(offset) = self.offset {
            let Some(e) = end.checked_add_signed(offset) else {
                return None;
            };
            let Some(st) = start.checked_add_signed(offset) else {
                return None;
            };
            start = st;
            end = e;
        }

        Some((start, end))
    }
}
