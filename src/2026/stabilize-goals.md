# Stabilize the Goals program

| Metadata      |               |
|:--------------|---------------|
| Contact       | @nxsaken      |
| Status        | Accepted      |
| Tracking issue | [rust-lang/goals#900] |
| Zulip channel | [#goals/meta](https://rust-lang.zulipchat.com/#narrow/channel/478266-goals.2Fmeta) |
| [goals] champion | @tomassedovic |

## Summary

The Project Goals program aims to improve the legibility of the Rust Project. It provides a shared framework for proposing initiatives, requesting support from Project teams, tracking work, and communicating progress to the Project and the wider community. It also helps direct potential contributors and funding to the work that needs those resources.

Our goal is to establish a stable, well-defined baseline for the program. Specifically, we'll clarify the goal lifecycle, improve tooling and documentation, and make it easier for people to engage with goals. We'll work closely with contributors and Project teams (including the Funding team) to make sure that the program meets their needs and that future changes are communicated well and aren't unnecessarily disruptive.

## Motivation

### The status quo

Project Goals were [introduced in 2024][rfc-2024h1] as an experiment and have since gone through three six-month cycles: [2024H2][rfc-2024h2], [2025H1][rfc-2025h1], and [2025H2][rfc-2025h2]. In [2026][rfc-2026], the program moved to an annual cadence, with more explicit handling of funding and recruiting contributors, and it has been gaining traction across the Project and beyond. We're seeing more people rely on Goals, which suggests that they've outgrown their experimental phase. However, the way we run the program doesn't quite reflect that yet.

[rfc-2024h1]: https://rust-lang.github.io/rfcs/3614-project-goals.html
[rfc-2024h2]: https://rust-lang.github.io/rfcs/3672-Project-Goals-2024h2.html
[rfc-2025h1]: https://rust-lang.github.io/rfcs/3764-Project-Goals-2025h1.html
[rfc-2025h2]: https://rust-lang.github.io/rfcs/3849-Project-Goals-2025h2.html
[rfc-2026]: https://rust-lang.github.io/rfcs/3935-Project-Goals-2026.html

The program has mostly grown organically, with new elements being introduced in reaction to emerging needs. This worked for experimentation but has also led to considerable debt over time: inconsistent terminology, process gaps, outdated documentation, brittle tooling, and more. This is becoming more and more noticeable (and frustrating) as the program scales.

Changes often happened quickly and weren't communicated effectively, which made it difficult for people to keep up with the program's evolution (or, sometimes, even be aware of its existence) and for teams to build their processes around it (e.g., using Goals for Lang experiments).

There are also some [questions and issues][goals-issues] about how the program should work that we need to address. What do we do with goals that seem to be stalled? How do we handle completed or discontinued goals? Should we accept goals that need funding or contributors but don't currently have these resources? Answering questions like this requires us to consider how the program works as a whole.

[goals-issues]: https://github.com/rust-lang/goals/issues?q=is%3Aissue+state%3Aopen+label%3AC-goals-meta

We want to make the program more reliable but also keep our ability to evolve it. Finally, we think it's important that the Goals team experiences the program from the perspective of its users, so this goal doubles as an exercise in "eating our own dog food".

### What we propose to do about it

The goals serve multiple purposes: they provide a good overview of ongoing work happening in the Project, as well as a historical account of relevant changes. Project members can propose goals they want to drive, support other people or request support/funding themselves. And finally, they help people outside of the Project to either drive changes or fund a particular effort.

To that effect, they should be easy to find, convenient to provide progress updates for, easy to create and update, with all their processes and the full lifecycle easy to discover and follow.

We've identified parts of the goals lifecycle that we want to have a proper discussion about and finalise:

* **Defining the exact workflow for closing goals:** we're leaning towards closing them after some period of inactivity (defined as no updates), but we need to nail down the details e.g. how and when do we reach out to the owner before that happens, what's the process of reopening them, etc.
* **Representing goals that are desired, but unresourced:** we're thinking of distinguishing between Active and Dormant goal states.
* **Settle on the plan for goal cycles**: Right now, we have annual cycles (we're in the 2026 goal cycle now), but we've seen lots of goals being open throughout the year and we're leaning towards dropping the cycles entirely and have goals be a rolling program.

For both of these, there are, many details to hash out and feedback we need to gather from the Project members, people who used goals etc.

Since we also added funded goals, we want to see how that is going and make it easier discover goals sponsors would like to support, connect them to owners and make sure they're informed about the progress and effects the funds have.

We will talk to goal owners (both funded and not), the affected teams, reach out to sponsors as well as well as the Funding team and figure out what is missing or could be done better.

#### The shiny future we're working towards

* People are aware of the goals program and relevant goals
* Peoplecan quickly tell what they can expect from a given goal
  * Updates/progress or lack thereof
  * Approximate timeline (where that's possible to show)
* People can easily understand how a goal could be pushed forward
  * Can I / my employer etc. fund this?
  * Can I work on / contribute to this myself?
* People understand the weight of a given goal
  * Is it exploratory?
  * Is the design already done?
  * Is this mostly about resolving blockers / stabilizing the feature?
* People can discover the connections between related goals easily, and understand how they're related
* People can learn to write an effective goal update

### Work items over the next year

| Task                                               | Owner(s) | Notes |
|----------------------------------------------------|----------|-------|
| Gather feedback from the community                 |          |       |
| Define the process for closing goals               |          |       |
| Figure out plans for goal cycles                   |          |       |
| Gather feedback on funded goals                    |          |       |
| Improve the Goals documentation                    |          |       |
| Set up process for regular updates on funded goals |          |       |
| Write RFC outlining the new changes                |          |       |

Some open questions we'd like to look into:

* Can we only merge goals once they're ready to be worked on?
* How can we make Roadmaps better (or does it make sense to have them at all)?
* Subgoals appear in roadmaps alongside top-level goals. That seems confusing.
* Document the entire lifecycle of a Project goal

## Team asks

| Team          | Support level | Notes                       |
|---------------|---------------|-----------------------------|
| [goals]       | Large         | Design, discussion, reviews |
| [goal-owners] | Small         | Feedback, process reviews   |
| [funding]     | Small         | Feedback, keeping in touch  |

## Frequently asked questions

### But doesn't this cause more churn?

The program has changed a lot and we expect the processes, tooling etc. to keep evolving.

But we believe the main reason this caused issues for people was that these changes and the aim of the Goals program itself weren't communicated as well as they should have been.

What we're trying to do with this goal is to set up a good baseline of tooling and processes that works well (people understand what goals are about, how to navigate and use them), communicate this properly and then engage with people when we do make changes -- by asking for feedback and checking with teams ahead of time.
