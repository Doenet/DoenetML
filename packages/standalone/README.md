# Standalone DoenetML Renderer

This workspace contains a standalone DoenetML renderer.

## Usage

Include

```html
<script type="module" src="doenet-standalone.js"></script>
```

in your webpage. The bundle is code-split: the editor stack and individual
component renderers load on demand from the `chunks/` directory published
beside `doenet-standalone.js` (the co-located `doenetml-worker/` and
`locales/` are fetched the same way), so serve the package directory as-is
rather than copying the one file. Served from a CDN under a floating tag
(`@latest`, or no version), the bundle resolves its chunks — like the worker
and message catalogs — at the exact release it was built as, so an
already-cached entry keeps working across releases. A host that needs a truly single file —
for example one that evaluates the bundle from a Blob or `srcdoc` URL, where
relative chunk resolution has no base — can use
`doenet-standalone-inline.js`, which inlines every chunk (it still loads the
core worker from `doenetml-worker/` beside it, or from
`/doenetml-worker/index.js` at the page origin when the bundle URL has no
usable base).

Then you can call the globally-exported function
`renderDoenetViewerToContainer` (or `renderDoenetEditorToContainer` for the
editor), which expects a `<div>` element containing a
`<script type="text/doenetml"></script>` as a child.

For example

```html
<script type="module">
    renderDoenetViewerToContainer(document.querySelector(".doenetml-applet"));
</script>

<div class="doenetml-applet">
    <script type="text/doenetml">
        <p>Use this to test DoenetML</p>
        <graph showNavigation="false">

          <line through="(-8,8) (9,6)" />
          <line through="(0,4)" slope="1/2" styleNumber="2" />

          <line equation="y=2x-8" styleNumber="3" />
          <line equation="x=-6" styleNumber="4" />

        </graph>
    </script>
</div>
```

To pass attributes to the DoenetML react component, write them in kebob-case
prefixed with `data-doenet` **on the container element** — the same element you
hand to `renderDoenet{Viewer,Editor}ToContainer`. Attributes on the inner
`<script type="text/doenetml">` are part of the source payload and are not read.
For example,

```html
<div class="doenetml-applet" data-doenet-read-only="true">
    <script type="text/doenetml">
        <graph showNavigation="false">
          <line equation="x=-6" styleNumber="4" />
        </graph>
    </script>
</div>
```

A numeric flag is written the same way. For example,
`data-doenet-max-num-attempts="3"` sets the `maxNumAttempts` flag, which caps
how many times each answer can be submitted. An answer gets the smaller of
that cap and the author's own `maxNumAttempts`; inside a container with
`sectionWideCheckWork`, the cap applies to the container's check-work
button. Leaving the attribute out means no cap.

## Math keys on phones and tablets

On a touch device a math input raises the device's own keyboard when the
viewer has no Doenet keyboard (`data-doenet-add-virtual-keyboard="false"`).
That keyboard has letters and digits but no union, root or fraction bar.
`data-doenet-math-key-strip="true"` adds a row of math keys on top of it while
a math input has focus, in groups set apart by a wider gap: fraction, power,
nth root and absolute value; pi and infinity; ≤, ≥, ≠, < and >; union and
intersection; then ±. A right-arrow key (the same as the arrow key: from the
end of an exponent, root or fraction it steps out) is pinned at the end. The
row scrolls sideways. It is a labelled toolbar of named buttons, and pressing
a key leaves focus, and the device's keyboard, in the math input. On the
viewer's own page it also works with a hardware keyboard: Tab from a math
input goes into the row (one tab stop, arrow keys, Escape back to the input).

| Attribute                                       | Prop                              | Meaning                                                                                          |
| ----------------------------------------------- | --------------------------------- | ------------------------------------------------------------------------------------------------ |
| `data-doenet-math-key-strip`                    | `mathKeyStrip`                    | Show the row of math keys above the device's keyboard. Default `false`.                          |
| `data-doenet-external-virtual-keyboard-provided` | `externalVirtualKeyboardProvided` | The embedding page draws the keyboard (or the row of keys) and sends its keys into this frame. |

With the Doenet keyboard on (the default), the row appears only once the
reader closes the Doenet keyboard and gets the device's keyboard back.

**In an iframe**, the row has to be drawn by the page that holds the iframe:
inside it, it would sit at the bottom of the iframe rather than on top of the
device's keyboard. Render the activity with all three settings, and load
`math-key-strip.js` on the host page:

