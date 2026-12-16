//! Rust-only throughput of the normalizer on a text corpus, one text per line.
//!
//! ```text
//! cargo run --release -p banglakit-normalize --example throughput -- data/bn-100mb.txt [--batch]
//! ```
//!
//! Prints MB/s (MB = 10^6 bytes of input) for the `Standard` and `Mt` profiles:
//! single-threaded `clean` per line, and with `--batch` also `clean_batch`
//! (all cores) in chunks of 10 000 lines.

use std::error::Error;
use std::hint::black_box;
use std::time::Instant;

use banglakit_normalize::{Config, Locale, Normalizer, Profile};

const CHUNK: usize = 10_000;

fn main() -> Result<(), Box<dyn Error>> {
    let mut path = None;
    let mut batch = false;
    for arg in std::env::args().skip(1) {
        if arg == "--batch" {
            batch = true;
        } else {
            path = Some(arg);
        }
    }
    let path = path.ok_or("usage: throughput <corpus.txt> [--batch]")?;
    let text = std::fs::read_to_string(&path)?;
    let lines: Vec<&str> = text.lines().collect();
    let bytes: usize = lines.iter().map(|l| l.len()).sum();
    println!(
        "corpus: {path} ({:.1} MB, {} lines), {} threads",
        mb(bytes),
        lines.len(),
        rayon_threads()
    );

    for profile in [Profile::Standard, Profile::Mt] {
        let n = Normalizer::new(Locale::BnBd, Config::from_profile(profile));

        let start = Instant::now();
        for line in &lines {
            black_box(n.clean(line));
        }
        report(profile, "single", bytes, start.elapsed().as_secs_f64());

        if batch {
            let start = Instant::now();
            for chunk in lines.chunks(CHUNK) {
                black_box(n.clean_batch(chunk));
            }
            report(profile, "batch", bytes, start.elapsed().as_secs_f64());
        }
    }
    Ok(())
}

#[expect(clippy::cast_precision_loss, reason = "MB figures only need ~3 digits")]
fn mb(bytes: usize) -> f64 {
    bytes as f64 / 1e6
}

fn report(profile: Profile, mode: &str, bytes: usize, secs: f64) {
    println!(
        "{profile:<8} {mode:<6} {secs:>8.3} s  {:>9.1} MB/s",
        mb(bytes) / secs.max(f64::EPSILON)
    );
}

fn rayon_threads() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}
