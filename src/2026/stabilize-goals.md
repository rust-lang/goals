# Stabilize the Goals program

| Metadata      |                                                                       |
| :------------ | --------------------------------------------------------------------- |
| Contact       | @nxsaken                                                              |
| Status        | Proposed                                                              |
| Zulip channel | [#goals/meta][https://rust-lang.zulipchat.com/#narrow/channel/478266] |

## Summary

TODO

## Motivation

### The status quo

The Project Goals program has changed a lot from the end of 2025 and throughout 2026. We switched from a six-moth to annual periods, we defined a process to add goals throughout the year and we added the Funding scaffolding which provided a way for people to ask for — and crucially receive — money to work on a particular goal.

However, these changes came really quickly, which made some people a bit wary of relying on the program for other things (such as running Lang experiments) and a lot of people are not aware of them altogether.

Given that we want to keep evolving the program (hopefully for the better!), we need to make the current processes more accessible, communicate any changes better and be mindful adding more churn.

In addition, it is important that the Goals team has a direct experience with the entire goal lifecycle process itself, so this goal is an attempt at "eating our own dog food".

### What we propose to do about it

The goals should serve people in the Project (who are either proposing their own, supporting someone else's or requesting funding) as well as outside (people who want to drive changes in Rust or fund a particular effort).

To that effect, they should be easy to find, easy to create and update, convenient to provide progress updates to, with all their processes and the full lifecycle easy to discover and follow.

There are two parts of the goals lifecycle we've talked about that we want to have a proper discussion about and finalise:

* **Defining the exact workflow for closing goals:** we're leaning towards closing them after some period of inactivity (defined as no updates), but we need to nail down the details e.g. how and when do we reach out to the owner before that happens, what's the process of reopening them, etc.
* **Settle on the plan for goal cycles**: Right now, we have annual cycles (we're in the 2026 goal cycle now), but we've seen lots of goals being open throughout the year so we're leaning towards dropping  the cycles entirely and have goals be a rolling program.

For both of these, there are, many details to hash out and feedback we need to gather from the Project members, people who used goals etc.

Since 2026 was the year we added funded goals, we want to see how that went and improve it so there's more funding flowing to people and the sponsors are satisfied with what they're getting for their money.

We will talk to both as well as the Funding team and figure out what is missing or could be done better.

### Work items over the next year

| Task                                              | Owner(s) | Notes |
|---------------------------------------------------|----------|-------|
| Define the process for closing goals              |          |       |
| Figure out plans for goal cycles                  |          |       |
| Gather feedback on funded goals                   |          |       |
| Improve the Goals documentation                   |          |       |
| Set up system for regular updates on funded goals |          |       |
| Write RFC                                         |          |       |

TODO: what about the idea of only merging goals when they're ready to be worked on? We kind of do that now I think, but we merge codes that need help / need funding.

How about we only merged those once funding is ready? That would need some GH labels or something to expose those.

## Team asks

| Team          | Support level | Notes                       |
|---------------|---------------|-----------------------------|
| [goals]       | Large         | Design, discussion, reviews |
| [goal-owners] | Small         |                             |
| [funding]     | Small         |                             |

## Frequently asked questions

### But doesn't this cause churn?

TODO
