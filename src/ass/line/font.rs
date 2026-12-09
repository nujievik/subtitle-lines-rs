use crate::byte_helpers::trim_start;

bytes_field_struct!(FontName, name: &'a [u8]);
bytes_field_struct!(Font);

impl<'a> FontName<'a> {
    pub(crate) fn get_new(bytes: &'a [u8]) -> Option<FontName<'a>> {
        bytes.strip_prefix(b"fontname:").map(|name| FontName {
            bytes,
            name: trim_start(name),
        })
    }

    pub fn name(&self) -> &'a [u8] {
        self.name
    }
}

impl<'a> Font<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Font<'a> {
        Font { bytes }
    }
}
