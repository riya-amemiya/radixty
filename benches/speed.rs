use std::hint::black_box;
use std::time::{Duration, Instant};

use base64::engine::{Engine, Simd, general_purpose};

const RUNS: usize = 30;

const BYTES_PER_RUN: u32 = 4 << 20;

const SIZES: [(&str, u32); 5] = [
    ("44 B", 44),
    ("1 KiB", 1 << 10),
    ("64 KiB", 64 << 10),
    ("1 MiB", 1 << 20),
    ("16 MiB", 16 << 20),
];

type Call<'a> = &'a dyn Fn(&[u8]) -> Vec<u8>;

fn bytes(size: u32) -> Vec<u8> {
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    (0..size)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed.to_le_bytes()[3]
        })
        .collect()
}

fn rates(size: u32, input: &[u8], calls: [Call; 3]) -> [f64; 3] {
    let repeats = (BYTES_PER_RUN / size).max(1);
    let mut best = [Duration::MAX; 3];
    for _ in 0..RUNS {
        for (best, call) in best.iter_mut().zip(calls) {
            let start = Instant::now();
            for _ in 0..repeats {
                black_box(call(black_box(input)));
            }
            *best = start.elapsed().min(*best);
        }
    }
    best.map(|time| f64::from(size) * f64::from(repeats) / time.as_secs_f64() / f64::from(1 << 20))
}

fn main() {
    let scalar = general_purpose::STANDARD;
    let simd = Simd::standard(general_purpose::PAD);
    println!("| MiB/s of decoded bytes | radixty | base64 `STANDARD` | base64 `Simd` |");
    println!("| --- | --- | --- | --- |");
    for (name, size) in SIZES {
        let bytes = bytes(size);
        let text = radixty::encode(&bytes);
        assert_eq!(text, scalar.encode(&bytes).as_bytes());
        assert_eq!(radixty::decode(&text).as_deref(), Ok(&bytes[..]));
        let encode = rates(
            size,
            &bytes,
            [
                &radixty::encode,
                &|bytes| scalar.encode(bytes).into_bytes(),
                &|bytes| simd.encode(bytes).into_bytes(),
            ],
        );
        let decode = rates(
            size,
            &text,
            [
                &|text| radixty::decode(text).unwrap(),
                &|text| scalar.decode(text).unwrap(),
                &|text| simd.decode(text).unwrap(),
            ],
        );
        for (call, [ours, scalar, simd]) in [("encode", encode), ("decode", decode)] {
            println!("| {call} {name} | {ours:.0} | {scalar:.0} | {simd:.0} |");
        }
    }
}
