# Stabilize the Goals program

| Metadata      |               |
|:--------------|---------------|
| Contact       | @nxsaken      |
| Status        | Proposed      |
| Zulip channel | [#goals/meta] |

## Summary

Project Goals are a project-wide system used to improve the legibility of the project. Its purpose is to track and communicate work happening in the project, both to its members and to the wider community. We are adapting it to the changing needs of the project - e.g. more directly using it for funding purposes - and are learning from our experience. We want to make sure the program is as effective as possible.

For this, we're looking into ways to make it more useful and reliable while avoiding unnecessary disruptions. We intend to improve our communication via better documentation and by proactively reaching out to affected people.

## Motivation

### The status quo

The Project Goals program has changed a lot from the end of 2025 and throughout 2026. We switched from a six-moth to annual periods, we defined a process to add goals throughout the year and we added the Funding scaffolding which provided a way for people to ask for — and receive — money to work on a particular goal.

These changes happened quite quickly while not being too visible. This resulted in a lot of people not being aware of them or the program in general while also making them a bit wary of relying on the program for other things (such as running Lang experiments).

Given that we want to keep evolving the program (hopefully for the better!), we need to make the current processes more accessible, communicate any changes better and be mindful adding more churn.

In addition, it is important that the Goals team has a direct experience with the entire goal lifecycle process itself, so this goal is an attempt at "eating our own dog food".

### What we propose to do about it

The goals should serve people in the Project (who are either proposing their own, supporting someone else's or requesting funding) as well as outside (people who want to drive changes in Rust or fund a particular effort).

To that effect, they should be easy to find, convenient to provide progress updates for, easy to create and update, with all their processes and the full lifecycle easy to discover and follow.

There are two parts of the goals lifecycle we've talked about that we want to have a proper discussion about and finalise:

* **Defining the exact workflow for closing goals:** we're leaning towards closing them after some period of inactivity (defined as no updates), but we need to nail down the details e.g. how and when do we reach out to the owner before that happens, what's the process of reopening them, etc.
* **Settle on the plan for goal cycles**: Right now, we have annual cycles (we're in the 2026 goal cycle now), but we've seen lots of goals being open throughout the year and we're leaning towards dropping the cycles entirely and have goals be a rolling program.

For both of these, there are, many details to hash out and feedback we need to gather from the Project members, people who used goals etc.

Since we also added funded goals, we want to see how that is going and make it easier discover goals sponsors would like to support, connect them to owners and make sure they're informed about the progress and effects the funds have.

We will talk to goal owners (both funded and not), the affected teams, reach out to sponsors as well as well as the Funding team and figure out what is missing or could be done better.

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

There has been a lot of churn in the past and we should we wary of the idea that we can design a once-and-for-all process that would justify more/large breakage and remain stable ever since. We will instead plan for incremental changes, collect feedback along the way and share them in time and widely.

Nothing that's proposed here necessitates large changes to how goal owners work today. There may be some reporting changes needed for funded goals, but we want to make sure this is as unintrusive as possible whilst acknowledging that once money is involved, there will be more scrutiny from the sponsors and appropriate reporting is an expected part of that arrangement.

The rest should be about clarifying the processes, improving tooling and documentation.
