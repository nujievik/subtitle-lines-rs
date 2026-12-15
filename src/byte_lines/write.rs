use super::*;
use crate::{StreamingIterator, WriteLines, WriteOptions};
use std::io::Write;

impl<T: BufRead> WriteLines for ByteLines<'_, T> {
    fn write_to_writer_with<W>(&mut self, writer: &mut W, opts: &WriteOptions) -> Result<()>
    where
        W: Write + ?Sized,
    {
        if opts.bom {
            writer.write_all(crate::BOM)?;
        }

        while let Some(line) = self.next() {
            writer.write_all(line)?;
            writer.write_all(b"\n")?;
        }

        writer.flush()?;
        Ok(())
    }
}
