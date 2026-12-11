# Answers

An answer's responses, its type, its credit, and when submission stops.

Part of the [DoenetML principles](README.md). `ANSWERS-1.n` are Tier 1, author guarantees;
`ANSWERS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### ANSWERS-1.1: credit records the last submission; it is not a live grade
If what is correct changes after a submission, the recorded credit does not change. Only "just
submitted" turns false (**[probe]**: the credit stays 1 after the award's value changes, after a
reload, and after a reload into an edited award).

Gradebooks depend on this. ADR 0017 in the cells core instead says "credit derived … the answer
regrades". That needs a decision (D16).

Applied to `<answer type="videoWatched">` (#2539, decided): credit saved before a change to how
watching is counted (#2532) isn't re-graded on reload. The answer submits itself each time a
watched segment is recorded, so its credit catches up the next time the student watches. Since
#2575, segments are kept through late polls and fast playback. **Known violation** (#2581): an
HTML5 `<video source>` records no viewing, so its `videoWatched` answer can never give credit.

Evidence: `T/tagSpecific/answer.test.ts:5214`, `:4565`, `:4634`, `:7663`, `:7875`, `:4957`,
`:4988`.

### ANSWERS-1.2: an answer's responses are its inputs
An answer's responses are the inputs inside it, and those written `forAnswer` it.

- `forAnswer` on an input outside the answer makes it a response (#836).
- A missing entry is an empty response that equals nothing (VALUES-1.2).

### ANSWERS-2.1: with no inputs, its responses are the references inside its awards
Rules:
- With no input, every *reference* in an award is a potential response (#826).
- `<considerAsResponses>` and `referencesAreResponses` select references explicitly.
- `referencesAreResponses` holds on an award made by `copy`, and on one reached through an
  `extend` of what holds it, from load and after an update (#2529, closing #2151). An award
  can't itself be extended (D42, done by #2571). A path through a `<group>` (`$g.gp.x`, a `<point name="gp">` in a
  `<group name="g">`) and the
  math of a `<select>` are marked too; #2575 pinned it with a test (closing #2538).

Evidence: `answer.test.ts:3583-3947`, `:8892-9232`; the responses section of
`T/copying/value_references.test.ts`.

### ANSWERS-1.3: an answer's type comes from its input
An award's content is compared with the input written inside the answer, so that input's type is
the answer's type. Plain text in every award of the answer is read as that type. With no input
inside, the awards' typed content decides it, references included, and so decides the input the
answer adds. Authors write `type` only when nothing else decides it.

```xml
<answer><textInput/>hello there</answer>               <!-- a text: "hello there" earns credit -->
<answer><booleanInput/>true</answer>                   <!-- a boolean -->
<answer><award><text>hello</text></award><award credit="0.5">hi</award></answer>
                                                       <!-- a text input; "hi" is a text too -->
