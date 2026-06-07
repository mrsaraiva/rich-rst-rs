# rich-rst-rs

A terminal renderer for [reStructuredText](https://docutils.sourceforge.io/rst.html) — a
Rust port of Python's [rich-rst](https://github.com/wasi-master/rich-rst), built on
[rich-rs](https://crates.io/crates/rich-rs).

> **Attribution.** rich-rst-rs is a derivative work: a Rust port of
> [rich-rst](https://github.com/wasi-master/rich-rst) by Wasi Master. All credit for the
> original design goes to the upstream author.

## Status

GitHub-only / work in progress — not published to crates.io. It vendors a copy of the
`parserst` reStructuredText parser under `vendor/` so the repository builds standalone.

## Build & Run

```sh
cargo run -- path/to/document.rst
cargo run -- --help
```

## License

Licensed under the [MIT License](LICENSE).
