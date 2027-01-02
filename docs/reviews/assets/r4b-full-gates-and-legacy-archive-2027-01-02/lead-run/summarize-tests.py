#!/usr/bin/env python3
"""Summarize cargo test logs without changing them."""
import re, sys
from pathlib import Path

for arg in sys.argv[1:]:
    p = Path(arg)
    t = p.read_text(encoding='utf-8', errors='replace')
    rows = re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out; finished in ([0-9.]+)s', t, re.M)
    bins = len(re.findall(r'^\s+Running ', t, re.M))
    docs = len(re.findall(r'^\s+Doc-tests ', t, re.M))
    failed = re.findall(r'^test (.+?) \.\.\. FAILED', t, re.M)
    ignored = re.findall(r'^test (.+?) \.\.\. ignored', t, re.M)
    passed = sum(int(r[1]) for r in rows)
    nfail = sum(int(r[2]) for r in rows)
    nign = sum(int(r[3]) for r in rows)
    secs = sum(float(r[6]) for r in rows)
    print(f'file={p}')
    print(f'  test_result_lines={len(rows)} test_binaries={bins} doc_test_binaries={docs} statuses={sorted(set(r[0] for r in rows))}')
    print(f'  passed={passed} failed={nfail} ignored={nign} failed_test_names={failed}')
    print(f'  test_elapsed_sum_seconds={secs:.2f}')
    if ignored:
        print(f'  ignored_test_lines={ignored}')
