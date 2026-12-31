# Make incremental rebuilds 10x faster in 2027

| Metadata      |                                                                        |
| :------------ | :--------------------------------------------------------------------- |
| Contact       | @susitsm                                                               |
| Status        | Proposed                                                               |
| What and why  | Set up user facing targets for incremental rebuilds and make sure we achieve them in 2027 |
| Roadmap       | Fast Builds                                                            |
| [compiler] champion |                                                                        |

## Summary

By the end of 2027, make rebuilds after a small edit at least 10x faster on 8 threads and at least 5x faster on a single thread, on the stable compiler. We measure the wall time of whole `cargo` commands on large real-world workspaces, where slow rebuilds hurt the most: [`zed`][zed], [`cargo`][cargo-repo], [`bevy`][bevy] and `rustc`.

The goal here is to set those targets, name the problems that need addressing, fix small to medium ones, and help find owners, champions and funding for fixing the large ones.

## Motivation

### The status quo

Slow incremental rebuilds are one of the main pain points in the [2025 compiler performance survey][perf-survey]. In a large project, adding a `println!` and rerunning `cargo build` or `cargo test` can take tens of seconds, sometimes a minute. Yet we have no target for how fast an incremental rebuild should be, and no plan for getting there. The [Fast Builds](./../2026/roadmap-fast-builds.md) roadmap contains a lot of valuable work. Most of its goals, though, are described in terms of the compiler: a new query system, a parallel front end, relinking instead of rebuilding. A compiler engineer can guess what each of them is worth. A user cannot tell how much faster their own rebuilds will get, or when.

Without user-facing targets it is also unclear which work to prioritize. Is a given goal needed for 10x faster rebuilds, or only for 100x? Does it help rebuilds at all, or mostly first builds? This makes it hard to direct funding to these projects. When we know that 10x faster rebuilds are possible, looking for funding for a goal that is required to get there but is nowhere near 10x speedup on its own is difficult. Incremental resolver and macro expansion, which only removes 5–56% of the rebuild times we measured and will take months to implement and get to stable, is hard to pitch without a place to point to showing that it isn't just reducing rebuild times by 30% on average, but is a requirement for much larger total speedups.

### What we propose to do about it

1. **Set targets users understand.** Rebuild times for real workspaces and real `cargo` commands, measured in wall time, on 8 threads and on 1.
2. **Benchmark what users run.** Add these workloads to our benchmarking, as whole `cargo` commands on multi-crate workspaces, so that every change is measured against the targets.
3. **Plan the small changes and implement them.** Many of the required changes are too small to get their own project goal. Make sure these get the attention they need.
4. **Find people and money for the large changes.** Find goal owners and champions for large changes, and help direct funding to the ones that need it.
5. **Make sure it all comes together in 2027, on stable.** Help anywhere where there is a bottleneck: implement small and mid-sized changes, assist with design, do LLM experiments, arrange reviews, help with optimizing, land refactors.

#### Targets

