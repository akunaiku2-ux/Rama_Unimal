#!/usr/bin/env python3
"""Smoke publik RAMA: tiga GET terbatas, tanpa kredensial atau respons mentah."""

from __future__ import annotations

import sys
import time
from urllib.error import HTTPError, URLError
from urllib.parse import urljoin
from urllib.request import HTTPRedirectHandler, Request, build_opener
from urllib.robotparser import RobotFileParser

BASE = "https://rama.unimal.ac.id"
UA = "RamaUnimalMobile/0.1.0 (+https://github.com/akunaiku2-ux/Rama_Unimal; klien tidak resmi)"
INTERVAL = 1.1
LIMIT = 4096


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def safe_mime(value: str) -> str:
    mime = value.split(";", 1)[0].strip().lower()
    if mime in {"text/plain", "text/html", "application/xhtml+xml"}:
        return mime
    return "<tipe>"


def html_marker(body: bytes) -> bool:
    return b"<html" in body.lower() or b"<!doctype html" in body.lower()


def robots_parser(body: bytes) -> RobotFileParser:
    parser = RobotFileParser()
    parser.set_url(urljoin(BASE, "/robots.txt"))
    parser.parse(body.decode("utf-8", errors="replace").splitlines())
    return parser


def fetch(path: str) -> tuple[int, str, bytes]:
    request = Request(urljoin(BASE, path), headers={"User-Agent": UA}, method="GET")
    try:
        with build_opener(NoRedirect()).open(request, timeout=15) as response:
            return response.status, safe_mime(response.headers.get("Content-Type", "")), response.read(LIMIT)
    except HTTPError as exc:
        return exc.code, safe_mime(exc.headers.get("Content-Type", "")), b""
    except (URLError, TimeoutError, OSError):
        return 0, "<tipe>", b""


def selftest() -> int:
    parser = robots_parser(b"User-agent: *\nDisallow: /cgi/\n")
    cases = [
        ("root_diizinkan", parser.can_fetch(UA, urljoin(BASE, "/")), True),
        ("panduan_diizinkan", parser.can_fetch(UA, urljoin(BASE, "/id/eprint/1/")), True),
        ("cgi_dilarang", parser.can_fetch(UA, urljoin(BASE, "/cgi/search")), False),
        ("mime_aman", safe_mime("Text/HTML; charset=utf-8"), "text/html"),
        ("mime_tidak_dikenal", safe_mime("private/value"), "<tipe>"),
        ("html_marker", html_marker(b"<!DOCTYPE HTML><html>"), True),
    ]
    failures = 0
    for name, actual, expected in cases:
        if actual != expected:
            failures += 1
            print(f"SELFTEST-GAGAL {name}")
    if failures:
        return 1
    print(f"SELFTEST-LULUS ({len(cases)} kasus)")
    return 0


def live() -> int:
    status, mime, body = fetch("/robots.txt")
    print(f"robots.txt status={status} type={mime}")
    if status != 200:
        return 1
    parser = robots_parser(body)
    print(f"robots /cgi/ diizinkan={parser.can_fetch(UA, urljoin(BASE, '/cgi/'))}")
    delay = parser.crawl_delay(UA) or 0
    if delay > 60:
        print("SKIP (robots Crawl-delay melebihi batas job)")
        return 0
    gap = max(INTERVAL, delay)
    failed = False
    for path in ("/", "/id/eprint/1/"):
        time.sleep(gap)
        if not parser.can_fetch(UA, urljoin(BASE, path)):
            print(f"{path} SKIP (robots)")
            continue
        status, mime, body = fetch(path)
        marker = html_marker(body)
        print(f"{path} status={status} type={mime} html={marker}")
        failed |= status != 200 or not marker
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(selftest() if "--selftest" in sys.argv[1:] else live())
