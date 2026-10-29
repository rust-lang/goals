# Implement "merged doctests" to save doctest time

| Metadata       |                                    |
| ---            | ---                                |
| Contact | [Guillaume Gomez][]                    |
| Status         | Accepted                           |
| Tracking issue | [rust-lang/goals#111](https://github.com/rust-lang/goals/issues/111) |
| Zulip channel  | N/A                                |
| Teams            | [rustdoc][] |
| Task owners      | [Guillaume Gomez][] |
[Guillaume Gomez][]: https://github.com/GuillaumeGomez

## Motivation

Most of the time in doctests is spent in compilation. Merging doctests and compiling them together allows to greatly reduce the overall amount of time.

### The next six months

* Finish reviewing the [pull request](https://github.com/rust-lang/rust/pull/126245)
* Run crater with the feature enabled by default.
* Merge it.

### The "shiny future" we are working towards

Merged doctests.

## Design axioms

N/A

## Ownership and team asks

**Owner:** [Guillaume Gomez][]

| Task             | Owner(s) or team(s) | Notes |
| ---------------- | ------------------- | ----- |
| Implementation   | [Guillaume Gomez][]     |       |
| Standard reviews | ![Team][] [rustdoc] |       |

## Frequently asked questions

None yet.

[Guillaume Gomez]: https://github.com/GuillaumeGomez


[rustdoc]: https://github.com/rust-lang/rust


[Team]: https://img.shields.io/badge/Team%20ask-red
