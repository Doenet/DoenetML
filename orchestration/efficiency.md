# What the streams cost, and what would lower it

First report, 2026-12-31. Measured: the orchestrator and five streams (T, Y1, P1, I and one fix stream, C9), 15:00Z to about 21:20Z, with `orchestration/token-usage.py`. Three more fix streams are still to come, so figures for fix work rest on C9 alone.

**In short:** about half the cost is sessions re-reading their own context, a little at every tool call. So cost follows the number of calls, not build or test time. The best levers are a cheaper model for well-defined tasks (untested), fewer calls for waiting and reading, and a smaller starting context. Restarting sessions, compacting much earlier and a build cache would save few tokens.

## Where the cost goes

One unit is the price of 1,000 uncached input tokens. On the published price list, for the current model, output costs 5 times input, a one-hour cache write 2 times, and a cache read 0.05 times ([source](https://platform.claude.com/docs/en/about-claude/pricing), read 2026-12-31).

| | Orchestrator | T | Y1 | P1 | I | C9 | All six |
|---|---|---|---|---|---|---|---|
| Cost, units | 13,138 | 6,836 | 6,255 | 8,586 | 3,645 | 10,602 | 49,062 |
| Tool calls and replies | 652 | 327 | 288 | 313 | 165 | 379 | 2,124 |
| Re-reading context | 62% | 57% | 56% | 44% | 50% | 44% | 53% |
| Writing new context | 24% | 26% | 28% | 35% | 32% | 39% | 31% |
| Output | 14% | 17% | 15% | 22% | 19% | 17% | 17% |
| Median context, tokens | 255k | 246k | 252k | 251k | 222k | 256k | |
| Commands that wait or poll | 1% or less | 5% | 7% | 16% | 12% | 3% | 6% |
| Commands that read or search files | 1% or less | 15% | 15% | 15% | 10% | 36% | 15% |

Token counts are exact. The split by kind of command is an estimate.

**Cost of a landed fix:** very roughly 750 units. This takes 20 streams at the average of these five, plus the orchestrator, over the 207 issues named in commit subjects. Some of those issues are only partly fixed. C9 alone made 7 commits, about 1,500 units each.

**Work done twice looks small.** Of 258 commits, none is titled a revert. About ten repair something an earlier commit of the same day broke or left stale, by the sentences in which they cite it; faults nobody has cited are not counted. 17 issues have commits from more than one stream, but some are planned splits. One fix is known to have been made twice. Reds left on the tip are not measured yet.

## What to change

Savings are estimates, and they overlap, so they can't be added up.

| # | Change | Expected saving | Evidence | Risk to quality | How we would tell |
|---|---|---|---|---|---|
| 1 | Use a cheaper model for small, well-defined tasks | About 9% of the total, if a quarter of the work moves and takes 1.3 times the tokens | The next model down costs half as much in every category. It loses only if it needs twice the tokens, repairs included | Highest of the five: more faults could get through | A trial on four tasks, judged without knowing the model |
| 2 | Start a smaller session: turn off connectors and tools the streams never use | About 2% for each 10k tokens removed | A session starts at 79k to 98k tokens. In mine, about 60k of 80k is tool definitions (by subtraction), re-read at every call | Low; a tool could turn out to be needed | First context size in the script's output |
| 3 | Read files with fewer calls: ask for several ranges at once, search before reading, and keep a short map of the core's main files | About 5%, if a third of the reading cost goes | 21% of the five streams' cost; in C9, 244 commands returned 2.1M characters | Low to medium: too little reading causes wrong fixes | Read and search share per stream; follow-up fixes |
| 4 | Wait once: run long jobs in the background and act when told they have finished | About 4%, at most 6% | P1 made 80 waiting calls, I 38, Y1 35 | Low | Waiting calls per stream |
| 5 | Join reports: a stream reports when its queue is empty or something is urgent, not after each push | Up to 24% of the orchestrator's cost if three wakes become one; about 2% of the whole project | 202 wakes at about 65 units each. Each spends one call fetching the message and one ending the turn | Low to medium: duplicates are noticed later | Wakes per hour; duplicated fixes |

Changes 1 to 5 all touch how the streams work, so they are the maintainer's choice. My order would be 4, 5 and 2 now, because they are cheap and carry little risk; 3 as a one-page map to try on two streams; and 1 as a trial.

## What would not save much

- **Avoiding pauses.** I expected long pauses to be costly, because the cache expires after an hour. In these six sessions it never did. Results from the stream blocked on a prompt are still to come.
- **Fresh sessions in place of long ones.** Replacing a 300k session pays only after some 30 to 50 calls, and it loses what the session has learned. It makes sense at a change of topic, not on a schedule.
- **Compacting earlier.** Sessions compact near 366k. A limit around 230k to 250k might save the orchestrator 5% to 10%. For streams that read a lot it saves about nothing, and a 200k limit would cost C9 more.
- **Faster builds, or a build cache.** These save time, not many tokens. Test, lint and build commands are 11% to 20% of a stream's cost, but most of that is the call itself (re-reading and output), which a faster command doesn't change. Running fewer of them would save some. The time is real, though: C9 spent 146 minutes in `cargo test`.

## Not known

- Whether the other streams look like these five.
- What part of the 60k of tool definitions can be turned off.
- What billing shows; only list prices were used.

**This stream's own cost:** 353 units before this report was written, 21 calls and 22k output tokens.
