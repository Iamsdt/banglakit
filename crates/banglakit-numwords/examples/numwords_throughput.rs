//! Rust-only throughput of the verbalizer on a text corpus, one text per line.
//!
//! ```text
//! cargo run --release -p banglakit-numwords --example numwords_throughput -- data/bn-100mb.txt [--limit-mb 20] [--batch]
//! ```
//!
//! Prints MB/s (MB = 10^6 bytes of input) for `verbalize` per line,
//! single-threaded, for `bn-BD` and `bn-IN`, plus how many spans each
//! verbalizer replaced. `--batch` also times `verbalize_batch` (all cores) in
//! chunks of 10 000 lines. `--limit-mb N` reads only the first N MB (cut at a
//! line end).

use std::collections::BTreeMap;
use std::error::Error;
use std::hint::black_box;
use std::io::Read;
use std::time::Instant;

use banglakit_numwords::{Config, Locale, Verbalizer};

const CHUNK: usize = 10_000;

fn main() -> Result<(), Box<dyn Error>> {
    let mut path = None;
    let mut batch = false;
    let mut limit_mb: Option<u64> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--batch" => batch = true,
            "--limit-mb" => limit_mb = Some(args.next().ok_or("--limit-mb needs N")?.parse()?),
            _ => path = Some(arg),
        }
    }
    let path = path.ok_or("usage: throughput <corpus.txt> [--limit-mb N] [--batch]")?;
    let mut bytes = Vec::new();
    let file = std::fs::File::open(&path)?;
    match limit_mb {
        Some(n) => file.take(n * 1_000_000).read_to_end(&mut bytes)?,
        None => std::io::BufReader::new(file).read_to_end(&mut bytes)?,
    };
    // Cut at the last newline so no line (or UTF-8 char) is split.
    if let Some(i) = bytes.iter().rposition(|b| *b == b'\n') {
        bytes.truncate(i);
    }
    let text = String::from_utf8(bytes)?;
    let lines: Vec<&str> = text.lines().collect();
    let total: usize = lines.iter().map(|l| l.len()).sum();
    println!(
        "corpus: {path} ({:.1} MB, {} lines)",
        mb(total),
        lines.len()
    );

    for locale in [Locale::BnBd, Locale::BnIn] {
        let v = Verbalizer::new(locale, Config::default());
        let start = Instant::now();
        let mut out_bytes = 0usize;
        for line in &lines {
            out_bytes += black_box(v.verbalize(line)).len();
        }
        report(
            locale,
            "single",
            total,
            start.elapsed().as_secs_f64(),
            out_bytes,
        );
        if batch {
            let start = Instant::now();
            let mut out_bytes = 0usize;
            for chunk in lines.chunks(CHUNK) {
                out_bytes += black_box(v.verbalize_batch(chunk))
                    .iter()
                    .map(String::len)
                    .sum::<usize>();
            }
            report(
                locale,
                "batch",
                total,
                start.elapsed().as_secs_f64(),
                out_bytes,
            );
        }
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for line in &lines {
            for r in v.explain(line) {
                *counts.entry(r.verbalizer.to_string()).or_default() += 1;
            }
        }
        println!("  replacements: {counts:?}");
    }
    Ok(())
}

#[expect(clippy::cast_precision_loss, reason = "MB figures only need ~3 digits")]
fn mb(bytes: usize) -> f64 {
    bytes as f64 / 1e6
}

fn report(locale: Locale, mode: &str, bytes: usize, secs: f64, out: usize) {
    println!(
        "{locale:<6} {mode:<6} {secs:>8.3} s  {:>9.1} MB/s  (output {:.1} MB)",
        mb(bytes) / secs.max(f64::EPSILON),
        mb(out)
    );
}