```html
<!-- inside the iframe -->
<div
    class="doenetml-applet"
    data-doenet-add-virtual-keyboard="false"
    data-doenet-external-virtual-keyboard-provided="true"
    data-doenet-math-key-strip="true"
>
    …
</div>

<!-- on the host page -->
<script src="https://cdn.jsdelivr.net/npm/@doenet/standalone@<version>/math-key-strip.js"></script>
<script>
    const detach = DoenetMathKeyStrip.attach(
        document.querySelector("iframe#activity"),
        { theme: "system" }, // or "light" / "dark"
    );
</script>
```

`math-key-strip.js` has no dependencies (no React) and only acts on messages
from the iframe it was attached to. The row hides when that iframe is removed
or loads another page. Its keys are named in English; for another language,
pass `translate: (key, args, fallback) => string` to `attach`, which is asked
for the `math-key-*` names of `@doenet/i18n`'s catalog. The row a host page
draws is for touch only: Tab from a math input stays inside the iframe, where
a hardware keyboard types the same notation as commands (`\cup`). An
activity rendered with a version of DoenetML that does not know
`mathKeyStrip` never reports focus to it, so the row simply does not appear.

## MathJax

The renderer uses MathJax to typeset math. It **coexists** with a MathJax that
the host page already provides:

- If the page already has a live MathJax engine, the renderer reuses it and
  never overwrites `window.MathJax`.
- If a MathJax `<script>` is already on the page (including a deferred one that
  has not executed yet), the renderer waits for it instead of loading a second
  copy.
- Only when the page provides no MathJax does the renderer load its own.

This avoids the double-loaded / clobbered MathJax that could otherwise break
embeds in pages that ship their own MathJax (e.g. PreTeXt books).

Two `data-doenet` attributes (or `renderDoenet{Viewer,Editor}ToContainer`
config keys / React props) control this:

| Attribute                          | Prop                 | Meaning                                                                                        |
| ---------------------------------- | -------------------- | ---------------------------------------------------------------------------------------------- |
| `data-doenet-mathjax-url`          | `mathjaxUrl`         | URL of the MathJax script to load when the page provides none.                                 |
| `data-doenet-use-existing-mathjax` | `useExistingMathjax` | Force reuse of a host MathJax even when it is not yet detectable (host loads it after Doenet). |

```html
<div class="doenetml-applet" data-doenet-use-existing-mathjax="true">
    <script type="text/doenetml">
        <p>$x^2 + y^2$</p>
    </script>
</div>
```

Because a page shares a single MathJax, when several activities are embedded
only the first one to mount decides which MathJax is loaded.

**Supported versions:** Doenet renders with MathJax 4 and loads that version
when injecting its own copy. When reusing a host-provided engine, the host's
version governs typesetting; MathJax 3.x–4.x are supported for reuse (they
share the typesetting API Doenet relies on). MathJax 2 is not supported.

## Language

Doenet keeps two languages apart: the language of the **content** and the
language of the **chrome** (buttons, panel headers, diagnostics). They
genuinely differ — a Spanish-speaking student may work a French physics
problem.

| Attribute                     | Prop / config key | Meaning                                                                       |
| ----------------------------- | ----------------- | ----------------------------------------------------------------------------- |
| `data-doenet-document-locale` | `documentLocale`  | BCP-47 tag for the content's language (`es`, `es-MX`). Defaults to `en`.      |
| `data-doenet-ui-locale`       | `uiLocale`        | BCP-47 tag for the chrome's language. Defaults to following `documentLocale`. |

```html
<div class="doenetml-applet" data-doenet-document-locale="es-MX">
    <script type="text/doenetml">
        <p>Hola</p>
    </script>
</div>
```

An authored `<document lang="es-MX">` overrides `documentLocale`: the author
knows what language they wrote in, the host only knows what it would prefer to
receive.

The rendered container always carries a `lang` attribute naming the language
the content was rendered in, so screen readers pronounce it with the right
voice and rules. When neither route declares one, that language is `en` — the
language the core computes such an activity's prose in.

Changing `documentLocale` rebuilds the document, since it changes every string
the core computes; `uiLocale` updates in place.

