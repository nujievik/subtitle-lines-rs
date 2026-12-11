use subtitle_lines::{Milliseconds, ass::AssTimeBuf};

#[test]
fn format_into_ass_994ms() {
    let mut buf = AssTimeBuf::new();
    assert_eq!("0:00:00.99", Milliseconds(994).format_into_ass(&mut buf));
}

#[test]
fn format_into_ass_999ms() {
    let mut buf = AssTimeBuf::new();
    assert_eq!("0:00:01.00", Milliseconds(999).format_into_ass(&mut buf));
}
