# Coordinating many DoenetML activities on one page

Static host pages that embed many DoenetML activities as same-origin iframes
— the model PreTeXt uses for its generated `…-if.html` interactive pages —
historically paid for every activity at once: N parallel multi-MB bundle
parses and N dedicated ~100 MB core workers at load, and all N stayed in
memory forever (Active Calculus pages have been measured at 1.7–3.6 GB).

`coordinator.js`, published alongside the bundle in `@doenet/standalone`,
fixes this with **one script tag on the host page**:

```html
<script src="https://cdn.jsdelivr.net/npm/@doenet/standalone@<version>/coordinator.js"></script>
```

The activity pages themselves need **no changes**: the coordinator marks
each activity iframe's URL with a fragment token, and the standalone bundle
the activity already loads detects that token and cooperates.

## What it does

- **Lazy boot with a concurrency cap.** Activity iframes are detached up
  front and only load when they come near the viewport AND a boot slot is
  free (default: 2 at a time, visible-first). An activity the reader never
  scrolls to never boots at all.
- **Park / restore.** At most `maxLiveViewers` (default 3) activities stay
  live. When the reader scrolls on, off-screen activities beyond the budget
  are _parked_: the coordinator flushes their state (`SPLICE.flushState`),
  warehouses the final `SPLICE.reportScoreAndState`, and detaches the
  iframe (`about:blank`) — the element, and therefore the page layout,
  stays. Scrolling back restores the activity; the rebooting viewer asks
  for its state (`SPLICE.getState`) and the coordinator answers from the
  warehouse, so **the reader's work survives** with no interaction. (Not
  while an activity is holding its saves because its saved work could not
  be restored: it reports nothing, so the warehouse has nothing new, and
  the work done during the hold is gone after a park. See the standalone
  README's "A failed restore holds saving".)
- **Shared core workers** (opt-in, `data-shared-core-workers="true"`):
  activities obtain their document cores from a coordinator-owned worker
  pool instead of each booting a dedicated worker — the dominant per-
  activity memory cost on multi-activity pages.

## Configuration

Options are read from the script tag's `data-` attributes:

```html
<script
    src="…/coordinator.js"
    data-max-live-viewers="3"
    data-max-concurrent-boots="2"
    data-visible-margin="1000px"
    data-park-delay-ms="2000"
    data-flush-timeout-ms="5000"
    data-boot-watchdog-ms="90000"
    data-shared-core-workers="true"
    data-no-backend="true"
    data-iframe-selector="iframe[src$='-if.html']"
></script>
```

`data-boot-watchdog-ms` (default 90000) is the backstop for an activity that
never reports either outcome of its boot — an ancient bundle, or a realm that
died outright. Activities running a current bundle report both success and
failure, so the watchdog rarely fires.

**Something on the page has to answer `SPLICE.getState`, or the page has to
say that it has no backend.** The coordinator answers only once it holds an
activity's work, because it can't tell whether a backend on the page is about
to. Until something answers, the student can read an activity but not work in
it; after 5 seconds it offers them a **Start without saved work** button (see
the standalone README's "Reports wait for the answer").

If nothing on the page keeps students' work, add `data-no-backend="true"` (off
by default):

```html
<script src="…/coordinator.js" data-no-backend="true"></script>
```

Each activity then starts at once. Work is still kept while the page is open,
when an activity is parked and restored.

Don't set it on a page whose backend may answer, however slowly. An activity
there still restores the saved work if the answer comes before the student does
something, and reports nothing until then. But once the student has done
something, a later answer is ignored and their new work is reported in its
place. On such a page, have the backend answer every request, with
`state: null` when nothing is saved.

For programmatic control, set `data-doenet-manual-init` on the script tag
and call `window.initializeDoenetCoordinator({ maxLiveViewers: 3, … })`
yourself (same option names, camelCase).

`window.doenetCoordinatorStats()` returns live diagnostics
(`{ activities, byState, booting, bootQueue, sharedCorePool }`).

## Requirements and behavior notes

- Activity iframes must be **same-origin** with the host page (the
  activity _page_, not the CDN bundle it loads — PreTeXt's layout). The
  default selector targets `…-if.html` URLs plus any iframe with a
  `data-doenet-coordinate` attribute.
- Activities should have an explicit `height` (PreTeXt sets one): the
  iframe element stays in the layout while parked, so no reflow occurs.
- Parked activities' state lives in the coordinator's in-page warehouse.
  Navigating away from the host page discards it, exactly as it discards
  live activities' state — pair with a persistence backend (Runestone,
  etc.) if state must survive navigation; the coordinator's flushes ride
  the normal `SPLICE.reportScoreAndState` channel such a backend already
  consumes.
- On such a page the warehouse and the backend both answer a restoring
  activity's `SPLICE.getState`. The **first answer carrying state this viewer can restore from wins**:
  the warehouse answers at once and holds the reader's most recent work, so
  the backend's later answer — a round trip to storage, and possibly behind
  what the reader has just done — is ignored. On a fresh page load the
  warehouse is empty and stays silent, leaving the backend's answer the
  only one, and it restores as usual. An answer with no state — or with
  state written in a saved-state format this version cannot read — does not
  count as the winner, so a backend with nothing usable cannot shut out an
  answer still in flight. The rule is purely about order, so a backend
  that answered **synchronously** out of an in-memory cache would win
  instead — return the reader's saved state from storage rather than from
  a page-lifetime cache, and the warehouse's fresher answer keeps its
  place.
- Activities running a standalone bundle older than the coordinator
  protocol boot normally but are managed conservatively (the boot watchdog
  stands in for their missing boot-complete signal, and their state cannot
  be warehoused; they still lazy-load).
- An activity whose core cannot start reports that too, so its boot slot is
  freed at once rather than at the watchdog. It is then held in a `failed`
  state: still counted against `maxLiveViewers` (its document is committed
  and holding memory) and still parkable, but parking skips the state flush,
  since it has no core to answer one (what it last reported, if anything, is
  already warehoused). A later attempt in the same realm that _does_ start a
  core clears the mark, so an activity that recovers flushes its state like
  any other. Scrolling away from a failed activity and back reboots it, which
  doubles as a retry.
- The coordinator manages iframes present at initialization
  (DOMContentLoaded); dynamically inserted activities are not yet managed.