English is bundled. Every other language is fetched on demand from the
`locales/` directory published beside `doenet-standalone.js` — **serve that
directory next to the bundle** and any language it holds works with nothing
else configured, named by `data-doenet-document-locale` or by a
`<document lang>` in the DoenetML. When the bundle's own URL cannot be resolved
against (an embed that boots it from a blob URL), `/locales/` at the page's
origin is tried instead. If neither is served, those fetches fail quietly and
the language falls back to English.

A host with translations of its own passes them as `localeResources`, supplied
only through the `renderDoenet{Viewer,Editor}ToContainer` config object — they
are FTL sources keyed by locale, too large to ride an HTML attribute. A host's
catalog wins over a bundled or fetched one for the same locale, which is how a
deployment corrects a translation it disagrees with.

## Editor control handle

`renderDoenetEditorToContainer` (also exposed as a global) returns a small
control handle so the host page can drive the editor's diagnostics/responses
panel. Calls made before the editor finishes mounting are queued and replayed
on first commit.

```html
<script type="module">
    const handle = renderDoenetEditorToContainer(
        document.querySelector(".doenetml-editor"),
    );
    document
        .querySelector("#open-accessibility")
        .addEventListener("click", () =>
            handle.openDiagnosticsTab("accessibility"),
        );
    document
        .querySelector("#close-panel")
        .addEventListener("click", () => handle.closeDiagnosticsPanel());
    document
        .querySelector("#update-viewer")
        .addEventListener("click", () => handle.updateRenderedView());
</script>
```

Valid tab IDs: `"errors" | "warnings" | "info" | "accessibility" | "responses"`.

`handle.updateRenderedView()` programmatically presses the editor's "Update"
button: it flushes any pending edits to the viewer so the next
`diagnosticsSummaryCallback` reflects the current editor buffer. It's a
no-op when nothing has changed, and warns when there is no viewer
(`showViewer={false}`).

## Coordinating many activities on one page

