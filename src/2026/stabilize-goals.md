# Stabilize the Goals program

| Metadata      |               |
|:--------------|---------------|
| Contact       | @nxsaken      |
| Status        | Proposed      |
| Zulip channel | [#goals/meta](https://rust-lang.zulipchat.com/#narrow/channel/478266-goals.2Fmeta) |
| [goals] champion | @tomassedovic |

## Summary

The Project Goals program aims to improve the legibility of the Rust Project. It provides a shared framework for proposing initiatives, requesting support from Project teams, tracking work, and communicating progress to the Project and the wider community. It also helps direct potential contributors and funding to the work that needs those resources.

Our goal is to establish a stable, well-defined baseline for the program. Specifically, we'll clarify the goal lifecycle, improve tooling and documentation, and make it easier for people to engage with goals. We'll work closely with contributors and Project teams (including the Funding team) to make sure that the program meets their needs and that future changes are communicated well and aren't unnecessarily disruptive.

## Motivation

### The status quo

The Project Goals program has changed a lot from the end of 2025 and throughout 2026. We switched from six-month to annual periods, we defined a process to add goals throughout the year and we added the Funding scaffolding which provided a way for people to ask for — and receive — money to work on a particular goal.

These changes happened quite quickly while not being too visible. This resulted in a lot of people not being aware of them or the program in general while also making them a bit wary of relying on the program for other things (such as running Lang experiments).

Given that we want to keep evolving the program (hopefully for the better!), we need to make the current processes more accessible, communicate any changes better and be mindful of their impact.

In addition, some of the changes are difficult to do with the way the current tooling is set up and some of the procedures are not exactly clear or underdocumented. For example, what do we do with goals that seem to be stalled? What do we do with completed or cancelled goals? Can we accept a goal that needs funding but doesn't currently have it?

It's important that the Goals team has a direct experience with the entire goal lifecycle process itself, so this goal is an attempt at "eating our own dog food".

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

* People can quickly tell what they can expect from a given goal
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
