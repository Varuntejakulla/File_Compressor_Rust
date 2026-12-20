<div align="center">

# Rust Compressor

**Compress any file. Decompress it back. Beautiful, interactive, safe.**

A simple interactive gzip file compressor written in Rust.
No command-line arguments needed — everything is done through
friendly, colorful prompts.

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![MIT license](https://img.shields.io/badge/license-MIT-f4c430?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue?style=flat-square)]()

<sub>**English** · [简体中文](docs/readme/README_zh.md) · [日本語](docs/readme/README_ja.md) · [한국어](docs/readme/README_ko.md) · [Español](docs/readme/README_es.md) · [Français](docs/readme/README_fr.md) · [Deutsch](docs/readme/README_de.md)</sub>

<a href="#get-started"><img alt="Get started" src="https://img.shields.io/badge/Get%20started-4493F8?style=for-the-badge" height="40"></a> <a href="#how-to-run"><img alt="How to run" src="https://img.shields.io/badge/How%20to%20run-5865F2?style=for-the-badge" height="40"></a> <a href="#documentation"><img alt="Documentation" src="https://img.shields.io/badge/Documentation-000000?style=for-the-badge" height="40"></a>

<br />

<img src="docs/assets/readme/hero.png" alt="The Rust Compressor menu: Compress a file, Decompress a file, Exit. Below it, a completed compression showing 240.31 KB → 91.44 KB, 38.1% of original, saved 148.87 KB." width="1000" />

<sub>Compressing a real file in the interactive terminal UI. The result comes with size statistics and bytes saved.</sub>

</div>

## What Rust Compressor does

Have a file you want to shrink or archive? Rust Compressor wraps it in a
gzip `.gz` file and later restores it byte-for-byte. It runs entirely on your
computer, works on Windows, macOS and Linux, and tells you exactly what
happened — original size, compressed size, ratio, and bytes saved.

- **Compress** any file to `.gz` (gzip)
- **Decompress** `.gz` back to its original form
- **Interactive** — no CLI flags to remember
- **Safe** — pre-flight checks before touching the filesystem

## Get started

Install [Rust](https://rustup.rs), then from the `compressor/` folder:

```bash
cargo run