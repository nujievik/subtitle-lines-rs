use super::Milliseconds;

pub struct TimeBuf<const N: usize> {
    pub(crate) buf: [u8; N],
}

pub struct AssTimeBuf(TimeBuf<10>);
pub struct SrtTimeBuf(TimeBuf<12>);
pub struct VttTimeBuf(TimeBuf<12>);

impl AssTimeBuf {
    #[inline]
    pub const fn new() -> AssTimeBuf {
        AssTimeBuf(TimeBuf {
            buf: *b"0:00:00.00",
        })
    }

    /// Formats a milliseconds into an ASS timestamp format (`H:MM:SS.cc`).
    ///
    /// Hours > 9 are truncated to 9. Milliseconds are rounded to the nearest
    /// centisecond (two decimal places).
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::{Milliseconds, ass::AssTimeBuf};
    ///
    /// let mut buf = AssTimeBuf::new();
    ///
    /// assert_eq!("0:00:00.00", buf.format(Milliseconds::ZERO));
    ///
    /// let total_ms = (1 * 60 * 60 + 23 * 60 + 45) * 1000 + 680;
    /// assert_eq!("1:23:45.68", buf.format(Milliseconds(total_ms)));
    ///
    /// // Truncated hours
    /// assert_eq!("9:00:00.00", buf.format(Milliseconds::from_hours(222)));
    ///
    /// // Rounded milliseconds
    /// assert_eq!("0:00:00.12", buf.format(Milliseconds(124)));
    /// assert_eq!("0:00:00.13", buf.format(Milliseconds(129)));
    /// ```
    #[inline]
    pub const fn format(&mut self, ms: Milliseconds) -> &str {
        let (hours, mins, secs, millis) = Milliseconds(ms.0.saturating_add(5)).to_hms_ms();
        let hours = if hours > 9 { 9 } else { hours };
        let millis = (millis / 10) as u8;

        self.0.buf[0] = b'0' + hours as u8;
        self.0.write_two_digits(2, mins);
        self.0.write_two_digits(5, secs);
        self.0.write_two_digits(8, millis);

        // SAFETY: buf contains ascii bytes only
        unsafe { str::from_utf8_unchecked(&self.0.buf) }
    }
}

impl SrtTimeBuf {
    #[inline]
    pub const fn new() -> SrtTimeBuf {
        SrtTimeBuf(TimeBuf {
            buf: *b"00:00:00,000",
        })
    }

    /// Formats a milliseconds into an SRT timestamp format (`HH:MM:SS,mms`).
    ///
    /// Hours > 99 truncated to 99.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::{Milliseconds, srt::SrtTimeBuf};
    ///
    /// let mut buf = SrtTimeBuf::new();
    ///
    /// assert_eq!("00:00:00,000", buf.format(Milliseconds::ZERO));
    ///
    /// let total_ms = (1 * 60 * 60 + 23 * 60 + 45) * 1000 + 678;
    /// assert_eq!("01:23:45,678", buf.format(Milliseconds(total_ms)));
    ///
    /// // Truncated hours
    /// assert_eq!("99:00:00,000", buf.format(Milliseconds::from_hours(222)));
    /// ```
    #[inline]
    pub const fn format(&mut self, ms: Milliseconds) -> &str {
        self.0.write_all_digits(ms);
        // SAFETY: buf contains ascii bytes only
        unsafe { str::from_utf8_unchecked(&self.0.buf) }
    }
}

impl VttTimeBuf {
    #[inline]
    pub const fn new() -> VttTimeBuf {
        VttTimeBuf(TimeBuf {
            buf: *b"00:00:00.000",
        })
    }

    /// Formats a milliseconds into a VTT timestamp format (`HH:MM:SS.mms`).
    ///
    /// Hours > 99 truncated to 99.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::{Milliseconds, vtt::VttTimeBuf};
    ///
    /// let mut buf = VttTimeBuf::new();
    ///
    /// assert_eq!("00:00:00.000", buf.format(Milliseconds::ZERO));
    ///
    /// let total_ms = (1 * 60 * 60 + 23 * 60 + 45) * 1000 + 678;
    /// assert_eq!("01:23:45.678", buf.format(Milliseconds(total_ms)));
    ///
    /// // Truncated hours
    /// assert_eq!("99:00:00.000", buf.format(Milliseconds::from_hours(222)));
    /// ```
    #[inline]
    pub const fn format(&mut self, ms: Milliseconds) -> &str {
        self.0.write_all_digits(ms);
        // SAFETY: buf contains ascii bytes only
        unsafe { str::from_utf8_unchecked(&self.0.buf) }
    }
}

impl TimeBuf<12> {
    #[inline]
    const fn write_all_digits(&mut self, ms: Milliseconds) {
        let (hours, mins, secs, millis) = ms.to_hms_ms();
        let hours = if hours > 99 { 99 } else { hours };

        self.write_two_digits(0, hours as u8);
        self.write_two_digits(3, mins);
        self.write_two_digits(6, secs);
        self.write_three_digits(9, millis);
    }
}

impl<const N: usize> TimeBuf<N> {
    const fn write_two_digits(&mut self, start_idx: usize, value: u8) {
        self.buf[start_idx] = b'0' + (value / 10 % 10);
        self.buf[start_idx + 1] = b'0' + (value % 10);
    }

    const fn write_three_digits(&mut self, start_idx: usize, value: u16) {
        self.buf[start_idx] = b'0' + (value / 100 % 10) as u8;
        self.buf[start_idx + 1] = b'0' + (value / 10 % 10) as u8;
        self.buf[start_idx + 2] = b'0' + (value % 10) as u8;
    }
}
