# Rust project goals for 2024H2

> ![Status: Accepted](https://img.shields.io/badge/Status-Accepted-green) [RFC #3672](https://github.com/rust-lang/rfcs/pull/3672) has been **accepted**, establishing [26 total Rust project goals for 2024H2](#other-goals).

This page lists the 26 project goals accepted for 2024h2.

## Flagship goals

Flagship goals represent the goals expected to have the broadest overall impact. 

| Goal                                                                           | Contact       | Tracking issue                                                                                                                                  |
| :--                                                                            | :--           | :--                                                                                                                                       |
| [Bring the Async Rust experience closer to parity with sync Rust](async.md)    | [Tyler Mandry][]      | [#105](https://github.com/rust-lang/goals/issues/105)     |
| [Resolve the biggest blockers to Linux building on stable Rust](rfl_stable.md) | [Niko Matsakis][] | [#116](https://github.com/rust-lang/goals/issues/116)     |
| [Rust 2024 Edition](Rust-2024-Edition.md)                                      | [TC][]  | [#117](https://github.com/rust-lang/goals/issues/117)     |


## Other goals

This is the full list of goals (including flagship).

**Invited goals.** Some goals here are marked with the ![Help wanted][] badge for their contact. These goals are called "invited goals". Teams have reserved some capacity to pursue these goals but until an appropriate owner is found they are only considered provisionally accepted. If you are interested in serving as the owner for one of these invited goals, reach out to the contact listed in the goal description.

| Goal                                                                                                      | Contact          | Tracking issue                                                                                                                                  |
| :--                                                                                                       | :--              | :--                                                                                                                                       |
| ["Stabilizable" prototype for expanded const generics](min_generic_const_arguments.md)                    | [Boxy][]         | [#100](https://github.com/rust-lang/goals/issues/100)     |
| [Assemble project goal slate](Project-goal-slate.md)                                                      | [Niko Matsakis][]    | [#102](https://github.com/rust-lang/goals/issues/102)     |
| [Associated type position impl trait](ATPIT.md)                                                           | [Oli Scherer][]         | [#103](https://github.com/rust-lang/goals/issues/103)     |
| [Begin resolving `cargo-semver-checks` blockers for merging into cargo](cargo-semver-checks.md)           | [Predrag Gruevski][]      | [#104](https://github.com/rust-lang/goals/issues/104)     |
| [Const traits](const-traits.md)                                                                           | [Deadbeef][]       | [#106](https://github.com/rust-lang/goals/issues/106)     |
| [Ergonomic ref-counting](ergonomic-rc.md)                                                                 | @jkelleyrtp      | [#107](https://github.com/rust-lang/goals/issues/107)     |
| [Explore sandboxed build scripts](sandboxed-build-script.md)                                              | [Weihang Lo][]       | [#108](https://github.com/rust-lang/goals/issues/108)     |
| [Expose experimental LLVM features for automatic differentiation and GPU offloading](Rust-for-SciComp.md) | [Manuel Drehwald][]          | [#109](https://github.com/rust-lang/goals/issues/109)     |
| [Extend pubgrub to match cargo's dependency resolution](pubgrub-in-cargo.md)                              | [Jacob Finkelman][]          | [#110](https://github.com/rust-lang/goals/issues/110)     |
| [Implement "merged doctests" to save doctest time](merged-doctests.md)                                    | [Guillaume Gomez][]  | [#111](https://github.com/rust-lang/goals/issues/111)     |
| [Make Rustdoc Search easier to learn](rustdoc-search.md)                                                  | [Michael Howell][]       | [#112](https://github.com/rust-lang/goals/issues/112)     |
| [Next-generation trait solver](next-solver.md)                                                            | [lcnr][]            | [#113](https://github.com/rust-lang/goals/issues/113)     |
| [Optimizing Clippy & linting](optimize-clippy.md)                                                         | [Alejandra González][]         | [#114](https://github.com/rust-lang/goals/issues/114)     |
| [Patterns of empty types](Patterns-of-empty-types.md)                                                     | [@Nadrieril][]       | [#115](https://github.com/rust-lang/goals/issues/115)     |
| [Provided reasons for yanked crates](yank-crates-with-a-reason.md)                                        | @Rustin170506    | [#101](https://github.com/rust-lang/goals/issues/101)     |
| [Scalable Polonius support on nightly](Polonius.md)                                                       | [Rémy Rakic][]             | [#118](https://github.com/rust-lang/goals/issues/118)     |
| [Stabilize cargo-script](cargo-script.md)                                                                 | [Ed Page][]           | [#119](https://github.com/rust-lang/goals/issues/119)     |
| [Stabilize doc_cfg](doc_cfg.md)                                                                           | [Guillaume Gomez][]  | [#120](https://github.com/rust-lang/goals/issues/120)     |
| [Stabilize parallel front end](parallel-front-end.md)                                                     | [Sparrow Li][]      | [#121](https://github.com/rust-lang/goals/issues/121)     |
| [Survey tools suitability for Std safety verification](std-verification.md)                               | [Celina G. Val][]        | [#126](https://github.com/rust-lang/goals/issues/126)     |
| [Testing infra + contributors for a-mir-formality](a-mir-formality.md)                                    | [Niko Matsakis][]    | [#122](https://github.com/rust-lang/goals/issues/122)     |
| [Use annotate-snippets for rustc diagnostic output](annotate-snippets.md)                                 | [Scott Schafer][]        | [#123](https://github.com/rust-lang/goals/issues/123)     |
| [User-wide build cache](user-wide-cache.md)                                                               | ![Help Wanted][] | [#124](https://github.com/rust-lang/goals/issues/124)     |

## Not accepted

This section contains goals that were proposed but ultimately not accepted, either for want of resources or consensus. In many cases, narrower versions of these goals were accepted.

| Goal                                                                           | Contact       | Task Owners and Champions       |
| :--                                                                            | :--           | :--                             |
| [Contracts and Invariants](Contracts-and-invariants.md)                        | [Felix Klock][]     |                                 |
| [Experiment with relaxing the Orphan Rule](Relaxing-the-Orphan-Rule.md)        | [Niko Matsakis][] | ![Help wanted][], Josh Triplett |
| [Faster build experience](faster-iterative-builds.md)                          | @jkelleyrtp   | [jkelleyrtp] + tbd              |
| [Reduce clones and unwraps, support partial borrows](ergonomics-initiative.md) | @jkelleyrtp   | @jkelleyrtp + tbd               |
| [Seamless C support](Seamless-C-Support.md)                                    | [Josh Triplett][] |                          



[Boxy]: https://github.com/BoxyUwU
[Guillaume Gomez]: https://github.com/GuillaumeGomez
[Scott Schafer]: https://github.com/Muscraft
[@Nadrieril]: https://github.com/Nadrieril
[Sparrow Li]: https://github.com/SparrowLii
[Manuel Drehwald]: https://github.com/ZuseZ4
[Alejandra González]: https://github.com/blyxyas
[Celina G. Val]: https://github.com/celinval
[Jacob Finkelman]: https://github.com/eh2406
[Ed Page]: https://github.com/epage
[Deadbeef]: https://github.com/fee1-dead
[lcnr]: https://github.com/lcnr
[Rémy Rakic]: https://github.com/lqd
[Niko Matsakis]: https://github.com/nikomatsakis
[Michael Howell]: https://github.com/notriddle
[Predrag Gruevski]: https://github.com/obi1kenobi
[Oli Scherer]: https://github.com/oli-obk
[Tyler Mandry]: https://github.com/tmandry
[TC]: https://github.com/traviscross
[Weihang Lo]: https://github.com/weihanglo
[Felix Klock]: https://github.com/pnkfelix



[Help wanted]: https://img.shields.io/badge/Help%20wanted-yellow
