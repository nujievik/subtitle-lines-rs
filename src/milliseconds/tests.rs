use crate::{Milliseconds as Ms, ass::AssTimeBuf};

#[test]
fn from_hours() {
    for hours in [0, 1, 2, 8, 16, u8::MAX] {
        let ms = (hours as u32).checked_mul(Ms::IN_HOUR.0).unwrap();
        assert_eq!(ms, Ms::from_hours(hours).0);
    }
}

#[test]
fn from_mins() {
    for mins in [0, 1, 2, 8, 16, u16::MAX] {
        let ms = (mins as u32).checked_mul(Ms::IN_MINUTE.0).unwrap();
        assert_eq!(ms, Ms::from_mins(mins).0);
    }
}

#[test]
fn from_secs() {
    for secs in [0, 1, 2, 8, 16, u16::MAX] {
        let ms = (secs as u32).checked_mul(Ms::IN_SECOND.0).unwrap();
        assert_eq!(ms, Ms::from_secs(secs).0);
    }
}

#[test]
fn format_into_ass_994ms() {
    let mut buf = AssTimeBuf::new();
    assert_eq!("0:00:00.99", Ms(994).format_into_ass(&mut buf));
}

#[test]
fn format_into_ass_999ms() {
    let mut buf = AssTimeBuf::new();
    assert_eq!("0:00:01.00", Ms(999).format_into_ass(&mut buf));
}

#[test]
fn get_from_hms_ms_zero() {
    assert_eq!(Ms(0), Ms::get_from_hms_ms(0, 0, 0, 0).unwrap());
}

#[test]
fn get_from_hms_millis() {
    assert_eq!(None, Ms::get_from_hms_ms(0, 0, 0, 1000));
    for ms in [0, 1, 8, 999] {
        assert_eq!(Ms(ms), Ms::get_from_hms_ms(0, 0, 0, ms as _).unwrap());
    }
}

#[test]
fn get_from_hms_secs() {
    assert_eq!(None, Ms::get_from_hms_ms(0, 0, 60, 0));

    for secs in [0, 1, 8, 59] {
        let ms = secs * Ms::IN_SECOND.0;
        assert_eq!(Ms(ms), Ms::get_from_hms_ms(0, 0, secs as _, 0).unwrap());
    }
}

#[test]
fn get_from_hms_mins() {
    assert_eq!(None, Ms::get_from_hms_ms(0, 60, 0, 0));

    for mins in [0, 1, 8, 59] {
        let ms = mins * Ms::IN_MINUTE.0;
        assert_eq!(Ms(ms), Ms::get_from_hms_ms(0, mins as _, 0, 0).unwrap());
    }
}

#[test]
fn get_from_hms_hours() {
    assert_eq!(None, Ms::get_from_hms_ms(u16::MAX, 0, 0, 0));

    for hours in [0, 1, 8, 59, 1193] {
        let ms = hours as u32 * Ms::IN_HOUR.0;
        assert_eq!(Ms(ms), Ms::get_from_hms_ms(hours, 0, 0, 0).unwrap());
    }
}

#[test]
fn checked_add() {
    assert_eq!(Ms(u32::MAX - 2).checked_add(Ms(1)), Some(Ms(u32::MAX - 1)));
    assert_eq!(Ms(u32::MAX - 2).checked_add(Ms(3)), None);
}

#[test]
fn checked_add_signed() {
    assert_eq!(Ms(1).checked_add_signed(2), Some(Ms(3)));
    assert_eq!(Ms(1).checked_add_signed(-2), None);
    assert_eq!(Ms(u32::MAX - 2).checked_add_signed(3), None);
}

#[test]
fn checked_sub() {
    assert_eq!(Ms(1).checked_sub(Ms(1)), Some(Ms(0)));
    assert_eq!(Ms(0).checked_sub(Ms(1)), None);
}

#[test]
fn checked_sub_signed() {
    assert_eq!(Ms(1).checked_sub_signed(2), None);
    assert_eq!(Ms(1).checked_sub_signed(-2), Some(Ms(3)));
    assert_eq!(Ms(u32::MAX - 2).checked_sub_signed(-4), None);
}

#[test]
fn add() {
    assert_eq!(Ms(1), Ms(0) + Ms(1));
    assert_eq!(Ms(u32::MAX - 1), Ms(u32::MAX - 3) + Ms(2));
}

#[test]
fn add_assign() {
    let mut ms = Ms(0);
    ms += Ms(2);
    assert_eq!(ms, Ms(2));
    ms += Ms(100);
    assert_eq!(ms, Ms(102));
}

#[test]
fn sub() {
    assert_eq!(Ms(0), Ms(1) - Ms(1));
    assert_eq!(Ms(u32::MAX - 2), Ms(u32::MAX) - Ms(2));
}

#[test]
fn sub_assign() {
    let mut ms = Ms(102);
    ms -= Ms(2);
    assert_eq!(ms, Ms(100));
    ms -= Ms(100);
    assert_eq!(ms, Ms(0));
}