<text name="t">hello</text> <answer>$t</answer>        <!-- a text input, since $t is a text -->
<answer type="text">hello there</answer>               <!-- nothing else decides: type is needed -->
```

- A written `type` that disagrees with the input is an error at load.
- Award content of another type than the input (`<textInput/>` with `<math>2</math>`) can never
  earn credit: a type-mix warning at load.
- With more than one input, an award with content and no `<when>` is compared with nothing: a
  warning at load suggesting a `<when>`.
- A `forAnswer` input is reached only through a `<when>`. An answer with one, whose award has
  content and no `<when>`, adds an input of its own: a warning at load suggesting moving the input
  inside, or a `<when>`.
- `<considerAsResponses>` and `referencesAreResponses` decide what is recorded and what a
  `<when>` reads; they don't decide the type. A `<when>` reads its literal text by detection
  (D45 decision 7).

**Done by #2648** (closing #2608; `W/utils/dast/answerTypesAtLoad.ts`): each example above earns
credit. A `type` that disagrees with the input is **`doenet-e0092`**; award content of another
type is **`doenet-w0205`**; an award with content in an answer with several inputs is
**`doenet-w0206`**, and with a `forAnswer` input **`doenet-w0207`**. A bare reference to a
`<when>` is a boolean value, so `<answer>$w</answer>` adds a `<booleanInput>`.

**Fixed by #2671** (closing #2657; D67 decisions 2–5): an `<award copy>` from outside the answer
reads plain text as the answer's type; no false `w0206`/`w0207` for an indexed reference to a
composite holding a `<when>`; content of another type inside a composite gets `w0205`; `w0205` alone
where it and `w0203` would both fire; a warning names a reference's value (`$ti` gives a `text`);
`w0078` at the attribute; `type` trimmed. An `<award>` inside a composite in an answer (a group,
an option, a case, an iteration) is the answer's award (PLACEMENT-1.1). Left: `w0197` for `type` in
another case (PR 49, #2647).

**An answer's `<label>` labels its one written input** (D66 decision 2; done by #2671): with
several inputs, or an input with a label of its own, it labels none, with **`doenet-w0209`**. Left
(#2580): an input written inside a `<group>` in the answer, or with `copy`, doesn't take it, with no
warning. **Fixed by #2751:** a copied or extended answer's own `<label>` labels its input (it
took the source's). **Left** (#2754): a copy's own hidden `<label>` should leave its input
unlabeled; it falls through to the source's. **Fixed by #2658** (D70): a boolean answer no longer credits "false" for plain text
whose operand the boolean–number rule blanks (`<award>$b = 1</award>`) or that names nothing: the
logic is missing, and a missing value equals nothing. **Under D88** (December 2026) such logic is
`false` again, two-valued; a broken reference is caught at load by DIAGNOSTICS-2.7 (an error), and a blank
response still earns nothing.

### ANSWERS-1.4: `maxNumAttempts` and `disableAfterCorrect` stop submission
See INHERITANCE-1.10. Code: `effectiveMaxNumAttempts`, `invertMaxNumAttempts`, and the `maxNumAttempts` and
`numAttemptsLeft` definitions in `W/utils/answer.js`.

**The host can lower the limit** (#2498). A host page sets the flag `maxNumAttempts` without
editing the document:
- an answer allows the smaller of the author's `maxNumAttempts` and the flag. The flag only
  lowers a limit, never raises it;
- inside a `sectionWideCheckWork` container, the flag caps the container's check-work button; a
  container without `sectionWideCheckWork` keeps the author's value;
- **an exception to "the property is the attribute"** (PROPERTIES-1.1, ATTRIBUTES-1.2): `$ans.maxNumAttempts` is
  the limit that applies, so "You have $ans.maxNumAttempts attempts" stays true under a cap;
- a write to `maxNumAttempts` goes to the attribute, or to the `<number>` it references, or,
  with no attribute, to a stored value rounded to an integer. The capped value is never stored
  (INTERACTION-1.2, ATTRIBUTES-1.2, ATTRIBUTES-2.4);
- the flag raises no diagnostic. The warnings that `maxNumAttempts` is ignored (`w0070`, `w0081`)
  fire only for an attribute the author wrote (DIAGNOSTICS-2.2, DIAGNOSTICS-2.4).

Since #2496, a `"submitted"` event from an answer, a pretzel or a section-wide check work carries
`numSubmissions`, `maxNumAttempts` and `numAttemptsLeft` in its `result`. Every event's
`timestamp` is ISO 8601 UTC, and the event `version` is `0.2.0`.

### ANSWERS-1.5: a part with nothing to weigh carries no weight
**A scored section with no answers, or with only `weight="0"` answers, behaves exactly as though
it had `weight="0"`.** Its own credit is unchanged (a section with nothing to score is complete,
D66 decision 14, D86 item 3), but it adds nothing to the credit of the container around it: one with
no scored descendants at all is left out of its parent's parts, and is not one of the document's
items; one whose scored descendants weigh nothing is a part of weight 0, so a section-wide check
work whose other parts weigh nothing can still ask it. The rule composes: a container holding only
empty containers is empty itself. `<cascade>` made this common, since it then scored every step:
an activity started at 25.8% credit before any input, from its prose steps. Section-wide check work
agrees with the score (wrapping zero-weight answers in a section makes no difference). **Done by
#2801.** Breaking: a document with one answer beside an empty `<problem>` starts at 0, not 0.5.

**`weight` reports the weight a section carries** (done by #2805): 0 when it doesn't aggregate
or has nothing to weigh, as `fixed` reports the effective value; a `weight` written on a container
that doesn't aggregate does nothing, so it gets a warning (`doenet-w0254`, DIAGNOSTICS-2.8), an info
when a value decides `aggregateScores` or `sectionWideCheckWork` (DIAGNOSTICS-2.2), withdrawn when the
container comes to aggregate. An aggregating container with nothing to weigh gets no diagnostic:
its answers may not be shown yet, and a prose step of a cascade is routine. Breaking, rare:
`<answer weight="$prob.weight">` inside `prob` is now a circular reference.

**A cascade reveals its steps without changing how the document is scored** (decided December
2026; done by #2808). A `<cascade>` tracks its steps' progress (`childrenTrackProgress`) instead
of making them aggregate, so a step is scored as the same section would be outside a cascade: it
aggregates only when its author says so (`aggregateScores`, `sectionWideCheckWork`, a
`<problem>`), otherwise its answers count individually and are the document's items. When steps
are revealed, `numCompleted` and the heading bar are unchanged: a step completes when its answers'
weighted progress does, a prose step when it is shown, and a `weight="0"` answer doesn't count
toward completion (ANSWERS-1.5). A `weight` on a step that doesn't aggregate is ignored with `w0254`.
Breaking: a section holding a cascade whose steps hold different numbers of answers scores
differently; `aggregateScores` on the steps restores one part per step. D86 item 1 is dropped.

**A section's `creditAchieved` reports its credit whether or not it aggregates** (decided December
2026, on review of #2808; #2811, PR 118): the weighted credit of what it holds, as an aggregating
section's is. `weight` says whether it counts as one part of the score around it; `creditAchieved`
says how much of it is done, and agrees with its heading bar. Scoring is unchanged, since a
container that doesn't aggregate is looked through. **Known violation** until #2811: it reads `0`
(`$plain.creditAchieved` with one of two answers correct; a cascade step done).

### ANSWERS-1.6: a value compares as written: a lone value never matches a set
**Rule.** A value compares as written. A lone value never matches a set: `{x}` is a set of one,
distinct from `x`. Round, square and angle brackets around one value are only grouping, so
`(x)`, `[x]` and `⟨x⟩` are `x`. Sets compare as sets: order and repeated elements don't matter,
except under `symbolicEquality`, where each element counts as often as it is written.

**Examples.**
| Response | Award `x` | Award `{x}` |
|---|---|---|
| `x` | match | no match |
| `(x)`, `[x]`, `⟨x⟩` | match | no match |
| `{x}` | no match | match |

`{HT, TH, TH}` matches `{HT, TH}`, but not under `symbolicEquality`.

**Related.** ANSWERS-1.3, VALUES-1.2.

**Status.** Holds in every comparison of maths (an award, a `<when>`, `=` and `≠`), done by
#2817. Membership and containment (`elementof`, `subset`) still read a lone value as a set of one
(`x ∈ x`), #2830.
