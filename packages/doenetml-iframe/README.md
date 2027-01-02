# DoenetML IFrame Renderer

This workspace contains a DoenetML viewer and editor that render inside of an iframe.
This allows DoenetML to be used without affecting the surrounding page.
It also allows multiple versions of DoenetML to be used at the same time.

## DoenetEditor

### Programmatic control of the diagnostics panel

The iframe `<DoenetEditor>` accepts the same `initialOpenTab` prop and
`DoenetEditorHandle` ref API as the in-process `<DoenetEditor>` from
`@doenet/doenetml`. Calls bridge into the iframe via ComLink. If the
ref handle is invoked before the iframe has finished loading, the call
is queued in the outer wrapper and replayed once the iframe is ready —
consumers do not need to coordinate timing.

```tsx
import { useRef } from "react";
import { DoenetEditor, type DoenetEditorHandle } from "@doenet/doenetml-iframe";

function App() {
    const editorRef = useRef<DoenetEditorHandle>(null);
    return (
        <>
            <button
                onClick={() =>
                    editorRef.current?.openDiagnosticsTab("accessibility")
                }
            >
                Show accessibility violations
            </button>
            <DoenetEditor ref={editorRef} doenetML="..." />
        </>
    );
}
```

Mount-time form (panel opens on the requested tab on first paint):

```tsx
<DoenetEditor doenetML="..." initialOpenTab="accessibility" />
```

Valid tab IDs: `"errors" | "warnings" | "info" | "accessibility" | "responses"`.
See the `@doenet/doenetml` README for usage patterns including the lazy-mount
"link in a different panel" scenario.

### Programmatically updating the rendered view

The handle also exposes `updateRenderedView()`, which forwards across the
iframe to "press" the editor's Update button. Pair it with
`diagnosticsSummaryCallback` (which receives the source the viewer
rendered against as its second argument) to ensure diagnostics reflect the
latest editor buffer:

```tsx
<button onClick={() => editorRef.current?.updateRenderedView()}>
    Update viewer
</button>
```

> **Note:** The handle methods are fire-and-forget across the iframe boundary.
> Although they share the same `DoenetEditorHandle` type as the in-process
> editor (so consumers can swap implementations), the iframe variant cannot
> surface a completion signal or error to the caller — failures from the
> underlying ComLink RPC are logged to the console rather than thrown.

## DoenetViewer

### Prop changes and iframe reloads

Changing props on a mounted `<DoenetViewer>` does **not** reload the iframe:
the wrapper pushes changes into the already-loaded iframe as messages, and
the inner viewer applies them with the same semantics as the in-process
`<DoenetViewer>` from `@doenet/doenetml`. In particular:

| Prop change                                                                                                      | Effect                                                                                                                               |
| ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `render`, `darkMode`, `styleOverrides`, `uiLocale`, `flags`, `answerResponseCounts`, callbacks, …                | applied live, no reload (flipping `render` false→true starts the document in the already-loaded realm)                               |
| `doenetML`, `activityId`, `docId`, `attemptNumber`, `requestedVariantIndex`, `documentLocale`, `localeResources` | the document's core re-initializes **inside the same iframe realm** — the multi-MB bundle is not re-parsed                           |
| `initialState`, `forceDisable` and the other `force*` props, `userId`                                            | read at (re-)initialization only, exactly like the in-process viewer — change `docId`/`attemptNumber` or remount via `key=` to apply |
| `standaloneUrl`, `cssUrl`, `doenetmlVersion` (or a version change detected in `doenetML`), `useSharedCoreWorker` | a different bundle/realm is required, so the iframe reloads                                                                          |

To force a full remount (fresh realm and worker), change the component's
React `key`.

### Reader style overrides (`styleOverrides`)

Hosts can let a **reader** remap what each style number looks like — for
example a color-blind user picking colors they can better tell apart — by
passing a `styleOverrides` prop (type `ReaderStyleOverrides`, re-exported
from this package). Overrides win over everything authored in the document
(`<styleDefinition>` and `<stylePalette>` alike) and update live when the
prop changes:

```tsx
<DoenetViewer
    doenetML={source}
    styleOverrides={{
        styles: {
            1: { lineColor: "#0072b2", markerColor: "#0072b2" },
            2: { lineColor: "#d55e00", lineWidth: 6 },
        },
    }}
/>
```

