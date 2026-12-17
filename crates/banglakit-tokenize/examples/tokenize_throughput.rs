//! Rust-only throughput of the tokenizer on a text corpus, one text per line.
//!
//! ```text
//! cargo run --release -p banglakit-tokenize --example tokenize_throughput -- data/bn-100mb.txt [--limit-mb 20] [--batch]
//! ```
//!
//! Prints MB/s (MB = 10^6 bytes of input) for `sentences` and `words` per
//! line, single-threaded, plus sentence and token counts by kind. `--batch`
//! also times the batch functions (all cores) in chunks of 10 000 lines.
//! `--limit-mb N` reads only the first N MB (cut at a line end).

use std::collections::BTreeMap;
use std::error::Error;
use std::hint::black_box;
use std::io::Read;
use std::time::Instant;

use banglakit_tokenize::{Config, Locale, Tokenizer};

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
    let path = path.ok_or("usage: tokenize_throughput <corpus.txt> [--limit-mb N] [--batch]")?;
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

    let t = Tokenizer::new(Locale::BnBd, Config::default());

    let start = Instant::now();
    let mut n_sentences = 0usize;
    for line in &lines {
        n_sentences += black_box(t.sentences(line)).len();
    }
    report("sentences", "single", total, start.elapsed().as_secs_f64());

    let start = Instant::now();
    let mut n_tokens = 0usize;
    for line in &lines {
        n_tokens += black_box(t.words(line)).len();
    }
    report("words", "single", total, start.elapsed().as_secs_f64());

    if batch {
        let start = Instant::now();
        for chunk in lines.chunks(CHUNK) {
            black_box(t.sentences_batch(chunk));
        }
        report("sentences", "batch", total, start.elapsed().as_secs_f64());
        let start = Instant::now();
        for chunk in lines.chunks(CHUNK) {
            black_box(t.words_batch(chunk));
        }
        report("words", "batch", total, start.elapsed().as_secs_f64());
    }

    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for line in &lines {
        for w in t.words(line) {
            *kinds.entry(w.kind.to_string()).or_default() += 1;
        }
    }
    println!("  sentences: {n_sentences}, tokens: {n_tokens}");
    println!("  tokens by kind: {kinds:?}");
    Ok(())
}

#[expect(clippy::cast_precision_loss, reason = "MB figures only need ~3 digits")]
fn mb(bytes: usize) -> f64 {
    bytes as f64 / 1e6
}

fn report(what: &str, mode: &str, bytes: usize, secs: f64) {
    println!(
        "{what:<10} {mode:<6} {secs:>8.3} s  {:>9.1} MB/s",
        mb(bytes) / secs.max(f64::EPSILON)
    );
}
