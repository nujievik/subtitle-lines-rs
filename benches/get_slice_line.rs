#![feature(test)]
extern crate test;

use memchr::memchr2;
use test::{Bencher, black_box};

pub fn get_slice_line_naive<'a>(data: &'a [u8], pos: &mut usize) -> Option<(&'a [u8], bool)> {
    if *pos >= data.len() {
        return None;
    }
    let start = *pos;
    while *pos < data.len() {
        match data[*pos] {
            b'\r' => {
                let end = *pos;
                *pos += 1;
                if data.get(*pos) == Some(&b'\n') {
                    *pos += 1;
                }
                return Some((&data[start..end], true));
            }
            b'\n' => {
                let end = *pos;
                *pos += 1;
                return Some((&data[start..end], true));
            }
            _ => *pos += 1,
        }
    }
    Some((&data[start..], false))
}

pub fn get_slice_line_memchr<'a>(data: &'a [u8], pos: &mut usize) -> Option<(&'a [u8], bool)> {
    if *pos >= data.len() {
        return None;
    }
    let start = *pos;
    let remaining = &data[start..];

    match memchr2(b'\r', b'\n', remaining) {
        Some(offset) => {
            let end = start + offset;
            *pos = end + 1;
            if remaining[offset] == b'\r' && data.get(*pos) == Some(&b'\n') {
                *pos += 1;
            }
            Some((&data[start..end], true))
        }
        None => {
            *pos = data.len();
            Some((remaining, false))
        }
    }
}

#[inline]
fn has_zero_byte(x: u64) -> bool {
    (x.wrapping_sub(0x0101_0101_0101_0101) & !x & 0x8080_8080_8080_8080) != 0
}

fn find_newline_swar(haystack: &[u8]) -> Option<usize> {
    const MASK_R: u64 = 0x0d0d_0d0d_0d0d_0d0d;
    const MASK_N: u64 = 0x0a0a_0a0a_0a0a_0a0a;

    let mut chunks = haystack.chunks_exact(8);
    let mut offset = 0;

    for chunk in &mut chunks {
        let word = u64::from_ne_bytes(chunk.try_into().unwrap());
        if has_zero_byte(word ^ MASK_R) || has_zero_byte(word ^ MASK_N) {
            for (i, &b) in chunk.iter().enumerate() {
                if b == b'\r' || b == b'\n' {
                    return Some(offset + i);
                }
            }
        }
        offset += 8;
    }

    for (i, &b) in chunks.remainder().iter().enumerate() {
        if b == b'\r' || b == b'\n' {
            return Some(offset + i);
        }
    }

    None
}

pub fn get_slice_line_swar<'a>(data: &'a [u8], pos: &mut usize) -> Option<(&'a [u8], bool)> {
    if *pos >= data.len() {
        return None;
    }
    let start = *pos;
    let remaining = &data[start..];

    match find_newline_swar(remaining) {
        Some(offset) => {
            let end = start + offset;
            *pos = end + 1;
            if remaining[offset] == b'\r' && data.get(*pos) == Some(&b'\n') {
                *pos += 1;
            }
            Some((&data[start..end], true))
        }
        None => {
            *pos = data.len();
            Some((remaining, false))
        }
    }
}

fn generate_test_data() -> Vec<u8> {
    let mut data = Vec::with_capacity(115_000);
    for i in 0..1500 {
        data.extend_from_slice(
            b"2026-12-15 20:36:00 [INFO] User logged in successfully from IP 192.168.1.1",
        );
        if i % 3 == 0 {
            data.extend_from_slice(b"\r\n");
        } else {
            data.push(b'\n');
        }
    }
    data
}

#[bench]
fn bench_1_naive(b: &mut Bencher) {
    let data = generate_test_data();
    b.bytes = data.len() as u64;

    b.iter(|| {
        let mut pos = 0;
        let mut count = 0;
        while let Some((line, _)) = get_slice_line_naive(black_box(&data), &mut pos) {
            black_box(line);
            count += 1;
        }
        count
    });
}

#[bench]
fn bench_2_swar_u64(b: &mut Bencher) {
    let data = generate_test_data();
    b.bytes = data.len() as u64;

    b.iter(|| {
        let mut pos = 0;
        let mut count = 0;
        while let Some((line, _)) = get_slice_line_swar(black_box(&data), &mut pos) {
            black_box(line);
            count += 1;
        }
        count
    });
}

#[bench]
fn bench_3_memchr(b: &mut Bencher) {
    let data = generate_test_data();
    b.bytes = data.len() as u64;

    b.iter(|| {
        let mut pos = 0;
        let mut count = 0;
        while let Some((line, _)) = get_slice_line_memchr(black_box(&data), &mut pos) {
            black_box(line);
            count += 1;
        }
        count
    });
}
