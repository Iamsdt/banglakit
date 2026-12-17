#!/usr/bin/env python3
"""Run every benchmark on one corpus and print a markdown table.

    python bench/run_all.py --corpus data/bn-100mb.txt [--skip-reference]

Setup (once, from the repo root):
    uv venv bench/.venv                       # see bench/pyproject.toml for reference libs
    uv pip install --python bench/.venv/bin/python .   # banglakit, release build

All Python numbers (banglakit and references) use the same interpreter
(--python, default bench/.venv/bin/python). The Rust-only rows come from
`cargo run --release -p banglakit-normalize --example normalize_throughput`.
MB = 10^6 bytes of UTF-8 input; timing excludes reading the file.
Python rows count the line's trailing newline, Rust rows do not (<0.2% apart).
"""
import argparse, datetime, json, os, platform, re, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHUNK = 10_000
PROFILES = ["standard", "mt"]


def worker(corpus, profile):
    """Runs inside the benchmark interpreter; prints one JSON list."""
    from banglakit.normalize import Normalizer

    with open(corpus, encoding="utf-8", newline="") as f:
        lines = [l.rstrip("\n") for l in f]
    total = sum(len(l.encode("utf-8")) + 1 for l in lines)
    n = Normalizer(profile=profile)
    res = []
    t0 = time.perf_counter()
    for l in lines:
        n.clean(l)
    res.append(("single", time.perf_counter() - t0))
    t0 = time.perf_counter()
    for i in range(0, len(lines), CHUNK):
        n.clean_batch(lines[i:i + CHUNK])
    res.append(("batch", time.perf_counter() - t0))
    print(json.dumps([{"mode": m, "seconds": s, "mb_per_s": total / 1e6 / s} for m, s in res]))


def run(cmd, **kw):
    print("+", " ".join(cmd), file=sys.stderr)
    r = subprocess.run(cmd, capture_output=True, text=True, cwd=ROOT, **kw)
    if r.returncode:
        sys.exit(f"command failed ({r.returncode}): {' '.join(cmd)}\n{r.stderr}")
    return r.stdout


def rust_rows(corpus):
    rows = []
    for extra in ([], ["--batch"]):
        out = run(["cargo", "run", "--release", "-q", "-p", "banglakit-normalize",
                   "--example", "normalize_throughput", "--", corpus, *extra])
        for m in re.finditer(r"^(\w+)\s+(single|batch)\s+([\d.]+) s\s+([\d.]+) MB/s", out, re.M):
            if extra and m.group(2) == "single":
                continue  # already measured in the first run
            rows.append(("banglakit (Rust)", m.group(1).lower(), m.group(2), float(m.group(4))))
    return rows


def machine():
    cpu = "unknown"
    try:
        for l in open("/proc/cpuinfo"):
            if l.startswith("model name"):
                cpu = l.split(":", 1)[1].strip()
                break
    except OSError:
        pass
    return f"{cpu}, {os.cpu_count()} logical cores, {platform.system()} {platform.release()}"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--corpus", required=True)
    ap.add_argument("--skip-reference", action="store_true")
    ap.add_argument("--python", default=os.path.join(ROOT, "bench/.venv/bin/python"))
    ap.add_argument("--worker", choices=PROFILES, help=argparse.SUPPRESS)
    a = ap.parse_args()
    if a.worker:
        return worker(a.corpus, a.worker)
    corpus = os.path.abspath(a.corpus)

    rows = rust_rows(corpus)
    for p in PROFILES:
        out = run([a.python, os.path.abspath(__file__), "--corpus", corpus, "--worker", p])
        for r in json.loads(out):
            rows.append(("banglakit (Python)", p, r["mode"], r["mb_per_s"]))
    if not a.skip_reference:
        for lib in ["csebuetnlp", "bnunicode"]:
            for mode in ["single", "batch"]:
                out = run([a.python, os.path.join(ROOT, "bench/baseline.py"),
                           "--corpus", corpus, "--lib", lib, "--mode", mode])
                rows.append((lib, "default", mode, json.loads(out)["mb_per_s"]))

    base = next((r[3] for r in rows if r[0] == "csebuetnlp" and r[2] == "single"), None)
    size = os.path.getsize(corpus)
    date = datetime.date.today().isoformat()
    md = [f"# Benchmark v0.1 ({date})", "",
          f"Machine: {machine()}.",
          f"Python {platform.python_version()} (runner) / interpreter `{a.python}`.",
          f"Corpus: `{os.path.basename(corpus)}`, {size:,} bytes. MB = 10^6 bytes; file read excluded.",
          f"Batch: banglakit `clean_batch` in chunks of {CHUNK} lines (all cores); "
          "reference libs use `multiprocessing.Pool` (see bench/baseline.py).", "",
          "| lib | profile | mode | MB/s | speedup vs csebuetnlp single |", "|---|---|---|---|---|"]
    for lib, prof, mode, v in rows:
        sp = f"{v / base:.1f}x" if base else "n/a"
        md.append(f"| {lib} | {prof} | {mode} | {v:.3f} | {sp} |")
    text = "\n".join(md) + "\n"
    print(text)
    os.makedirs(os.path.join(ROOT, "bench/results"), exist_ok=True)
    with open(os.path.join(ROOT, f"bench/results/{date}-v0.1.md"), "w", encoding="utf-8") as f:
        f.write(text)


if __name__ == "__main__":
    main()
