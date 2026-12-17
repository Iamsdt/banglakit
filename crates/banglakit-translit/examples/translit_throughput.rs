//! Rust-only throughput of the transliterator on generated romanized Bengali.
//!
//! ```text
//! cargo run --release -p banglakit-translit --example translit_throughput [-- --mb 20]
//! ```
//!
//! Builds about `--mb` MB (10^6 bytes, default 20) of Avro-typed text from a
//! fixed word list with a seeded generator (same text every run; one line =
//! 12 words, some digits, a URL every 50 lines), then prints MB/s of input for
//! `transliterate` per line (single thread) and `transliterate_batch` (all
//! cores, chunks of 10 000 lines).

use std::error::Error;
use std::hint::black_box;
use std::time::Instant;

use banglakit_translit::{Config, Locale, Transliterator};

const CHUNK: usize = 10_000;

const WORDS: &[&str] = &[
    "ami",
    "tumi",
    "apni",
    "amra",
    "tomra",
    "bangla",
    "bangladesh",
    "bhalo",
    "bhalO",
    "kemon",
    "achO",
    "achi",
    "shuvo",
    "nOtun",
    "bochor",
    "amar",
    "sOnar",
    "khub",
    "kotha",
    "Thik",
    "ache",
    "Dhaka",
    "kolkata",
    "ma",
    "baba",
    "bhai",
    "bondhu",
    "pani",
    "khabar",
    "bhat",
    "mach",
    "cha",
    "ghor",
    "bari",
    "shohor",
    "gram",
    "desh",
    "manush",
    "meye",
    "chele",
    "boi",
    "pORa",
    "lekha",
    "likhi",
    "bola",
    "kaj",
    "kori",
    "korchi",
    "jacchi",
    "khao",
    "din",
    "rat",
    "sokal",
    "bikel",
    "aj",
    "kal",
    "shomoy",
    "ghonTa",
    "kShoma",
    "shikkha",
    "porikkha",
    "biggan",
    "rritu",
    "krrishok",
    "ongko",
    "rong",
    "ingreji",
    "OUShodh",
    "ut``sob",
    "bidyut``",
    "korrkoT",
    "baRi",
    "aShaRh",
    "byakoron",
    "nodI",
    "shUnZo",
    "anondo",
    "gaRi",
    "haoya",
    "kheyechi",
    "abar",
    "kOmpiuTar",
    "ba^sh",
    "du:kho",
    "ki",
    "na",
    "hoy",
    "jabe",
    "eSho",
    "boshO",
    "dekho",
];

/// Small deterministic generator (xorshift64*), so the text is the same every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n).unwrap_or(1)).unwrap_or(0)
    }
}

fn generate(target: usize) -> Vec<String> {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut lines = Vec::new();
    let mut total = 0;
    while total < target {
        let mut line = String::with_capacity(96);
        for i in 0..12 {
            if i > 0 {
                line.push(' ');
            }
            if rng.below(20) == 0 {
                line.push_str(&rng.below(10_000).to_string());
            } else {
                line.push_str(WORDS.get(rng.below(WORDS.len())).copied().unwrap_or("ami"));
            }
        }
        if lines.len() % 50 == 0 {
            line.push_str(" https://example.com/x");
        }
        line.push('.');
        total += line.len();
        lines.push(line);
    }
    lines
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut mb: usize = 20;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mb" => mb = args.next().ok_or("--mb needs N")?.parse()?,
            other => return Err(format!("unknown argument {other:?}").into()),
        }
    }
    let lines = generate(mb * 1_000_000);
    let total: usize = lines.iter().map(String::len).sum();
    println!(
        "generated romanized Bengali: {:.1} MB, {} lines",
        mb_of(total),
        lines.len()
    );

    for locale in [Locale::BnBd, Locale::BnIn] {
        let t = Transliterator::new(locale, Config::default());
        let start = Instant::now();
        let mut out = 0usize;
        for line in &lines {
            out += black_box(t.transliterate(line)).len();
        }
        report(locale, "single", total, start.elapsed().as_secs_f64(), out);

        let start = Instant::now();
        let mut out = 0usize;
        for chunk in lines.chunks(CHUNK) {
            out += black_box(t.transliterate_batch(chunk))
                .iter()
                .map(String::len)
                .sum::<usize>();
        }
        report(locale, "batch", total, start.elapsed().as_secs_f64(), out);
    }
    Ok(())
}

#[expect(
    clippy::cast_precision_loss,
    reason = "byte counts far below 2^52 in a benchmark"
)]
fn mb_of(bytes: usize) -> f64 {
    bytes as f64 / 1e6
}

fn report(locale: Locale, mode: &str, total: usize, secs: f64, out: usize) {
    println!(
        "{locale} {mode:>6}: {:7.1} MB/s  ({secs:.2} s, output {:.1} MB)",
        mb_of(total) / secs,
        mb_of(out)
    );
}
