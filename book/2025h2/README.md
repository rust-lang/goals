> ![Status: Accepted](https://img.shields.io/badge/Status-Accepted-green) [RFC #3849](https://github.com/rust-lang/rfcs/pull/3849) has been **accepted**, establishing [41 total Rust project goals for 2025H2](#project-goals).

## Summary

Propose a slate of 41 goals for 2025H2.

## Motivation

The 2025h2 goal slate consists of 41 project goals, of which we have selected a subset as **flagship goals**. Flagship goals represent the highest priority being done by the various Rust teams.


## Guide-level explanation

### Rust's mission

Our goals are selected to further Rust's mission of making it dramatically more accessible to author and maintain *foundational software*—the software that underlies everything else. This includes the CLI tools and development infrastructure that developers rely on, the cloud platforms that run applications, the embedded systems in devices around us, and increasingly the kernels and operating systems that power it all.

Foundational software has particularly demanding requirements: reliability is paramount because when foundations fail, everything built on top fails too. Performance overhead must be minimized because it becomes a floor on what the layers above can achieve. Traditionally, meeting these requirements meant choosing between the power-but-danger of C/C++ or the safety-but-constraints of higher-level languages used in very specific ways.

Rust changes this balance by combining zero-cost abstractions with memory safety guarantees, often allowing you to write high-level code with low-level performance. While Rust's primary focus remains foundational software, we also recognize that supporting higher-level applications helps identify ergonomic improvements that benefit all users and enables developers to use Rust throughout their entire stack.

### Flagship goals

This period we have 14 flagship goals, broken out into four themes:

* [Beyond the `&`](#beyond-the-), making it possible to create user-defined smart pointers that are as ergonomic as Rust's built-in references `&`.
* [Unblocking dormant traits](#unblocking-dormant-traits), extending the core capabilities of Rust's trait system to unblock long-desired features for language interop, lending iteration, and more.
* [Flexible, fast(er) compilation](#flexible-faster-compilation), making it faster to build Rust programs and improving support for specialized build scenarios like embedded usage and sanitizers.
* [Higher-level Rust](#higher-level-rust), making higher-level usage patterns in Rust easier.

#### "Beyond the `&`"

| Goal                                                                         | Contact      | Task Owners and Champions                    |
| :--                                                                          | :--          | :--                                          |
| [Continue Experimentation with Pin Ergonomics](pin-ergonomics.md)            | [Frank King][]  | [Oli Scherer][] ([compiler]), [TC][] ([lang]) |
| [Design a language feature to solve Field Projections](field-projections.md) | [Benno Lossin][] | [Tyler Mandry][] ([lang])                            |
| [Reborrow traits](autoreborrow-traits.md)                                    | [Aapo Alasuutari][]    | [Oli Scherer][] ([compiler]), [Tyler Mandry][] ([lang])     |


One of Rust's core value propositions is that it's a "library-based language"—libraries can build abstractions that feel built-in to the language even when they're not. Smart pointer types like `Rc` and `Arc` are prime examples, implemented purely in the standard library yet feeling like native language features. However, Rust's built-in reference types (`&T` and `&mut T`) have special capabilities that user-defined smart pointers cannot replicate. This creates a "second-class citizen" problem where custom pointer types can't provide the same ergonomic experience as built-in references.

The "Beyond the `&`" initiative aims to share `&`'s special capabilities, allowing library authors to create smart pointers that are truly indistinguishable from built-in references in terms of syntax and ergonomics. This will enable more ergonomic smart pointers for use in cross-language interop (e.g., references to objects in other languages like C++ or Python) and for low-level projects like Rust for Linux which use smart pointers to express particular data structures.

#### "Unblocking dormant traits"

| Goal                                                    | Contact   | Task Owners and Champions                                                                             |
| :--                                                     | :--       | :--                                                                                                   |
| [Evolving trait hierarchies](evolving-traits.md)        | [Taylor Cramer][] | [Taylor Cramer][] & others, [Taylor Cramer][] ([lang]), [Oli Scherer][] ([types])                                            |
| [In-place initialization](in-place-initialization.md)   | [Alice Ryhl][] | [Benno Lossin][], [Michael Goulet][], [Taylor Cramer][], [Josh Triplett][], [Gary Guo][], [Yoshua Wuyts][], [Taylor Cramer][] ([lang]) |
| [Next-generation trait solver](next-solver.md)          | [lcnr][]     | [Boxy][], [Michael Goulet][], [lcnr][] ([types])                                                           |
| [Stabilizable Polonius support on nightly](polonius.md) | [Rémy Rakic][]      | [Amanda Stjerna][], [Niko Matsakis][], [Jack Huey][] ([types])                                                    |


Rust's trait system is one of its most powerful features, but it has a number of longstanding limitations that are preventing us from adopting new patterns. The goals in this category unblock a number of new capabilities:

* [Polonius](./polonius.md) will enable new borrowing patterns, and in particular [unblock "lending iterators"](https://github.com/rust-lang/rust/issues/92985). Over the last few goal periods we have identified an "alpha" version of polonius that addresses the most important cases while being relatively simple and optimizable. Our goal for 2025H2 is to implement this algorithm in a form that is ready for stabilization in 2026.
* The [next gen trait solver](./next-solver.md) is a refactored trait solver that unblocks better support for numerous language features (implied bounds, negative impls, the list goes on) in addition to closing a number of existing bugs and unsoundnesses. Over the last few goal periods, the trait solver went from early prototype to being production use in coherence. The goal for 2025H2 is to prepare it for stabilization.
* The work on [evolving trait hierarchies](./evolving-traits.md) will make it possible to refactor some parts of an existing trait out into a new supertrait so they can be used on their own. This unblocks a number of features where the existing trait is insufficiently general, in particular stabilizing support for custom receiver types, a prior project goal that wound up blocking on this refactoring. This will also make it safer to provide stable traits in the standard library, while preserving the ability to evolve them in the future.
* The work to [expand Rust's `Sized` hierarchy](./scalable-vectors.md) will permit us to express types that are neither `Sized` nor `?Sized`, such as extern types (which have no size) or Arm's Scalable Vector Extension (which have a size that is known at runtime, but not compilation time). This goal builds on [RFC #3729](https://github.com/rust-lang/rfcs/pull/3729) and [RFC #3838](https://github.com/rust-lang/rfcs/pull/3838), authored in previous project goal periods.
* [In-place initialization](./in-place-initialization.md) allows creating structs and values that are tied to a particular place in memory. While useful directly for projects doing advanced C interop, it also unblocks expanding `dyn Trait` to support for `async fn` and `-> impl Trait` methods, as compiling such methods requires the ability for the callee to return a future whose size is not known to the caller.

#### "Flexible, fast(er) compilation"

| Goal                                                                | Contact     | Task Owners and Champions                                                  |
| :--                                                                 | :--         | :--                                                                        |
| [build-std](build-std.md)                                           | [David Wood][]  | [Adam Gemmell][], [Eric Huss][] ([cargo]), [David Wood][] ([compiler]), [Amanieu d'Antras][] ([libs]) |
| [Production-ready cranelift backend](production-ready-cranelift.md) | [Folkert de Vries][] | [bjorn3][], [Trifecta Tech Foundation], [bjorn3][] ([compiler])                  |
| [Promoting Parallel Front End](parallel-front-end.md)               | [Sparrow Li][] |                                                                            |
| [Relink don't Rebuild](relink-dont-rebuild.md)                      | [Jane Lusby][]      | @dropbear32, @osiewicz, [Weihang Lo][] ([cargo]), [Oli Scherer][] ([compiler])        |


The "Flexible, fast(er) compilation" initiative focuses on improving Rust's build system to better serve both specialized use cases and everyday development workflows:

* We are improving compilation performance through (1) [parallel compilation in the compiler front-end](./parallel-front-end.md), which delivers 20-30% faster builds, and (2) [making the Cranelift backend production-ready for development use](./production-ready-cranelift.md), offering roughly 20% faster code generation compared to LLVM for debug builds.
* We are working to [stabilize a core MVP of the `-Zbuild-std` feature](./build-std.md), which allows developers to rebuild the standard library from source with custom compiler flags. This unblocks critical use cases for embedded developers and low-level projects like Rust for Linux, while also enabling improvements like using sanitizers with the standard library or building `std` with debug information.

#### "Higher-level Rust"

| Goal                                                                | Contact       | Task Owners and Champions                                             |
| :--                                                                 | :--           | :--                                                                   |
| [Ergonomic ref-counting: RFC decision and preview](ergonomic-rc.md) | [Niko Matsakis][] | [Santiago Pastorino][], [Santiago Pastorino][] ([compiler]), [Niko Matsakis][] ([lang])         |
| [Stabilize cargo-script](cargo-script.md)                           | [Ed Page][]        | [Ed Page][] ([cargo]), [Josh Triplett][] ([lang]), [Josh Triplett][] ([lang-docs]) |


People generally start using Rust for foundational use cases, where the requirements for performance or reliability make it an obvious choice. But once they get used to it, they often find themselves turning to Rust even for higher-level use cases, like scripting, web services, or even GUI applications. Rust is often "surprisingly tolerable" for these high-level use cases -- except for some specific pain points that, while they impact everyone using Rust, hit these use cases particularly hard. We plan two flagship goals this period in this area:

* We aim to stabilize [cargo script](./cargo-script.md), a feature that allows single-file Rust programs that embed their dependencies, making it much easier to write small utilities, share code examples, and create reproducible bug reports without the overhead of full Cargo projects.
* We aim to finalize the design of [ergonomic ref-counting](./ergonomic-rc.md) and to finalize the experimental impl feature so it is ready for beta testing. Ergonomic ref counting makes it less cumbersome to work with ref-counted types like `Rc` and `Arc`, particularly in closures.

### Project goals

The full slate of project goals are as follows. These goals all have identified points of contact who will drive the work forward as well as a viable work plan. The goals include asks from the listed Rust teams, which are cataloged in the [team asks](#team-asks) section below.

**Invited goals.** Some goals of the goals below are "invited goals", meaning that for that goal to happen we need someone to step up and serve as a contact. To find the invited goals, look for the ![Help wanted][] badge in the table below. Invited goals have reserved capacity for teams and a mentor, so if you are someone looking to help Rust progress, they are a great way to get involved.

| Goal                                                                                                       | Contact          | Task Owners and Champions                                                                                                                                             |
| :--                                                                                                        | :--              | :--                                                                                                                                                                   |
| [Add a team charter for rustdoc team](rustdoc-team-charter.md)                                             | [Guillaume Gomez][]  | [Guillaume Gomez][] ([rustdoc])                                                                                                                                           |
| [Borrow checking in a-mir-formality](a-mir-formality.md)                                                   | [Niko Matsakis][]    | [tiif][], [Niko Matsakis][] ([types])                                                                                                                                        |
| [build-std](build-std.md)                                                                                  | [David Wood][]       | [Adam Gemmell][], [Eric Huss][] ([cargo]), [David Wood][] ([compiler]), [Amanieu d'Antras][] ([libs])                                                                                            |
| [C++/Rust Interop Problem Space Mapping](interop-problem-map.md)                                           | [Joel Marcey][]      | [Oli Scherer][] ([compiler]), [Tyler Mandry][] ([lang]), [David Tolnay][] ([libs])                                                                                                           |
| [Comprehensive niche checks for Rust](comprehensive-niche-checks.md)                                       | [Bastian Kersting][]          | [Bastian Kersting][], [Jakob Koschel][], [Ben Kimock][] ([compiler]), [Ben Kimock][] ([opsem])                                                                                                     |
| [Const Generics](const-generics.md)                                                                        | [Boxy][]         | [Noah Lev][], [Niko Matsakis][] ([lang])                                                                                                                                      |
| [Continue Experimentation with Pin Ergonomics](pin-ergonomics.md)                                          | [Frank King][]      | [Oli Scherer][] ([compiler]), [TC][] ([lang])                                                                                                                          |
| [Continue resolving `cargo-semver-checks` blockers for merging into cargo](cargo-semver-checks.md)         | [Predrag Gruevski][]      | [Ed Page][] ([cargo]), [Alona Enraght-Moony][] ([rustdoc])                                                                                                                          |
| [Design a language feature to solve Field Projections](field-projections.md)                               | [Benno Lossin][]     | [Tyler Mandry][] ([lang])                                                                                                                                                     |
| [Develop the capabilities to keep the FLS up to date](FLS-up-to-date-capabilities.md)                      | [Pete LeVasseur][]      | Contributors from Ferrous Systems and others TBD, `t-spec` and contributors from Ferrous Systems, [Jakub Beránek][] ([bootstrap]), [Niko Matsakis][] ([lang]), [Pete LeVasseur][] ([spec]) |
| [Emit Retags in Codegen](codegen_retags.md)                                                                | [Ian McCormack][]        | [Ralf Jung][] ([compiler]), [Tyler Mandry][] ([lang]), [Ralf Jung][] ([opsem])                                                                                                        |
| [Ergonomic ref-counting: RFC decision and preview](ergonomic-rc.md)                                        | [Niko Matsakis][]    | [Santiago Pastorino][], [Santiago Pastorino][] ([compiler]), [Niko Matsakis][] ([lang])                                                                                                         |
| [Evolving trait hierarchies](evolving-traits.md)                                                           | [Taylor Cramer][]        | [Taylor Cramer][] & others, [Taylor Cramer][] ([lang]), [Oli Scherer][] ([types])                                                                                                            |
| [Expand the Rust Reference to specify more aspects of the Rust language](reference-expansion.md)           | [Josh Triplett][]    | [Amanieu d'Antras][], [Guillaume Gomez][], [Jack Huey][], [lcnr][], [Mara Bos][], [Vadim Petrochenkov][], [Jane Lusby][], [Josh Triplett][] ([lang-docs]), [Josh Triplett][] ([spec])                                     |
| [Finish the libtest json output experiment](libtest-json.md)                                               | [Ed Page][]           | [Ed Page][] ([cargo])                                                                                                                                                      |
| [Finish the std::offload module](finishing-gpu-offload.md)                                                 | [Manuel Drehwald][]          | LLVM offload/GPU contributors, [Manuel Drehwald][] ([compiler]), [TC][] ([lang])                                                                                            |
| [Getting Rust for Linux into stable Rust: compiler features](Rust-for-Linux-compiler.md)                   | [Tomáš Šedovič][]    | (depending on the flag), [Wesley Wiser][] ([compiler])                                                                                                                    |
| [Getting Rust for Linux into stable Rust: language features](Rust-for-Linux-language.md)                   | [Tomáš Šedovič][]    | [Ding Xiang Fei][], [Josh Triplett][] ([lang]), [TC][] ([lang-docs])                                                                                                 |
| [Implement Open API Namespace Support](open-namespaces.md)                                                 | ![Help Wanted][] | [b-naber][], [Ed Page][] ([cargo]), [b-naber][] ([compiler]), [Carol Nichols][] ([crates-io])                                                                                       |
| [In-place initialization](in-place-initialization.md)                                                      | [Alice Ryhl][]        | [Benno Lossin][], [Michael Goulet][], [Taylor Cramer][], [Josh Triplett][], [Gary Guo][], [Yoshua Wuyts][], [Taylor Cramer][] ([lang])                                                                 |
| [MIR move elimination](mir-move-elimination.md)                                                            | [Amanieu d'Antras][]         | [Amanieu d'Antras][] ([lang])                                                                                                                                                     |
| [Next-generation trait solver](next-solver.md)                                                             | [lcnr][]            | [Boxy][], [Michael Goulet][], [lcnr][] ([types])                                                                                                                           |
| [Production-ready cranelift backend](production-ready-cranelift.md)                                        | [Folkert de Vries][]      | [bjorn3][], [Trifecta Tech Foundation], [bjorn3][] ([compiler])                                                                                                             |
| [Promoting Parallel Front End](parallel-front-end.md)                                                      | [Sparrow Li][]      |                                                                                                                                                                       |
| [Prototype a new set of Cargo "plumbing" commands](cargo-plumbing.md)                                      | ![Help Wanted][] | ![Help wanted][], [Ed Page][] ([cargo])                                                                                                                                    |
| [Prototype Cargo build analysis](cargo-build-analysis.md)                                                  | [Weihang Lo][]       | ![Help wanted][] [Weihang Lo][], [Weihang Lo][] ([cargo])                                                                                                                     |
| [Reborrow traits](autoreborrow-traits.md)                                                                  | [Aapo Alasuutari][]        | [Oli Scherer][] ([compiler]), [Tyler Mandry][] ([lang])                                                                                                                              |
| [reflection and comptime](reflection-and-comptime.md)                                                      | [Oli Scherer][]         | [Oli Scherer][] ([compiler]), [Scott McMurray][] ([lang]), [Josh Triplett][] ([libs])                                                                                                     |
| [Relink don't Rebuild](relink-dont-rebuild.md)                                                             | [Jane Lusby][]           | @dropbear32, @osiewicz, [Weihang Lo][] ([cargo]), [Oli Scherer][] ([compiler])                                                                                                   |
| [Rework Cargo Build Dir Layout](cargo-build-dir-layout.md)                                                 | [Ross Sullivan][]     | [Weihang Lo][] ([cargo])                                                                                                                                                  |
| [Run more tests for GCC backend in the Rust's CI](gcc-backend-tests.md)                                    | [Guillaume Gomez][]  | [Wesley Wiser][] ([compiler]), [Marco Ieni][] ([infra])                                                                                                                       |
| [Rust Stabilization of MemorySanitizer and ThreadSanitizer Support](stabilization-of-sanitizer-support.md) | [Jakob Koschel][]       | [Bastian Kersting][], [Jakob Koschel][]                                                                                      |
| [Rust Vision Document](rust-vision-doc.md)                                                                 | [Niko Matsakis][]    | vision team                                                                                                                                                           |
| [rustc-perf improvements](rustc-perf-improvements.md)                                                      | [James][]    | [Jakub Beránek][], [David Wood][], [David Wood][] ([compiler]), [Jakub Beránek][] ([infra])                                                                                                       |
| [Stabilizable Polonius support on nightly](polonius.md)                                                    | [Rémy Rakic][]             | [Amanda Stjerna][], [Niko Matsakis][], [Jack Huey][] ([types])                                                                                                                    |
| [Stabilize cargo-script](cargo-script.md)                                                                  | [Ed Page][]           | [Ed Page][] ([cargo]), [Josh Triplett][] ([lang]), [Josh Triplett][] ([lang-docs])                                                                                                 |
| [Stabilize public/private dependencies](pub-priv.md)                                                       | ![Help Wanted][] | ![Help wanted][], [Ed Page][] ([cargo])                                                                                                                                    |
| [Stabilize rustdoc `doc_cfg` feature](rustdoc-doc-cfg.md)                                                  | [Guillaume Gomez][]  | [Guillaume Gomez][] ([rustdoc])                                                                                                                                           |
| [SVE and SME on AArch64](scalable-vectors.md)                                                              | [David Wood][]       | [David Wood][] ([compiler]), [Niko Matsakis][] ([lang]), [Amanieu d'Antras][] ([libs])                                                                                                    |
| [Type System Documentation](typesystem-docs.md)                                                            | [Boxy][]         | [lcnr][], [Boxy][] ([types])                                                                                                                                             |
| [Unsafe Fields](unsafe-fields.md)                                                                          | [Jack Wrenn][]         | [Jacob Pratt][], [Luca Versari][], [Jack Wrenn][] ([compiler]), [Scott McMurray][] ([lang])                                                                                                        |


### Goals by champion

Who is championing which goals?

| Champion        | # | Goal                                                                                               |
| :--             | :-- | :--                                                                                                |
| [Amanieu d'Antras][]        | 3 | [MIR move elimination](mir-move-elimination.md)                                                    |
|                 |   | [SVE and SME on AArch64](scalable-vectors.md)                                                      |
|                 |   | [build-std](build-std.md)                                                                          |
| [Guillaume Gomez][] | 2 | [Add a team charter for rustdoc team](rustdoc-team-charter.md)                                     |
|                 |   | [Stabilize rustdoc `doc_cfg` feature](rustdoc-doc-cfg.md)                                          |
| [Pete LeVasseur][]     | 1 | [Develop the capabilities to keep the FLS up to date](FLS-up-to-date-capabilities.md)              |
| [Ralf Jung][]       | 1 | [Emit Retags in Codegen](codegen_retags.md)                                                        |
| [Wesley Wiser][]    | 2 | [Getting Rust for Linux into stable Rust: compiler features](Rust-for-Linux-compiler.md)           |
|                 |   | [Run more tests for GCC backend in the Rust's CI](gcc-backend-tests.md)                            |
| [Manuel Drehwald][]         | 1 | [Finish the std::offload module](finishing-gpu-offload.md)                                         |
| [Alona Enraght-Moony][]  | 1 | [Continue resolving `cargo-semver-checks` blockers for merging into cargo](cargo-semver-checks.md) |
| [b-naber][]        | 1 | [Implement Open API Namespace Support](open-namespaces.md)                                         |
| [bjorn3][]         | 1 | [Production-ready cranelift backend](production-ready-cranelift.md)                                |
| [Boxy][]        | 1 | [Type System Documentation](typesystem-docs.md)                                                    |
| [Carol Nichols][]  | 1 | [Implement Open API Namespace Support](open-namespaces.md)                                         |
| [Taylor Cramer][]       | 2 | [Evolving trait hierarchies](evolving-traits.md)                                                   |
|                 |   | [In-place initialization](in-place-initialization.md)                                              |
| [David Wood][]      | 3 | [SVE and SME on AArch64](scalable-vectors.md)                                                      |
|                 |   | [build-std](build-std.md)                                                                          |
|                 |   | [rustc-perf improvements](rustc-perf-improvements.md)                                              |
| [David Tolnay][]        | 1 | [C++/Rust Interop Problem Space Mapping](interop-problem-map.md)                                   |
| [Eric Huss][]          | 1 | [build-std](build-std.md)                                                                          |
| [Ed Page][]          | 6 | [Continue resolving `cargo-semver-checks` blockers for merging into cargo](cargo-semver-checks.md) |
|                 |   | [Finish the libtest json output experiment](libtest-json.md)                                       |
|                 |   | [Implement Open API Namespace Support](open-namespaces.md)                                         |
|                 |   | [Prototype a new set of Cargo "plumbing" commands](cargo-plumbing.md)                              |
|                 |   | [Stabilize cargo-script](cargo-script.md)                                                          |
|                 |   | [Stabilize public/private dependencies](pub-priv.md)                                               |
| [Jack Huey][]       | 1 | [Stabilizable Polonius support on nightly](polonius.md)                                            |
| [Josh Triplett][]   | 4 | [Expand the Rust Reference to specify more aspects of the Rust language](reference-expansion.md)   |
|                 |   | [Getting Rust for Linux into stable Rust: language features](Rust-for-Linux-language.md)           |
|                 |   | [Stabilize cargo-script](cargo-script.md)                                                          |
|                 |   | [reflection and comptime](reflection-and-comptime.md)                                              |
| [Jack Wrenn][]        | 1 | [Unsafe Fields](unsafe-fields.md)                                                                  |
| [Jakub Beránek][]         | 2 | [Develop the capabilities to keep the FLS up to date](FLS-up-to-date-capabilities.md)              |
|                 |   | [rustc-perf improvements](rustc-perf-improvements.md)                                              |
| [lcnr][]           | 1 | [Next-generation trait solver](next-solver.md)                                                     |
| [Marco Ieni][]      | 1 | [Run more tests for GCC backend in the Rust's CI](gcc-backend-tests.md)                            |
| [Niko Matsakis][]   | 5 | [Borrow checking in a-mir-formality](a-mir-formality.md)                                           |
|                 |   | [Const Generics](const-generics.md)                                                                |
|                 |   | [Develop the capabilities to keep the FLS up to date](FLS-up-to-date-capabilities.md)              |
|                 |   | [Ergonomic ref-counting: RFC decision and preview](ergonomic-rc.md)                                |
|                 |   | [SVE and SME on AArch64](scalable-vectors.md)                                                      |
| [Oli Scherer][]        | 6 | [C++/Rust Interop Problem Space Mapping](interop-problem-map.md)                                   |
|                 |   | [Continue Experimentation with Pin Ergonomics](pin-ergonomics.md)                                  |
|                 |   | [Evolving trait hierarchies](evolving-traits.md)                                                   |
|                 |   | [Reborrow traits](autoreborrow-traits.md)                                                          |
|                 |   | [Relink don't Rebuild](relink-dont-rebuild.md)                                                     |
|                 |   | [reflection and comptime](reflection-and-comptime.md)                                              |
| [Vadim Petrochenkov][]   | 1 | [Delegation](delegation.md)                                                                        |
| [Ben Kimock][]       | 1 | [Comprehensive niche checks for Rust](comprehensive-niche-checks.md)                               |
| [Scott McMurray][]       | 2 | [Unsafe Fields](unsafe-fields.md)                                                                  |
|                 |   | [reflection and comptime](reflection-and-comptime.md)                                              |
| [Santiago Pastorino][]     | 1 | [Ergonomic ref-counting: RFC decision and preview](ergonomic-rc.md)                                |
| [Tyler Mandry][]        | 4 | [C++/Rust Interop Problem Space Mapping](interop-problem-map.md)                                   |
|                 |   | [Design a language feature to solve Field Projections](field-projections.md)                       |
|                 |   | [Emit Retags in Codegen](codegen_retags.md)                                                        |
|                 |   | [Reborrow traits](autoreborrow-traits.md)                                                          |
| [TC][]    | 3 | [Continue Experimentation with Pin Ergonomics](pin-ergonomics.md)                                  |
|                 |   | [Finish the std::offload module](finishing-gpu-offload.md)                                         |
|                 |   | [Getting Rust for Linux into stable Rust: language features](Rust-for-Linux-language.md)           |
| [Weihang Lo][]      | 3 | [Prototype Cargo build analysis](cargo-build-analysis.md)                                          |
|                 |   | [Relink don't Rebuild](relink-dont-rebuild.md)                                                     |
|                 |   | [Rework Cargo Build Dir Layout](cargo-build-dir-layout.md)                                         |


### Team asks

The following table highlights the asks from each affected team.
The "owner" in the column is the person expecting to do the design/implementation work that the team will be approving.


#### bootstrap team
| Goal                                                                                                       | [Ded. r?][valid_team_asks] |
| :--                                                                                                        | :-- |
| [Develop the capabilities to keep the FLS up to date](FLS-up-to-date-capabilities.md)                      |     |
| [Rust Stabilization of MemorySanitizer and ThreadSanitizer Support](stabilization-of-sanitizer-support.md) | ✅   |

#### cargo team
| Goal                                                                                               | [Design mtg.][valid_team_asks] | [RFC][valid_team_asks] |
| :--                                                                                                | :-- | :-- |
| [Continue resolving `cargo-semver-checks` blockers for merging into cargo](cargo-semver-checks.md) |     |     |
| [Finish the libtest json output experiment](libtest-json.md)                                       |     |     |
| [Implement Open API Namespace Support](open-namespaces.md)                                         |     |     |
| [Prototype Cargo build analysis](cargo-build-analysis.md)                                          |     |     |
| [Prototype a new set of Cargo "plumbing" commands](cargo-plumbing.md)                              |     |     |
| [Relink don't Rebuild](relink-dont-rebuild.md)                                                     |     |     |
| [Rework Cargo Build Dir Layout](cargo-build-dir-layout.md)                                         |     |     |
| [Stabilize cargo-script](cargo-script.md)                                                          |     |     |
| [Stabilize public/private dependencies](pub-priv.md)                                               |     |     |
| [build-std](build-std.md)                                                                          | \*1 | ✅   |


\*1: Review initial RFC draft ([from here](build-std.md))

#### compiler team
| Goal                                                                                                       | [Ded. r?][valid_team_asks] | [Experiment][valid_team_asks] | [Design mtg.][valid_team_asks] | [RFC][valid_team_asks] | [MCP][valid_team_asks] | [Stabilize.][valid_team_asks] | [Policy][valid_team_asks] |
| :--                                                                                                        | :--       | :-- | :-- | :-- | :-- | :-- | :-- |
| [C++/Rust Interop Problem Space Mapping](interop-problem-map.md)                                           |           |     |     |     |     |     |     |
| [Comprehensive niche checks for Rust](comprehensive-niche-checks.md)                                       | [Ben Kimock][] |     |     |     | \*5 |     |     |
| [Continue Experimentation with Pin Ergonomics](pin-ergonomics.md)                                          |           |     |     |     |     |     |     |
| [Emit Retags in Codegen](codegen_retags.md)                                                                | \*1       |     | ✅   | ✅   |     |     |     |
| [Ergonomic ref-counting: RFC decision and preview](ergonomic-rc.md)                                        |           |     |     |     |     |     |     |
| [Evolving trait hierarchies](evolving-traits.md)                                                           |           |     |     |     |     |     |     |
| [Finish the std::offload module](finishing-gpu-offload.md)                                                 |           |     |     |     |     |     |     |
| [Getting Rust for Linux into stable Rust: compiler features](Rust-for-Linux-compiler.md)                   |           |     |     |     |     |     |     |
| ↳ Finish and stabilize a given `-Z...` flag                                                                |           |     |     |     |     | ✅   |     |
| [Implement Open API Namespace Support](open-namespaces.md)                                                 |           |     |     |     |     |     |     |
| [MIR move elimination](mir-move-elimination.md)                                                            |           |     |     | ✅   |     |     |     |
| [Production-ready cranelift backend](production-ready-cranelift.md)                                        | \*2       |     |     |     |     |     |     |
| [Promoting Parallel Front End](parallel-front-end.md)                                                      |           |     |     |     |     |     |     |
| [Reborrow traits](autoreborrow-traits.md)                                                                  |           |     |     |     |     |     |     |
| [Relink don't Rebuild](relink-dont-rebuild.md)                                                             |           |     | ✅   |     |     |     |     |
| [Run more tests for GCC backend in the Rust's CI](gcc-backend-tests.md)                                    |           |     |     |     |     |     |     |
| [Rust Stabilization of MemorySanitizer and ThreadSanitizer Support](stabilization-of-sanitizer-support.md) |           |     |     |     |     | ✅   |     |
| [SVE and SME on AArch64](scalable-vectors.md)                                                              |           | \*6 |     |     |     |     |     |
| [Stabilize cargo-script](cargo-script.md)                                                                  |           |     |     |     |     |     |     |
| ↳ Implement language feature `frontmatter`                                                                 |           |     |     |     |     |     |     |
| [Stabilize public/private dependencies](pub-priv.md)                                                       |           |     |     |     |     |     |     |
| [Unsafe Fields](unsafe-fields.md)                                                                          |           |     |     |     |     |     |     |
| [build-std](build-std.md)                                                                                  |           |     | \*3 | ✅   |     |     |     |
| [reflection and comptime](reflection-and-comptime.md)                                                      |           |     |     |     |     |     |     |
| ↳ Implement language feature                                                                               |           |     |     |     |     |     |     |
| [rustc-perf improvements](rustc-perf-improvements.md)                                                      |           |     |     |     |     |     | \*4 |


\*1: Most of our changes are within `rustc_codegen_ssa`, but it would also be helpful to have feedback from someone familiar with how retags are handled within Miri's [`borrow_tracker`](https://doc.rust-lang.org/nightly/nightly-rustc/miri/borrow_tracker/index.html) module. ([from here](codegen_retags.md))


\*2: Larger changes to `rustc_codegen_ssa`. While not strictly required, we think having a dedicated reviewer will speed up our progress. ([from here](production-ready-cranelift.md))


\*3: Review initial RFC draft ([from here](build-std.md))


\*4: Update performance regression policy ([from here](rustc-perf-improvements.md))


\*5: Where to insert the check / checked load ([from here](comprehensive-niche-checks.md))


\*6: Approve experiment of [rfcs#3838] ([from here](scalable-vectors.md))

#### crates-io team
| Goal                                                       |
| :--                                                        |
| [Implement Open API Namespace Support](open-namespaces.md) |

#### infra team
| Goal                                                                                                       | [Deploy][valid_team_asks] |
| :--                                                                                                        | :-- |
| [Run more tests for GCC backend in the Rust's CI](gcc-backend-tests.md)                                    |     |
| [Rust Stabilization of MemorySanitizer and ThreadSanitizer Support](stabilization-of-sanitizer-support.md) |     |
| [rustc-perf improvements](rustc-perf-improvements.md)                                                      | \*1 |


\*1: rustc-perf improvements, testing infrastructure ([from here](rustc-perf-improvements.md))

#### lang team
| Goal                                                                                     | [Experiment][valid_team_asks] | [Design mtg.][valid_team_asks] | [RFC][valid_team_asks] | [Stabilize.][valid_team_asks] |
| :--                                                                                      | :--           | :--                 | :--      | :-- |
| [C++/Rust Interop Problem Space Mapping](interop-problem-map.md)                         |               |                     |          |     |
| [Const Generics](const-generics.md)                                                      |               | \*3                 |          |     |
| [Continue Experimentation with Pin Ergonomics](pin-ergonomics.md)                        |               | ✅                   |          |     |
| [Design a language feature to solve Field Projections](field-projections.md)             | \*5           | \*4                 |          |     |
| [Develop the capabilities to keep the FLS up to date](FLS-up-to-date-capabilities.md)    |               |                     |          |     |
| [Ergonomic ref-counting: RFC decision and preview](ergonomic-rc.md)                      |               | \*7                 | \*8      |     |
| [Evolving trait hierarchies](evolving-traits.md)                                         |               |                     |          | \*6 |
| [Finish the std::offload module](finishing-gpu-offload.md)                               | ![Complete][] |                     |          |     |
| [Getting Rust for Linux into stable Rust: language features](Rust-for-Linux-language.md) |               |                     |          |     |
| ↳ Finish and stabilize `arbitrary_self_types` and `derive_coerce_pointee`                |               |                     |          | ✅   |
| [In-place initialization](in-place-initialization.md)                                    |               | Two design meetings |          |     |
| [MIR move elimination](mir-move-elimination.md)                                          |               |                     | ✅        |     |
| [Reborrow traits](autoreborrow-traits.md)                                                | \*2           |                     |          |     |
| [SVE and SME on AArch64](scalable-vectors.md)                                            |               |                     | \*9 \*10 |     |
| [Stabilize cargo-script](cargo-script.md)                                                |               |                     |          |     |
| ↳ Stabilize language feature `frontmatter`                                               |               |                     |          | ✅   |
| [Unsafe Fields](unsafe-fields.md)                                                        |               | ✅                   | ✅        |     |
| [reflection and comptime](reflection-and-comptime.md)                                    |               |                     |          |     |
| ↳ Design language feature to solve problem                                               | \*1           |                     |          |     |
| ↳ Implement language feature                                                             |               | ✅                   |          |     |


\*1: Needs libstd data structures (lang items) to make the specialization data available ([from here](reflection-and-comptime.md))


\*2: allows coding pre-RFC; only for trusted contributors ([from here](autoreborrow-traits.md))


\*3: topic: `adt_const_params` design ([from here](const-generics.md))


\*4: Possibly more than one required as well as discussions on zulip. ([from here](field-projections.md))


\*5: [Ding Xiang Fei][], [Benno Lossin][] ([from here](field-projections.md))


\*6: Stabilizing `arbitrary_self_types`. Unblocked by new `Receiver` API. ([from here](evolving-traits.md))


\*7: Two meetings to evaluate both approaches ([from here](ergonomic-rc.md))


\*8: Choose between maximally additive vs seamlessly integrated ([from here](ergonomic-rc.md))


\*9: Language team decide whether to accept [rfcs#3729] ([from here](scalable-vectors.md))


\*10: Compiler/Library team decide whether to accept [rfcs#3838] ([from here](scalable-vectors.md))

#### lang-docs team
| Goal                                                                                             | [Reference text][valid_team_asks] |
| :--                                                                                              | :--    |
| [Expand the Rust Reference to specify more aspects of the Rust language](reference-expansion.md) |        |
| [Getting Rust for Linux into stable Rust: language features](Rust-for-Linux-language.md)         |        |
| ↳ Finish and stabilize `arbitrary_self_types` and `derive_coerce_pointee`                        | ✅      |
| [Stabilize cargo-script](cargo-script.md)                                                        |        |
| ↳ Stabilize language feature `frontmatter`                                                       | [Eric Huss][] |

#### leadership-council team
| Goal                                       |
| :--                                        |
| [Rust Vision Document](rust-vision-doc.md) |

#### libs team
| Goal                                                             | [Experiment][valid_team_asks] | [Design mtg.][valid_team_asks] | [RFC][valid_team_asks] | [Stabilize.][valid_team_asks] |
| :--                                                              | :-- | :-- | :-- | :-- |
| [C++/Rust Interop Problem Space Mapping](interop-problem-map.md) |     |     |     |     |
| [Evolving trait hierarchies](evolving-traits.md)                 |     |     |     | \*2 |
| [Finish the libtest json output experiment](libtest-json.md)     |     |     |     |     |
| [SVE and SME on AArch64](scalable-vectors.md)                    | \*4 |     |     |     |
| [build-std](build-std.md)                                        |     | \*3 | ✅   |     |
| [reflection and comptime](reflection-and-comptime.md)            |     |     |     |     |
| ↳ Design language feature to solve problem                       | \*1 |     |     |     |


\*1: Needs libstd data structures (lang items) to make the specialization data available ([from here](reflection-and-comptime.md))


\*2: Stabilizing `Receiver`. Unblocked by implementation. ([from here](evolving-traits.md))


\*3: Review initial RFC draft ([from here](build-std.md))


\*4: Approve experiment of [rfcs#3838] ([from here](scalable-vectors.md))

#### opsem team
| Goal                                                                                  | [Ded. r?][valid_team_asks] | [Design mtg.][valid_team_asks] | [RFC][valid_team_asks] |
| :--                                                                                   | :--       | :-- | :-- |
| [C++/Rust Interop Problem Space Mapping](interop-problem-map.md)                      |           |     |     |
| [Comprehensive niche checks for Rust](comprehensive-niche-checks.md)                  | [Ben Kimock][] |     |     |
| [Develop the capabilities to keep the FLS up to date](FLS-up-to-date-capabilities.md) |           |     |     |
| [Emit Retags in Codegen](codegen_retags.md)                                           | \*1       | ✅   | ✅   |
| [MIR move elimination](mir-move-elimination.md)                                       |           | ✅   |     |


\*1: Most of our changes are within `rustc_codegen_ssa`, but it would also be helpful to have feedback from someone familiar with how retags are handled within Miri's [`borrow_tracker`](https://doc.rust-lang.org/nightly/nightly-rustc/miri/borrow_tracker/index.html) module. ([from here](codegen_retags.md))

#### project-exploit-mitigations team
| Goal                                                                                                       | [Ded. r?][valid_team_asks] |
| :--                                                                                                        | :-- |
| [Rust Stabilization of MemorySanitizer and ThreadSanitizer Support](stabilization-of-sanitizer-support.md) | ✅   |

#### rustdoc team
| Goal                                                                                               | [Org][valid_team_asks] |
| :--                                                                                                | :--                |
| [Add a team charter for rustdoc team](rustdoc-team-charter.md)                                     | Write team charter |
| [Continue resolving `cargo-semver-checks` blockers for merging into cargo](cargo-semver-checks.md) |                    |
| [Stabilize rustdoc `doc_cfg` feature](rustdoc-doc-cfg.md)                                          |                    |

#### spec team
| Goal                                                                                             |
| :--                                                                                              |
| [Develop the capabilities to keep the FLS up to date](FLS-up-to-date-capabilities.md)            |
| [Expand the Rust Reference to specify more aspects of the Rust language](reference-expansion.md) |

#### testing-devex team
| Goal                                                         |
| :--                                                          |
| [Finish the libtest json output experiment](libtest-json.md) |

#### types team
| Goal                                                                                  | [Ded. r?][valid_team_asks] | [FCP][valid_team_asks] |
| :--                                                                                   | :-- | :-- |
| [Borrow checking in a-mir-formality](a-mir-formality.md)                              | \*2 |     |
| [Develop the capabilities to keep the FLS up to date](FLS-up-to-date-capabilities.md) |     |     |
| [Evolving trait hierarchies](evolving-traits.md)                                      |     |     |
| [Next-generation trait solver](next-solver.md)                                        |     | \*1 |
| [SVE and SME on AArch64](scalable-vectors.md)                                         | \*3 |     |
| [Stabilizable Polonius support on nightly](polonius.md)                               |     |     |
| [Type System Documentation](typesystem-docs.md)                                       |     |     |


\*1: for necessary refactorings ([from here](next-solver.md))


\*2: Assign specific reviewers for Polonius Alpha model implementation ([Rémy Rakic][]) ([from here](a-mir-formality.md))


\*3: Review Part II of Sized Hierarchy implementation ([from here](scalable-vectors.md))

#### wg-compiler-performance team
| Goal                                                                | [Deploy][valid_team_asks] |
| :--                                                                 | :-- |
| [Production-ready cranelift backend](production-ready-cranelift.md) | \*1 |


\*1: If possible, track and show `rustc_codegen_cranelift` performance. See note below for more details. ([from here](production-ready-cranelift.md))

#### wg-mir-opt team
| Goal                                            | [Design mtg.][valid_team_asks] |
| :--                                             | :-- |
| [MIR move elimination](mir-move-elimination.md) | ✅   |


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

#### How are project goals proposed?

**Project goals** are proposed bottom-up by somebody who is willing to commit resources (time, money, leadership) to seeing the work get done (the **contact**). The contact identifies the problem they want to address and sketches the solution of how they want to do so. They also identify the support they will need from the Rust teams (typically things like review bandwidth or feedback on RFCs). Teams then read the goals and provide feedback. If the goal is approved, teams are committing to support the contact in their work.

#### What goals were not accepted?

The following goals were not accepted as nobody stepped up to champion them. This should not be taken as a rejection of the underlying idea but likely indicates bandwidth constraints or concerns about scope.

| Goal                        | Contact       | Task Owners and Champions              |
| :--                         | :--           | :--                                    |
| [Delegation](delegation.md) | [Vadim Petrochenkov][] | @bryanskiy, [Vadim Petrochenkov][] ([compiler]) |


#### Does accepting a goal mean that the work is going to happen for sure?

No. Accepting a goal is not a promise to accept an RFC, stabilize a feature, or take any other binding action. Rather, it means that the team wants the goal to make progress and is committing to commit time to complete the Team Asks described in the goal. To give some concrete examples, when the compiler team accepts a goal, they are committing to make sure reviews get done, but they are not committing to give an `r+` if the code doesn't pass muster. Similarly, the lang team is agreeing to discuss an RFC and provide actionable feedback, but not necessarily to accept it.

#### What is a "team champion"? What do they do?

Team champions are people who have volunteered to track progress on the goal and to serve as a liaison between the goal owner(s) and the team. They are committing to support the owner to avoid the goal getting stuck in some kind of procedural limbo. For example, the goal champion might make sure the goal gets discussed in a meeting, or help to find a reviewer for a PR that is stuck in the queue. (In cases where the goal owner is also on the team, they can serve as their own champion.)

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


#### Do goals have to have champions to be accepted?

Yes -- to be accepted, a goal needs some champions. They don't necessarily have to have a champion for *every team*, particularly not those with minor asks, but they do need to have enough champions that it seems the goal owner will be adequately supported. Those champions also need to not be too overloaded.

#### How will we avoid taking on too many goals?

That's a tough one. Part of the reason to have champions is to help us filter out goals -- if one champion has too many goals, or nobody is willing to champion the goal, that's a bad sign.


<!-- GitHub usernames -->

[Bastian Kersting]: https://github.com/1c3t3a
[Amanieu d'Antras]: https://github.com/Amanieu
[Benno Lossin]: https://github.com/BennoLossin
[Boxy]: https://github.com/BoxyUwU
[Alice Ryhl]: https://github.com/Darksonn
[Guillaume Gomez]: https://github.com/GuillaumeGomez
[James]: https://github.com/Jamesbarford
[Joel Marcey]: https://github.com/JoelMarcey
[Jakub Beránek]: https://github.com/Kobzol
[Pete LeVasseur]: https://github.com/PLeVasseur
[Ralf Jung]: https://github.com/RalfJung
[Sparrow Li]: https://github.com/SparrowLii
[Wesley Wiser]: https://github.com/WesleyWiser
[Manuel Drehwald]: https://github.com/ZuseZ4
[Aapo Alasuutari]: https://github.com/aapoalas
[Adam Gemmell]: https://github.com/adamgemmell
[Alona Enraght-Moony]: https://github.com/adotinthevoid
[Amanda Stjerna]: https://github.com/amandasystems
[b-naber]: https://github.com/b-naber
[bjorn3]: https://github.com/bjorn3
[Boxy]: https://github.com/boxyuwu
[Noah Lev]: https://github.com/camelid
[Carol Nichols]: https://github.com/carols10cents
[Michael Goulet]: https://github.com/compiler-errors
[Taylor Cramer]: https://github.com/cramertj
[David Wood]: https://github.com/davidtwco
[Ding Xiang Fei]: https://github.com/dingxiangfei2009
[David Tolnay]: https://github.com/dtolnay
[Eric Huss]: https://github.com/ehuss
[Ed Page]: https://github.com/epage
[Folkert de Vries]: https://github.com/folkertdev
[Frank King]: https://github.com/frank-king
[Ian McCormack]: https://github.com/icmccorm
[Jack Huey]: https://github.com/jackh726
[Jakob Koschel]: https://github.com/jakos-sec
[Jacob Pratt]: https://github.com/jhpratt
[Josh Triplett]: https://github.com/joshtriplett
[Jack Wrenn]: https://github.com/jswrenn
[Jakub Beránek]: https://github.com/kobzol
[lcnr]: https://github.com/lcnr
[Rémy Rakic]: https://github.com/lqd
[Mara Bos]: https://github.com/m-ou-se
[Marco Ieni]: https://github.com/marcoieni
[Gary Guo]: https://github.com/nbdd0121
[Niko Matsakis]: https://github.com/nikomatsakis
[Predrag Gruevski]: https://github.com/obi1kenobi
[Oli Scherer]: https://github.com/oli-obk
[Vadim Petrochenkov]: https://github.com/petrochenkov
[Ross Sullivan]: https://github.com/ranger-ross
[Ben Kimock]: https://github.com/saethlin
[Scott McMurray]: https://github.com/scottmcm
[Santiago Pastorino]: https://github.com/spastorino
[tiif]: https://github.com/tiif
[Tyler Mandry]: https://github.com/tmandry
[Tomáš Šedovič]: https://github.com/tomassedovic
[TC]: https://github.com/traviscross
[Luca Versari]: https://github.com/veluca93
[Weihang Lo]: https://github.com/weihanglo
[Jane Lusby]: https://github.com/yaahc
[Yoshua Wuyts]: https://github.com/yoshuawuyts


[bootstrap]: https://github.com/rust-lang/rust
[cargo]: https://github.com/rust-lang/cargo
[compiler]: http://github.com/rust-lang/compiler-team
[crates-io]: https://github.com/rust-lang/crates.io
[infra]: https://github.com/rust-lang/infra-team
[lang]: http://github.com/rust-lang/lang-team
[lang-docs]: https://www.rust-lang.org/governance/teams
[libs]: https://github.com/rust-lang/libs-team
[opsem]: https://github.com/rust-lang/opsem-team
[rustdoc]: https://github.com/rust-lang/rust
[spec]: https://github.com/rust-lang/spec
[types]: https://github.com/rust-lang/types-team


[Help wanted]: https://img.shields.io/badge/Help%20wanted-yellow
[Complete]: https://img.shields.io/badge/Complete-green