The targets come in phases, at 3, 6, 9 and 12 months, depending on the size of the changes. Each change is described in detail in [The changes](#the-changes).

##### In 3 months, land the small changes: 30% less wall time on incremental rebuilds

These changes don't need minimal design, and they are small enough that merging them is straightforward.

- [Benchmark real-world incremental rebuilds](#benchmark-real-world-incremental-rebuilds): end-to-end workflows (`cargo` commands), covering many more kinds of edits
- [Make mono item collection and CGU partitioning incremental and parallel](#make-mono-item-collection-and-cgu-partitioning-incremental-and-parallel)
- [Reduce query invalidations caused by spans](#reduce-query-invalidations-caused-by-spans)
- [Optimize cross-crate incrementality](#optimize-cross-crate-incrementality)
- [Improve parallelism in rustc](#improve-parallelism-in-all-parts-of-the-compiler)
- [Improve parallelism in cargo](#improve-parallelism-in-cargo)

##### In 6 months, land the mid-sized changes: 60% less wall time on incremental rebuilds

These changes are bigger and need a proper design. There are implementations in the [proof of concept][poc], but they need much more thorough exploration than an LLM-assisted proof of concept made in a week can give.

- [Make CGU merging more stable](#make-cgu-merging-more-stable)
- [Push-based dep graph walk](#push-based-dep-graph-walk)
- [Don't rewrite the whole dep graph](#dont-rewrite-the-whole-dep-graph)
- [Make metadata encoding incremental and parallel](#make-metadata-encoding-incremental-and-parallel)
- [Make global queries incremental](#make-global-queries-incremental)

##### In 9 months, land the large changes: 90% less wall time on incremental rebuilds

These changes should be their own project goals or major change proposals. They can happen faster than 9 months depending on the funding they get.

- [Incremental resolver and macro expansion](#incremental-resolver-and-macro-expansion)
- [Incremental linking](#incremental-linking)

##### In 12 months, it all lands on stable: 90% less wall time on incremental rebuilds, on stable

From main to stable takes 6 to 12 weeks, so everything must be in main after 9 months to reach stable in time.

### Relation to other performance goals

#### Target directory size reduction

Having faster incremental builds will require more caching. Incremental directory size will increase, metadata size will also increase. We must work together with the [target directory size reduction][target-dir-size] goal to mitigate this.

#### Relink Don't Rebuild

[Relink Don't Rebuild][rdr] skips rebuilding a dependent crate when a change in its dependency is purely internal, and only relinks. In `zed-deep`, none of the crates after `fs` had their code changed, so RDR targets exactly that chain. This goal is complementary: it makes the rebuilds that still have to happen faster, such as the edited crate itself, dependents of a changed public API, and the final binary. Both need stable cross-crate hashes, so the cross-crate changes here help RDR too.

#### Promoting Parallel Front End

The [parallel front end][parallel-front-end] lets a single rustc use several threads. Today it gives `zed-deep` only 1.5% (see [Improve parallelism in all parts of the compiler](#improve-parallelism-in-all-parts-of-the-compiler)). Finding and fixing the bottlenecks in incremental rebuilds is work we want to do together with that goal.

#### Faster codegen backends and polymorphization

[Cranelift][cg_clif] and [TPDE][tpde] make code generation faster. In the rebuilds we measured, codegen and LLVM together take at most 7% of the time, so they mainly help clean builds. After fixing the CGU merging instability, backend should take even less time in incremental. [Polymorphization][polymorphization] reduces the number of mono items, greatly speeding up first builds, reduces total code size. I think that this could become an incredibly valuable goal when it comes to build performance, but it is not required to reach a 10x faster incremental rebuilds. Currently it seems it has too many unknowns to confidently say it in can land in stable this year.

### Work items over the next year

| Task | Owner(s) | Notes |
| ---- | -------- | ----- |
| Add multi-crate `cargo` benchmarks to [rustc-perf] | @susitsm | Needs infra support |
| Find goal owners and funding for incremental resolver and macro expansion | @susitsm | I can take this if necessary. Needs a reviewer |
| Find goal owners and funding for incremental linking | @susitsm | [Wild] |
| Ensure we hit the 3 month target, report results | @susitsm |  |
| Ensure we hit the 6 month target, report results | @susitsm |  |
| Ensure we hit the 9 month target, report results | @susitsm |  |

## Team asks

| Team       | Support level | Notes |
| ---------- | ------------- | ----- |
| [compiler] | Medium        | Review of the plan and the proposed changes, code review |
| [cargo]    | Small         | Review of parallelization changes in cargo |
| [infra]    | Small         | New rustc-perf scenarios for multi-crate workspaces |

## Funding

| Purpose | Cost | Funded | Sponsor(s) |
|---------|------|--------|------------|
| Contributor: coordinating the goal, adding benchmarks, implementing the small and mid-sized changes | Ask | No |  |
| Contributor: incremental resolver and macro expansion | TBD | No |  |
| Contributor: incremental linking | TBD | No |  |

## Measurements

All numbers are from rust/main (December 2026), debug builds, on a 16-core machine with 32 threads.
The 30–60–90% numbers are based on measurements from the [initial LLM implementation][poc] of many of the ideas listed above.

### Where the time goes

We measured one small edit and the rebuild after it, on rust/main (December 2026), in debug builds:

- `cargo-lib`: a `println!` in a function of the `cargo` library, `cargo build --lib`;
- `cargo-bin`: the same edit, `cargo build --bin cargo`, which also builds and links the binary;
- `diesel` and `libc`: the edits of their rustc-perf benchmarks ([`diesel`][diesel-bench], [`libc`][libc-bench]);
- `bevy`: a `println!` in the `breakout` example, `cargo build --example breakout`;
- `zed-deep`: a `println!` in a function of the `fs` crate, deep in the dependency tree, `cargo build`. This reruns rustc on 121 crates.

The phases are listed in the order rustc runs them. Each rustc ran single-threaded, so its phases are CPU time. The linker ([Wild]) uses many threads, so its row uses its wall time instead.

| phase | cargo-lib | cargo-bin | diesel | libc | bevy | zed-deep |
| --- | --: | --: | --: | --: | --: | --: |
| Parsing, macro expansion, name resolution, HIR lowering | 928ms (33%) | 946ms (31%) | 705ms (56%) | 101ms (45%) | 47ms (5%) | 14573ms (12%) |
| Loading incremental files | 91ms (3%) | 97ms (3%) | 31ms (2%) | 9ms (4%) | 7ms (1%) | 2220ms (2%) |
| Type checking | 281ms (10%) | 309ms (10%) | 80ms (6%) | 25ms (11%) | 29ms (3%) | 15942ms (13%) |
| MIR building, borrow checking | 87ms (3%) | 89ms (3%) | 23ms (2%) | 3ms (1%) | 8ms (1%) | 1054ms (1%) |
| MIR optimization | 10ms (0%) | 8ms (0%) | 1ms (0%) | 0ms (0%) | 0ms (0%) | 296ms (0%) |
| Lints, crate-wide checks | 129ms (5%) | 127ms (4%) | 80ms (6%) | 13ms (6%) | 5ms (0%) | 1495ms (1%) |
| Metadata encoding | 163ms (6%) | 158ms (5%) | 221ms (18%) | 47ms (21%) | 0ms (0%) | 3347ms (3%) |
| Mono item collection, partitioning | 628ms (23%) | 685ms (22%) | 2ms (0%) | 0ms (0%) | 334ms (32%) | 62892ms (52%) |
| Codegen to LLVM IR | 65ms (2%) | 68ms (2%) | 1ms (0%) | 1ms (0%) | 26ms (3%) | 5597ms (5%) |
| LLVM, writing object files | 32ms (1%) | 41ms (1%) | 2ms (0%) | 0ms (0%) | 12ms (1%) | 2439ms (2%) |
| Saving incremental files | 241ms (9%) | 251ms (8%) | 75ms (6%) | 11ms (5%) | 7ms (1%) | 4044ms (3%) |
| Writing the rlib, linking | 34ms (1%) | 216ms (7%) | 2ms (0%) | 0ms (0%) | 526ms (51%) | 1523ms (1%) |
| Freeing memory, exit | 53ms (2%) | 60ms (2%) | 18ms (1%) | 4ms (2%) | 15ms (1%) | 2892ms (2%) |
| Other | 35ms (1%) | 41ms (1%) | 21ms (2%) | 8ms (4%) | 16ms (2%) | 2699ms (2%) |
| **total** | **2776ms** | **3096ms** | **1261ms** | **223ms** | **1033ms** | **121013ms** |
| wall time of the `cargo` command | 2906ms | 3359ms | 1318ms | 254ms | 1251ms | 23148ms |
| rustc invocations | 1 | 2 | 1 | 1 | 1 | 121 |

The work that is not incremental at all, or only barely, takes 74–90% of these rebuilds: parsing through HIR lowering, loading and saving incremental files, lints, metadata encoding, mono item collection and linking. Type checking, borrow checking and code generation, the parts incremental compilation was designed around, are a small share.

Linking looks small here only because Wild uses every core: it took 3.8 s of CPU for `cargo-bin`, 13 s for `bevy` and 23 s for `zed-deep`. With the default linker (`rust-lld`) the link takes about three times as long: 0.5 s instead of 0.2 s for `cargo-bin`, 1.8 s instead of 0.5 s for `bevy`, where it becomes 78% of the rebuild.

### A bigger machine does not help

The `zed-deep` rebuild limited to different core counts:

| | 32 threads (16 cores + SMT) | 8 cores | 4 cores + SMT (8 threads) | 1 core |
| --- | --: | --: | --: | --: |
| wall time of the `cargo` command | 23.1 s | 24.3 s (+5%) | 27.9 s (+20%) | 85.9 s (+271%) |
| rustc CPU total | 121.0 s | 109.9 s | 133.8 s | 79.4 s |
| average parallelism (CPU ÷ wall) | 5.2 | 4.5 | 4.8 | 0.9 |

Going from one core to eight makes this rebuild 3.5 times faster. Going from eight to 32 makes it only 5% faster. Each rustc ran on a single thread here, so this speedup comes from cargo running several rustc processes at the same time, not from parallelism inside rustc. Giving each rustc more frontend threads barely helps either, see [Improve parallelism in all parts of the compiler](#improve-parallelism-in-all-parts-of-the-compiler).

| crate on the critical path | starts at | time until the next one starts |
| --- | --: | --: |
| (cargo, before the first rustc) | 0.00 s | 0.60 s |
| `fs` (the edited crate) | 0.60 s | 0.47 s |
| `settings` | 1.07 s | 0.48 s |
| `language` | 1.55 s | 0.93 s |
| `worktree` | 2.48 s | 0.78 s |
| `client` | 3.26 s | 0.63 s |
| `dap` | 3.89 s | 0.46 s |
| `extension` | 4.35 s | 0.26 s |
| `snippet_provider` | 4.61 s | 0.17 s |
| `project` | 4.78 s | 2.85 s |
| `agent_settings` | 7.63 s | 0.65 s |
| `workspace` | 8.28 s | 1.94 s |
| `breadcrumbs` | 10.22 s | 0.30 s |
| `editor` | 10.52 s | 3.38 s |
| `terminal_view` | 13.90 s | 1.89 s |
| `agent_ui` | 15.79 s | 2.92 s |
| `sidebar` | 18.71 s | 1.66 s |
| `zed` binary, compiling and linking | 20.37 s | 3.22 s |

For 7.9 s of the rebuild exactly one rustc is running, and for 6.6 s more only two to four. None of the crates after `fs` had their code changed: each reruns only because the metadata of a dependency changed ([Relink Don't Rebuild][rdr] targets exactly this). A deep edit in a large workspace is limited by the time of each crate on that chain, so making a single crate's rebuild faster helps directly, and more cores barely do.

### What the proof of concept reached

The [proof of concept][poc] implements a lot of the small and mid-sized changes. On the same `zed-deep` rebuild, against the same base:

| | base | proof of concept | change |
| --- | --: | --: | --: |
| wall time of the `cargo` command | 23.1 s | 8.7 s | −62% |
| rustc CPU total | 121.0 s | 23.9 s | −80% |
| rustc CPU without parsing, macro expansion, name resolution and HIR lowering | 106.4 s | 10.0 s | −91% |

On a single crate, the `println!` edit of the rustc-perf `cargo-0.87.1` benchmark goes from 2.9 s to 1.4 s (−51%), and without parsing, macro expansion, name resolution and HIR lowering, from 1.9 s to 0.4 s of CPU time (−81%).

Of the 23.9 s left in `zed-deep`, 13.8 s (58%) are parsing, macro expansion, name resolution and HIR lowering, which the proof of concept does not touch. Linking the `zed` binary takes another 22–24 s of CPU time in Wild, which is not in these totals. This is why reaching 90% needs [incremental resolver and macro expansion](#incremental-resolver-and-macro-expansion) and [incremental linking](#incremental-linking), and why the 60% target is realistic without them.

## The changes

### Benchmark real-world incremental rebuilds

Add multi-crate benchmarks to [rustc-perf] and measure the wall time of whole `cargo` commands on 1 and 8 threads. Cover more kinds of edits than a `println!` in the top-level crate: a newline in a dependency, a changed function signature, a new item, `cargo test`.

Make many small edits on existing benchmarks: adding large crates like `zed` as a benchmark that always runs would slow down our infra quite a lot. Instead use existing crates like [`ripgrep`][ripgrep-bench] and [`cargo`][cargo-bench] (and find one more for async) to add many more incremental edit benchmarks.

### Make mono item collection and CGU partitioning incremental and parallel

For many crates and final binaries this is the single largest part of the rebuild today. It is not incremental, it parallelizes badly, and it decodes huge amounts of data from metadata. Fixing it would make the rebuilds of many large binaries about 20% faster.

### Reduce query invalidations caused by spans

Inside a crate, locations are stored relative to items. Across crates they are not: if you shift a function in a dependency, your crate type checks again (see `zed-deep`). This is a huge issue for multi-crate incremental rebuilds. There are also query invalidations caused by macro spans and other line information, which are easy to fix.

### Optimize cross-crate incrementality

Cross-crate incremental builds, where a dependency changed and its dependents have to be rebuilt, are poorly optimized. rustc-perf has no benchmarks for them, and they have large low-hanging fruit that can be fixed in weeks.

#### Reduce cross-crate decoding

To check that an item from a dependency did not change, incremental compilation first checks the dependency's crate hash, which changes with literally any change to that crate or to its dependencies. So when a crate is edited, all of its dependents get a new crate hash, and the final binary crate decodes everything again, even from crates where only a dependency changed. Storing incremental hashes in the metadata is a simple, low-hanging fix with large speedups.

### Improve parallelism in all parts of the compiler

With 8 frontend threads (`-Zthreads=8`, see [Promoting Parallel Front End][parallel-front-end]), a rustc process keeps on average only 1.3 threads busy in the `cargo-lib` rebuild, and 1.2 across the rustc processes of `zed-deep` (without the final binary, whose time is mostly the linker). The `zed-deep` rebuild is only 1.5% faster than with one frontend thread (34.9 s against 35.4 s, on a slower CPU setting than the tables above). In both runs cargo ran many rustc processes in parallel: that is where the speedup of the core-count table comes from, not the threads inside rustc. A lot of the code still does not parallelize well. Find where the bottlenecks are on 8 threads, and fix them.

### Improve parallelism in cargo

Cargo's first phase, which checks whether any file has changed, is single-threaded and takes considerable time for large projects. Make it parallel.

### Make CGU merging more stable

Codegen units are merged down to the `-Ccodegen-units` count, and adding or removing a few items can move many others into different units, cascading the rebuild to many units. A merging algorithm that keeps units stable across small edits lets the unchanged ones be reused.

### Push-based dep graph walk

Today every query result is checked by walking back to its inputs, so the cost of a rebuild grows with the size of the crate. Instead, start from the inputs that changed and recompute only their dependents; anything the walk does not reach is unchanged. The query system is not granular enough for a fully push-based version, but a partial one already gives large wins in the [proof of concept][poc].

### Don't rewrite the whole dep graph

Each session loads, checks and saves the whole dep graph and query result cache again, even when one function changed. The [proof of concept][poc] stores them as a base plus appended changes, and compacts them when they have grown enough. This takes saving incremental files in `zed-deep` from 4.0 s to 0.3 s of CPU time, and loading them from 2.2 s to 0.6 s: the base is memory-mapped and used in place instead of being decoded.

### Make metadata encoding incremental and parallel

Metadata (`rmeta`) is encoded in one monolithic pass that reruns when anything in the crate changes. Instead, encode its parts, such as MIR bodies, as separately cached blocks and link them into the final file. The blocks can be built in parallel, and reused when they did not change.

### Make global queries incremental

Queries over the whole crate, such as mono item collection, reachability, exported symbols, lints and crate-wide checks, change whenever anything in the crate changes, so caching them gains little. Compute them from their previous result and the diff of their inputs instead; the push-based walk provides that diff.

A simple example for how this works is the set of lint warnings. Today the lints run over the whole crate as one query, so any edit runs them on every item again. Instead, keep the warnings of each item from the previous session. The push-based walk reports which items changed: run the lints only on those, replace their warnings in the set, and drop the warnings of items that were removed. The work grows with the size of the edit and the number of warnings, not with the size of the crate. In the [proof of concept][poc], a `println!` in `cargo` takes lints and the other crate-wide checks from 140 ms to 18 ms.

### Incremental resolver and macro expansion

Parsing, macro expansion, name resolution and HIR lowering rerun on the whole crate after every edit: 31–56% of the smaller rebuilds we measured, and 12% of `zed-deep`. Reparse only the files that changed, and reuse expansions whose inputs did not change. This requires stabilizing the [proc macro APIs for tracking inputs][tracked], so that it is sound and can land on stable.

### Incremental linking

Every rebuild relinks the binary from scratch. With Wild the link is about half of the `bevy` rebuild, and with the default linker 78%. An incremental linker would update the previous binary with only the sections that changed. Wild aims to become incremental, but it isn't yet, and as far as we know nobody is working on it. Making it happen will need dedicated funding.

[perf-survey]: https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results/#incremental-rebuilds
[poc]: https://github.com/rust-lang/rust/pull/167948
[rustc-perf]: https://github.com/rust-lang/rustc-perf
[Wild]: https://github.com/davidlattimore/wild
[zed]: https://github.com/zed-industries/zed
[cargo-repo]: https://github.com/rust-lang/cargo
[bevy]: https://github.com/bevyengine/bevy
[diesel-bench]: https://github.com/rust-lang/rustc-perf/tree/master/collector/compile-benchmarks/diesel-2.2.10
[libc-bench]: https://github.com/rust-lang/rustc-perf/tree/master/collector/compile-benchmarks/libc-0.2.172
[ripgrep-bench]: https://github.com/rust-lang/rustc-perf/tree/master/collector/compile-benchmarks/ripgrep-14.1.1
[cargo-bench]: https://github.com/rust-lang/rustc-perf/tree/master/collector/compile-benchmarks/cargo-0.101.0
[tracked]: https://github.com/rust-lang/rust/issues/99515
[rdr]: ./../2026/relink-dont-rebuild.md
[parallel-front-end]: ./../2026/parallel-front-end.md
[target-dir-size]: ./../2026/target-dir-size.md
[isr]: ./../2026/incremental-system-rethought.md
[cpo]: ./../2026/compiler-performance-optimization.md
[cg_clif]: ./../2026/improve-cg_clif-performance.md
[tpde]: ./../2026/tpde.md
[polymorphization]: ./../2026/polymorphization.md
