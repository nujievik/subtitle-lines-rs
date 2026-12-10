use super::line::{Number, Text};
use crate::{
    Milliseconds, Result, SrtLine, SrtLines, StreamingIterator, WriteLines, WriteOptions,
    milliseconds::bufs::SrtTimeBuf,
};
use core::fmt::NumBuffer;
use std::io::{BufRead, Write};

impl<'a, T: BufRead> WriteLines for SrtLines<'a, T> {
    fn write_to_writer_with<W>(&mut self, writer: &mut W, opts: &WriteOptions) -> Result<()>
    where
        W: Write + ?Sized,
    {
        if opts.bom {
            writer.write_all(crate::BOM)?;
        }

        let mut number = 1usize;
        let mut is_written_header = false;
        let mut time_range: Option<(Milliseconds, Milliseconds)> = None;

        let mut num_buf: NumBuffer<usize> = NumBuffer::new();
        let mut time_buf = SrtTimeBuf::new();

        while let Some(line) = self.next() {
            match line {
                SrtLine::Blank => {
                    is_written_header = false;
                    time_range = None;
                }
                SrtLine::TimeRange(bs) => match opts.output_time_range(bs.start(), bs.end()) {
                    Some(tr) => time_range = Some(tr),
                    None => {
                        time_range = None;
                        is_written_header = false;
                    }
                },
                SrtLine::Number(Number { bytes }) | SrtLine::Text(Text { bytes }) => {
                    if !is_written_header {
                        if let Some((start, end)) = time_range {
                            if number > 1 {
                                writer.write_all(b"\n")?;
                            }
                            writer.write_all(number.format_into(&mut num_buf).as_bytes())?;
                            writer.write_all(b"\n")?;
                            writer.write_all(time_buf.format(start).as_bytes())?;
                            writer.write_all(b" --> ")?;
                            writer.write_all(time_buf.format(end).as_bytes())?;
                            writer.write_all(b"\n")?;

                            number += 1;
                            is_written_header = true;
                        } else {
                            continue;
                        }
                    }
                    writer.write_all(bytes)?;
                    writer.write_all("\n".as_bytes())?;
                }
            }
        }

        writer.flush()?;
        Ok(())
    }
}