Pages embedding many activities as same-origin iframes (the PreTeXt model)
can add `coordinator.js` — published alongside this bundle — to lazy-load,
cap, park, and restore activities so memory tracks what the reader can see
instead of how many activities the page embeds, optionally serving all
activities from a shared core-worker pool. One script tag on the host page;
the activity pages need no changes. See
[COORDINATION.md](https://github.com/Doenet/DoenetML/blob/main/packages/standalone/COORDINATION.md).

## Host message protocol (SPLICE)

The viewer exchanges JSON messages with its host via `postMessage`.
Viewer → host messages go to the page's own `window`, or to `window.parent`
when the container has `data-doenet-message-parent="true"` (the pattern
iframe-per-activity pages use). Host → viewer requests are posted to the
window the viewer lives in. On a page with several viewers, every viewer
receives a broadcast request; correlate responses by
`activity_id`/`doc_id`/`message_id`.

(Consumers of the in-process React components from `@doenet/doenetml` can
pass callback props — e.g. `reportScoreAndStateCallback` — instead; the
corresponding message is only posted when the prop is absent.)

| Subject                                    | Direction     | Purpose                                  |
| ------------------------------------------ | ------------- | ---------------------------------------- |
| `SPLICE.reportScoreAndState`               | viewer → host | periodic score/state saves               |
| `SPLICE.getState` / `.response`            | viewer ⇄ host | load saved state at boot                 |
| `SPLICE.flushState` / `.response`          | host ⇄ viewer | on-demand state flush (lossless unmount) |
| `SPLICE.submitAllAnswers` / `.response`    | host ⇄ viewer | submit every answer in the document      |
| `SPLICE.requestSolutionView` / `.response` | viewer ⇄ host | permission gate for viewing solutions    |
| `SPLICE.sendEvent`                         | viewer → host | analytics/event stream                   |
| `lti.frameResize`                          | page → parent | content height for iframe sizing         |

### Listing the available style palettes

The bundle exposes its built-in style palettes so a page can render a
palette picker — with swatches — whose choices match the DoenetML version
it loaded:

```js
const palettes = window.getDoenetStylePalettes();
// [{ name: "default", description: "...", styles: { "1": {...}, ... } }, ...]
const grayscale = window.getDoenetStylePalette("grayscale");
```

Each style entry is a fully-resolved style definition: `lineColor`,
`markerColor`, `fillColor`, `textColor` and their `*DarkMode` variants for
swatches in either theme, plus `lineWidth`, `lineStyle`, `markerStyle`, and
`markerSize`, and the `*Word` fields (e.g. `"blue"`) for accessible swatch
labels. Every palette has at least four styles, keyed contiguously from
`"1"`. Pass a chosen palette name back in as the `palette` field of the
viewer's `styleOverrides` config to render the document with it.

### Saving and restoring state (lossless unmount)

As the student works, the viewer posts `SPLICE.reportScoreAndState`
messages carrying the serialized document state — to the page's own
`window`, or to `window.parent` when the container has
`data-doenet-message-parent="true"` (the pattern iframe-per-activity pages
use). Store `e.data.state` opaquely; to restore, render a fresh viewer with
it:

```js
renderDoenetViewerToContainer(container, doenetMLSource, {
    flags: { allowLoadState: true },
    initialState: savedState,
});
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
seconds per viewer), so work committed since the last report would be
silently lost if the viewer's page were torn down based on save events
alone. Before tearing down, request a flush by posting to the window the
viewer lives in:

```js
viewerWindow.postMessage(
    { subject: "SPLICE.flushState", message_id: "my-id-123" },
    "*",
);
```

The flush settles in-flight updates and pushes any pending state out through
the **normal `SPLICE.reportScoreAndState` message** — so a host that already
persists those reports saves the just-flushed state with no extra code, and
need not even know a flush occurred. (No report is emitted when nothing is
pending, or when state saving is disabled — there is then nothing to lose.)
The viewer then replies with a stateless acknowledgement (delivered like its
other messages — same window, or the parent per `data-doenet-message-parent`):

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
`reportScoreAndState` is current, so tearing the viewer down loses nothing —
rendering later with `initialState: <the last saved state>` (and
`flags: { allowLoadState: true }`) restores the document exactly.
`hadState: false` means the viewer held no state beyond what it was
initialized with (e.g. its core was never created) — equally safe to tear
down. The one exception is a viewer holding its saves after a failed restore
(see [A failed restore holds saving](#a-failed-restore-holds-saving)): it
still acknowledges, but sends no report, so what the student did since the
failure is lost on teardown, as the notice beside the document warns them. And a cells
viewer still waiting for your answer to `SPLICE.getState` acknowledges only
once that wait is over (see
[Reports wait for the answer](#reports-wait-for-the-answer)).

This split suits a host topology where the party managing lifecycle (which
sends `flushState` and waits for the acknowledgement) is not the party
persisting state (which just saves `reportScoreAndState`): for example a
coordinator unmounting off-screen viewers on a page whose saved state is
owned by a separate host.

> **Note:** Wrap the round-trip in a retry/timeout — the viewer's listener
> registers on mount, and flushing is idempotent, so re-posting is safe.
> Every viewer in the target window receives a broadcast request and
> responds (correlate by `activity_id`/`doc_id`/`message_id`).

#### The page going away flushes on its own

A host need not send `flushState` for an ordinary departure. The viewer
flushes whatever the throttle is holding back when its page hides — on
`pagehide` and on a `visibilitychange` to `hidden` — so closing the tab,
typing a new URL, following an external link, or backgrounding a tab on a
phone no longer strands up to a minute of work. The flushed work arrives as
an ordinary `SPLICE.reportScoreAndState` message, so a host that already
persists those saves it with no extra code. Nothing is torn down on the way,
so a page that comes back — a re-foregrounded tab, a back/forward-cache
restore — carries on with its state already saved. (Not
while the cells viewer
[waits for your answer to `SPLICE.getState`](#reports-wait-for-the-answer).)

> **Important:** for this to survive a real unload, your listener has to
> persist **synchronously**. The report is handed over by dispatching the
> message event directly rather than posting it, because a document being
> unloaded is destroyed before a posted message is ever delivered — but a
> listener that defers its own write (a `fetch`, a `setTimeout`, an `await`)
> is destroyed just the same. Write from the listener itself, with
> `navigator.sendBeacon` or a synchronous store such as `localStorage`.

### Loading saved state at boot (`SPLICE.getState`)

With `flags: { allowLoadState: true }` and no `initialState` in the config,
the viewer asks its host for saved state when it boots:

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
**reboots seeded with the state** if a response arrives. If the host has
saved state for this document (an object previously received from
`reportScoreAndState`, whose `cid` matches the request), respond:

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

Until you do, the cells viewer holds back its reports (see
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
afterwards keeps the cache's answer. The rule is what makes a page holding
more than one such listener work — see
[COORDINATION.md](https://github.com/Doenet/DoenetML/blob/main/packages/standalone/COORDINATION.md)
for the coordinator beside a book's own persistence layer.

Passing `initialState` in the config (or `initialState: null` for "start
fresh") skips this request entirely.

#### Reports wait for the answer

The document that boots fresh is blank, and reporting it would store it over
saved work that you are still fetching. So from the request on, the cells
viewer sends no `SPLICE.reportScoreAndState` and does not call
`reportScoreAndStateCallback`, until

- you answer with `state: null`: what was held is reported at once;
- you answer with state: the viewer reports again once the restored document
  has loaded, and the blank one is never reported;
- you answer with an error: see
  [A failed restore holds saving](#a-failed-restore-holds-saving);
- about 10 seconds pass with no answer: what the student has done by then is
  reported. If they have done nothing yet, nothing is reported until they do,
  so your copy stays as it is. An answer later than that is still restored, in
  place of what the student has done by then; but once they have done
  something, it may have been stored over your copy before you read it.

While the viewer waits:

- `SPLICE.flushState` is acknowledged only once the wait is over, after the
  held report, so allow for up to 10 seconds if you don't answer `getState`.
- A page that goes away sends nothing, because the viewer can't tell whether
  that would replace saved work. What a student did in that time is lost. A
  page that is only hidden and comes back reports it as usual.
- Unmounting the viewer without a flush loses the same.

Only answering quickly, with `state: null` when nothing is saved, keeps this
window short.

#### A failed restore holds saving

An error reply protects the state you have stored. The viewer has already
started a fresh document by the time the error arrives, and that document's
first report would otherwise replace the row you could not read. So from an
error that reaches the student (one with a string `message`, and a code
outside the platform set above) — or from saved state in a format this
version cannot read, whether it came as a `getState` answer or as
`initialState` — the viewer sends **no** `SPLICE.reportScoreAndState`, and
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

So reply with an error whenever stored state exists but cannot be produced —
for instance when the stored JSON fails to parse — rather than with no state:
a reply with no state means "nothing saved", and the fresh document reports
over the row as usual.

### Submitting all answers (`SPLICE.submitAllAnswers`)

Post `{ subject: "SPLICE.submitAllAnswers" }` to the viewer's window and it
submits every answer in the document, then responds with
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
  attempts are unlimited. That is the author's limit, lowered by the
  `maxNumAttempts` flag where the flag applies (see
  `data-doenet-max-num-attempts` above).
- `numAttemptsLeft`: attempts left after this submission, or `null` when
  unlimited.

Inside a section-wide check work, the section sets the limit. An `<answer>`,
a `<pretzel>`, or a container nested in the section then reports the
section's `numAttemptsLeft`, while its `maxNumAttempts` is still its own,
which does not apply there. Only the section's own check work uses one of
those attempts. Any other submission inside it (a pretzel's own button,
auto-submit, a direct action, or a submission of a nested container) reports
the section's count unchanged.

A submission made after the attempts are used up is ignored and sends no
event.

The `object` of a `"submitted"` event from an `<answer>` or a `<pretzel>`
names it by `rootName`, the key to record its submissions under. It is the
component's name path from the document root (`ans`, `sec.ans`, `r:2.ans`),
or, for one with no name path (an unnamed answer, or one inside an unnamed
copy), its state id, such as `/~a/4` or `/6|3`. Either is the same on every
load of the same document with the same saved state. The answer response
button (`requestAnswerResponses`) asks for responses by the same
`answerId`. `componentIdx` is also sent, but is the order in which the core
made the component, which can differ between two loads, so it does not
identify it.

Version history: `0.2.0` changed `timestamp` to ISO 8601 UTC (it was
`"YYYY-MM-DD HH:MM:SS"`, UTC with no zone) and added the attempt counts
above.

### Frame resizing (`lti.frameResize`)

When the container has `data-doenet-send-resize-events="true"`, the page
posts its content height to `window.parent` after the viewer has rendered
and on every size change:

```js
{
    subject: ("lti.frameResize", height);
}
```

Hosts that embed the page in an iframe use it to size the frame. The
message is deliberately withheld until the first render completes, so a
still-booting viewer never collapses the host's iframe. (The
`@doenet/doenetml-iframe` wrapper consumes this message internally.)

## Development

Run

```bash
npm run dev
```

to start a `vite` dev server that serves the test viewer and navigate to the indicated URL. By default
`index.html` is served. You can instead navigate to `index-inline-worker.html` to view the same page but
with the inlined version of the DoenetML web worker.
