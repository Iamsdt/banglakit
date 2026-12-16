#!/usr/bin/env python3
"""Throughput baseline of third-party Bengali normalizers.

Libraries are used only as external black boxes.
- csebuetnlp: `normalizer.normalize(line)` with default arguments, per line.
- bnunicode: bnunicodenormalizer is word-level. Each line is split on
  whitespace, every word goes through `Normalizer()(word)["normalized"]`
  (None means the word is dropped), survivors are rejoined with one space.
  This is not equivalent to line-level cleaning; see the results notes.
Timing covers processing only (file reading excluded). MB = 10^6 bytes of UTF-8.
"""
import argparse, json, os, platform, time
from multiprocessing import Pool

_bn = None


def _csebuet_line(line):
    from normalizer import normalize
    return normalize(line)


def _bn_line(line):
    global _bn
    if _bn is None:
        from bnunicodenormalizer import Normalizer
        _bn = Normalizer()
    out = []
    for w in line.split():
        r = _bn(w)["normalized"]
        if r is not None:
            out.append(r)
    return " ".join(out)


def _chunk(args):
    fn, lines = args
    return [fn(l) for l in lines]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--corpus", required=True)
    ap.add_argument("--lib", choices=["csebuetnlp", "bnunicode"], required=True)
    ap.add_argument("--mode", choices=["single", "batch"], required=True)
    ap.add_argument("--limit-mb", type=float, default=None)
    a = ap.parse_args()
    fn = _csebuet_line if a.lib == "csebuetnlp" else _bn_line

    limit = int(a.limit_mb * 1e6) if a.limit_mb else None
    lines, total = [], 0
    with open(a.corpus, encoding="utf-8", newline="") as f:
        for line in f:
            b = len(line.encode("utf-8"))
            if limit is not None and total + b > limit:
                break
            lines.append(line.rstrip("\n"))
            total += b

    t0 = time.perf_counter()
    if a.mode == "single":
        for l in lines:
            fn(l)
    else:
        chunks = [(fn, lines[i:i + 1000]) for i in range(0, len(lines), 1000)]
        with Pool(os.cpu_count()) as p:
            for _ in p.imap_unordered(_chunk, chunks):
                pass
    dt = time.perf_counter() - t0
    print(json.dumps({
        "lib": a.lib, "mode": a.mode, "bytes": total, "seconds": round(dt, 3),
        "mb_per_s": round(total / 1e6 / dt, 3), "cpu_count": os.cpu_count(),
        "python": platform.python_version(),
    }))


if __name__ == "__main__":
    main()