A reader can also switch the whole document to one of the built-in style
palettes by name (case-insensitive) — for example `grayscale`, four grays
laddered for maximum luminance separation, for readers who distinguish
styles by lightness alone, or `okabeIto` for common color vision
deficiencies:

```tsx
<DoenetViewer doenetML={source} styleOverrides={{ palette: "grayscale" }} />
```

A reader-selected palette replaces the document's base styles everywhere:
authored `<stylePalette>` selections and `<styleDefinition>` customizations
are discarded (they were tuned against different colors), style numbers
beyond the reader palette's size wrap around onto it, and any `styles`
overrides apply on top of the reader's palette. Unregistered palette names
are ignored, so offer readers the palette list as fixed choices.

Every style-definition key is overridable except the `*Word` descriptors:
all colors (including the `*DarkMode` variants), opacities, `lineWidth`,
`lineStyle`, `markerStyle`, `markerSize`, `markerFilled`, and the fill
settings. Human-readable color/style words are always re-derived from the
overridden values, so text style descriptions (e.g. "the blue line") stay
truthful, and a missing dark-mode color is derived from the reader's
light-mode color with the same accessibility-aware derivation authored
styles get. Pass `null` (or omit the prop) to clear all overrides.

The same prop exists on `<DoenetEditor>`, where it applies to the editor's
rendered preview (the code pane and context help keep showing the authored
values).

#### Listing the available palettes (`onStylePalettes`)

To build a palette picker, a host needs the palettes that the DoenetML
version **inside the iframe** supports — this wrapper and the standalone
bundle ship separately, and a host may pin an older `doenetmlVersion`. The
`onStylePalettes` callback fires once the bundle has booted, with that
bundle's palettes:

```tsx
const [palettes, setPalettes] = React.useState(null);

<DoenetViewer
    doenetML={source}
    onStylePalettes={setPalettes}
    styleOverrides={chosenPalette ? { palette: chosenPalette } : undefined}
/>;
```

Each entry is `{ name, description, styles }`, where `styles` is keyed by
style number (contiguous from 1, always at least four) and each style is a
fully-resolved style definition — `lineColor`, `markerColor`, `fillColor`,
`textColor` and their `*DarkMode` variants for swatches in either theme,
plus `lineWidth`, `lineStyle`, `markerStyle`, and `markerSize` for the
non-color distinctions palettes also carry, and the `*Word` fields (e.g.
`"blue"`) for labelling swatches accessibly. Feed a chosen `name` back in as
the `palette` field of `styleOverrides`.

The callback receives `null` when the booted bundle predates palette
discovery, which is the host's cue to hide the picker. The same prop exists
on `<DoenetEditor>`.

Function props (callbacks) are forwarded across the iframe boundary via
Comlink proxies and always follow the latest identity passed — parents may
pass inline arrow functions freely; identity churn does not re-render the
inner viewer.

> **Note:** in-place updates require a standalone bundle ≥ 0.7.18. When an
> older version is pinned (via `doenetmlVersion` or detected from the
> document's `xmlns`), the wrapper falls back to its historical behavior of
> reloading the iframe on any prop change.

### Language (`documentLocale` / `uiLocale`)

Doenet keeps the language of the **content** apart from the language of the
**chrome** (buttons, panel headers, diagnostics), because they genuinely
differ — a Spanish-speaking student may work a French physics problem.

- `documentLocale` — BCP-47 tag for the content's language (`"es"`,
  `"es-MX"`). Defaults to `"en"`. An authored `<document lang="es-MX">`
  overrides it: the author knows what language they wrote in, the host only
  knows what it would prefer to receive.
- `uiLocale` — BCP-47 tag for the chrome's language. Defaults to following
  `documentLocale`, so a fully Spanish activity is fully Spanish without the
  host configuring anything.
- `localeResources` — FTL message catalogs keyed by locale, for a host with
  translations of its own. English is bundled and every translation is fetched
  from the `locales/` directory published beside the standalone bundle the
  iframe loads, so a host needing only the shipped translations passes nothing;
  a catalog supplied here wins over either, which is how a deployment corrects
  a translation.

