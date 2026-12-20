# Improving reproducibility in rustc and the Rust toolchain

| Metadata | |
| --- | --- |
| Contact | @paradoxicalguy |
| Status | Proposed |
| Timespan | 2027 |
| What and why | Make reproducibility regressions easier to catch in rustc and give contributors a way to check the compiler Rust ships. |
| Zulip channel | [#t-compiler > Checking reproducibility of rustc](https://rust-lang.zulipchat.com/#narrow/channel/131828-t-compiler/topic/Checking.20reproducibility.20of.20rustc) , [#t-compiler > hermetic and reproducible builds for long term](https://rust-lang.zulipchat.com/#narrow/channel/131828-t-compiler/topic/Hermetic.20and.20reproducible.20builds.20for.20the.20long.20term.3F/with/652967822)|

## Summary

I’ll investigate and fix reproducibility bugs in rustc, add regression tests and document which outputs we expect to remain identical when build conditions change. I’ll also attempt to reproduce an official Linux nightly using the profile-guided optimization (PGO) data Rust publishes with it.

## Motivation

I’ve spent a good part of the past year building the Rust compiler twice. Well, considerably more than twice, but usually in pairs.

A question I keep coming back to is what exactly we mean by “the same build”. If I move my checkout and remap the paths, should I get the same binary? What if I give rustc a few more threads? What if all I did was install `rust-src`?

These questions connect work on format string diagnostics, [sysroot path remapping](https://github.com/rust-lang/rust/pull/166923) and [parallel metadata encoding](https://github.com/rust-lang/rust/pull/167323). Compiler contributors need to know which properties their changes should preserve. Build systems need to know which inputs can affect an artifact before they reuse it on another machine.

### The status quo

Rust already has substantial support for reproducible builds through rustc’s `--remap-path-prefix` and `--remap-path-scope` and Cargo’s `trim-paths`. These address many of the differences introduced by building in different directories. However, the availability of dependency sources can still affect the resulting artifacts, independently of path remapping.

Consider a crate that calls a macro defined in a dependency. In [#167367](https://github.com/rust-lang/rust/issues/167367), rustc looks for the dependency’s source to locate a format string more precisely. Whether that lookup succeeds can change the downstream crate’s strict version hash, even though the source file is absent from `--emit=dep-info`. Two workers can therefore agree on every listed input and still produce different crate hashes.

Beyond source availability, there are still platform-specific and parallel compilation issues to address. We already [compare builds across directories](https://github.com/rust-lang/rust/blob/main/tests/run-make/reproducible-build/rmake.rs) and [repeat compilations with the parallel frontend](https://github.com/rust-lang/rust/tree/main/tests/run-make/parallel-reproducible-build). Coverage varies by platform and artifact. For example, the cross-directory test skips Windows executables and runs the Windows `rlib` cases [without debug information](https://github.com/rust-lang/rust/issues/129117). The [tracking issue](https://github.com/rust-lang/rust/issues/129080) collects reports, but it takes work to establish which cases still reproduce and which have tests.

The compiler itself raises a further question. Even if two local builds agree, do they match the compiler users download? Rust already [packages optimization profiles](https://github.com/rust-lang/rust/blob/main/src/bootstrap/src/core/build_steps/dist.rs). I’d like to find out whether another builder can use those profiles and the public build instructions to reproduce a shipped compiler.

### What we propose to do about it

**Improve the reproducibility of rustc output.** I’ll start with build paths, dependency source availability and compiler thread counts. I’ll repeat builds with fixed inputs, then vary one condition at a time. For example, I’ll test repeated parallel builds separately from switching between one and several frontend threads. I’ll focus on Linux and selected Windows MSVC cases, prioritizing failures that affect downstream builds and reducing them to small examples before submitting fixes with regression tests.

**Reproduce a distributed compiler.** I’ll start with a non-PGO RISC-V Linux build to work through bootstrap and packaging. I’ll then attempt to rebuild an `x86_64-unknown-linux-gnu` nightly released on a specific date, using the matching source revision and `reproducible-artifacts` package. I’ll investigate how to reuse the rustc and LLVM profiles and reproduce the BOLT optimization steps performed by [opt-dist](https://github.com/rust-lang/rust/blob/main/src/tools/opt-dist/src/main.rs). I’ll compare the complete unpacked `rustc` component with the published one and investigate any differences.

#### Design axioms

In priority order, these principles will guide the work.

- **Preserve correctness under parallel builds.** A stable name in a linker map is useful. Sharing a temporary file between compiler invocations can [break concurrent builds](https://github.com/rust-lang/rust/issues/167425). Keep temporary files isolated even when their names need to appear consistently in the output.
- **Keep the information users rely on.** Aim to preserve precise diagnostics and full debug information. If a fix loses precision or slows compilation, quantify the trade-off and discuss it with the relevant team.
- **Be explicit about what matched.** Equal crate hashes can hide differences in linked binaries. Identical files can have different [archive compression](https://github.com/rust-lang/promote-release/blob/master/src/recompress.rs). Report each comparison separately and preserve the original results when filtering helps explain a difference.
- **Use the smallest test that catches the bug**. It might take two full compiler builds to find a bug. If a ten-line crate can reproduce it, that’s the test I’d like us to keep running.

### Work items over the next year

| Task | Owner(s) | Notes |
| --- | --- | --- |
| Establish a baseline | @paradoxicalguy | Publish a table of tested configurations, affected outputs, reproducers and current test coverage. |
| Fix regressions and close test gaps | @paradoxicalguy  | Submit focused patches and rerun the same comparisons to show what changed. |
| Rebuild distributed compilers | @paradoxicalguy  | Record both the non-PGO and PGO attempts. Publish the inputs, commands, results and unresolved blockers. Invite an independent rerun. |
| Document reproducibility expectations | @paradoxicalguy| Propose a contributor guide distinguishing established guarantees, observed behavior, known limitations and open questions. |

## Team asks

I’ll be responsible for running the experiments, investigating failures and reporting progress. I expect most of the work to go through the usual review processes, much like my existing reproducibility contributions.

| Team | Support level | Notes |
| --- | --- | --- |
| [compiler] | Small | Review focused compiler fixes and tests. Check the description of existing expectations. |
| [bootstrap] | Small | Review build instructions and targeted changes to bootstrap. |
| [infra] | Small | Help verify our understanding of the distribution jobs and release packaging. Seconded by @Kobzol. |

## Funding

I'm seeking $75,000 in funding to work full-time (35–40 hours a week) on this goal throughout 2027. I've split the request into two six-month terms so that sponsors can fund either term independently.

| Purpose | Cost | Funded | Sponsor(s) |
| --- | --- | --- | --- |
| @paradoxicalguy as goal owner (January–June, full-time) | $37,500 | No | |
| @paradoxicalguy as goal owner (July–December, full-time) | $37,500 | No | |

I intend to continue working on reproducibility in Rust regardless of funding. Sponsorship would allow me to give this goal my full attention and pursue investigations that require sustained engineering effort.

I'd also welcome partial funding or access to additional build machines, particularly for full toolchain builds.

## Frequently asked questions

### What counts as reproducing the compiler?

For the selected nightly, the unpacked component must have the same paths, file types, file contents, executable permissions and link targets. I’ll report archive equality separately. If a build differs or cannot be completed, I’ll document the earliest difference or missing input I can establish and how another contributor can investigate it.

### What is outside this goal?

The PGO rebuild takes the published profiles as inputs. Regenerating those profiles from training runs is a separate experiment. Any proposal for a required CI job or a new compiler-wide guarantee would go through the relevant team’s decision process.
