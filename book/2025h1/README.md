> ![Status: Accepted](https://img.shields.io/badge/Status-Accepted-green) [RFC #3764](https://github.com/rust-lang/rfcs/pull/3764) has been **accepted**, establishing [40 total Rust project goals for 2025H1](#project-goals).

## Summary

Propose a slate of 40 project goals for 2025H1, including 3 flagship goals:

* Continue making Rust easier to use for network systems by [**bringing the Async Rust experience closer to parity with sync Rust**](./async.md). In 2025H1 we plan to:
    * tell a complete story for the use of async fn in traits, unblocking wide ecosystem adoption;
    * improve the ergonomics of `Pin`, which is frequently used in low-level async code; and
    * prepare to support asynchronous (and synchronous) generators in the language.
* Continue helping Rust support low-level projects by [**stabilizing compiler options and tooling used by the Rust-for-Linux project**](./rfl.md). In 2025H1 we plan to:
    * implement [RFC #3716](https://github.com/rust-lang/rfcs/pull/3716) to allow stabilizing ABI-modifying compiler flags to control code generation, sanitizer integration, and so forth;
    * taking the first step towards stabilizing [`build-std`](https://doc.rust-lang.org/cargo/reference/unstable.html#build-std) by [creating a stable way to rebuild core with specific compiler options](./build-std.html);
    * add rustdoc features to extract and customize rustdoc tests (`--extract-doctests`);
    * stabilize clippy configuration like `.clippy.toml` and `CLIPPY_CONF_DIR`;
    * stabilize compiler flags to extract dependency info (e.g., as via `-Zbinary-dep-depinfo=y`) and to configure no-std without requiring it in the source file (e.g., as via `-Zcrate-attr`);
* Address the biggest concerns raised by Rust maintainers, lack of face-to-face interaction, by [**organizing the Rust All-Hands 2025**](./all-hands.md). In 2025H1 we plan to:
    * convene Rust maintainers to celebrate Rust's tenth birthday at [RustWeek 2025](https://2025.rustweek.org) (co-organized with [RustNL](https://2025.rustweek.org/about/));
    * author a first draft for a [Rust vision doc](./rust-vision-doc.md) and gather feedback.

## Motivation

The 2025H1 goal slate consists of 40 project goals, of which we have selected 3 as **flagship goals**. Flagship goals represent the goals expected to have the broadest overall impact.

### How the goal process works

**Project goals** are proposed bottom-up by somebody who is willing to commit resources (time, money, leadership) to seeing the work get done (the **contact**). The contact identifies the problem they want to address and sketches the solution of how they want to do so. They also identify the support they will need from the Rust teams (typically things like review bandwidth or feedback on RFCs). Teams then read the goals and provide feedback. If the goal is approved, teams are committing to support the contact in their work.

Project goals can vary in scope from an internal refactoring that affects only one team to a larger cross-cutting initiative. No matter its scope, accepting a goal should never be interpreted as a promise that the team will make any future decision (e.g., accepting an RFC that has yet to be written). Rather, it is a promise that the team are aligned on the contents of the goal thus far (including the design axioms and other notes) and will prioritize giving feedback and support as needed.

Of the proposed goals, a small subset are selected by the roadmap owner as **flagship goals**. Flagship goals are chosen for their high impact (many Rust users will be impacted) and their shovel-ready nature (the org is well-aligned around a concrete plan). Flagship goals are the ones that will feature most prominently in our public messaging and which should be prioritized by Rust teams where needed.

### Rust’s mission

Our goals are selected to further Rust's mission of **empowering everyone to build reliable and efficient software**. Rust targets programs that prioritize

* reliability and robustness;
* performance, memory usage, and resource consumption; and
* long-term maintenance and extensibility.

We consider "any two out of the three" as the right heuristic for projects where Rust is a strong contender or possibly the best option.

### Axioms for selecting goals

We believe that...

* **Rust must deliver on its promise of peak performance and high reliability.** Rust’s maximum advantage is in applications that require peak performance or low-level systems capabilities. We must continue to innovate and support those areas above all.
* **Rust's goals require high productivity and ergonomics.** Being attentive to ergonomics broadens Rust impact by making it more appealing for projects that value reliability and maintenance but which don't have strict performance requirements.
* **Slow and steady wins the race.** We don't want to create stress via unrealistic, ambitious goals. We want to make steady progress each goal period on important problems.

## Guide-level explanation

### Flagship goals

The flagship goals proposed for this roadmap are as follows:

* Continue making Rust easier to use for network systems by [**bringing the Async Rust experience closer to parity with sync Rust**](./async.md). In 2025H1 we plan to:
    * tell a complete story for the use of async fn in traits, unblocking wide ecosystem adoption;
    * improve the ergonomics of `Pin`, which is frequently used in low-level async code; and
    * prepare to support asynchronous (and synchronous) generators in the language.
* Continue helping Rust support low-level projects by [**stabilizing compiler options and tooling used by the Rust-for-Linux (RFL) project**](./rfl.md). In 2025H1 we plan to:
    * implement [RFC #3716](https://github.com/rust-lang/rfcs/pull/3716) to allow stabilizing ABI-modifying compiler flags to control code generation, sanitizer integration, and so forth;
    * taking the first step towards stabilizing [`build-std`](https://doc.rust-lang.org/cargo/reference/unstable.html#build-std) by [creating a stable way to rebuild core with specific compiler options](./build-std.md);
    * add rustdoc features to extract and customize rustdoc tests (`--extract-doctests`);
    * stabilize clippy configuration like `.clippy.toml` and `CLIPPY_CONF_DIR`;
    * stabilize compiler flags to extract dependency info (e.g., as via `-Zbinary-dep-depinfo=y`) and to configure no-std without requiring it in the source file (e.g., as via `-Zcrate-attr`);
* Address the biggest concerns raised by Rust maintainers, lack of face-to-face interaction, by [**organizing the Rust All-Hands 2025**](./all-hands.md). In 2025H1 we plan to:
    * convene Rust maintainers to celebrate Rust's tenth birthday at [RustWeek 2025](https://2025.rustweek.org) (co-organized with [RustNL](https://2025.rustweek.org/about/));
    * author a first draft for a [Rust vision doc](./rust-vision-doc.md) and gather feedback.

#### Why these particular flagship goals?

[**Async.**](./async.md) This work continues our drive to improve support for async programming in Rust. In 2024H2 we stabilized async closures; explored the generator design space; and began work on the `dynosaur` crate, an experimental proc-macro to provide dynamic dispatch for async functions in traits. In 2025H1 [our plan](./async.md) is to deliver (1) improved support for async-fn-in-traits, completely subsuming the functionality of the [`async-trait` crate](https://crates.io/crates/async-trait); (2) progress towards sync and async generators, simplifying the creation of iterators and async data streams; (3) and improve the ergonomics of `Pin`, making lower-level async coding more approachable. These items together start to unblock the creation of the next generation of async libraries in the wider ecosystem, as progress there has been blocked on a stable solution for async traits and streams.

[**Rust for Linux.**](./rfl.md) This goal continues our work from 2024H2 in supporting the [experimental support for Rust development in the Linux kernel][RFL.com]. Whereas in 2024H2 we were focused on stabilizing required language features, our focus in 2025H1 is stabilizing compiler flags and tooling options. We will (1) implement [RFC #3716](https://github.com/rust-lang/rfcs/pull/3716) which lays out a design for ABI-modifying flags; (2) take the first step towards stabilizing [`build-std`](https://doc.rust-lang.org/cargo/reference/unstable.html#build-std) by [creating a stable way to rebuild core with specific compiler options](./build-std.md); (3) extend rustdoc, clippy, and the compiler with features that extract metadata for integration into other build systems (in this case, the kernel's build system).

[**Rust All Hands 2025.**](./all-hands.md) May 15, 2025 marks the 10-year anniversary of Rust's 1.0 release; it also marks 10 years since the [creation of the Rust subteams](https://internals.rust-lang.org/t/announcing-the-subteams/2042). At the time [there were 6 Rust teams with 24 people in total](http://web.archive.org/web/20150517235608/http://www.rust-lang.org/team.html). There are now 57 teams with 166 people. In-person All Hands meetings are an effective way to help these maintainers get to know one another with high-bandwidth discussions. This year, the Rust project will be coming together for [RustWeek 2025](https://2025.rustweek.org), a joint event organized with [RustNL](https://2025.rustweek.org/about/). Participating project teams will use the time to share knowledge, make plans, or just get to know one another better. One particular goal for the All Hands is reviewing a draft of the [Rust Vision Doc](./rust-vision-doc.md), a document that aims to take stock of where Rust is and lay out high-level goals for the next few years.

[RFL.com]: https://rust-for-linux.com/

### Project goals

The full slate of project goals are as follows. These goals all have identified owners who will drive the work forward as well as a viable work plan. The goals include asks from the listed Rust teams, which are cataloged in the [team asks](#team-asks) section below.

**Invited goals.** Some goals of the goals below are "invited goals", meaning that for that goal to happen we need someone to step up and serve as an owner. To find the invited goals, look for the ![Help wanted][] badge in the table below. Invited goals have reserved capacity for teams and a mentor, so if you are someone looking to help Rust progress, they are a great way to get involved.

| Goal                                                                                                        | Contact          | Tracking issue                                                                                                                                  |
| :--                                                                                                         | :--              | :--                                                                                                                                       |
| ["Stabilizable" prototype for expanded const generics](min_generic_const_arguments.md)                      | [Boxy][]         | [#100](https://github.com/rust-lang/goals/issues/100)     |
| [Bring the Async Rust experience closer to parity with sync Rust](async.md)                                 | [Tyler Mandry][]         | [#105](https://github.com/rust-lang/goals/issues/105)     |
| [build-std](build-std.md)                                                                                   | [David Wood][]       | [#274](https://github.com/rust-lang/goals/issues/274)     |
| [Continue resolving `cargo-semver-checks` blockers for merging into cargo](cargo-semver-checks.md)          | [Predrag Gruevski][]      | [#104](https://github.com/rust-lang/goals/issues/104)     |
| [Declarative (`macro_rules!`) macro improvements](macro-improvements.md)                                    | [Josh Triplett][]    | [#252](https://github.com/rust-lang/goals/issues/252)     |
| [Evaluate approaches for seamless interop between C++ and Rust](seamless-rust-cpp.md)                       | [Tyler Mandry][]         | [#253](https://github.com/rust-lang/goals/issues/253)     |
| [Experiment with ergonomic ref-counting](ergonomic-rc.md)                                                   | [Santiago Pastorino][]      | [#107](https://github.com/rust-lang/goals/issues/107)     |
| [Expose experimental LLVM features for GPU offloading](GPU-Offload.md)                                      | [Manuel Drehwald][]          | [#109](https://github.com/rust-lang/goals/issues/109)     |
| [Extend pubgrub to match cargo's dependency resolution](pubgrub-in-cargo.md)                                | [Jacob Finkelman][]          | [#110](https://github.com/rust-lang/goals/issues/110)     |
| [Externally Implementable Items](eii.md)                                                                    | [Mara Bos][]         | [#254](https://github.com/rust-lang/goals/issues/254)     |
| [Finish the libtest json output experiment](libtest-json.md)                                                | [Ed Page][]           | [#255](https://github.com/rust-lang/goals/issues/255)     |
| [Implement Open API Namespace Support](open-namespaces.md)                                                  | ![Help Wanted][] | [#256](https://github.com/rust-lang/goals/issues/256)     |
| [Implement restrictions, prepare for stabilization](restrictions.md)                                        | [Jacob Pratt][]         | [#257](https://github.com/rust-lang/goals/issues/257)     |
| [Improve state machine codegen](improve-rustc-codegen.md)                                                   | [Folkert de Vries][]      | [#258](https://github.com/rust-lang/goals/issues/258)     |
| [Instrument the Rust standard library with safety contracts](std-contracts.md)                              | [Celina G. Val][]        | [#126](https://github.com/rust-lang/goals/issues/126)     |
| [Making compiletest more maintainable: reworking directive handling](compiletest-directive-rework.md)       | [Jieyou Xu][]        | [#259](https://github.com/rust-lang/goals/issues/259)     |
| [Metrics Initiative](metrics-initiative.md)                                                                 | [Jane Lusby][]           | [#260](https://github.com/rust-lang/goals/issues/260)     |
| [Model coherence in a-mir-formality](formality.md)                                                          | [Niko Matsakis][]    | [#122](https://github.com/rust-lang/goals/issues/122)     |
| [Next-generation trait solver](next-solver.md)                                                              | [lcnr][]            | [#113](https://github.com/rust-lang/goals/issues/113)     |
| [Nightly support for ergonomic SIMD multiversioning](simd-multiversioning.md)                               | [Luca Versari][]        | [#261](https://github.com/rust-lang/goals/issues/261)     |
| [Null and enum-discriminant runtime checks in debug builds](null-enum-discriminant-debug-checks.md)         | [Bastian Kersting][]          | [#262](https://github.com/rust-lang/goals/issues/262)     |
| [Optimizing Clippy & linting](optimize-clippy-linting-2.md)                                                 | [Alejandra González][]         | [#114](https://github.com/rust-lang/goals/issues/114)     |
| [Organize Rust All-Hands 2025](all-hands.md)                                                                | [Mara Bos][]         | [#263](https://github.com/rust-lang/goals/issues/263)     |
| [Prepare const traits for stabilization](const-trait.md)                                                    | [Oli Scherer][]         | [#106](https://github.com/rust-lang/goals/issues/106)     |
| [Promoting Parallel Front End](parallel-front-end.md)                                                       | [Sparrow Li][]      | [#121](https://github.com/rust-lang/goals/issues/121)     |
| [Prototype a new set of Cargo "plumbing" commands](cargo-plumbing.md)                                       | ![Help Wanted][] | [#264](https://github.com/rust-lang/goals/issues/264)     |
| [Publish first rust-lang-owned release of "FLS"](spec-fls-publish.md)                                       | [Joel Marcey][]      | [#265](https://github.com/rust-lang/goals/issues/265)     |
| [Publish first version of StableMIR on crates.io](stable-mir.md)                                            | [Celina G. Val][]        | [#266](https://github.com/rust-lang/goals/issues/266)     |
| [Research: How to achieve safety when linking separately compiled code](safe-linking.md)                    | [Mara Bos][]         | [#267](https://github.com/rust-lang/goals/issues/267)     |
| [Run the 2025H1 project goal program](stabilize-project-goal-program.md)                                    | [Niko Matsakis][]    | [#268](https://github.com/rust-lang/goals/issues/268)     |
| [Rust Vision Document](rust-vision-doc.md)                                                                  | [Niko Matsakis][]    | [#269](https://github.com/rust-lang/goals/issues/269)     |
| [rustc-perf improvements](perf-improvements.md)                                                             | [David Wood][]       | [#275](https://github.com/rust-lang/goals/issues/275)     |
| [Scalable Polonius support on nightly](Polonius.md)                                                         | [Rémy Rakic][]             | [#118](https://github.com/rust-lang/goals/issues/118)     |
| [Secure quorum-based cryptographic verification and mirroring for crates.io](verification-and-mirroring.md) | [walterhpearce][]   | [#271](https://github.com/rust-lang/goals/issues/271)     |
| [Stabilize cargo-script](cargo-script.md)                                                                   | [Ed Page][]           | [#119](https://github.com/rust-lang/goals/issues/119)     |
| [Stabilize public/private dependencies](pub-priv.md)                                                        | ![Help Wanted][] | [#272](https://github.com/rust-lang/goals/issues/272)     |
| [Stabilize tooling needed by Rust for Linux](rfl.md)                                                        | [Niko Matsakis][]    | [#116](https://github.com/rust-lang/goals/issues/116)     |
| [SVE and SME on AArch64](arm-sve-sme.md)                                                                    | [David Wood][]       | [#270](https://github.com/rust-lang/goals/issues/270)     |
| [Unsafe Fields](unsafe-fields.md)                                                                           | [Jack Wrenn][]         | [#273](https://github.com/rust-lang/goals/issues/273)     |
| [Use annotate-snippets for rustc diagnostic output](annotate-snippets.md)                                   | [Scott Schafer][]        | [#123](https://github.com/rust-lang/goals/issues/123)     |


### Team asks

The following table highlights the asks from each affected team.
The rows are goals and columns are [asks being made of the team][valid_team_asks].
The contents of each cell may contain extra notes (or sometimes footnotes) with more details.
Teams often use these notes to indicate the person on the team signed up to do the work, for example.


#### bootstrap team
| Goal                                                                                                  |
| :--                                                                                                   |
| [Making compiletest more maintainable: reworking directive handling](compiletest-directive-rework.md) |
| [Publish first rust-lang-owned release of "FLS"](spec-fls-publish.md)                                 |

#### cargo team
| Goal                                                                                               | [Ded. r?][valid_team_asks] | [Design mtg.][valid_team_asks] |
| :--                                                                                                | :-- | :--     |
| [Continue resolving `cargo-semver-checks` blockers for merging into cargo](cargo-semver-checks.md) |     |         |
| [Crates.io mirroring](verification-and-mirroring.md)                                               | \*3 | \*1 \*2 |
| [Extend pubgrub to match cargo's dependency resolution](pubgrub-in-cargo.md)                       |     |         |
| [Finish the libtest json output experiment](libtest-json.md)                                       |     |         |
| [Implement Open API Namespace Support](open-namespaces.md)                                         |     |         |
| [Prototype a new set of Cargo "plumbing" commands](cargo-plumbing.md)                              |     |         |
| [Rust-for-Linux](rfl.md)                                                                           |     |         |
| [Stabilize cargo-script](cargo-script.md)                                                          |     |         |
| [Stabilize public/private dependencies](pub-priv.md)                                               |     |         |
| [build-std](build-std.md)                                                                          |     |         |


\*1: 1 hour Overall Design and threat model ([from here](verification-and-mirroring.md))


\*2: 1 hour General design/implementation for index verification ([from here](verification-and-mirroring.md))


\*3: 1 hour Design for novel incremental download mechanism for bandwidth conservation ([from here](verification-and-mirroring.md))

#### clippy team
| Goal                                                        | [Stabilize.][valid_team_asks] |
| :--                                                         | :-- |
| [Optimizing Clippy & linting](optimize-clippy-linting-2.md) |     |
| [Rust-for-Linux](rfl.md)                                    |     |
| ↳ Clippy configuration                                      | ✅   |

#### compiler team
| Goal                                                                                                  | [Ded. r?][valid_team_asks] | [Design mtg.][valid_team_asks] | [RFC][valid_team_asks] | [Stabilize.][valid_team_asks] | [Policy][valid_team_asks] |
| :--                                                                                                   | :-- | :-- | :-- | :-- | :-- |
| [Async](async.md)                                                                                     |     |     |     |     |     |
| ↳ Implementable trait aliases                                                                         |     |     |     |     |     |
| ↳ Return type notation                                                                                |     |     |     |     |     |
| [Evaluate approaches for seamless interop between C++ and Rust](seamless-rust-cpp.md)                 |     | \*5 |     |     |     |
| [Expose experimental LLVM features for GPU offloading](GPU-Offload.md)                                |     |     |     |     |     |
| [Externally Implementable Items](eii.md)                                                              |     |     |     |     |     |
| [Implement Open API Namespace Support](open-namespaces.md)                                            |     |     |     |     |     |
| [Implement restrictions, prepare for stabilization](restrictions.md)                                  |     |     |     |     |     |
| [Improve state machine codegen](improve-rustc-codegen.md)                                             |     |     |     |     |     |
| [Instrument the Rust standard library with safety contracts](std-contracts.md)                        |     |     |     |     |     |
| ↳ Experimental Contract attributes                                                                    |     | ✅   |     |     |     |
| [Making compiletest more maintainable: reworking directive handling](compiletest-directive-rework.md) |     |     |     |     |     |
| [Metrics Initiative](metrics-initiative.md)                                                           |     |     |     |     |     |
| [Null and enum-discriminant runtime checks in debug builds](null-enum-discriminant-debug-checks.md)   |     |     |     |     |     |
| [Prepare const traits for stabilization](const-trait.md)                                              |     |     |     |     |     |
| [Promoting Parallel Front End](parallel-front-end.md)                                                 |     |     |     |     |     |
| [Publish first version of StableMIR on crates.io](stable-mir.md)                                      |     |     |     |     |     |
| [Research: How to achieve safety when linking separately compiled code](safe-linking.md)              |     |     |     |     |     |
| [Rust-for-Linux](rfl.md)                                                                              |     |     |     |     |     |
| ↳ ABI-modifying compiler flags                                                                        |     |     | \*2 | \*3 |     |
| ↳ Extract dependency information, configure no-std externally                                         |     |     |     | ✅   |     |
| [SVE and SME on AArch64](arm-sve-sme.md)                                                              |     |     |     |     |     |
| ↳ Extending type system to support scalable vectors                                                   |     |     |     |     |     |
| ↳ Investigate SME support                                                                             |     |     |     |     |     |
| ↳ Land nightly experiment for SVE types                                                               |     |     |     |     |     |
| [Stabilize cargo-script](cargo-script.md)                                                             |     |     |     |     |     |
| ↳ Implement language feature `frontmatter`                                                            |     |     |     |     |     |
| [Stabilize public/private dependencies](pub-priv.md)                                                  |     |     |     |     |     |
| [Unsafe Fields](unsafe-fields.md)                                                                     |     |     |     |     |     |
| [Use annotate-snippets for rustc diagnostic output](annotate-snippets.md)                             |     |     |     |     |     |
| ↳ Production use of annotate-snippets                                                                 | \*4 |     |     |     |     |
| ↳ Standard reviews                                                                                    |     |     |     |     |     |
| [rustc-perf improvements](perf-improvements.md)                                                       |     |     |     |     | \*1 |


\*1: Update performance regression policy ([from here](perf-improvements.md))


\*2: [RFC #3716](https://github.com/rust-lang/rfcs/pull/3716), currently in PFCP ([from here](rfl.md))


\*3: For each of the relevant compiler flags ([from here](rfl.md))


\*4: [Esteban Kuber][] will be the reviewer ([from here](annotate-snippets.md))


\*5: 2-3 meetings expected; all involve lang ([from here](seamless-rust-cpp.md))

#### crates-io team
| Goal                                                 | [Design mtg.][valid_team_asks] |
| :--                                                  | :--     |
| [Crates.io mirroring](verification-and-mirroring.md) | \*1 \*2 |


\*1: 1 hour Overall Design, threat model, and discussion of key management and quorums ([from here](verification-and-mirroring.md))


\*2: 1 hour General design/implementation for automated index signing ([from here](verification-and-mirroring.md))

#### infra team
| Goal                                                 | [Deploy][valid_team_asks] | [Design mtg.][valid_team_asks] |
| :--                                                  | :-- | :-- |
| [Crates.io mirroring](verification-and-mirroring.md) |     | \*1 |
| [Metrics Initiative](metrics-initiative.md)          |     |     |
| [rustc-perf improvements](perf-improvements.md)      | \*2 |     |


\*1: 3 hours of design and threat model discussion. Specific production infrastructure setup will come at a later time after the initial proof of concept. ([from here](verification-and-mirroring.md))


\*2: rustc-perf improvements, testing infrastructure ([from here](perf-improvements.md))

#### lang team
| Goal                                                                                                | [Experiment][valid_team_asks] | [Design mtg.][valid_team_asks] | [RFC][valid_team_asks] | [Stabilize.][valid_team_asks] | [Policy][valid_team_asks] |
| :--                                                                                                 | :--           | :--                 | :--            | :-- | :-- |
| ["Stabilizable" prototype for expanded const generics](min_generic_const_arguments.md)              |               |                     |                |     |     |
| [Async](async.md)                                                                                   |               |                     |                |     |     |
| ↳ Implementable trait aliases                                                                       |               |                     | ✅              |     |     |
| ↳ Pin ergonomics                                                                                    | ![Complete][] |                     |                |     |     |
| ↳ Return type notation                                                                              |               |                     | ![Complete][]  | ✅   |     |
| ↳ Trait for generators (sync)                                                                       |               | 2 meetings expected | ✅              |     |     |
| ↳ Unsafe binders                                                                                    |               |                     | Stretch goal   |     |     |
| [Declarative (`macro_rules!`) macro improvements](macro-improvements.md)                            |               |                     |                |     | \*2 |
| ↳ Design and iteration for macro fragment fields                                                    |               | ✅                   | ✅              |     |     |
| ↳ Design for macro metavariable constructs                                                          |               |                     |                |     |     |
| ↳ `macro_rules!` attributes                                                                         |               |                     | ✅              |     |     |
| ↳ `macro_rules!` derives                                                                            |               |                     | ✅              |     |     |
| [Evaluate approaches for seamless interop between C++ and Rust](seamless-rust-cpp.md)               |               | \*3                 |                |     |     |
| [Experiment with ergonomic ref-counting](ergonomic-rc.md)                                           |               |                     |                |     |     |
| [Expose experimental LLVM features for GPU offloading](GPU-Offload.md)                              | ![Complete][] |                     |                |     |     |
| [Externally Implementable Items](eii.md)                                                            | ![Complete][] |                     |                |     |     |
| [Implement restrictions, prepare for stabilization](restrictions.md)                                |               |                     |                | ✅   |     |
| [Improve state machine codegen](improve-rustc-codegen.md)                                           | ✅             |                     |                |     |     |
| [Nightly support for ergonomic SIMD multiversioning](simd-multiversioning.md)                       | ✅             | ✅                   | ✅              |     |     |
| [Null and enum-discriminant runtime checks in debug builds](null-enum-discriminant-debug-checks.md) |               |                     |                |     |     |
| [Prepare const traits for stabilization](const-trait.md)                                            | ![Complete][] | \*1                 | (stretch goal) |     |     |
| [Research: How to achieve safety when linking separately compiled code](safe-linking.md)            | [Niko Matsakis][] |                     |                |     |     |
| [SVE and SME on AArch64](arm-sve-sme.md)                                                            |               |                     |                |     |     |
| ↳ Extending type system to support scalable vectors                                                 |               |                     | ✅              |     |     |
| ↳ Investigate SME support                                                                           |               |                     |                |     |     |
| [Stabilize cargo-script](cargo-script.md)                                                           |               |                     |                |     |     |
| ↳ Stabilize language feature `frontmatter`                                                          |               |                     |                | ✅   |     |
| [Unsafe Fields](unsafe-fields.md)                                                                   |               | ✅                   | ✅              |     |     |


\*1: first meeting scheduled for Jan; second meeting may be required ([from here](const-trait.md))


\*2: Discussed with [Eric Holk][] and [Vincenzo Palazzo][]; lang would decide whether to delegate specific matters to wg-macros ([from here](macro-improvements.md))


\*3: 2-3 meetings expected; all involve lang ([from here](seamless-rust-cpp.md))

#### lang-docs team
| Goal                                                                 | [Reference text][valid_team_asks] |
| :--                                                                  | :--           |
| [Async](async.md)                                                    |               |
| ↳ Return type notation                                               | [Niko Matsakis][] |
| [Implement restrictions, prepare for stabilization](restrictions.md) | [Joel Marcey][]   |
| [Stabilize cargo-script](cargo-script.md)                            |               |
| ↳ Stabilize language feature `frontmatter`                           | [Eric Huss][]        |

#### leadership-council team
| Goal                                                                     | [Alloc funds][valid_team_asks] | [Org][valid_team_asks] | [Policy][valid_team_asks] | [Misc][valid_team_asks] |
| :--                                                                      | :-- | :-- | :-- | :-- |
| [Crates.io mirroring](verification-and-mirroring.md)                     |     |     | \*4 |     |
| [Organize Rust All-Hands 2025](all-hands.md)                             | \*1 |     |     | \*2 |
| ↳ Team swag                                                              |     |     |     | \*3 |
| [Run the 2025H1 project goal program](stabilize-project-goal-program.md) |     | \*5 |     |     |
| [Rust Vision Document](rust-vision-doc.md)                               |     |     |     | \*6 |


\*1: ![Complete][] for event ([from here](all-hands.md))


\*2: Prepare one or two plenary sessions ([from here](all-hands.md))


\*3: Decide on team swag; suggestions very welcome! ([from here](all-hands.md))


\*4: 1 hour synchronously discussing the threat models, policy, and quorum mechanism. Note: The ask from the Leadership Council is not a detailed exploration of *how* we address these threat models; rather, this will be a presentation of the threat models and a policy decision that the project cares about those threat models, along with the specific explanation of why a quorum is desirable to address those threat models. ([from here](verification-and-mirroring.md))


\*5: approve creation of new team ([from here](stabilize-project-goal-program.md))


\*6: Create supporting subteam + Zulip stream ([from here](rust-vision-doc.md))

#### libs team
| Goal                                                                                  | [Design mtg.][valid_team_asks] | [RFC][valid_team_asks] |
| :--                                                                                   | :-- | :-- |
| [Async](async.md)                                                                     |     |     |
| ↳ Trait for generators (sync)                                                         |     | ✅   |
| [Evaluate approaches for seamless interop between C++ and Rust](seamless-rust-cpp.md) | \*1 |     |
| [Finish the libtest json output experiment](libtest-json.md)                          |     |     |
| [Instrument the Rust standard library with safety contracts](std-contracts.md)        |     |     |
| ↳ Standard Library Contracts                                                          |     |     |


\*1: 2-3 meetings expected; all involve lang ([from here](seamless-rust-cpp.md))

#### opsem team
| Goal                                                                                                |
| :--                                                                                                 |
| [Null and enum-discriminant runtime checks in debug builds](null-enum-discriminant-debug-checks.md) |

#### project-rustc-public team
| Goal                                                             |
| :--                                                              |
| [Publish first version of StableMIR on crates.io](stable-mir.md) |

#### release team
| Goal                                                 |
| :--                                                  |
| [Crates.io mirroring](verification-and-mirroring.md) |

#### rustdoc team
| Goal                                                                                                  | [RFC][valid_team_asks] | [Stabilize.][valid_team_asks] |
| :--                                                                                                   | :-- | :-- |
| [Continue resolving `cargo-semver-checks` blockers for merging into cargo](cargo-semver-checks.md)    |     |     |
| [Making compiletest more maintainable: reworking directive handling](compiletest-directive-rework.md) |     |     |
| [Rust-for-Linux](rfl.md)                                                                              |     |     |
| ↳ Rustdoc features to extract doc tests                                                               | ✅   | ✅   |

#### spec team
| Goal                                                                  |
| :--                                                                   |
| [Publish first rust-lang-owned release of "FLS"](spec-fls-publish.md) |

#### testing-devex team
| Goal                                                         |
| :--                                                          |
| [Finish the libtest json output experiment](libtest-json.md) |

#### types team
| Goal                                                                                   | [RFC][valid_team_asks] | [RFC rev.][valid_team_asks] | [Stabilize.][valid_team_asks] | [FCP][valid_team_asks] |
| :--                                                                                    | :--          | :-- | :-- | :-- |
| ["Stabilizable" prototype for expanded const generics](min_generic_const_arguments.md) |              |     |     |     |
| [Async](async.md)                                                                      |              |     |     |     |
| ↳ Implementable trait aliases                                                          | ✅            |     |     |     |
| ↳ Return type notation                                                                 |              |     | ✅   |     |
| ↳ Unsafe binders                                                                       | Stretch goal |     |     |     |
| [Model coherence in a-mir-formality](formality.md)                                     |              |     |     |     |
| [Next-generation trait solver](next-solver.md)                                         |              |     |     | \*1 |
| [Prepare const traits for stabilization](const-trait.md)                               |              | \*2 |     |     |
| ↳ Formalize const-traits in a-mir-formality                                            |              |     |     |     |
| [SVE and SME on AArch64](arm-sve-sme.md)                                               |              |     |     |     |
| ↳ Extending type system to support scalable vectors                                    | ✅            |     |     |     |
| ↳ Investigate SME support                                                              |              |     |     |     |
| ↳ Land nightly experiment for SVE types                                                | ✅            |     |     |     |
| [Scalable Polonius support on nightly](Polonius.md)                                    |              |     |     |     |


\*1: for necessary refactorings ([from here](next-solver.md))


\*2: Types team needs to validate the approach ([from here](const-trait.md))

#### wg-macros team
| Goal                                                                     | [Policy][valid_team_asks] |
| :--                                                                      | :-- |
| [Declarative (`macro_rules!`) macro improvements](macro-improvements.md) | \*1 |
| ↳ Design for macro metavariable constructs                               |     |


\*1: Discussed with [Eric Holk][] and [Vincenzo Palazzo][]; lang would decide whether to delegate specific matters to wg-macros ([from here](macro-improvements.md))


### Definitions

Definitions for terms used above:

* *Author RFC* and *Implementation* means actually writing the code, document, whatever.
* *Design meeting* means holding a synchronous meeting to review a proposal and provide feedback (no decision expected).
* *RFC decisions* means reviewing an RFC and deciding whether to accept.
* *Org decisions* means reaching a decision on an organizational or policy matter.
* *Secondary review* of an RFC means that the team is "tangentially" involved in the RFC and should be expected to briefly review.
* *Stabilizations* means reviewing a stabilization and report and deciding whether to stabilize.
* *Standard reviews* refers to reviews for PRs against the repository; these PRs are not expected to be unduly large or complicated.
* Other kinds of decisions:
    * [Lang team experiments](https://lang-team.rust-lang.org/how_to/experiment.html) are used to add nightly features that do not yet have an RFC. They are limited to trusted contributors and are used to resolve design details such that an RFC can be written.
    * Compiler [Major Change Proposal (MCP)](https://forge.rust-lang.org/compiler/mcp.html) is used to propose a 'larger than average' change and get feedback from the compiler team.
    * Library [API Change Proposal (ACP)](https://std-dev-guide.rust-lang.org/development/feature-lifecycle.html) describes a change to the standard library.


### Frequently asked questions

#### What goals were not accepted?

The following goals were proposed but ultimately not accepted, either for want of resources or consensus. In some cases narrower versions of these goals were prepared.

| Goal                                          | Contact      | Task Owners and Champions |
| :--                                           | :--          | :--              |
| [Field Projections](field-projections.md)     | @y86-dev     | ![Help wanted][] |
| [Rust Specification Testing](spec-testing.md) | [Connor Horman][] |                  |


#### What do the column names like "Ded. r?" mean?

[valid_team_asks]: #what-do-the-column-names-like-ded-r-mean

Those column names refer to specific things that can be asked of teams:

| Ask                            | aka            | Description                                                                                                                                                                                    |
| :--                            | :--            | :--                                                                                                                                                                                            |
| "Allocate funds"               | Alloc funds    | allocate funding                                                                                                                                                                               |
| "Discussion and moral support" | Good vibes     | approve of this direction and be prepared for light discussion on Zulip or elsewhere                                                                                                           |
| "Deploy to production"         | Deploy         | deploy code to production (e.g., on crates.io                                                                                                                                                  |
| "Standard reviews"             | r?             | review PRs (PRs are not expected to be unduly large or complicated)                                                                                                                            |
| "Dedicated reviewer"           | Ded. r?        | assign a specific person (or people) to review a series of PRs, appropriate for large or complex asks                                                                                          |
| "Lang-team experiment"         | Experiment     | begin a [lang-team experiment](https://lang-team.rust-lang.org/how_to/experiment.html) authorizing experimental impl of lang changes before an RFC is written; limited to trusted contributors |
| "Design meeting"               | Design mtg.    | hold a synchronous meeting to review a proposal and provide feedback (no decision expected)                                                                                                    |
| "RFC decision"                 | RFC            | review an RFC and deciding whether to accept                                                                                                                                                   |
| "RFC secondary review"         | RFC rev.       | briefly review an RFC without need of a formal decision                                                                                                                                        |
| "Org decision"                 | Org            | reach a decision on an organizational or policy matter                                                                                                                                         |
| "MCP decision"                 | MCP            | accept a [Major Change Proposal](https://forge.rust-lang.org/compiler/mcp.html)                                                                                                                |
| "ACP decision"                 | ACP            | accept an [API Change Proposal](https://std-dev-guide.rust-lang.org/development/feature-lifecycle.html)                                                                                        |
| "Review/revise Reference PR"   | Reference text | assign a lang-docs team liaison to finalize edits to Rust Reference                                                                                                                            |
| "Stabilization decision"       | Stabilize.     | reach a decision on a stabilization proposal                                                                                                                                                   |
| "Policy decision"              | Policy         | make a decision related to team policy                                                                                                                                                         |
| "FCP decision(s)"              | FCP            | make formal decision(s) that require 'checkboxes' and a FCP (Final Comment Period)                                                                                                             |
| "Blog post approval"           | Blog           | approve of posting about this on the main Rust blog                                                                                                                                            |
| "Miscellaneous"                | Misc           | do some one-off action as described in the notes                                                                                                                                               |


<!-- GitHub usernames -->


[Bastian Kersting]: https://github.com/1c3t3a
[Boxy]: https://github.com/BoxyUwU
[Scott Schafer]: https://github.com/Muscraft
[Sparrow Li]: https://github.com/SparrowLii
[Manuel Drehwald]: https://github.com/ZuseZ4
[Alejandra González]: https://github.com/blyxyas
[Celina G. Val]: https://github.com/celinval
[Connor Horman]: https://github.com/chorman0773
[David Wood]: https://github.com/davidtwco
[Jacob Finkelman]: https://github.com/eh2406
[Eric Holk]: https://github.com/eholk
[Eric Huss]: https://github.com/ehuss
[Ed Page]: https://github.com/epage
[Esteban Kuber]: https://github.com/estebank
[Folkert de Vries]: https://github.com/folkertdev
[Jacob Pratt]: https://github.com/jhpratt
[Jieyou Xu]: https://github.com/jieyouxu
[Joel Marcey]: https://github.com/joelmarcey
[Josh Triplett]: https://github.com/joshtriplett
[Jack Wrenn]: https://github.com/jswrenn
[lcnr]: https://github.com/lcnr
[Rémy Rakic]: https://github.com/lqd
[Mara Bos]: https://github.com/m-ou-se
[Niko Matsakis]: https://github.com/nikomatsakis
[Predrag Gruevski]: https://github.com/obi1kenobi
[Oli Scherer]: https://github.com/oli-obk
[Santiago Pastorino]: https://github.com/spastorino
[Tyler Mandry]: https://github.com/tmandry
[Luca Versari]: https://github.com/veluca93
[Vincenzo Palazzo]: https://github.com/vincenzopalazzo
[walterhpearce]: https://github.com/walterhpearce
[Jane Lusby]: https://github.com/yaahc




[Help wanted]: https://img.shields.io/badge/Help%20wanted-yellow
[Complete]: https://img.shields.io/badge/Complete-green