The rendered container always carries a `lang` attribute naming the language
the content was rendered in, so screen readers pronounce it with the right
voice and rules. When neither route declares one, that language is `en` — the
language the core computes such an activity's prose in.

Passing `null` (or dropping the prop) clears any of the three, exactly as with
`styleOverrides`.

### Windowed mounting (`mountPolicy`)

Pages that embed many viewers (assignment pages, textbook chapters) pay
memory for every mounted iframe, whether or not the student can see it. The
opt-in `mountPolicy` prop bounds this: windowed viewers **start as
placeholders and only create their iframe when they come near the viewport**
(an off-screen viewer never boots at all), simultaneous boots are capped
page-wide, and at most `maxLiveViewers` viewers stay live. Off-screen
viewers beyond the budget are **parked** — their state is flushed (via the
`SPLICE.flushState` machinery) and their iframe is replaced by a placeholder
of the same height, so the page layout doesn't shift. Scrolling a parked
viewer back near the viewport restores it, seeded with the flushed state:
typed work survives the round trip with no user interaction.

```tsx
<DoenetViewer
    doenetML={doenetML}
    flags={{ allowSaveState: true }}
    mountPolicy={{ mode: "windowed", maxLiveViewers: 3 }}
/>
```

- `maxLiveViewers` (default 3) — page-wide budget, shared by every windowed
  viewer (the smallest value wins when viewers disagree). The budget is
  soft: currently-visible viewers are never parked, even over budget.
- `visibleMargin` (default `"1000px"`) — how far outside the viewport a
  viewer still counts as visible (the `IntersectionObserver` rootMargin).
- `parkDelayMs` (default 2000) — how long a viewer must stay off-screen
  before it may be parked (debounce against scroll flicker).
- `flushTimeoutMs` (default 5000) — how long to wait for the pre-park state
  flush to be acknowledged before parking anyway.
- `maxConcurrentBoots` (default 2) — page-wide cap on how many windowed
  viewers may be booting their iframe realm at once (each boot parses the
  multi-MB standalone bundle and starts a core worker). Additional viewers
  wait for a slot, visible-first — this removes the initialization stampede
  when a page with many activities loads.

**Parking requires a persistence path** so no student work can be lost:
`flags.allowSaveState` (the wrapper snapshots the flushed
`reportScoreAndState` and seeds `initialState` on restore). Windowed viewers
without it still mount lazily but, once booted, always stay live
(a console warning — once per page — points this out). Hosts that consume
reports through the `reportScoreAndStateCallback` prop are fully supported:
the wrapper captures the flushed report for its park snapshot before
forwarding it to the callback.

Parking also requires a standalone bundle new enough to acknowledge the
flush (v0.7.21+). A viewer pinned to an older `doenetmlVersion` mounts
lazily and obeys the boot cap, but is never parked. A host-specified
`standaloneUrl` is assumed modern (hosts shipping a custom URL control both
sides — note a `-dev.N` prerelease _version string_ compares as its base
release, so dev-channel hosts should pin `standaloneUrl` rather than
`doenetmlVersion`).

#### `keepLive`: prefetching hosts

A windowed viewer inside a hidden (`display:none`) or far-off-screen
container never intersects the viewport, so it would stay parked forever.
A host that knows the viewer is about to be shown — e.g. a paginator
prefetching the pages adjacent to the current one — sets the dynamic
`keepLive` prop to treat it as visible: it boots eagerly (still subject to
`maxConcurrentBoots`, visible-first) and is never parked while the hint is
set. Clear the hint and the viewer becomes an ordinary windowed citizen
again (parked when off-screen and over budget).

```tsx
<DoenetViewer
    doenetML={doenetML}
    flags={{ allowSaveState: true }}
    mountPolicy={{ mode: "windowed", maxLiveViewers: 3 }}
    keepLive={Math.abs(itemIndex - currentIndex) <= 1}
/>
```

Notes:

- Eviction is least-recently-visible first.
- A boot slot is released when the viewer's document initializes _or_ when
  its core cannot be started at all, so a failed activity does not hold a
  slot until the wrapper's 90 s boot watchdog expires.
- While parked, a viewer emits no reports (its state was flushed at park
  time). A host `SPLICE.flushState` broadcast is answered by the wrapper on
  the parked viewer's behalf, so pre-navigation flush round-trips don't
  hang.
