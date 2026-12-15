pub(crate) mod bufs;
#[cfg(test)]
mod tests;

use bufs::{AssTimeBuf, SrtTimeBuf, VttTimeBuf};
use std::ops::{Add, AddAssign, Sub, SubAssign};

/// Represents a time in whole milliseconds.
#[derive(Copy, Clone, Debug, Default, Ord, Eq, PartialOrd, PartialEq)]
#[repr(transparent)]
pub struct Milliseconds(pub u32);

macro_rules! opt_math {
    ($method:ident) => {
        #[doc = concat!("Wraps [`u32::", stringify!($method), "`].")]
        #[inline]
        pub const fn $method(self, rhs: Milliseconds) -> Option<Milliseconds> {
            match self.0.$method(rhs.0) {
                Some(ms) => Some(Self(ms)),
                None => None,
            }
        }
    };
}

macro_rules! opt_math_signed {
    ($method:ident) => {
        #[doc = concat!("Wraps [`u32::", stringify!($method), "`].")]
        #[inline]
        pub const fn $method(self, rhs: i32) -> Option<Milliseconds> {
            match self.0.$method(rhs) {
                Some(ms) => Some(Self(ms)),
                None => None,
            }
        }
    };
}

impl Milliseconds {
    /// The zero milliseconds.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    /// assert_eq!(0, Milliseconds::ZERO.0);
    /// ```
    pub const ZERO: Milliseconds = Milliseconds(0);

    /// The smallest milliseconds value (the zero).
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    /// assert_eq!(0, Milliseconds::MIN.0);
    /// ```
    pub const MIN: Milliseconds = Milliseconds(0);

    /// The largest milliseconds value that can be represented by u32 type.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    /// assert_eq!(u32::MAX, Milliseconds::MAX.0);
    /// ```
    pub const MAX: Milliseconds = Milliseconds(u32::MAX);

    /// The whole milliseconds in hour.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    /// assert_eq!(60 * 60 * 1000, Milliseconds::IN_HOUR.0);
    /// ```
    pub const IN_HOUR: Milliseconds = Milliseconds(60 * 60 * 1000);

    /// The whole milliseconds in minute.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    /// assert_eq!(60 * 1000, Milliseconds::IN_MINUTE.0);
    /// ```
    pub const IN_MINUTE: Milliseconds = Milliseconds(60 * 1000);

    /// The whole milliseconds in second.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    /// assert_eq!(1000, Milliseconds::IN_SECOND.0);
    /// ```
    pub const IN_SECOND: Milliseconds = Milliseconds(1000);

    /// Creates a new `Milliseconds` from the specified number of whole milliseconds.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    /// assert_eq!(Milliseconds(0), Milliseconds::new(0));
    /// assert_eq!(Milliseconds(u32::MAX), Milliseconds::new(u32::MAX));
    /// ```
    #[inline]
    pub const fn new(millis: u32) -> Milliseconds {
        Milliseconds(millis)
    }

    /// Creates a new `Milliseconds` from the specified number of whole hours.
    #[inline]
    pub const fn from_hours(hours: u8) -> Milliseconds {
        Milliseconds(hours as u32 * Milliseconds::IN_HOUR.0)
    }

    /// Creates a new `Milliseconds` from the specified number of whole minutes.
    #[inline]
    pub const fn from_mins(mins: u16) -> Milliseconds {
        Milliseconds(mins as u32 * Milliseconds::IN_MINUTE.0)
    }

    /// Creates a new `Milliseconds` from the specified number of whole seconds.
    #[inline]
    pub const fn from_secs(secs: u16) -> Milliseconds {
        Milliseconds(secs as u32 * Milliseconds::IN_SECOND.0)
    }

    /// Creates a new `Milliseconds` from the specified number of whole milliseconds.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    /// assert_eq!(Milliseconds(0), Milliseconds::from_millis(0));
    /// assert_eq!(Milliseconds(u32::MAX), Milliseconds::from_millis(u32::MAX));
    /// ```
    #[inline]
    pub const fn from_millis(millis: u32) -> Milliseconds {
        Milliseconds(millis)
    }

    pub(crate) fn get_from_hms_ms(hours: u16, mins: u8, secs: u8, millis: u16) -> Option<Self> {
        const MAX_HOURS: u16 = (Milliseconds::MAX.0 / Milliseconds::IN_HOUR.0) as u16;
        if hours > MAX_HOURS {
            return None;
        }

        if mins > 59 || secs > 59 || millis > 999 {
            return None;
        }

        let non_hours_ms = millis as u32 + secs as u32 * 1000 + mins as u32 * Self::IN_MINUTE.0;
        let hours_ms = hours as u32 * Self::IN_HOUR.0;

        let ms = hours_ms.checked_add(non_hours_ms)?;
        Some(Milliseconds(ms))
    }

