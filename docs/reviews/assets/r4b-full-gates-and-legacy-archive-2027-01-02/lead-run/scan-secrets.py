#!/usr/bin/env python3
"""Scan text files for credential-shaped strings; never print matched values."""
import os, re, sys
from pathlib import Path

PATTERNS = {
    'pem_private_key': re.compile(r'-----BEGIN (?:RSA |EC |OPENSSH |DSA |PGP )?PRIVATE KEY-----'),
    'aws_access_key': re.compile(r'\bAKIA[0-9A-Z]{16}\b'),
    'github_token': re.compile(r'\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9_]{20,}\b|\bgithub_pat_[A-Za-z0-9_]{20,}\b'),
    'slack_token': re.compile(r'\bxox[abprs]-[A-Za-z0-9-]{10,}\b'),
    'google_api_key': re.compile(r'\bAIza[0-9A-Za-z_-]{35}\b'),
    'openai_or_anthropic_sk': re.compile(r'\bsk-[A-Za-z0-9_-]{16,}\b'),
    'jwt': re.compile(r'\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b'),
}
SKIP_DIRS = {'.git', 'target', 'node_modules', '__pycache__'}

def scan(paths):
    scanned=0; skipped=0; hits=[]
    for arg in paths:
        base=Path(arg)
        files=[base] if base.is_file() else (base.rglob('*') if base.is_dir() else [])
        for p in files:
            if not p.is_file() or any(part in SKIP_DIRS for part in p.parts):
                continue
            try:
                data=p.read_bytes()
                if b'\x00' in data[:4096]:
                    skipped+=1; continue
                t=data.decode('utf-8')
            except (OSError, UnicodeDecodeError):
                skipped+=1; continue
            scanned+=1
            for name,rx in PATTERNS.items():
                for m in rx.finditer(t):
                    hits.append((name,str(p),m.start()))
    return scanned, skipped, hits

if __name__=='__main__':
    if len(sys.argv)<2:
        print('usage: scan-secrets.py PATH [PATH...]'); sys.exit(2)
    scanned,skipped,hits=scan(sys.argv[1:])
    print(f'files_scanned={scanned} binary_or_undecodable_skipped={skipped} hits={len(hits)}')
    for name,path,pos in hits[:50]:
        line=t_line=None
        try:
            text=Path(path).read_text(encoding='utf-8',errors='replace')
            line=text.count('\n',0,pos)+1
        except OSError:
            pass
        print(f'HIT pattern={name} file={path} line={line}')
    sys.exit(1 if hits else 0)