- When `requestedVariantIndex` is not specified, windowed viewers pin a
  random variant once per mount so a restore cannot reroll the document.
- Restoring pays a fresh iframe boot (bundle evaluation + core boot, ~1–2 s
  warm). Pair with `useSharedCoreWorker` to make both live and restored
  viewers cheaper.
- `mountPolicy` is read at mount; changing it afterwards is not supported.

### Host integration

A summary of what a host page can rely on; the subsections below give each
message in full.

**Commands in** (post on your own window; the wrapper forwards them into the
iframe):

- `SPLICE.getState.response`: the saved state the viewer asked for at boot.
- `SPLICE.requestSolutionView.response`: allow or refuse a solution view.
- `SPLICE.submitAllAnswers`: submit every answer; answered by
  `SPLICE.submitAllAnswers.response`.
- `SPLICE.flushState`: push out any state the save throttle is holding
  back; answered by `SPLICE.flushState.response`.

**Events out** (arrive on your window):

- `SPLICE.reportScoreAndState`: score and serialized state, at most one
  report per 60 seconds per viewer unless a flush or a page hide pushes one
  out sooner.
- `SPLICE.getState`: the request for saved state at boot (with
  `flags.allowLoadState` and no `initialState`).
- `SPLICE.requestSolutionView`: the permission request (with
  `flags.solutionDisplayMode: "buttonRequirePermission"`).
- `SPLICE.sendEvent`: the event stream (with `flags.allowSaveEvents`).

`iframeReady`, `scrollTo` and `lti.frameResize` also cross the frame
boundary, but the wrapper consumes them itself: `iframeReady` starts the
connection to the viewer inside, `scrollTo` scrolls your window to an
in-document link target (unless you pass `requestScrollTo`), and
`lti.frameResize` sizes the iframe to its content. A host does not need to
handle them.

**Capping submissions (`flags.maxNumAttempts`).** A host can limit how many
times each answer can be submitted without editing the document:

```tsx
<DoenetViewer doenetML={doenetML} flags={{ maxNumAttempts: 3 }} />
```