    /// Returns convenient representation in (hours, minutes, seconds, milliseconds).
    ///
    /// Its ensures that returned minutes < 60, seconds < 60 and milliseconds < 1000.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    ///
    /// let total_millis = (1 * 60 * 60 * 1000) + (2 * 60 * 1000) + (3 * 1000) + 456;
    ///
    /// let (hours, mins, secs, millis) = Milliseconds(total_millis).to_hms_ms();
    /// assert_eq!(hours, 1);
    /// assert_eq!(mins, 2);
    /// assert_eq!(secs, 3);
    /// assert_eq!(millis, 456);
    /// ```
    #[inline]
    pub const fn to_hms_ms(self) -> (u16, u8, u8, u16) {
        let total_seconds = self.0 / 1_000;
        let milliseconds = self.0 % 1_000;

        let hours = total_seconds / 3_600;
        let minutes = (total_seconds % 3_600) / 60;
        let seconds = total_seconds % 60;

        (
            hours as u16,
            minutes as u8,
            seconds as u8,
            milliseconds as u16,
        )
    }

    /// Returns true if this `Milliseconds` is zero.
    ///
    /// # Examples
    /// ```
    /// use subtitle_lines::Milliseconds;
    /// assert!(Milliseconds::ZERO.is_zero());
    /// assert!(!Milliseconds::MAX.is_zero());
    /// ```
    #[inline]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    opt_math!(checked_add);
    opt_math_signed!(checked_add_signed);

    opt_math!(checked_sub);
    opt_math_signed!(checked_sub_signed);

    /// Formats a milliseconds into an ASS timestamp format (`H:MM:SS.cc`).
    ///
    /// See [`AssTimeBuf::format`] for more info.
    #[inline]
    pub const fn format_into_ass(self, buf: &mut AssTimeBuf) -> &str {
        buf.format(self)
    }

    /// Formats a milliseconds into an SRT timestamp format (`HH:MM:SS,mms`).
    ///
    /// See [`SrtTimeBuf::format`] for more info.
    #[inline]
    pub const fn format_into_srt(self, buf: &mut SrtTimeBuf) -> &str {
        buf.format(self)
    }

    /// Formats a milliseconds into a VTT timestamp format (`HH:MM:SS.mms`).
    ///
    /// See [`VttTimeBuf::format`] for more info.
    #[inline]
    pub const fn format_into_vtt(self, buf: &mut VttTimeBuf) -> &str {
        buf.format(self)
    }
}

macro_rules! impl_ops_trait {
    ($trait:ident, $method:ident) => {
        impl_ops_trait!($trait, $method; Milliseconds, Milliseconds);
        impl_ops_trait!($trait, $method; &Milliseconds, Milliseconds);
        impl_ops_trait!($trait, $method; Milliseconds, &Milliseconds);
        impl_ops_trait!($trait, $method; &Milliseconds, &Milliseconds);
    };

    ($trait:ident, $method:ident; $lhs:ty, $rhs:ty) => {
        impl $trait<$rhs> for $lhs {
            type Output = Milliseconds;

            #[doc = concat!("Wraps [`u32::", stringify!($method), "`].")]
            #[inline]
            fn $method(self, rhs: $rhs) -> Milliseconds {
                Milliseconds(self.0.$method(rhs.0))
            }
        }
    };
}

impl_ops_trait!(Add, add);
impl_ops_trait!(Sub, sub);

macro_rules! impl_in_place_ops_trait {
    ($trait:ident, $method:ident) => {
        impl_in_place_ops_trait!($trait, $method; Milliseconds);
        impl_in_place_ops_trait!($trait, $method; &Milliseconds);
    };

    ($trait:ident, $method:ident; $rhs:ty) => {
        impl $trait<$rhs> for Milliseconds {
            #[doc = concat!("Wraps [`u32::", stringify!($method), "`].")]
            #[inline]
            fn $method(&mut self, rhs: $rhs) {
                self.0.$method(rhs.0);
            }
        }
    };
}

impl_in_place_ops_trait!(AddAssign, add_assign);
impl_in_place_ops_trait!(SubAssign, sub_assign);
