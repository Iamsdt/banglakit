//! Rust-only throughput of the normalizer on a text corpus, one text per line.
//!
//! ```text
//! cargo run --release -p banglakit-normalize --example normalize_throughput -- data/bn-100mb.txt [--batch] [--per-rule] [--out DIR]
//! ```
//!
//! Prints MB/s (MB = 10^6 bytes of input) for the `Standard` and `Mt` profiles:
//! single-threaded `clean` per line, and with `--batch` also `clean_batch`
//! (all cores) in chunks of 10 000 lines.
//!
//! `--per-rule` also times each built-in rule on its own (single-threaded).
//! `--out DIR` writes the output of every measured pipeline to `DIR/<name>.txt`
//! (one cleaned line per input line), so two builds can be compared byte for byte.

use std::error::Error;
use std::hint::black_box;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use banglakit_normalize::text::{DigitsRule, PunctuationRule, WhitespaceRule};
use banglakit_normalize::unicode::{
    FormRule, KhandaTaRule, NuktaRule, SignOrderRule, ZeroWidthRule,
};
use banglakit_normalize::web::{EmailRule, EmojiRule, UrlRule};
use banglakit_normalize::{
    Config, DigitStyle, Form, Locale, Normalizer, NuktaStyle, Profile, PunctStyle, Replace, Rule,
};

const CHUNK: usize = 10_000;

fn main() -> Result<(), Box<dyn Error>> {
    let mut path = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut batch = false;
    let mut per_rule = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--batch" => batch = true,
            "--per-rule" => per_rule = true,
            "--out" => out_dir = Some(args.next().ok_or("--out needs a directory")?.into()),
            _ => path = Some(arg),
        }
    }
    let path = path.ok_or("usage: throughput <corpus.txt> [--batch] [--per-rule] [--out DIR]")?;
    let text = std::fs::read_to_string(&path)?;
    let lines: Vec<&str> = text.lines().collect();
    let bytes: usize = lines.iter().map(|l| l.len()).sum();
    println!(
        "corpus: {path} ({:.1} MB, {} lines), {} threads",
        mb(bytes),
        lines.len(),
        rayon_threads()
    );
    if let Some(dir) = &out_dir {
        std::fs::create_dir_all(dir)?;
    }

    for profile in [Profile::Standard, Profile::Mt] {
        let n = Normalizer::new(Locale::BnBd, Config::from_profile(profile));
        let name = profile.to_string();

        let start = Instant::now();
        for line in &lines {
            black_box(n.clean(line));
        }
        report(&name, "single", bytes, start.elapsed().as_secs_f64());

        if batch {
            let start = Instant::now();
            for chunk in lines.chunks(CHUNK) {
                black_box(n.clean_batch(chunk));
            }
            report(&name, "batch", bytes, start.elapsed().as_secs_f64());
        }
        if let Some(dir) = &out_dir {
            write_output(&n, &lines, dir, &name)?;
        }
    }

    if per_rule {
        for (name, rule) in single_rules() {
            let n = Normalizer::with_rules(Locale::BnBd, vec![rule]);
            let start = Instant::now();
            for line in &lines {
                black_box(n.clean(line));
            }
            report(name, "single", bytes, start.elapsed().as_secs_f64());
            if let Some(dir) = &out_dir {
                write_output(&n, &lines, dir, name)?;
            }
        }
    }
    Ok(())
}

/// Every built-in rule on its own, with a non-`Keep` option where it has one.
fn single_rules() -> Vec<(&'static str, Box<dyn Rule>)> {
    let token = || Replace::Token("<X>".into());
    vec![
        ("form_nfc", Box::new(FormRule::new(Form::Nfc))),
        ("form_nfkc", Box::new(FormRule::new(Form::Nfkc))),
        ("khanda_ta", Box::new(KhandaTaRule::new())),
        ("zero_width", Box::new(ZeroWidthRule::new())),
        ("sign_order", Box::new(SignOrderRule::new())),
        ("nukta", Box::new(NuktaRule::new(NuktaStyle::Composed))),
        ("email", Box::new(EmailRule::new(token()))),
        ("url", Box::new(UrlRule::new(token()))),
        ("emoji_token", Box::new(EmojiRule::new(token()))),
        ("emoji_remove", Box::new(EmojiRule::new(Replace::Remove))),
        ("digits", Box::new(DigitsRule::new(DigitStyle::Ascii))),
        (
            "punct_std",
            Box::new(PunctuationRule::new(PunctStyle::Standard)),
        ),
        (
            "punct_ascii",
            Box::new(PunctuationRule::new(PunctStyle::Ascii)),
        ),
        ("whitespace", Box::new(WhitespaceRule::new())),
    ]
}

fn write_output(
    n: &Normalizer,
    lines: &[&str],
    dir: &std::path::Path,
    name: &str,
) -> Result<(), Box<dyn Error>> {
    let mut w = std::io::BufWriter::new(std::fs::File::create(dir.join(format!("{name}.txt")))?);
    for line in lines {
        w.write_all(n.clean(line).as_bytes())?;
        w.write_all(b"\n")?;
    }
    w.flush()?;
    Ok(())
}

#[expect(clippy::cast_precision_loss, reason = "MB figures only need ~3 digits")]
fn mb(bytes: usize) -> f64 {
    bytes as f64 / 1e6
}

fn report(name: &str, mode: &str, bytes: usize, secs: f64) {
    println!(
        "{name:<12} {mode:<6} {secs:>8.3} s  {:>9.1} MB/s",
        mb(bytes) / secs.max(f64::EPSILON)
    );
}

fn rayon_threads() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}