The cap combines with the author's own `maxNumAttempts`: an answer gets the
smaller of the two, so an author's stricter limit still holds and a larger
cap never raises it. Inside a container with `sectionWideCheckWork`, the cap
applies to the container's check-work button, which is what submits its
answers. `null`, the default, means no cap; `0` allows no submissions. The
remaining count shows beside each check-work button, and saved state keeps
the number already used, so a reload does not reset it. `$answer.maxNumAttempts` (and a section-wide container's) reports the limit
that applies, so text such as "You have $ans.maxNumAttempts attempts" matches
the count beside the button. The flag is read when the document's core
starts: changing it on a mounted viewer takes effect only at the next core
start (a change of `doenetML`, `docId`, `attemptNumber` or the other props
that re-initialize the document, or a remount).

### Host message protocol (SPLICE)

The viewer exchanges JSON messages with the host page via `postMessage`.
Viewer → host messages arrive on **your window** (the iframe posts to
`window.parent`, which is your page). Host → viewer requests are posted on
**your own window** too — the wrapper forwards these subjects into the
iframe: `SPLICE.getState.response`, `SPLICE.requestSolutionView.response`,
`SPLICE.submitAllAnswers`, and `SPLICE.flushState`. On a page with several
viewers, every viewer receives a forwarded request; correlate responses by
`activity_id`/`doc_id`/`message_id`.

The messages are documented in the subsections below:

| Subject                                    | Direction     | Purpose                                  |
| ------------------------------------------ | ------------- | ---------------------------------------- |
| `SPLICE.reportScoreAndState`               | viewer → host | periodic score/state saves               |
| `SPLICE.getState` / `.response`            | viewer ⇄ host | load saved state at boot                 |
| `SPLICE.flushState` / `.response`          | host ⇄ viewer | on-demand state flush (lossless unmount) |
| `SPLICE.submitAllAnswers` / `.response`    | host ⇄ viewer | submit every answer in the document      |
| `SPLICE.requestSolutionView` / `.response` | viewer ⇄ host | permission gate for viewing solutions    |
| `SPLICE.sendEvent`                         | viewer → host | analytics/event stream                   |

### Saving and restoring state (lossless unmount)

The viewer reports the student's serialized document state to the host as
they work: it posts `SPLICE.reportScoreAndState` messages to the host
window (the wrapper's iframe posts to `window.parent`, which is your page):

```js
window.addEventListener("message", (e) => {
    if (e.data?.subject === "SPLICE.reportScoreAndState") {
        // e.data.state — serialized document state (opaque; store as-is)
        // e.data.score, e.data.activity_id, e.data.doc_id
    }
});
```

To read on a server the credit a stored state earns, answer by answer, see
[`@doenet/doenetml-headless`](../doenetml-headless/README.md)'s `gradeState`.
For an answer already submitted and not changed since, that is the credit the
state holds, which is not checked. It grades only a state the cells core saved,
and refuses one from the JavaScript core (see [Which core and release wrote a
saved state](#which-core-and-release-wrote-a-saved-state)).

To restore, remount the viewer with the saved state:

```tsx
<DoenetViewer
    doenetML={doenetML}
    flags={{ allowLoadState: true }}
    initialState={savedState}
/>
```

Each payload records the saved-state format it was written in, so that state
an upgraded viewer cannot read is discarded rather than applied to components
it no longer denotes. When that happens the document opens fresh and the
student is told beside it that their work was saved by an earlier version of
Doenet. The viewer then **stops reporting** — see
[A failed restore holds saving](#a-failed-restore-holds-saving) — so the
stored payload is not overwritten unless the student chooses to replace it.
The credit already recorded for the student is unaffected, because the host
keeps it apart from the state. Keeping the payload opaque — stored and
returned exactly as received — is what carries that format marker back.

**The gap — and `SPLICE.flushState`.** Reports are throttled (one per 60
seconds per viewer), so at any moment the student may have committed work
that no report has delivered yet. A host that unmounts a viewer based on
save events alone silently loses that work. Before unmounting, request a
flush — post on your own window; the wrapper forwards it into the iframe:

```js
window.postMessage(
    { subject: "SPLICE.flushState", message_id: "my-id-123" },
    "*",
);
```

The flush settles in-flight updates and pushes any pending state out through
the **normal `SPLICE.reportScoreAndState` message** (which reaches your page
as shown above) — so a host that already persists those reports saves the
just-flushed state with no extra code. (No report is emitted when nothing is
pending, or when state saving is disabled — there is then nothing to lose.)
The viewer then replies with a stateless acknowledgement (again on your
window):

```js
{
    subject: "SPLICE.flushState.response",
    message_id: "my-id-123",   // echoed from the request
    activity_id, doc_id,       // to correlate on multi-viewer pages
    success: true,
    hadState: true,            // false ⇒ nothing beyond initialization
}
```

The acknowledgement is the completion signal: once it arrives, every saved
`reportScoreAndState` is current, so unmounting loses nothing — remounting
later with `initialState: <the last saved state>` (and
`flags: { allowLoadState: true }`) restores the document exactly, including
work an earlier report never delivered. `hadState: false` means the viewer
held no state beyond what it was initialized with (e.g. its core has not
booted yet) — equally safe to unmount. The one exception is a viewer holding
its saves after a failed restore (see
[A failed restore holds saving](#a-failed-restore-holds-saving)): it still
acknowledges, but sends no report, so what the student did since the failure
is lost on unmount, as the notice beside the document warns them.

> **Note:** Wrap the round-trip in a retry/timeout — the viewer's listener
> registers on mount, so a request posted moments after mounting can land
> before anyone is listening, and flushing is idempotent so re-posting is
> safe. Every viewer on the page receives a broadcast request and responds
> (correlate by `activity_id`/`doc_id`/`message_id`).

#### The page going away flushes on its own

A host need not send `flushState` for an ordinary departure. The viewer
flushes whatever the throttle is holding back when the page hides — on
`pagehide` and on a `visibilitychange` to `hidden` — so closing the tab,
typing a new URL, following an external link, or backgrounding a tab on a
phone no longer strands up to a minute of work. The flushed work arrives on
your window as an ordinary `SPLICE.reportScoreAndState` message, so a host
that already persists those saves it with no extra code. Nothing is torn
down on the way, so a page that comes back — a re-foregrounded tab, a
back/forward-cache restore — carries on with its state already saved.

> **Important:** for this to survive a real unload, your listener has to
> persist **synchronously**. The report is handed over by dispatching the
> message event directly rather than posting it, because a document being
> unloaded is destroyed before a posted message is ever delivered — but a
> listener that defers its own write (a `fetch`, a `setTimeout`, an `await`)
> is destroyed just the same. Write from the listener itself, with
> `navigator.sendBeacon` or a synchronous store such as `localStorage`.
>
> The `reportScoreAndStateCallback` prop does not get this guarantee here:
> the viewer runs inside the iframe, so calling your callback crosses the
> frame boundary as a posted message, which an unloading page will not
> deliver. Listen for `SPLICE.reportScoreAndState` on your window if
> surviving an unload matters. (Everything else — routine reports, and
> flushes you requested yourself — reaches the callback as before.)

### Loading saved state at boot (`SPLICE.getState`)

With `flags: { allowLoadState: true }` and no `initialState` prop, the
viewer asks the host for saved state when it boots:

```js
{
    subject: "SPLICE.getState",
    message_id,
    cid,                 // content id of the DoenetML source
    domain_id: "Doenet",
    activity_id, doc_id, attempt_number, user_id,
}
```

The viewer does not block on a reply — it boots fresh immediately and
**reboots seeded with the state** if a response arrives. If you have saved
state for this document (an object previously received from
`reportScoreAndState`, whose `cid` matches the request),
respond:

```js
{
    subject: ("SPLICE.getState.response", message_id, state);
}
```

Quote the `message_id`: a response carrying state is only read by the viewer
whose request it names. Replies reach every viewer in the window, and `cid`
cannot tell two of them apart — it hashes the DoenetML text alone, so a
second attempt at the same document, or that document opened twice on a
page, carries the identical `cid`. An unaddressed answer would be restored
by all of them.

**Always answer.** If there is no saved state, say so with `state: null` (an
empty object, `state: {}`, says the same):

```js
{ subject: "SPLICE.getState.response", message_id, state: null }
```

Until you do, the student can read the document but not work in it, and the
cells viewer reports nothing (see
[Reports wait for the answer](#reports-wait-for-the-answer)).

To surface a load failure to the student instead, respond with
`{ subject: "SPLICE.getState.response", error: { code, message } }`,
either quoting the request's `message_id` or leaving it out — an error is
the one reply the viewer will take unaddressed, since it puts no one's work
into another's document. Quote it whenever you can, though: an unaddressed
error is taken by whichever request is open when it lands, on every viewer
on the page, including one a rebuild opened after the error was sent. Each
of those viewers shows the notice and stops reporting (see
[A failed restore holds saving](#a-failed-restore-holds-saving)) until a
usable answer reaches it or the student replaces the saved work — so a
viewer whose host has nothing saved for it stays held. A reply quoting a
_different_ id is ignored, since that id belongs to some other request.

The `message` is shown to the student **beside** the document, not in place
of it: the request stays open until an answer carries usable state, so an
error can land long after the document is on screen and being worked in, and
what it reports is that the document started without the student's saved
work rather than that there is no document. If no core could be started
either, the viewer says so on its failure pane and adds this message beneath
it, so the two are not mutually erasing.

Two kinds of error reach the student's screen as nothing at all, and both are
logged to the console instead:

- An error carrying no string `message`. The viewer has no text of its own
  worth showing a student here, so send the text you want them to read.
- An error whose `code` is `unsupported_subject`, `unauthorized`,
  `wrong_origin` or `bad_request`. Those are an LTI platform's postMessage
  vocabulary for a message it will not act on, not a host's load failure:
  Canvas answers _any_ message on _any_ of its pages, so a Doenet activity
  embedded in one gets `unsupported_subject` back for every `SPLICE` message
  it sends. The other three refuse a subject the platform does recognize,
  and are reserved alongside it. They all mean the page is not a host, which
  is the same to the viewer as no answer at all. Do not report a genuine
  load failure with one of these codes — any other code, or none at all,
  reaches the student as long as it comes with a `message`.

A request has a single answer: the **first** response carrying state this
viewer can restore from is the one it reboots from, and every response after
that — errors included — is ignored. A response with no state, state for a
different `cid`, or state written in a saved-state format this version cannot
read does not count as that answer, so a listener with nothing usable cannot
shut out one still in flight. Answer once, out of durable
storage: a host that replies from an in-memory cache first and from storage
afterwards keeps the cache's answer.

Passing `initialState` yourself (or `initialState: null` for "start
fresh") skips this request entirely.

#### Reports wait for the answer

The document that boots is blank until you answer, and your answer replaces
whatever is on screen with the saved work. So from the request until the
answer, the cells viewer shows the document but lets the student change
nothing in it, sends no `SPLICE.reportScoreAndState`, and does not call
`reportScoreAndStateCallback`. The wait ends when

- you answer with `state: null`: the blank document is freed, and reported;
- you answer with state: the restored document takes its place, and is
  reported once it has loaded. The blank one never is;
- you answer with an error: the blank document is freed; see
  [A failed restore holds saving](#a-failed-restore-holds-saving);
- the student decides not to wait. After 5 seconds a message in the document
  says that the saved work hasn't loaded, and offers a **Start without saved
  work** button. Once they press it, a later answer is ignored. What they do
  from then on is reported, in place of the work you have stored; until they
  do something, nothing is.

**No timer ends the wait.** If you never answer, every student has to wait 5
seconds and press that button, each time the activity loads. So always
answer, with `state: null` when nothing is saved, and quickly. An error that
only reaches the console doesn't end the wait either, nor does state for a
different `cid`: the message then comes at once, and says that the work
belongs to another version of the activity.

**If your page has no server that keeps students' work**, leave
`allowLoadState` out: the viewer then asks for nothing and doesn't wait. On a
page where the coordinator manages the activities, which need the flag to get
their work back after being parked, set `data-no-backend="true"` on the
coordinator's script tag (off by default; see
[COORDINATION.md](https://github.com/Doenet/DoenetML/blob/main/packages/standalone/COORDINATION.md)).

While the viewer waits:

- `SPLICE.flushState` is acknowledged at once, with `hadState: false`, as
  there is nothing to save;
- `SPLICE.submitAllAnswers` submits nothing, and is answered with
  `success: false`;
- a page that goes away sends nothing.

#### A failed restore holds saving

An error reply protects the state you have stored. The viewer has already
started a fresh document by the time the error arrives, and that document's
first report would otherwise replace the state you could not read. So from an
error that reaches the student (one with a string `message`, and a code
outside the platform set above) — or from saved state this version cannot
restore, whether it came as a `getState` answer or as `initialState` — the
viewer sends **no** `SPLICE.reportScoreAndState`, and
does not call `reportScoreAndStateCallback`. Neither state nor score is
reported, because a report without its state is not something every host can
tell apart from one that clears it. That covers the routine autosave,
`SPLICE.flushState` (which is still acknowledged) and the page-hide flush.

The notice beside the document tells the student that nothing they do is
being saved, and offers a **Replace saved work with this** button. Pressing
it is the only way the student ends the hold: the document on screen is
reported at once, with its score, and saving carries on as usual from then
on. A later answer to the same request that carries usable state also ends
the hold, by restoring the work. A rebuild of the viewer (a new
`doenetML`, attempt, or a retry) ends it too, and its own `getState` request
raises it again if the answer is the same.

A windowed viewer (`maxLiveViewers`) parked while it is holding has captured
no report since the failure, so the work done during the hold is gone when
the student scrolls back. If it reported nothing before the failure either,
the restored viewer asks for its state again and, if the answer is the same,
holds again; otherwise it restores from its last report from before the
failure.

So reply with an error whenever stored state exists but cannot be produced —
for instance when the stored JSON fails to parse — rather than with no state:
a reply with no state means "nothing saved", and the fresh document reports
over the stored state as usual.

#### Which core and release wrote a saved state

A saved state is restored by the same minor release of DoenetML, at the patch
that wrote it or a later one: 0.8.1 restores 0.8.0's, but 0.9.0 doesn't, and
0.8.0 doesn't restore 0.8.1's. Any other state is refused, never migrated, and
so is every state 0.7 wrote. A host that keeps attempts running across a new
minor release must therefore serve each attempt the release line that wrote its
state.

A state names who wrote it:

- A JavaScript-core state, from 0.7, carries `coreState` and no `coreKind`.
- A cells-core state carries `coreKind: "cells"`, the core's `release`, and
  `data_format_version: "cells-<v>"`.

`DoenetViewer`, given a state it cannot restore (another core's, another
release's, a damaged one, or one the document has changed too much for),
starts the document fresh and says so, as described under
[A failed restore holds saving](#a-failed-restore-holds-saving). An empty
object (`{}`) counts as no saved state.
Inside this repository, `savedStateOrigin`, `coreKindOfSavedState` and
`snapshotMismatch` in `packages/doenetml-core/src/cells/bridge/savedState.ts`
read these fields.

### Submitting all answers (`SPLICE.submitAllAnswers`)

Post `{ subject: "SPLICE.submitAllAnswers" }` and the viewer submits every
answer in the document, then responds with
`{ subject: "SPLICE.submitAllAnswers.response", success }`.

> **Note:** this pair carries no correlation id — on a page with several
> viewers, every viewer submits and responds, and the responses cannot be
> told apart. Use it with a single viewer per page (its original use case)
> or treat it as fire-and-forget.

### Solution-view permission (`SPLICE.requestSolutionView`)

With `flags: { solutionDisplayMode: "buttonRequirePermission" }`, a student
opening a solution triggers a permission request to the host:

```js
{
    subject: "SPLICE.requestSolutionView",
    message_id,
    activity_id, doc_id, attempt_number, user_id,
    component_idx,       // the solution component being opened
}
```

Decide and respond — note the response echoes the id as **`messageId`**
(camelCase), unlike the snake_case request field:

```js
{ subject: "SPLICE.requestSolutionView.response", messageId, allowView: true }
```

The solution is revealed only when `allowView` is `true`.

### Event stream (`SPLICE.sendEvent`)

With `flags: { allowSaveEvents: true }`, the viewer emits an analytics
event for student interactions (answers submitted, solutions viewed,
content experienced, …). Fire-and-forget; no response is expected:

```js
{
    subject: "SPLICE.sendEvent",
    message_id,
    name,                // mirrors data.verb
    data: {
        activityId, cid, docId, attemptNumber, variantIndex,
        verb,            // e.g. "answered", "experienced"
        object,          // JSON string: the component acted on
        result,          // JSON string: the outcome
        context,         // JSON string: additional context
        timestamp,       // "YYYY-MM-DDTHH:MM:SS.sssZ", ISO 8601 UTC
        version,         // "0.2.0"
    },
}
```

For a `"submitted"` event from an `<answer>`, a `<pretzel>`, or a
section-wide check work, `result` also counts attempts, so a host can count
and cap them without reading the document:

- `numSubmissions`: submissions so far, including this one.
- `maxNumAttempts`: the component's `maxNumAttempts`, or `null` when
  attempts are unlimited. That is the author's limit, lowered by
  `flags.maxNumAttempts` where the flag applies (see "Capping submissions"
  above).
- `numAttemptsLeft`: attempts left after this submission, or `null` when
  unlimited.

Inside a section-wide check work, the section sets the limit. An `<answer>`,
a `<pretzel>`, or a container nested in the section then reports the
section's `numAttemptsLeft`, while its `maxNumAttempts` is still its own,
which does not apply there. Only the section's own check work uses one of
those attempts. Any other submission inside it (a pretzel's own button,
auto-submit, a direct action, or a submission of a nested container) reports
the section's count unchanged.

Its `context` says where in the document's score the submission counts:

- `componentNumber`: which of the document's scored items the answer is in,
  from 1. A section that aggregates its scores counts as one item.
- `componentCreditAchieved`: that item's credit, from 0 to 1.
- `docCreditAchieved`: the document's credit, from 0 to 1.

An answer that is no part of the score (in a `<solution>`, say) has only
`docCreditAchieved`, and the event of a section-wide check work itself has an
empty `context`; each answer it submits has its own.

A submission made after the attempts are used up is ignored and sends no
event.

Version history: `0.2.0` changed `timestamp` to ISO 8601 UTC (it was
`"YYYY-MM-DD HH:MM:SS"`, UTC with no zone) and added the attempt counts
above.

## Development

Source code in `src/iframe-viewer-index.ts` and `src/iframe-editor-index.ts`
is pre-compiled and included directly in the generated iframe.
Source code in `src/index.tsx` is compiled into the `DoenetViewer` and `DoenetEditor` components.
