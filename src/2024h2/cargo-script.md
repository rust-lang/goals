# Stabilize cargo-script

| Metadata       |                                    |
| ---            | ---                                |
| Contact | [Ed Page][]                           |
| Status         | Accepted                           |
| Tracking issue | [rust-lang/goals#119](https://github.com/rust-lang/goals/issues/119) |
| Zulip channel  | N/A                                |
| Teams            | [cargo][], [lang][] |
| Task owners      | [Ed Page][] |

## Summary

Stabilize support for "cargo script", the ability to have a single file that contains both Rust code and a `Cargo.toml`.

## Motivation

Being able to have a Cargo package in a single file can reduce friction in development and communication,
improving bug reports, educational material, prototyping, and development of small utilities.

### The status quo

Today, at minimum a Cargo package is at least two files (`Cargo.toml` and either `main.rs` or `lib.rs`).
The `Cargo.toml` has several required fields.

To share this in a bug report, people resort to
- Creating a repo and sharing it
- A shell script that cats out to multiple files
- Manually specifying each file
- Under-specifying the reproduction case (likely the most common due to being the easiest)

To create a utility, a developer will need to run `cargo new`, update the
`Cargo.toml` and `main.rs`, and decide on a strategy to run this (e.g. a shell
script in the path that calls `cargo run --manifest-path ...`).

### The next six months

The support is already implemented on nightly.
The goal is to stabilize support.
With [RFC #3502](https://github.com/rust-lang/rfcs/pull/3502) and [RFC #3503](https://github.com/rust-lang/rfcs/pull/3503) approved, the next steps are being tracked in [rust-lang/cargo#12207](https://github.com/rust-lang/cargo/issues/12207).

At a high-level, this is
- Add support to the compiler for the frontmatter syntax
- Add support in Cargo for scripts as a "source"
- Polish

## Design axioms

- In the trivial case, there should be no boilerplate.  The boilerplate should scale with the application's complexity.
- A script with a couple of dependencies should feel pleasant to develop without copy/pasting or scaffolding generators.
- We don't need to support everything that exists today because we have multi-file packages.


## Ownership and team asks

**Owner:** epage

| Task                   | Owner(s) or team(s)      | Notes |
| ---------------------- | ------------------------ | ----- |
| Implementation         | [Ed Page][]                   |       |
| Stabilization decision | ![Team][] [lang] [cargo] |       |

[Ed Page]: https://github.com/epage


[cargo]: https://github.com/rust-lang/cargo
[lang]: http://github.com/rust-lang/lang-team


[Team]: https://img.shields.io/badge/Team%20ask-red
