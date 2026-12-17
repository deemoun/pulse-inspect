use capstone::prelude::*;
use iced_x86::{DecoderOptions, Formatter};
use std::{hint::black_box, time::Instant};
use yaxpeax_arch::{Decoder, Reader, U8Reader};
fn main() {
    let root = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    for m in ["a64", "arm", "thumb", "x86", "x64"] {
        let data = std::fs::read(root.join(format!("{m}.bin"))).unwrap();
        let cs = match m {
            "a64" => Capstone::new()
                .arm64()
                .mode(arch::arm64::ArchMode::Arm)
                .build(),
            "arm" | "thumb" => Capstone::new()
                .arm()
                .mode(if m == "arm" {
                    arch::arm::ArchMode::Arm
                } else {
                    arch::arm::ArchMode::Thumb
                })
                .build(),
            _ => Capstone::new()
                .x86()
                .mode(if m == "x86" {
                    arch::x86::ArchMode::Mode32
                } else {
                    arch::x86::ArchMode::Mode64
                })
                .build(),
        }
        .unwrap();
        let arm = yaxpeax_arm::armv7::InstDecoder::default().with_thumb_mode(m == "thumb");
        let a64 = yaxpeax_arm::armv8::a64::InstDecoder::default();
        let mut fmt = iced_x86::IntelFormatter::new();
        let mut sizes = vec![];
        for engine in 0..2 {
            let mut lens = vec![];
            let start = Instant::now();
            for pass in 0..101 {
                for bytes in data.chunks_exact(16) {
                    let mut r = U8Reader::new(bytes);
                    let size = if engine == 0 {
                        let mut iter = cs.disasm_iter(bytes, 0).unwrap();
                        if let Some(i) = iter.next() {
                            black_box(format!("{} {}", i.mnemonic().unwrap(), i.op_str().unwrap()));
                            i.bytes().len()
                        } else {
                            0
                        }
                    } else if m == "a64" {
                        if let Ok(i) = a64.decode(&mut r) {
                            black_box(i.to_string());
                            4
                        } else {
                            0
                        }
                    } else if m.starts_with('x') {
                        let mut d = iced_x86::Decoder::new(
                            if m == "x86" { 32 } else { 64 },
                            bytes,
                            DecoderOptions::NONE,
                        );
                        let ins = d.decode();
                        let mut out = String::new();
                        fmt.format(&ins, &mut out);
                        black_box(out);
                        if ins.is_invalid() { 0 } else { ins.len() }
                    } else if let Ok(i) = arm.decode(&mut r) {
                        black_box(i.to_string());
                        <U8Reader as Reader<u32, u8>>::total_offset(&mut r) as usize
                    } else {
                        0
                    };
                    if pass == 0 {
                        lens.push(size)
                    }
                }
            }
            println!(
                "{m} {engine} {} windows {:.2} us/pass, {} invalid",
                lens.len(),
                start.elapsed().as_secs_f64() * 1e6 / 101.,
                lens.iter().filter(|n| **n == 0).count()
            );
            sizes.push(lens);
        }
        println!(
            "size discrepancies {}",
            sizes[0]
                .iter()
                .zip(&sizes[1])
                .filter(|(a, b)| a != b)
                .count()
        );
    }
}
