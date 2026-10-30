# Testing infra + contributors for a-mir-formality

| Metadata       |                                    |
| ---            | ---                                |
| Contact | [Niko Matsakis][]                      |
| Status         | Accepted                           |
| Tracking issue | [rust-lang/goals#122](https://github.com/rust-lang/goals/issues/122) |
| Zulip channel  | [#t-types/formality][channel]      |
| Teams            | [types][] |
| Task owners      | [Niko Matsakis][], and others, lcnr |

[channel]: https://rust-lang.zulipchat.com/#narrow/channel/402470-t-types.2Fformality

## Summary

The goal for a-mir-formality this year is to bootstrap it as a live, maintained project:

* Achieve 2 regular contributors from T-types in addition to [Niko Matsakis][]
* Support fuzz testing and/or the ability to test against rustc

## Motivation

### The status quo

Most communication and definition of Rust's type/trait system today takes place through informal argument and with reference to compiler internals. a-mir-formality offers a model of Rust at a much higher level, but it remains very incomplete compared to Rust and, thus far, it has been primarily developed by [Niko Matsakis][].

### The next six months

The goal for a-mir-formality this year is to bootstrap it as a live, maintained project:

* Achieve 2 regular contributors from T-types in addition to [Niko Matsakis][]
* Support fuzz testing and/or the ability to test against rustc

### The "shiny future" we are working towards

The eventual goal is for a-mir-formality to serve as the official model of how the Rust type system works.
We have found that having a model enables us to evaluate designs and changes much more quickly than trying to do everything in the real compiler.
We envision a-mir-formality being updated with new features prior to stabilization which will require it to be a living codebase with many contributors.
We also envision it being tested both through fuzzing and by comparing its results to the compiler to detect drift.

## Design axioms

* **Designed for exploration and extension by ordinary Rust developers.** Editing and maintaining formality should not require a PhD. We prefer lightweight formal methods over strong static proof.
* **Focused on the Rust's static checking.** There are many things that a-mir-formality could model. We are focused on those things that we need to evaluate Rust's static checks. This includes the type system and trait system.
* **Clarity over efficiency.** Formality's codebase is only meant to scale up to small programs. Efficiency is distinctly secondary.
* **The compiler approximates a-mir-formality, a-mir-formality approximates the truth.** Rust's type system is Turing Complete and cannot be fully evaluated. We expect the compiler to have safeguards (for example, overflow detection) that may be more conservative than those imposed by a-mir-formality. In other words, formality may accept some programs the compiler cannot evaluate for practical reasons. Similarly, formality will have to make approximations relative to the "platonic ideal" of what Rust's type system would accept.

## Ownership and team asks

**Owner:** [Niko Matsakis][]

We will require participation from at least 2 other members of T-types. Current candidates are lcnr + compiler-errors.

| Task             | Owner(s) or team(s)            | Notes |
| ---------------- | ------------------------------ | ----- |
| Implementation   | [Niko Matsakis][], lcnr, and others |       |
| Standard reviews | ![Team][] [types]              |       |

[Niko Matsakis]: https://github.com/nikomatsakis


[types]: https://github.com/rust-lang/types-team


[Team]: https://img.shields.io/badge/Team%20ask-red
