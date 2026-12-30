# Improving reproducibility in rustc and the Rust toolchain

| Metadata | |
| --- | --- |
| Contact | @paradoxicalguy |
| Status | Proposed |
| Timespan | 2027 |
| What and why | Make Rust builds more reproducible across machines, document what build systems can rely on, and test whether a shipped compiler can be rebuilt independently. |
| Zulip channel | [#t-compiler > Checking reproducibility of rustc](https://rust-lang.zulipchat.com/#narrow/channel/131828-t-compiler/topic/Checking.20reproducibility.20of.20rustc), [#t-compiler > Hermetic and reproducible builds for the long term](https://rust-lang.zulipchat.com/#narrow/channel/131828-t-compiler/topic/Hermetic.20and.20reproducible.20builds.20for.20the.20long.20term.3F/with/652967822) |

## Summary

Developers should be able to build the same Rust project on different machines and obtain identical artifacts when the relevant inputs are the same. Differences between builds can prevent artifact deduplication, complicate distributed builds and make it harder to verify released software.

I'll investigate and fix reproducibility failures across the Rust toolchain, add regression tests and document what developers and build systems can rely on. I'll also test whether an independent builder can reproduce an official Linux nightly compiler from its published source and build inputs.

## Motivation

I've spent a good part of the past year building the Rust compiler twice. Well, considerably more than twice, but usually in pairs.

Most Rust users reasonably assume that compiling the same code with the same compiler gives the same result. Yet building in a different directory, working through a symlink, having `rust-src` installed or changing the number of frontend threads can change the resulting artifacts.

These differences matter in four ways.

- **Deduplicating build artifacts.** [Cargo's cross-workspace cache](https://goals.rust-lang.org/2026/cargo-cross-workspace-cache.html) can reduce disk usage by storing byte-identical artifacts only once. In a [synthetic benchmark](https://rust-lang.zulipchat.com/#narrow/channel/131828-t-compiler/topic/Hermetic.20and.20reproducible.20builds.20for.20the.20long.20term.3F/near/652197190) of its experimental shared storage, relocating dependency sources through a symlink with `trim-paths=all` reduced disk savings from 38.3% to 1.2%. After my fix in [cargo#17882](https://github.com/rust-lang/cargo/pull/17882), they returned to 38.3%.
- **Matching local and distributed builds.** Developers and CI systems often compile the same code on machines with different filesystem layouts or installed components. Chromium encountered a case where `rustc` output depended on whether dependency sources were available locally ([#167367](https://github.com/rust-lang/rust/issues/167367)).
- **Reproducible parallel builds.** Work on the [parallel frontend](https://goals.rust-lang.org/2026/parallel-front-end.html) has already addressed several sources of nondeterminism in metadata encoding and [tested reproducibility across 1,000 crates](https://github.com/rust-lang/goals/issues/121#issuecomment-6441280272). As parallel compilation becomes more widespread, we should also understand how it interacts with other build conditions that affect reproducibility.
- **Verifying what ships.** Distributions and organizations that want to verify the software they use need to consider the compiler itself. An independent rebuild that matches the published compiler provides evidence that the binaries correspond to their source and build inputs.

### The status quo

Rust already has substantial support for reproducible builds through `rustc`'s `--remap-path-prefix` and `--remap-path-scope`, alongside Cargo's `trim-paths`. These address many differences caused by building in different directories, but several gaps remain.

- **Hidden build inputs.** Whether dependency source files are present on disk, for example through `rust-src`, can change a crate's hash even though those files aren't listed in `--emit=dep-info`.
- **Incremental compilation.** In [one CI setup](https://github.com/rust-lang/rust/issues/132132), each build ran in a new directory. Changing `--remap-path-prefix` to keep local paths out of debug information caused `rustc` to discard the incremental cache. Cases like this can help identify which inputs matter for [sharing work across compiler invocations](https://goals.rust-lang.org/2026/incremental-system-rethought.html).
- **Reproducibility and diagnostics.** Local paths retained in [compiler metadata](https://doc.rust-lang.org/nightly/rustc/remap-source-paths.html#metadata-impact) help the compiler locate source files for diagnostics, but can prevent artifact deduplication across machines. Removing those paths indiscriminately can degrade diagnostics and debugging.
- **Uneven test coverage.** We already [compare builds across directories](https://github.com/rust-lang/rust/blob/main/tests/run-make/reproducible-build/rmake.rs) and [repeat compilations with the parallel frontend](https://github.com/rust-lang/rust/tree/main/tests/run-make/parallel-reproducible-build), but coverage varies by platform and artifact. The [tracking issue](https://github.com/rust-lang/rust/issues/129080) collects reports, but working out which cases still reproduce and which have tests takes manual investigation.
- **Reproducing the compiler itself.** Rust publishes source code and [optimization profiles](https://github.com/rust-lang/rust/blob/main/src/bootstrap/src/core/build_steps/dist.rs) for its distributed compilers. It remains unclear whether an independent builder can use those inputs and the available build instructions to reproduce a shipped compiler byte for byte.

### Work so far

Over the past year I've worked across `rustc`, Cargo, `rustdoc`, `bootstrap` and `cc-rs` to fix reproducibility failures and expand regression coverage.

- **The checkout path affected compiler and standard library packages.** I ran two full bootstrap builds from different checkout paths on the same x86_64 Linux machine, with incremental compilation, PGO and BOLT disabled. Of the five components I tested in both `.tar.gz` and `.tar.xz` formats, only `rustc` and `rust-std` differed. After I [fixed a path leak in crate metadata](https://github.com/rust-lang/rust/pull/168244), the number of byte-identical archives rose from 6 of 10 to 10 of 10.
- **The length of a build directory could change an archive.** I fixed archive batching in [cc-rs#2149](https://github.com/rust-lang/cc-rs/pull/2149), making archive member ordering independent of directory length and producing byte-identical archives with `llvm-lib` in the tested cases. I also extended path remapping to external source trees in [cc-rs#2146](https://github.com/rust-lang/cc-rs/pull/2146) and addressed reproducibility of `compiler-rt` archives on Windows in [rust-lang/rust#157914](https://github.com/rust-lang/rust/pull/157914).
- **Installing `rust-src` could change a crate's hash.** I fixed one cause in [#166377](https://github.com/rust-lang/rust/pull/166377) and opened [#167732](https://github.com/rust-lang/rust/pull/167732) to address further cases reported in [#167367](https://github.com/rust-lang/rust/issues/167367).
- **Local paths leaked through remapping.** I addressed cases in [bootstrap](https://github.com/rust-lang/rust/pull/166923), [rustdoc](https://github.com/rust-lang/rust/pull/167115) and [symlinked Cargo workspaces](https://github.com/rust-lang/cargo/pull/17882). I also added regression coverage for [debug information](https://github.com/rust-lang/rust/pull/166698) and [proc-macro metadata](https://github.com/rust-lang/rust/pull/166156).
- **Full path remapping can affect correctness.** While investigating reproducible crate metadata, I [found a miscompilation](https://rust-lang.zulipchat.com/#narrow/channel/131828-t-compiler/topic/Hermetic.20and.20reproducible.20builds.20for.20the.20long.20term.3F/near/653113203) where `rustc` compiles the contents of one source file in place of another when both are remapped to the same filename. I'm investigating how to distinguish them while preserving reproducibility, diagnostics and incremental compilation.

### What we propose to do about it

- **Make build artifacts more reliable and reusable.** Investigate and fix reproducibility failures involving build paths, dependency source availability and remapped source files on Linux and selected Windows MSVC configurations. Investigate whether measures taken to make builds reproducible, such as path remapping, cause unnecessary incremental invalidation. Prioritize failures that build systems cannot easily work around, and accompany fixes with minimal regression tests. Where changes affect incremental reuse, check for stale results and measure their impact on rebuild times.
- **Extend reproducibility coverage for parallel builds.** Build on the existing parallel frontend regression tests and investigate how frontend parallelism interacts with source relocation, dependency source availability and incremental compilation. Coordinate with parallel frontend contributors to identify gaps in existing coverage and contribute focused regression tests.
- **Test whether a distributed compiler can be reproduced independently.** Start with a Linux compiler that doesn't depend on profile-guided optimization (PGO) data, then attempt to reproduce an `x86_64-unknown-linux-gnu` nightly released on a specific date using its published optimization profiles. Publish the inputs, commands, results and remaining blockers so another contributor can repeat the check.
- **Document reproducibility expectations.** Propose a contributor guide distinguishing established guarantees, observed behavior, known limitations and open questions.

#### Design axioms

In priority order, these principles will guide the work.

- **Preserve correctness.** Reproducibility fixes must preserve program behavior, distinguish unrelated source files, avoid reusing invalid incremental state and keep [concurrent compiler invocations isolated](https://github.com/rust-lang/rust/issues/167425).
- **Keep the information users rely on.** Aim to preserve precise diagnostics and full debug information. If a fix loses precision or slows compilation, quantify the trade-off and discuss it with the relevant team.
- **Be explicit about what matched.** Equal crate hashes can hide differences in linked binaries. Report each comparison separately and preserve the original results when filtering helps explain a difference.
- **Use the smallest test that catches the bug.** It might take two full compiler builds to find a bug, but if a ten-line crate can reproduce it, that's the test we should keep running.

### Work items over the next year

The work is split into two six-month phases matching the funding terms below, with room to adjust priorities based on findings and feedback from the relevant teams.

| Task | Owner(s) | Notes |
| --- | --- | --- |
| Jan–Mar: Establish a baseline and address priority failures | @paradoxicalguy | Publish a table of tested configurations, affected outputs, reproducers and test coverage, including comparisons with empty and populated incremental caches where relevant. Start with path and dependency-source effects on crate hashes. |
| Apr–Jun: Rebuild a distributed compiler and expand parallel coverage | @paradoxicalguy | Attempt an independent rebuild of a distributed Linux compiler without PGO and publish the procedure, results and blockers. Add regression coverage for parallel frontend gaps. |
| Jul–Sep: Attempt to reproduce an optimized nightly | @paradoxicalguy | Attempt the selected nightly rebuild using its published profiles, document unresolved differences and invite an independent rerun. |
| Oct–Dec: Document expectations and finish follow-ups | @paradoxicalguy | Propose the contributor guide, submit remaining fixes where feasible, publish the final results and document unresolved questions for the relevant teams. |

## Team asks

I'll be responsible for running the experiments, investigating failures and reporting progress. I expect most of the work to go through the usual review processes, much like my existing reproducibility contributions. Any changes to Cargo or `cc-rs` will follow their respective review processes.

| Team | Support level | Notes |
| --- | --- | --- |
| [compiler] | Small | Review focused compiler fixes, regression tests and the proposed reproducibility expectations. |
| [bootstrap] | Small | Review build instructions and targeted changes to bootstrap. |
| [infra] | Small | Help verify our understanding of the distribution jobs and release packaging. Seconded by @Kobzol. |

## Funding

I'm seeking $75,000 in funding to work full-time (35–40 hours a week) on this goal throughout 2027. The request is split into two six-month terms so sponsors can fund either term independently.

| Purpose | Cost | Funded | Sponsor(s) |
| --- | --- | --- | --- |
| @paradoxicalguy as goal owner (January–June, full-time) | $37,500 | No | |
| @paradoxicalguy as goal owner (July–December, full-time) | $37,500 | No | |

I welcome partial funding and access to additional build machines, particularly for full toolchain builds. I'm also open to arranging funding through an organization preferred by the sponsor.

## Frequently asked questions

### What counts as reproducing the compiler?

For the selected nightly, the unpacked `rustc` component must have the same paths, file types, file contents, executable permissions and link targets. I'll report archive equality separately.

If a build differs or cannot be completed, I'll document the earliest difference or missing input I can establish and how another contributor can investigate it.

### What is outside this goal?

The compiler rebuild takes the published optimization profiles as inputs. Regenerating those profiles from training runs is a separate experiment.

When testing the effect of build history, I'll keep incremental compilation enabled and compare builds of the same source with the same flags using empty and populated caches. I'll prioritize differences that affect correctness, artifact verification or rebuild times. This goal doesn't require byte-identical output across every edit history, portable or byte-identical cache files, or a redesign of incremental compilation.

Any proposal for a required CI job or a new compiler-wide guarantee would go through the relevant team's decision process.
