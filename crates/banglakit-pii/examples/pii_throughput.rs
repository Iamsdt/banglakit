//! Rust-only throughput of the PII scanner on a text corpus, one text per line.
//!
//! ```text
//! cargo run --release -p banglakit-pii --example pii_throughput -- data/bn-100mb.txt [--limit-mb 20] [--batch]
//! ```
//!
//! Prints MB/s (MB = 10^6 bytes of input) for `scan` per line, single-threaded,
//! with the `bn-BD` and `bn-IN` defaults and with every kind enabled, plus
//! detection counts. `--batch` also times `scan_batch` (all cores) in chunks of
//! 10 000 lines. `--limit-mb N` reads only the first N MB (cut at a line end).

use std::error::Error;
use std::hint::black_box;
use std::io::Read;
use std::time::Instant;

use banglakit_pii::{Config, Locale, PiiKind, Scanner};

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

    let mut all = Config::default();
    all.kinds = Some(PiiKind::ALL.to_vec());
    let setups = [
        ("bn-BD", Scanner::new(Locale::BnBd, Config::default())),
        ("bn-IN", Scanner::new(Locale::BnIn, Config::default())),
        ("all-kinds", Scanner::new(Locale::BnBd, all)),
    ];
    for (name, s) in &setups {
        let start = Instant::now();
        let mut found = 0usize;
        for line in &lines {
            found += black_box(s.scan(line)).len();
        }
        report(name, "single", total, start.elapsed().as_secs_f64(), found);
        if batch {
            let start = Instant::now();
            let mut found = 0usize;
            for chunk in lines.chunks(CHUNK) {
                found += black_box(s.scan_batch(chunk))
                    .iter()
                    .map(Vec::len)
                    .sum::<usize>();
            }
            report(name, "batch", total, start.elapsed().as_secs_f64(), found);
        }
    }
    Ok(())
}

#[expect(clippy::cast_precision_loss, reason = "MB figures only need ~3 digits")]
fn mb(bytes: usize) -> f64 {
    bytes as f64 / 1e6
}

fn report(name: &str, mode: &str, bytes: usize, secs: f64, found: usize) {
    println!(
        "{name:<10} {mode:<6} {secs:>8.3} s  {:>9.1} MB/s  {found:>8} detections",
        mb(bytes) / secs.max(f64::EPSILON)
    );
}
