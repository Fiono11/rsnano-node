"""Redact and scan what grep cannot see in the anonymous bundle.

grep sees neither inside gzip files nor inside PDF streams, so make_anon_bundle.sh calls this:
  anon_deep_check.py redact <out>              redact operator names inside every .gz
  anon_deep_check.py scan <out> <terms file>   scan decompressed .gz and PDF text for terms
The scan needs pypdf for PDFs; without it, PDFs are reported as unchecked (exit status 1).
"""
import gzip
import re
import sys
from pathlib import Path

NAMES = [re.compile(rb"fiono[0-9]*\+?", re.I), re.compile(rb"ruimorais", re.I)]


def redact(out):
    changed = 0
    for f in out.rglob("*.gz"):
        raw = gzip.decompress(f.read_bytes())
        red = raw
        for pat in NAMES:
            red = pat.sub(b"anon", red)
        if red != raw:
            f.write_bytes(gzip.compress(red, mtime=0))
            changed += 1
    print(f"redacted inside {changed} .gz files")


def scan(out, terms_file):
    terms = [t.strip().lower() for t in terms_file.read_text().splitlines() if t.strip()]
    try:
        from pypdf import PdfReader
    except ImportError:
        PdfReader = None
    status = 0
    for f in sorted(out.rglob("*")):
        if not f.is_file() or f.suffix not in (".gz", ".pdf"):
            continue
        if f.suffix == ".gz":
            low = gzip.decompress(f.read_bytes()).lower()
        elif PdfReader is None:
            print(f"unchecked (no pypdf): {f}", file=sys.stderr)
            status = 1
            continue
        else:
            low = " ".join((p.extract_text() or "") for p in PdfReader(f).pages).lower().encode()
        found = [t for t in terms if t.encode() in low]
        if found:
            print(f"{len(found)} identity term(s) in {f}", file=sys.stderr)
            status = 1
    return status


if __name__ == "__main__":
    if sys.argv[1] == "redact":
        redact(Path(sys.argv[2]))
    else:
        sys.exit(scan(Path(sys.argv[2]), Path(sys.argv[3])))
