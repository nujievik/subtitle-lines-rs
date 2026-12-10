use super::{
    AssLines, AssTimeBuf,
    line::{AssLine, Event, EventFormatPositions},
};
use crate::{Result, StreamingIterator, WriteLines, WriteOptions};
use core::fmt::NumBuffer;
use std::io::{BufRead, Write};

impl<'a, T: BufRead> WriteLines for AssLines<'a, T> {
    fn write_to_writer_with<W>(&mut self, writer: &mut W, opts: &WriteOptions) -> Result<()>
    where
        W: Write + ?Sized,
    {
        if opts.bom {
            writer.write_all(crate::BOM)?;
        }

        let mut is_written_blank = false;
        let mut num_buf: NumBuffer<u16> = NumBuffer::new();
        let mut time_buf = AssTimeBuf::new();
        let mut positions = EventFormatPositions::new();

        while let Some(mut line) = self.next() {
            let bytes: &[u8] = match &mut line {
                AssLine::Blank => {
                    if !is_written_blank {
                        writer.write_all(b"\n")?;
                        is_written_blank = true;
                    }
                    continue;
                }
                AssLine::SectionMark(mark) => mark.as_bytes(),
                AssLine::Comment(comment) => {
                    writer.write_all(comment.prefix())?;
                    comment.text()
                }
                AssLine::ScriptInfo(info) => info.as_bytes(),
                AssLine::EventFormat(format) => {
                    positions = *format.positions();
                    format.as_bytes()
                }
                AssLine::Event(event) => {
                    let Some((start, end)) = opts.output_time_range(event.start, event.end) else {
                        continue;
                    };
                    event.start = start;
                    event.end = end;

                    event.write_into_writer(writer, &mut num_buf, &mut time_buf, &positions)?;
                    is_written_blank = false;
                    continue;
                }
                _ => line.as_bytes(),
            };
            writer.write_all(bytes)?;
            writer.write_all(b"\n")?;
            is_written_blank = false;
        }

        writer.flush()?;
        Ok(())
    }
}

impl<'a> Event<'a> {
    fn write_into_writer<W>(
        &self,
        writer: &mut W,
        num_buf: &mut NumBuffer<u16>,
        time_buf: &mut AssTimeBuf,
        positions: &EventFormatPositions,
    ) -> Result<()>
    where
        W: Write + ?Sized,
    {
        writer.write_all(self.ty.as_bytes())?;
        writer.write_all(b": ")?;

        for i in 0..EventFormatPositions::NUMBER_OF_FIELDS {
            let bytes = match i {
                i if i == positions.layer() => self.layer.format_into(num_buf).as_bytes(),
                i if i == positions.start() => time_buf.format(self.start).as_bytes(),
                i if i == positions.end() => time_buf.format(self.end).as_bytes(),
                i if i == positions.style_name() => self.style_name,
                i if i == positions.character_name() => self.character_name,
                i if i == positions.margin_l() => self.margin_l.format_into(num_buf).as_bytes(),
                i if i == positions.margin_r() => self.margin_r.format_into(num_buf).as_bytes(),
                i if i == positions.margin_v() => self.margin_v.format_into(num_buf).as_bytes(),
                i if i == positions.effect() => self.effect,
                _ => continue,
            };
            writer.write_all(bytes)?;
            writer.write_all(b",")?;
        }

        writer.write_all(self.text)?;
        writer.write_all(b"\n")?;

        Ok(())
    }
}
