#!/usr/bin/env python3
"""Menyusun laporan CI (ci-report.md) dari hasil run GitHub Actions.

Isi: status setiap job dan langkah, ringkasan galat rustc/Gradle, serta ekor log
langkah yang gagal. Semua keluaran diredaksi (alamat email dan token disamarkan);
tidak ada rahasia yang ikut dicetak.

Pemakaian: python3 scripts/ci/ci_report.py > ci-report.md
           python3 scripts/ci/ci_report.py --logs-dir outbox/logs
Butuh env: GH_TOKEN (GITHUB_TOKEN bawaan runner), GITHUB_REPOSITORY, GITHUB_RUN_ID.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

TAIL_LINES = 60
REDACTIONS = [
    (re.compile(r"[\w.+-]+@[\w-]+\.[\w.-]+"), "<email>"),
    (re.compile(r"\bgh[pousr]_[A-Za-z0-9]{20,}\b"), "<token>"),
    (re.compile(r"\bgithub_pat_[A-Za-z0-9_]{20,}\b"), "<token>"),
    (re.compile(r"\bAKIA[0-9A-Z]{16}\b"), "<token>"),
    (re.compile(r"\beyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\b"), "<token>"),
    (re.compile(r"(?i)(password|passwd|secret|token)(\s*[:=]\s*)\S+"), r"\1\2<redacted>"),
]
ERROR_HINT = re.compile(
    r"(^error(\[E\d+\])?:|error: could not compile|FAILURE: Build failed|"
    r"^\* What went wrong:|e: file:|Execution failed|panicked at|test result: FAILED|"
    r"^\s+--> |Caused by:|Ran \d+ tests?.*FAILED)",
    re.MULTILINE,
)


def _run(cmd: list[str]) -> subprocess.CompletedProcess:
    """Jalankan perintah tanpa membiarkan byte tak-valid menghancurkan laporan."""
    return subprocess.run(
        cmd, check=False, capture_output=True, encoding="utf-8", errors="replace"
    )


def gh_json(endpoint: str) -> dict:
    out = _run(["gh", "api", endpoint])
    if out.returncode != 0 or not out.stdout.strip():
        return {}
    try:
        data = json.loads(out.stdout)
    except json.JSONDecodeError:
        return {}
    return data if isinstance(data, dict) else {}


def gh_text(endpoint: str) -> str:
    out = _run(["gh", "api", endpoint])
    return out.stdout if out.returncode == 0 else ""


def job_log(repo: str, run_id: str, job: dict, diagnostics: list[str]) -> str:
    """Log lengkap satu job: lewat API, lalu lewat `gh run view` sebagai cadangan."""
    endpoint = f"repos/{repo}/actions/jobs/{job['id']}/logs"
    proc = _run(["gh", "api", endpoint, "--allow-escape-sequences"])
    if proc.returncode == 0 and proc.stdout.strip():
        return proc.stdout
    fallback = _run(
        [
            "gh",
            "run",
            "view",
            run_id,
            "--repo",
            repo,
            "--job",
            str(job["id"]),
            "--log",
            "--allow-escape-sequences",
        ]
    )
    diagnostics.append(
        f"{job.get('name')}: api rc={proc.returncode} bytes={len(proc.stdout)}; "
        f"fallback rc={fallback.returncode} bytes={len(fallback.stdout)}; "
        f"stderr={proc.stderr.strip()[:200]!r}"
    )
    return fallback.stdout


def redact(text: str) -> str:
    for pattern, replacement in REDACTIONS:
        text = pattern.sub(replacement, text)
    return text


def dump_logs(
    repo: str, run_id: str, jobs: list[dict], logs_dir: Path, diagnostics: list[str]
) -> None:
    """Menyimpan log lengkap setiap job (diredaksi) ke berkas terpisah."""
    logs_dir.mkdir(parents=True, exist_ok=True)
    for job in jobs:
        slug = re.sub(r"[^A-Za-z0-9.-]+", "_", job.get("name", "job"))[:80]
        log = redact(job_log(repo, run_id, job, diagnostics))
        if log.strip():
            (logs_dir / f"{slug}.log").write_text(log, encoding="utf-8")


def main() -> int:
    cli = argparse.ArgumentParser()
    cli.add_argument("--logs-dir", default="")
    args = cli.parse_args()

    repo = os.environ.get("GITHUB_REPOSITORY", "")
    run_id = os.environ.get("GITHUB_RUN_ID", "")
    diagnostics: list[str] = []
    sha = os.environ.get("GITHUB_SHA", "")
    ref = os.environ.get("GITHUB_REF", "")
    if not repo or not run_id:
        print("ci_report: GITHUB_REPOSITORY/GITHUB_RUN_ID tidak tersedia", file=sys.stderr)
        return 1

    jobs = gh_json(f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=100").get("jobs", [])
    lines = [
        "# Laporan CI",
        "",
        f"- Run: [{run_id}](https://github.com/{repo}/actions/runs/{run_id})",
        f"- Referensi: `{ref}`",
        f"- Commit: `{sha[:12]}`",
        "",
        "| Job | Kesimpulan |",
        "| --- | --- |",
    ]
    for job in jobs:
        conclusion = job.get("conclusion") or job.get("status") or "?"
        lines.append(f"| {job.get('name', '?')} | {conclusion} |")

    failed_any = False
    for job in jobs:
        if job.get("conclusion") == "success":
            continue
        failed_any = True
        lines += ["", f"## {job.get('name', '?')}", ""]
        try:
            _job_section(repo, job, lines)
        except Exception as exc:  # laporan parsial lebih baik daripada kegagalan total
            lines += ["", f"(galat menyusun bagian ini: {type(exc).__name__})", ""]
    if not failed_any:
        lines += ["", "Semua job berhasil.", ""]

    if args.logs_dir:
        try:
            dump_logs(repo, run_id, jobs, Path(args.logs_dir), diagnostics)
            (Path(args.logs_dir) / "_diagnostics.txt").write_text("\n".join(diagnostics))
        except Exception as exc:
            diagnostics.append(f"dump_logs gagal: {type(exc).__name__}: {exc}")

    report = "\n".join(lines) + "\n"
    sys.stdout.write(report)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as handle:
            handle.write(report)
    return 0


def _job_section(repo: str, job: dict, lines: list[str]) -> None:
        for step in job.get("steps", []):
            conclusion = step.get("conclusion") or step.get("status") or "?"
            mark = "x" if conclusion == "failure" else " "
            lines.append(f"- [{mark}] {step.get('name', '?')} — {conclusion}")
            if conclusion != "failure":
                continue
            log = redact(
                gh_text(f"repos/{repo}/actions/jobs/{job['id']}/logs")
            )
            hints = [m.group(0).strip() for m in ERROR_HINT.finditer(log)]
            if hints:
                lines += ["", "Ringkasan galat:", "", "```"]
                lines += [f"- {hint[:300]}" for hint in hints[:40]]
                lines += ["```"]
            tail = log.strip("\n").splitlines()[-TAIL_LINES:]
            lines += ["", f"Ekor log (maks. {TAIL_LINES} baris, diredaksi):", "", "```text"]
            lines += [line[:400] for line in tail]
            lines += ["```"]


if __name__ == "__main__":
    sys.exit(main())
