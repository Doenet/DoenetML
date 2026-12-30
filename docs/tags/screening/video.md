# Screening: the `<video>` tests

Where each of the JavaScript core's `<video>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`video.md`](../video.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`video.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/video.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

`video.md` states the size a video is drawn at and its `aspectRatio`, and `image.placement` its
`horizontalAlign` and `displayMode`. The tests of how much of it was watched act as
its player does, reporting to the core that it is ready, started, watched a segment, paused, ended
or has a new source; no step of a case makes those reports, so they need a format feature. They
read `time`, `duration`, `secondsWatched` and `fractionWatched`, which the schema lists, and the
credit of an `<answer type="videoWatched">`; the tests tagged `internal` also read
`segmentsWatched`, which it doesn't. What those reports do no statement says either.

## [`video.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/video.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 11 | video sizes | tag spec case | `image.size: a width with no unit is in pixels, and one halfway between two sizes is drawn at the smaller, for an image and a video`, `video.size: a youtube video is drawn at the default size, or the size nearest its width` | Each named size, full by default, and widths in pixels and percents drawn at the size nearest, a width with no unit, and one halfway between two sizes. An unknown `size` or `width` is an error by DIAGNOSTICS-2.8, read as not written; the image's cases check a `width`, and no case an unknown `size`, which ATTRIBUTES-1.1 states for every attribute of words. |  |
| 100 | aspectRatio is a number, by default 16/9 (#2521) | tag spec case | `video.aspect-ratio: a video's aspectRatio is 16/9, or as written, a number that a number can be made from`, `video.aspect-ratio: an aspectRatio that isn't a number above 0 is an error at it, read as not written` | `aspectRatio` is 16/9 by default, or as written, a number shown and taken by a `<number extend>`. |  |
| 120 | horizontal align | tag spec case | `image.placement: horizontalAlign and displayMode of an image and a video are center and block unless written, and another word is an error at the attribute` | `horizontalAlign` by default, as written, and unknown, which is an error by DIAGNOSTICS-2.8. |  |
| 154 | displayMode | tag spec case | `image.placement: horizontalAlign and displayMode of an image and a video are center and block unless written, and another word is an error at the attribute` | `displayMode` by default, as written, and unknown. |  |
| 189 | recordVideoSourceChanged drops playback state of the previous video | open: needs a format feature | `a step that reports a video's playback` | After 5 seconds watched, the player's report of a new source sets `time`, `secondsWatched` and `fractionWatched` to 0 and `duration` to none, so the new video's duration, reported later, is used. | |
| 316 | is 1 after watching the whole video in one go | open: needs a format feature | `a step that reports a video's playback` | A segment from just after the start to just before the end snaps to both: `fractionWatched` 1, and the answer's credit 1. | internal |
| 331 | is 1 after watching the whole video with a pause | open: needs a format feature | `a step that reports a video's playback` | Two segments with a short break between them join, and snap to the ends: 1. | internal |
| 347 | is 1 when a small gap is left unwatched | open: needs a format feature | `a step that reports a video's playback` | 1.5 seconds unwatched, within 2 seconds and 1% of the duration: `secondsWatched` 598.5, `fractionWatched` and credit 1. | |
| 361 | is below 1 when a larger gap is left unwatched | open: needs a format feature | `a step that reports a video's playback` | 2.5 seconds unwatched is over the margin: the fraction and the credit are 597.5/600. | |
| 374 | margin is at most 1% of a short video | open: needs a format feature | `a step that reports a video's playback` | For a 60-second video the margin is 0.6 seconds; with a duration at ready longer than the player's, the end snaps to the shorter. | internal |
| 401 | partial viewing is unchanged | open: needs a format feature | `a step that reports a video's playback` | A segment in the middle isn't snapped: 0.1, and the credit 0.1. | internal |
| 410 | does not exceed 1 when the player reports a longer duration | open: needs a format feature | `a step that reports a video's playback` | With the player reporting 610 seconds while playing against 600 at ready, `secondsWatched` is 610 and the fraction and credit stay 1. | |
| 427 | is 0 until the duration is known | open: needs a format feature | `a step that reports a video's playback` | With no duration reported, the duration is none and the fraction 0, though 5 seconds are watched. | |
| 437 | takes a positive duration reported after a duration of 0 (#2539) | open: needs a format feature | `a step that reports a video's playback` | A duration of 0 or none at ready is replaced by the one reported while playing; a positive one at ready is kept. | |
| 459 | takes the duration from a start, a pause or the end of playback (#2539) | open: needs a format feature | `a step that reports a video's playback` | After a ready report of 0, the duration a start, a pause or an end reports is the video's. | |
| 494 | keeps a positive duration when the player is ready with 0, also after a reload (#2539) | open: needs a format feature | `a step that reports a video's playback`, `SAVING-2.1` | A ready report of 0 doesn't replace a positive duration, before or after a reload, which saves it; another positive duration replaces it. | |
| 546 | does not snap the end while the player reports no duration | open: needs a format feature | `a step that reports a video's playback` | While the player reports a duration of 0, a segment isn't snapped to it: 5 seconds watched, fraction 0. | internal |
| 563 | accessibility diagnostic if no short description specified | principle case | `DIAGNOSTICS-1.3: a graph, an image and a video with no short description, or an empty or blank one, are each reported at the opening tag` | A video with no short description gets a level-1 accessibility diagnostic at `<video`, and no other diagnostic; the case's `v5` is, as the test's, a video with no source at all, which gets no warning on either core. The message's words aren't the rule (Tier 3). | |
