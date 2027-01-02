# DoenetML principles

These documents distill the behavior of DoenetML into **principles**: short, consistent rules
that let an author predict what a construction will do. They are written to guide a ground-up
rewrite of the core (such as the cells core in Doenet/DoenetML#2281). The ~5,000-test Vitest
suite is the parity oracle for any new core, but its tests are not equally important. A test that
locks in one of these principles is critical. A test that locks in an accident of the current
implementation is not, and should not force convoluted code into a new core.

The survey behind these documents read the tests, the worker code, the Rust resolver, and the
PR descriptions of the recent `extend`/`copy` work (#2213–#2263, #2318, #2322). Uncertain
behavior was checked by running small probe documents against `main` (2026-10-24, at
`c5eaefa`). Results from those probes are marked **[probe]**. File and line citations are to
that commit. Line numbers drift, so each citation also gives the test's name.

## The documents

The principle files are the reference for reviewing a change: what a PR must keep or move
toward. Why each rule was chosen is in the issues and PRs that decided it, and in git history: the
working log the rules were folded out of was retired once every rule was stated in a principle
file (December 2026). A principle's open questions are issues, named in its Status.


| Document | What it covers |
|---|---|
| [names.md](names.md) | NAMES: how a name in a reference finds what it names, scope, and cycles. **Start here.** |
| [references.md](references.md) | REFERENCES: a bare `$x` and `extend`, and what happens when they nest |
| [copies.md](copies.md) | COPIES: `copy` and `copyWithState`, with every rule a copy shares with `extend` |
| [placement.md](placement.md) | PLACEMENT: content a tag produces appears where the tag is written; `group`, `module` |
| [lists.md](lists.md) | LISTS: `<list>` and the typed lists, what a tag gathers or repeats seen as a list, `<sort>`, `<shuffle>`, commas |
| [repeats.md](repeats.md) | REPEATS: `<repeat>` and `<repeatForSequence>` |
| [choices.md](choices.md) | CHOICES: `<conditionalContent>`, `<select>` and the other selections, variants |
| [attributes.md](attributes.md) | ATTRIBUTES: what an attribute holds, written as text, as one reference or as an expression |
| [properties.md](properties.md) | PROPERTIES: `$x.prop`, read and changed through the property |
| [values.md](values.md) | VALUES: a reference read as a value, missing values, number formatting, the math operators' values |
| [types.md](types.md) | TYPES: every value a reference reaches has one type, decided from the DoenetML |
| [inheritance.md](inheritance.md) | INHERITANCE: `fixed`, `fixLocation`, `draggable`, `disabled`, `hide`, `styleNumber`, display settings, labels |
| [interaction.md](interaction.md) | INTERACTION: inputs, dragging, inverse updates and `bindValueTo` |
| [saving.md](saving.md) | SAVING: what a reload restores, what is saved, and how saved state is keyed |
| [actions.md](actions.md) | ACTIONS: `<updateValue>`, `<callAction>` and triggers |
| [answers.md](answers.md) | ANSWERS: an answer's responses, its type, its credit, and when submission stops |
| [diagnostics.md](diagnostics.md) | DIAGNOSTICS: what errors, warnings and infos mean, what a diagnostic says, where it is reported, and when a component with no accessible name is reported |
| [editor.md](editor.md) | EDITOR: what autocomplete and context-sensitive help offer, and what the editor shows as a document is edited |
| [testing-principles.md](testing-principles.md) | how the suite is organized today, and how to tag, sweep and encode principles so they keep holding |
| [spec-files.md](spec-files.md) | writing spec files: where a statement and its cases go (a principle, a tag spec or a docs example's expectation), and how to write them |

## Tiers

Every Tier 1 and Tier 2 principle carries an id `FAMILY-t.n` (`REFERENCES-1.4`, `DIAGNOSTICS-2.5`): its
family, its tier `t`, and its number among the family's principles of that tier.

- **Tier 1: author guarantees.** These can be explained to an author in a sentence or two, and
  authors rely on them to predict behavior. Breaking one breaks documents. A new core must pass
  every Tier 1 test before it ships.
- **Tier 2: consistency invariants.** Authors would not be told these. They are what make the
  experience uniform: every graphical component treats `fixed` the same way, a reload restores
  what the reader saw, and a bare `$m` is indistinguishable from `<math extend="$m"/>`. A new core
  should hold them. A deviation needs a recorded decision.
- **Tier 3: incidental behavior.** Tests pin it, but it follows from an implementation choice, a
  special case or an accident of history. A rewrite may change it, especially when keeping it
  costs convoluted code. Each Tier 3 entry says why it is incidental.

Two more labels appear:

- **Inconsistency.** Current behavior does not follow a clean rule. Each one is a known violation
  in its principle's Status, with an issue.
- **Changed.** A decision, for example in a cells-core ADR, deliberately replaces the current
  behavior. The old tests then count as expected failures, not parity gaps.

## How a principle is written

Every principle has the same parts, in this order. Every family is in this form (December 2026):
[diagnostics.md](diagnostics.md) was the first, [types.md](types.md) the
second, [attributes.md](attributes.md) the third, [properties.md](properties.md) the fourth,
[placement.md](placement.md) the fifth, [repeats.md](repeats.md) the sixth,
[actions.md](actions.md) the seventh, [answers.md](answers.md) the eighth,
[saving.md](saving.md) the ninth, [interaction.md](interaction.md) the tenth,
[inheritance.md](inheritance.md) the eleventh, [values.md](values.md) the twelfth,
[choices.md](choices.md) the thirteenth, [lists.md](lists.md) the fourteenth,
[copies.md](copies.md) the fifteenth, [names.md](names.md) the sixteenth,
[references.md](references.md) the seventeenth and [editor.md](editor.md) the eighteenth:

````markdown
### PLACEMENT-1.1: content a tag produces appears where the tag is written

**Rule.** One short paragraph, in the words an author uses, saying what can be relied on.

**Examples.**
| Written | Result |
|---|---|
| `<math>1 + <group>2 3</group></math>` | `1 + 2 * 3` |

**Exceptions.** What the principle deliberately doesn't cover, and which principle covers it.

**Why.** Optional, a sentence or two.

**Related.** PLACEMENT-1.2, LISTS-1.1.

**Status.** Holds. Known violations: #…. Open: #….

**Cases.**

```yaml case
name: what a group holds shows in its place
doenetML: <p>a<group><text>b</text> <math>x</math></group>c</p>
expect: { shows: ab xc }
```
````

- **Id: `FAMILY-tier.n`.** The family is a word (`REFERENCES`, `DIAGNOSTICS`); the first number is the
  tier, 1 or 2; the second counts the family's principles of that tier. A new principle takes the
  next free number, wherever it sits in its document, so an id never changes unless its tier does.
  Tier 3 behavior gets no id: it is listed at the end of its document.
- **Title:** one sentence, in author words. The words the core uses for how it is built
  (composite, replacement, shadow, state variable, …) stay out, as in author-facing text.
- **Rule:** says nothing about any core, so a new core can be checked against it.
- **Examples:** exact. Each one names everything it uses, and gives the result an author sees.
  Examples are what the tests of a new core are written from: each example is a case in the
  principle's **Cases.**, run on both cores. Two rules keep them about the principle:
  - **A diagnostic is its level and the text it marks.** Its code and its message's words may be
    given, as today's, but they are not the rule: a maintainer may change them.
  - **A list is written with `<list>`** (with `type` where needed), never the typed list tags
    (`<mathList>`, `<numberList>`, …), which are being phased out, unless the example is about
    such a tag.
- **Exceptions:** each one names the principle that covers it instead.
- **Why:** the reason a reader might ask for; the history of how it was decided stays in the
  issues and PRs, not here.
- **Related:** ids only.
- **Status:** one line about the JavaScript core: holds, or the issues of its known violations;
  open questions are `needs-discussion` issues. No "done by" history, and no file and line lists
  of tests: the tests carry the id as a tag.
- **Cases:** the cases that check the principle, each a fenced `yaml case` block (see
  [Cases](#cases)), after the Status and before the next heading, in one place: the examples and
  the edge cases a new core must get right. A principle with no case yet has no **Cases.** part.

## The author model in one page (Tier 1)

If an author learns only these rules, they can predict nearly every construction. Everything
else in these documents either refines one of them or is an exception that should be
removed.

**Names**

Every name is exact: a tag, an attribute, a property, and the `name` you give a component.
`<math>` and `simplify` work; `<MATH>` and `SIMPLIFY` are errors that suggest the right name.
A keyword in an attribute's value, such as `"full"` or `"true"`, can be written in any case.
(NAMES-1.1)

1. `$x` means the nearest `x` around where it is written. `$a.b` is the `b` inside `a`, and
   `$r[2]` is the second item of `r`. If the nearest scope has two `x`s, the reference is
   ambiguous, an error. (NAMES-1.2, NAMES-1.3)

   An index selects what a tag produces (entries, iterations, picks) or the entries of a value
   (coordinates, matrix entries), never a container's children: name the child instead. Nested
   repeats take one index per level, `$r[1][2]`. (NAMES-1.3, REPEATS-1.2)

   A `<group>` shows what it holds and, when it holds one component, stands for it: a tag, a
   property or an index after the group applies to that component (`$g[2]` of a group holding a
   list is the list's second entry). A pick, a shown case and an iteration do the same. A
   `<span>`, `<p>` or `<div>` is an element of its own, so none of these reach through it.
   (NAMES-1.3, REFERENCES-1.1)
2. Names inside a copied or repeated piece are private to it. Reach them through the
   container's name: `$copy.h`, `$r[2].h`. (NAMES-1.4)

   This holds wherever the reference is written, including in an attribute on the
   copy and in a child added inside it. A reference's first name only finds components written in
   the DoenetML, and an attribute sees what a child of its component would see. (NAMES-1.5,
   NAMES-2.1)

   Names inside a `<conditionalContent>`, or a `<select>` with one pick, are visible, as a
   group's are: `$x` finds the `x` in the active case. But every case (and the `<else>`, if there
   is one) must declare `x`, with the same type, or `$x` is an error. Give the else its own `x`,
   or use different names. (CHOICES-1.5)

**References and `extend`**

3. `$x` puts x itself there, again. It shows x's current state, and interacting with it
   changes x. `<T extend="$x"/>` is the same reference, written out so that you can change it.
   (REFERENCES-1.2, REFERENCES-1.4)

   **Exception: inputs.** A bare reference to an input is the input's value, not a second
   input: `$mi` is the math the reader entered. Write `<mathInput extend="$mi"/>` to get a
   second input box tied to the first. A few other components also read as a value when
   referenced bare: an `<answer>` gives its submitted responses, an `<award>` whether it was
   awarded, and a `<choice>` whether it was submitted. These come from each class's
   `variableForImplicitProp` (REFERENCES-1.3).
4. On an `extend`:
   - an attribute you write replaces x's;
   - an attribute you don't write comes from x;
   - children you write are added after x's;
   - a different tag `T` is allowed only between related types (math, number, text and
     boolean among each other; point and vector), and gives x's value as a T; any other pair
     is an error.
   - a tag you write makes that tag: `<math extend="$x"/>` is always a math. If x can be
     something that isn't a math (cases of different types, several components), it is an error.
     Wrap it instead, `<math>$cc</math>`, or index it, `$x[1]`.
   - something that isn't there right now shows as a blank, `＿`, written bare or as a tag: an index
     past the end, `$ans.submittedResponse` before a submission. A reference that can never name
     anything, such as a typo, is an error (DIAGNOSTICS-2.7). What holds nothing acts as if nothing
     were written there: an empty list, a repeat with no iterations, an empty `<group>` or case, a
     `<conditionalContent>` with no case shown (VALUES-1.7). A blank never equals anything, so it
     never earns credit. (VALUES-1.2, VALUES-1.3)

   (REFERENCES-1.1, REFERENCES-1.5 to REFERENCES-2.2)

**`copy`**

5. `copy="$x"` behaves as if x's DoenetML were written again there: no reader state, and random
   choices of its own, so two copies of a module draw different values. `copyWithState="$x"` is
   the same, plus the reader's current state and x's random choices, for repeating a reader's
   work. (Through 0.7, `copy` meant `copyWithState`.) Either way the copy is on its own after
   that: changing x no longer changes it. References inside it stay live. Ones that pointed into
   x now point into the copy. Ones that pointed outside x keep their referent, wherever the copy
   is written (COPIES-1.6, #2397). A child you add inside a copy draws its own random values. On
   `copyWithState`, an attribute that changes what is chosen is an error: use `copy`.
   (COPIES-1.1 to COPIES-1.4)
6. A copy of a reference pastes what the reference points to. A copy of a property
   (`copy="$P.x"`) has no DoenetML to paste, so it holds the value. (COPIES-2.1, COPIES-1.5)
7. A copy is independent of what it copied, but not of what that refers to. To start
   something new from another component's current value, copy its value:
   `<number name="x" copy="$x0.value"/>`, not `copy="$x0"`. Without `.value`, a module
   attribute passed as `x0="$initial"` pastes a live `$initial`. The copy then either cannot
   be dragged, or writes back to the caller's `initial`. (COPIES-1.7)

**Values and attributes**

8. `$x.prop` is a new value. It is not the component, so it has no label, no `hide` and no
   style of its own. It is still two-way: typing into it changes x. (PROPERTIES-1.1, PROPERTIES-1.2)
   An entry of a property that holds several values is reached by an index, `$P.xs[2]` or
   `$g.vertices[2]`; the names made for each entry, `$P.x2` or `$g.vertex2`, are deprecated: the
   JavaScript core reads them with a warning, and the cells core may drop them. (PROPERTIES-1.5)
9. A reference written where a value is read (`<math>$n+1</math>`, `xMin="$n"`) acts like
   the referent's current value written there. (VALUES-1.1) Every value a reference reaches has one
   type, decided from the DoenetML; what the reader enters, and saved state, never change it.
   (TYPES-1.1) A boolean is never read as a number, nor a number or a text as a boolean:
   written where the other is wanted, it is an error, and a blank is in its place, or, in an
   attribute (`hide="1"`), the attribute is read as not written. (VALUES-1.4) Every number is a
   math, and a math whose value is a number is a number, whatever tag it came from. (VALUES-1.8)
10. An attribute is read in one of three ways:
   - plain text is parsed as the attribute's type;
   - exactly one reference *is* that reference, in both directions. An attribute of `true` or
     `false`, or of a few words, reads it by its type, so a text that says `true` is never taken for
     a boolean (ATTRIBUTES-1.4);
   - an expression is recomputed from its references.

   (ATTRIBUTES-1.1 to ATTRIBUTES-1.4)

**Grouping, repeating and choosing**

These rules are stated per tag, in terms of what the reader sees. "Composite" is an
implementation term, and authors do not need it (PLACEMENT-1.1, EDITOR-2.5; how to write about these
tags is in the docs-authoring guide, `.claude/skills/doenetml-docs-authoring/SKILL.md`).

11. What a `<repeat>`, `<select>`, `<conditionalContent>`, `<collect>` or `<group>` produces is
    shown where the tag is written, as if written there. Content it repeats, picks or gathers
    is separated by commas, as a list is. (PLACEMENT-1.1, LISTS-1.1)

    What an index, a name or a property after a tag reaches depends on what the tag is to you:
    - **one thing** (a point, a vector, a matrix, a math holding a tuple) has its own properties,
      and an index reaches an entry of its value;
    - **many things** (a list, a collect, a sort or shuffle, a repeat, a select of several): an
      index picks an item, and a name or property after the tag is the tag's own (`numItems`,
      `hide`), never an item's. Index an item to reach into it: `$r[2].P`, `$pl[1].x`. A
      one-entry list is still a list (LISTS-2.3);
    - **one shown thing** (a `<conditionalContent>`, a `<select>` that picks one) stands for what
      it shows: `$cc.x`, `$s.P`;
    - **a `<group>`** holding one component stands for it; holding several, name the one you
      mean.

    A `<sort>` or `<shuffle>` takes one type; a shuffle of groups shuffles them as units. (LISTS-1.3
    to LISTS-2.5)
12. Selections are made once, from the variant, and never made again: not when content is hidden
    and shown again, not on a reload, not to recover from a problem. The same variant gives
    the same selections. A sampler is different: it draws again when what it reads changes or
    when it is resampled. (CHOICES-1.1, CHOICES-1.6)
13. The reader can decide whether a random choice appears, but never what it chooses from: that
    comes from what you wrote, and can't read a sampler. Every choice that can appear can be made
    as written; if DoenetML can't show that, you get an error, the same in every variant.
    (CHOICES-1.2, CHOICES-2.1)

**Inherited attributes**

14. `fixed`, `fixLocation`, `disabled`, `hide`, `styleNumber`, the display settings and
    `draggable` written on a container apply to everything inside it, at every level; an item that
    writes its own value decides for itself. A reference takes what its source writes, not what the
    source gets from its container; a value written on the reference decides. Two exceptions: a
    reference also takes the `fixed` and `fixLocation` its source inherits, and `false` on the
    reference can't undo them; and nothing inside a hidden container can unhide itself.
    (INHERITANCE-1.5)
15. What each one does:

    | Attribute | Effect |
    |---|---|
    | `fixed` | the component still follows what defines it (its children and attributes), but nothing can push a change into it: not a drag, not an input bound to it, not an `<updateValue>`, and not a change passed back from something that depends on it |
    | `fixLocation` | the same as `fixed`, but only for where it is; other properties, such as its label, can still be changed |
    | `draggable="false"` | the reader cannot drag it; other changes still reach it |
    | `disabled` | an input or button takes no input and does not act |
    | `hide` | it isn't drawn, nor anything inside it; it is still computed, its values can be read, and a reader's work in it is kept |

    The word "fixed" suggests a constant value, which is not what it means.
    (INHERITANCE-1.1 to INHERITANCE-1.4, INHERITANCE-1.12)

**Interaction**

16. An input shows the value it is bound to. Typing into it changes that value if a formula
    can be run backward (`2$n+1`, `($a,$b)`). Otherwise it snaps back, and a binding that can
    never write is a warning. (INTERACTION-1.1 to INTERACTION-1.3)
17. A reader's work survives a reload, and survives content being hidden and shown again.
    (SAVING-2.1, SAVING-1.1)

**Accessibility**

18. A graph, an image, a video, a chart, an input, a `<matching>`, a `<cardSort>` or a `<parsons>`
    with no short description and no label, and not `decorative`, gets an accessibility diagnostic of
    level 1: a reader using a screen reader would meet it with no name. It is decided at load, from
    what is written: one hidden for now is reported too, a label that is a reference blank at load
    counts as none, and what the reader does adds or removes none. (DIAGNOSTICS-1.3)

## Cases

A principle's examples are written as cases, under the principle, in its **Cases.** part: documents,
the steps a reader takes, and what must hold after each, written from the principles and not from
what either core does. Both cores run every case, through one runner:
`packages/doenetml-worker-javascript/src/test/principles/cases.test.ts`
(`npx vitest run src/test/principles/` in that package). It reaches each core only through the
core-neutral `HeadlessCore` interface of `@doenet/utils`, the JavaScript core's
(`doenetml-worker-javascript/src/headless`) and the cells core's, which is run through the core
API (`doenetml-core/src/headless.ts`, ADR 0120 of the cells core): the cells worker's own
`HeadlessCore` is not run. It runs every case on each as one Vitest test, under
`Principle cases > <core> core > principles/<family>.md`, tagged with its principles, not
`internal`: a case states only public behavior. Every family but EDITOR has cases; EDITOR's
examples are tests of the editor (see [editor.md](editor.md)). The tag specs in
[`docs/tags/`](../tags/README.md) hold their cases the same way, in the same format. A docs
example's expectation, a `yaml expect` block after the example, is a case in the same format
without `doenetML` and `name`, run by the docs-example runner with the same code
(`runCase.ts`; see [spec-files.md](spec-files.md#docs-expectations)).

A case passes when every check holds. A case that a core is known to fail is listed under that
core in `expectedFailures`, with the issue or ADR that explains it and what fails. The runner
fails on a case that fails unlisted. On the JavaScript core it also fails **on a listed case that
passes**, and on a listed case that fails other than as listed, so the lists stay true. On the
cells core, whose markers move each time main is merged, those two are reported instead of
failed (`src/test/principles/markerDrift.ts`): the run ends with a summary, "unexpected passes: N" and
"drifts: M" with each case, that CI also writes to the job summary, and the cells integrator's
hourly pass clears them. One failure of a listed case still fails there: when its `fails` names only
infos that aren't there (`no info at …`), a line that no entry names and that isn't about an info. A
`fails` of the wrong form fails on both cores. The docs examples'
cells known-failure lists are treated the same. A core that
throws while the case loads it, reads it or takes a step fails the case, as a check that doesn't
hold does. Set `PRINCIPLE_CASES_REPORT` to a file path to have the runner append each case's
result, per core, to it.

### A case

A case is YAML (YAML 1.2), in a fence whose info string is `yaml case`, anywhere below its
principle's heading and above the next heading. It checks the principle whose heading is the
nearest above it (`### DIAGNOSTICS-2.2: …`), whose id is its first, so the YAML doesn't repeat
it. A case under no principle heading is an error. Under DIAGNOSTICS-2.2:

```yaml
principle: DIAGNOSTICS-2.9
name: an index from an input out of range at load is an info, which stays whatever the value is
doenetML: <list name="l">1 2 3</list><mathInput name="i" prefill="0"/><p>$l[$i]</p>
expect:
    shows: 1, 2, 3 [0] ＿
    diagnostics:
        - { level: info, marks: "$l[$i]", code: doenet-w0104 }
steps:
    - do: typeMath
      name: i
      value: "2"
      expect: { shows: "1, 2, 3 [2] 2" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "the info goes once the index names an entry"
        fails:
            - 'after step 1 (typeMath): no info at "$l[$i]"'
```

(The fence above is `yaml`, not `yaml case`, so the runner doesn't read it.)

- `principle` (optional): the ids of the other principles the case checks, one or a list, when
  one document is the example of several. The JavaScript runner tags the test with them all,
  the heading's first.
- `name`: what the case shows, in a few words.
- `doenetML`: the document, as the principle writes it. A document of more than one line is
  written as a block, `doenetML: |`, indented; its trailing line break changes nothing a case
  checks.
- `variants` (optional): run the whole case once per variant index listed, as a principle that
  says "in every variant" asks. Each core is created with it as `variantIndex`. Without it, each
  core loads its default variant.
- `flags` (optional): the host's flags, as a viewer takes them, each a number (`.inf` and `-.inf`
  for the infinities), a text, a boolean or `null`: `flags: { maxNumAttempts: 2 }`. Each core is
  created with them, at the load and at every `reload` and `load` step. Without it, each core has
  the viewer's defaults. A docs expectation has none: an example is shown with the flags as they
  are.
- `styleOverrides` (optional): a reader's style overrides, as a host gives them to the viewer: a
  palette, by name, the whole document is drawn in (`palette: grayscale`), and values for a style
  number, each a number, a text or a boolean (`styles: { 1: { markerColor: purple } }`):
  `styleOverrides: { palette: grayscale, styles: { 1: { markerColor: purple } } }`. They are the
  host's, not the document's: each core is created with them at the load and at every `reload`
  and `load` step, as they are then (a `setStyleOverrides` step changes them). A core that doesn't
  take them fails the case at the load (`does not load: Error: the cells core takes no reader's
  style overrides`). A docs expectation has none: an example is shown as an author sees it.
- `locale` (optional): the host's language, a language tag, as a page gives it to the viewer:
  `locale: es`. Each core is created with it at the load and at every `reload` and `load` step, with
  the translations the viewer loads for it. Without it the host's language is English. A `lang` the
  document writes comes before it, and its translations are loaded without a `locale`. A docs
  expectation has none.
- `expect`: what must hold after the load.
- `steps` (optional): what the reader does next, each followed by its own `expect`.
- `expectedFailures` (optional): `{ js: { ref, reason, fails }, cells: { ref, reason, fails } }`,
  a core's known failure of the case: `ref` the issue (`#2825`), ADR (`ADR 0021`) or document
  section that explains it, `reason` one line on how it fails, and `fails` what fails (below). `node scripts/cells-markers.mjs` counts the
  `cells` markers by kind (to do, or an accepted divergence that cites an ADR or a decision) and
  by cause; a nightly workflow ("Cells markers") records the count and its change each day.

Quote what YAML would read as something other than text: `shows: [graph]` is a YAML list and
`shows: true` a boolean, so write `shows: "[graph]"`; and quote a value with `: ` or ` #` in it.
The runner refuses a `shows` that isn't text, and any key it doesn't know.

A case that checks that a change was refused (a drag that leaves a fixed point where it is, a
typed value that snaps back, a click that does nothing) also changes something movable in the same
document, in a step of its own, of the same kind where it can be (a point dragged, a value typed,
a button clicked), and checks that it changed: a **control**. Without it, the case would pass just
as well if the refused step were never sent. A case whose other steps already change something
has its control; one added for no other reason is named `free`.

#### What fails: `fails`

An expected failure names what fails, so a listed case still guards every check it doesn't name.
`fails` is a list of text, each a piece of a failure line as the runner reports it (`runCase.ts`):
the moment (`after the load`, `after step 2 (drag)`, with ` (variant 3)` in a case of several
variants), then the check:

| The check | Its failure line starts |
|---|---|
| `shows` | `after the load: shows` |
| `showsOf` | `after the load: p shows`, or `after the load: showsOf p:` when nothing is drawn for it |
| `renders` | `after the load: renders P: movable`, the field after the name (`style.markerColor`); in a tabular, its path (`renders t: rows[2].cells[1].hAlign`), or `renders t: rows:` for a list's length |
| `numVariants`, `variantNames`, `variant` | `after the load: the document has 3 variants`, `after the load: the variants are named`, `after the load: variant 2 is loaded` |
| a reference | `after step 1 (drag): $P.x is` (`$P.x at $sec is` for one written elsewhere) |
| a diagnostic missing | `after the load: no warning at "<point name=\"P\">[5,6]</point>"`, its marks as JSON |
| a diagnostic not expected | `after the load: unexpected error cells-bad-math at "<point name=\"P\">1</point>"` |
| a core that throws | `after step 1 (click): Error: …`, or `does not load: …` |

An entry names a failure line that contains it, unless it ends there mid-name, where the line goes
on with a letter, digit, `_` or `-`, or with `.` and one of them, or `[`: `after the load: shows`
names `after the load: shows "…"` but not `after the load: showsOf p: …`;
`renders P: style.markerColor` names neither `renders P2: …`, `renders P-2: …` nor
`renders P: style.markerColorDarkMode …`; and `renders g` doesn't name `renders g.P: …`, nor `$P`
`$P.x is`. An entry ending in an index ends mid-path where the line goes on with `.` and a letter,
digit or `_`, or with `[`: `renders t: rows[1]` doesn't name `renders t: rows[1].cells[2].hAlign …`.
The test of a listed case fails when no entry of `fails` names a failure line (a check that passed
and now fails, or a new reason to fail: the message prints those lines), and when an entry names no
failure line (fixed: remove the entry, or the whole expected failure when nothing fails; or, when a
line no other entry names contains it but goes on with a name or path there, cut too short: the
message says which). Keep each entry short, but name the moment, the check and the component, so
that another failure of the same kind doesn't match it: `after the load: renders P: movable`, not
`renders`. A diagnostic that is missing, or not expected, at every moment may leave the moment out,
as one diagnostic is the same at each: `no info at "$l[$i]"`. A diagnostic's marks may be cut short
once they name the tag, at the end of a name or path or after a character that isn't a letter or
digit (`at "<point name=\"P\" x=\"3\"`, not `at "<point na`; `at "$cc.numItems`, not `at "$cc`).
Write `fails` from the report:
`PRINCIPLE_CASES_REPORT=/tmp/cases.txt npx vitest run src/test/principles/cases.test.ts` in
`packages/doenetml-worker-javascript` lists each case's failure lines under it. An entry with `"` in
it, as a diagnostic's marks have, is written in single quotes, where a backslash is only itself. The
runner refuses an expected failure with no `fails`, or one that isn't a list of non-empty text.

### A name for what a graph draws

A step's or a check's `name` is a path from the document's root: `P`, `sec.g`, `r[2].m`. What has no name is
reached through the graph that draws it, by the kind it is drawn as and its place among those: `g/point[2]` is the
second point drawn in the graph `g` (`drawnPaths.ts`). It serves an entry of a list, a `<collect>` or a `<sort>`, a point a
button adds, and what a bare reference draws. In `renders`, write it in quotes: `"g/point[2]": { coords: [3, 4] }`.

- **What is counted** is each element the graph is sent to draw, with a name or not, in document order, as `shows`
  lists them (a `layer` changes nothing). What is in a `<group>`, a repeat, a chosen case, a list or a `<stickyGroup>` is
  counted one by one, the group itself not. What is hidden isn't
  counted, nor is an error box, nor what a drawn component has of its own: a polygon's vertices and their
  handles, a point's label, the graph's axes and its description. A blank entry of a list of points is counted, on both
  cores, though no mark is drawn; a reference in a graph that names nothing now (`$cc.P`, its case not chosen) is counted by the
  cells core only, so name nothing after one in the same graph.
- **A kind** is as `shows` lists it, not always the tag written: an `<endpoint>` and an `<equilibriumPoint>` are each a
  `point`, a `<function>` a `curve`, a `<triangle>` a `triangle` ([`shows`](#shows)). Use only a kind both cores agree on: a
  `<boolean>` written in a graph, for one, is a `text` on the JavaScript core and a `boolean` on the cells core.
- **The graph** is named by a path of its own (`r[2].g/point[1]`), and must be drawn. What a graph in a graph draws is
  counted by the inner graph's name.
- **A place past the last** fails the check or the step, and says how many there are: `"g" draws 2 of kind point (it draws
  point, polygon, point, text)`.
- **An entry of a list** (a `<list>`, a `<pointList>`, a `<collect>` or a `<sort>`) is read and acted on so on both cores. By a
  path (`l[2]`), only the cells core finds one (#3316).

Use it only for what can't be named: a point that extends one of an object's points or
vertices, with a name, is dragged as the object's own is.

### Steps

| `do` | With | What a reader does |
|---|---|---|
| `typeMath` | `name`, `value` (text), `box` (optional) | types `value` into the math input `name` and enters it; with `box`, into that box of the matrix input or the fraction input `name`, whose boxes have no names: `[row, column]`, from 1, or `numerator` or `denominator` (the step fails for a box that isn't drawn, and on such an input without `box`) |
| `editMath` | `name`, `value` (text), `box` (optional) | types `value` into the math input `name`, or its `box`, as `typeMath` does, and doesn't enter it: no Enter, and the input keeps focus |
| `typeText` | `name`, `value` (text), `beside` (optional) | types `value` into the text input `name` and enters it; with `beside`, into the box of the pretzel `name` beside the statement that shows `beside` (`beside: What is 1+1?`), read as a `shows` is, as the boxes have no names and the order of the problems is drawn at random (the step fails where no box, or more than one, is beside such a statement) |
| `editText` | `name`, `value` (text) | types `value` into the text input `name` and doesn't enter it: no Enter, and the input keeps focus |
| `setBoolean` | `name`, `value` (`true`, `false`) | checks or unchecks the boolean input `name` |
| `slide` | `name`, `to` | moves the handle of the slider `name` to `to`, a number (or the text, in a slider of texts), and lets go; the slider goes to the nearest value it takes, and takes no text it doesn't hold |
| `choose` | `name`, and `text` or `index` | chooses in the choice input `name`: the choice drawn with the text `text`, or drawn at the place `index`, from 1, in the order shown; with `selectMultiple`, a list of them, which is then every choice selected (`text: [cat, dog]`; `text: []` unchecks them all) |
| `click` | `name` | clicks the button `name` (an `<updateValue>`, `<callAction>` or `<triggerSet>`), or the point, polygon (a `<triangle>`, a `<rectangle>`, a `<regularPolygon>`), line segment, polyline, line or circle `name`; a text, number, label or image drawn as one to click (`clickable`: the step fails for one drawn plain, unless a check has failed before it); or an `<equilibriumPoint>`, an `<equilibriumLine>` or an `<equilibriumCurve>`, which it switches between stable and not while it is `switchable`, the core refusing the switch otherwise (a click on a curve sets nothing else off: the step sends the switch alone) |
| `focus` | `name` | focuses an object drawn in a graph, by pressing on it or with the keyboard: any object `click` takes but a button, for which the step fails; a text, number, label or image whether or not it is drawn as one to click (the step fails for one that isn't drawn in a graph, unless a check has failed before it). It sends the focus alone: like a `click` or a `drag`, it enters no edit an input holds. A reader's click is a press, which focuses the object, and a release, which clicks it: a case that wants both writes a `focus` and a `click` |
| `submit` | `name` | clicks the check-work button of the answer `name` (or of a `<pretzel>`, `<matching>` or `<cardSort>`, graded as one), or of the container `name` with section-wide check work, which submits every answer in it |
| `drag` | `name`, `to`, `part` (optional), `path` (optional) | drags the object `name` and lets go: a point to `to`, `[x, y]`, and with `path`, `[[x1, y1], [x2, y2], …]`, in one drag that passes through those places on the way, from press to release (the moves each core's renderer sends while the pointer moves, transient on the JavaScript core; the step fails for a `path` on anything but a point; without `path`, each drag step is a drag of its own, sending only its end); a vector by its `part`, `head` (the default) or `tail` to `to`, `[x, y]`, or `whole`, by the arrow, until its tail and head are `to`, `[[x1, y1], [x2, y2]]` (the arrow moves rigidly: `to` must keep the displacement the vector is drawn with, or the step fails, unless a check has failed before it); a circle by its center to `to`, `[x, y]` (the points it passes through move with it, the whole circle as its center); a whole line or segment until its two points are `to`, `[[x1, y1], [x2, y2]]`; a whole ray until its endpoint and the point it goes through are `to`, the same way (no renderer drags either alone); a whole polygon (a `<triangle>`, a `<rectangle>`, a `<regularPolygon>`) or `<polyline>` until its vertices are `to`, every one (a whole line, segment, ray, polygon or polyline moves rigidly too: `to` must move each point drawn as it moves the first, or the step fails, unless a check has failed before it); with `part` a number, from 1, one vertex of a polygon or a polyline, or one endpoint of a segment, alone, to `to`, `[x, y]` (`part: 2`, the second; the step fails for a vertex past the last one drawn, unless a check has failed before it); a curve through points, which has no drag of the whole, by a `part`: a number, from 1, a point it goes through, to `to`, `[x, y]`, or a pair, `[2, 1]`, a control of that point, on the side of the previous point (1) or of the next (2), as `$c.controlVectors[2][1]`, until its control vector, from its point to its handle, is `to`, `[x, y]` (the step fails for a curve that isn't through points, a point past the last one, or a control drawn with no handle, unless a check has failed before it: see `handles` below); a cobweb by its last vertex, the one drawn with a handle, `part` its number, to `to`, `[x, y]` (the step fails for another vertex, unless a check has failed before it); an `<equilibriumPoint>` as a point and an `<equilibriumLine>` as a line (an `<equilibriumCurve>` isn't dragged by a step yet: the cells core's headless adapter passes no drag of one); what a graph places at an anchor (a text, a math, an `<m>` or another display math, a number, a label, an input, a button, an image) by its anchor to `to` |
| `addRow`, `removeRow`, `addColumn`, `removeColumn` | `name` | presses that one of the matrix input `name`'s size controls, `r+`, `r-`, `c+` or `c-` (the step fails where a reader can't press it: an input hidden or in a graph, drawn with none, disabled, or with no more than one row, or column, to remove) |
| `typeCell` | `name`, `cell`, `value` (text) | types `value` into the cell at `cell`, an address (`B3`, column letters then a row from 1), of the spreadsheet `name`, and leaves the cell: a cell a `<cell>` is written at or a place none fills; `value: ""` clears it. It edits one cell, as a reader typing does (not a paste over a range). The step fails, unless a check has failed before it, on what isn't a spreadsheet's grid drawn now, and on a cell outside the grid or in a hidden row or column, which no reader can reach. An edit the core refuses (a fixed cell or spreadsheet) leaves the cell as it was; the step itself doesn't fail, so the case checks what is drawn after it |
| `navigate` | `name`, `to` | pans or zooms the graph `name` until its bounds are `to`, `[xMin, xMax, yMin, yMax]`, four finite numbers |
| `open`, `close` | `name` | clicks the heading of the solution, hint or collapsible division `name` to open it, or to close it |
| `turnPage` | `name`, `to` (a page's number, from 1) | presses the button that leads to page `to`, among the controls of the `<paginator>` `name`. The step doesn't check that the controls have such a button: they lead one page back or forward |
| `wait` | `ms` (a number above 0) | waits `ms` milliseconds: each running animation (`<animateFromSequence>`) takes the steps due in that time, in the order they are due; steps due at the same time run in an order that differs between the cores. The time is the core's own clock, not the test's: it passes only in a `wait`, so between waits an animation stands still however long the case takes |
| `setStyleOverrides` | `styleOverrides` (as the case's, or `null`) | the host gives the document a reader's new style overrides, or clears them with `null`, as a reader who picks other colors; they stay the host's from then on, at a later `reload` or `load` too |
| `reload` | | the document is saved, and loaded again from what was saved |
| `load` | `doenetML`, `variant` (both optional) | the document is loaded again with nothing saved: as the case writes it, or as `doenetML`, an edit the author made; in the same variant, or in variant `variant`. Later steps read that DoenetML. A `«name»` bound before keeps its value, so a load in another variant can say what stays the same, or, with `«≠name»`, what changes |

A typed value goes to both cores as the LaTeX the editor sends, read with the input's options, so
function names (`\log`), `\pi` and set braces are typed alike on both; an entry that can't be
read is a blank on both, not the box's earlier value. Cases written before this held may still
write functions in the award, not in what is typed, or give sets as a `prefill` or with an
`<updateValue>`; either is still correct.

A name is resolved from the document's root, as `$name` would be (`resolvePath`). A `typeMath`,
`editMath`, `typeText`, `editText`, `setBoolean` or `choose` whose `name` is an `<answer>` acts on the
answer's own input: the one input among its children and theirs (`getChildren`), which is the input
the answer adds, with no name, or the one written in it. The step fails when the answer has no
input, or more than one. Each step is
the action a core's own renderer sends for it (`dispatchAction`): for `typeMath`, `updateRawValue`
with the LaTeX and then `updateValue` on both; for `editMath`, `updateRawValue` with the LaTeX alone on both (a keystroke in the
editor); for `typeText`, `updateImmediateValue` with the text and then `updateValue` on
both; for `editText`, `updateImmediateValue` with the text alone on both; for `setBoolean`,
`updateBoolean` on both; for `choose`, `updateSelectedIndices` on both, with the places of
every choice selected now, as shown, which the step reads from what the input draws (its
`choiceTexts`, in the order shown, which `shuffleOrder` changes), a choice's text matched with the
spaces around it ignored: a list of checkboxes sends them in increasing order, an inline dropdown in
the order picked, which is the order the step lists them in. A `choose` fails, as a reader couldn't
make the choice, for a place past the choices, a text no choice shows, or one that several show
(choose those by `index`), a choice named twice, a hidden choice, a choice input drawn with no
choices, or more or fewer than one choice in an input without `selectMultiple`. A disabled choice is
sent, and so is the selection the input already has: a reader's renderer sends neither, but the
core API can, and the core, not the step, refuses the one and finds no change in the other, as a
disabled input refuses what is typed into it and an entry the same as the value isn't a change; for
`slide`, `changeValue` with the `value` slid to, on both (a value between the slider's own, or outside
its range, too, which a renderer rounds first but the core API can be sent); for `click`, the button's own action on both (`updateValue`,
`callAction`, `triggerActions`), or an object's click naming the object clicked (`componentIdx`), as
the JavaScript renderers send it, on both: a point's `pointClicked`, a polygon's (and a triangle's, a
rectangle's and a regular polygon's) `polygonClicked`, a segment's `lineSegmentClicked`, a
polyline's `polylineClicked`, a line's `lineClicked` and a circle's `circleClicked` (the cells
prototype's renderers send the same names); for `focus`, on both, the action the JavaScript renderers send, naming the object
focused as a click does: a point's `pointFocused`, and `polygonFocused`, `lineSegmentFocused`, `polylineFocused`, `lineFocused`, `circleFocused`,
`textFocused`, `numberFocused`, `labelFocused` and `imageFocused` for what `click` sends the `…Clicked` of; an equilibrium object's is that of its point, line or curve (`curveFocused`), and switches nothing (the core API's adapter
translates none yet, so a focus step throws on the cells core, #5903); for `submit`, `submitAnswer` on
both for an answer, a pretzel, a matching or a card sort (and for a component a core refused, an error box), and
`submitAllAnswers` for any other component, a container's check-work button; for `drag`, a point's `movePoint` (the cells core's `move`) with `x` and `y`, and on both
`moveVector` with `headcoords` (a head), `tailcoords` (a tail) or both (a whole vector), `moveCircle` with `center` (the JavaScript renderer sends the radius and the angles of the points the circle passes through as they were when the drag began too, which the core reads from its state when they aren't sent, and finds the same there; the cells prototype's renderer sends the center alone), `moveLine` or `moveLineSegment` with
`point1coords` and `point2coords` (one of them alone for one endpoint), `moveRay` with `endpointcoords` and `throughcoords`, `movePolygon` (a polygon, a triangle, a rectangle, a regular polygon) or `movePolyline` with `pointCoords`, every vertex, or for one vertex that vertex alone keyed by its index from 0 with `sourceDetails: { vertex }`, as a renderer sends at the
end of a drag, for a curve through points `moveThroughPoint` with `throughPointInd`, from 0, and `throughPoint`, or `moveControlVector` with `controlVectorInds`, `[point, side]` from 0, and `controlVector`, and for what is placed at an anchor, `moveText`, `moveMath`, `moveNumber`, `moveLabel`, `moveInput`, `moveButton` or `moveImage` with `x` and `y`; for `typeCell`, the spreadsheet's `onChange` with `changes: [[row, column, previous,
value]]`, row and column from 0, `previous` sent as `null` (the core doesn't read it) and `value`
`null` for a cleared cell, as the JavaScript viewer's grid sends it when a reader leaves an edited
cell; for `navigate`, the graph's `changeAxisLimits` (the cells core's
`changeBoundingBox`) with `xMin`, `xMax`, `yMin` and `yMax`, as a renderer sends when a pan or a
zoom changes the bounds; for `open` and `close`, `revealSolution`/`closeSolution` on a solution,
`revealSection`/`closeSection` on a division, and on a hint `revealHint`/`closeHint` (the cells
core's `toggle` with `open`); for `turnPage`, `setPage` with `number` on the paginator, on both. A drag or a navigation the core refuses (a fixed point, a graph with
`fixAxes` or `fixed`) leaves what it moves where it was; the step itself doesn't fail, so the case
checks what is drawn after it. On the cells core, the core API's `HeadlessCore` turns each action into the
request or the call it means. `wait` is no action: it is `advanceTime`, which each core's
`HeadlessCore` has for its own clock (on the cells core, the core API's `setTime`). After a `reload` partway through
an animation's interval, the JavaScript core waits a whole interval, as in a browser, and the cells
core what was left of it, so a case that waits again reloads just after a step.
`setStyleOverrides` is no action of a component either: it is the `HeadlessCore`'s
`setStyleOverrides`, which the JavaScript core's runs as the document-level action the viewer sends
when its host's overrides change, and the cells core's as its document's.
`reload` is `serializeState`, then a new core created with that as its `savedState`; `load` is a
new core created with no `savedState`. Each core is created with the case's `flags` and `locale`,
and with the reader's style overrides the host gives then.

### Checks

An `expect` has any of:

- `shows`: what the rendered document shows, in the form below. Left out, it isn't checked.
- `diagnostics`: every diagnostic the document reports now, in any order. Each is
  `{ level, marks }`, with `quotes` where the case checks DIAGNOSTICS-2.3:
    - `level`: `error`, `warning` or `info`.
    - `marks`: the exact source text the diagnostic is attached to: a reference (`$l[$i]`), an
      attribute (`foo="1"`), or a whole tag, its content included.
    - `quotes` (optional): text the message must contain, only what DIAGNOSTICS-2.3 asks for: the
      reference as the author wrote it (`$l[0]`, `$$f(2)`) and the author's tag or attribute
      (`<repeat>`). A message's other wording is not checked.
    - `code` (optional): today's code for the situation, a note for readers. **No runner compares
      it**: which code a situation gets, and a message's wording, can change without failing a
      case.

  Any other key is refused as not well formed.

  Left out after the load, or empty, the document must report none. **A step leaves them out:** every
  diagnostic is there at load and stays (DIAGNOSTICS-1.1, DIAGNOSTICS-2.9), so a step that writes
  none is checked for the ones its document was loaded with, and one that writes others than those
  is refused as not well formed. A `load` step is a load of its own: one with a `doenetML` is checked
  for the diagnostics it writes, none if it writes none; one without is checked for the case's,
  unless it writes its own. Accessibility diagnostics (`doenet-a…`) are
  left out on both sides: `accessibility` checks them. A diagnostic's `marks` is the source text
  between the offsets of the `position` the core reports with it (`getDiagnostics`).

- `accessibility`: every accessibility diagnostic (`doenet-a…`) the document reports now, in any
  order, checked **only where a case writes it**, so a case that doesn't is not checked for them
  (a graph or an input with no name is common in a case about something else). Written, even as
  `[]`, it must list every one. Each is `{ level, marks }`:
    - `level`: the level the cores give it, `1` (a component a reader would meet with no name,
      DIAGNOSTICS-1.3) or `2` (an advisory: math in a short description, `shortDescription.math`).
    - `marks`: the exact source text it is attached to, as for `diagnostics`: the opening tag's name
      (`<graph`, `<textInput`, `<answer`) or `<shortDescription`.
    - `code` (optional): today's code, a note for readers; no runner compares it.

  A failure reads `no accessibility level 1 at "<graph"` or `unexpected accessibility level 1
  doenet-a0001 at "<graph": …`. Those a reference check's `<setup>` causes are left out.

- `numVariants`, `variantNames`, `variant`: the document's variants, as the core tells a host.
  `numVariants` is how many it has; `variantNames` all their names, in order (`[cat, dog, c]`);
  `variant` the one loaded, by number from 1 (`variant: 2`) or by name (`variant: dog`). The one
  loaded may not be the number asked for: a case's `variants: [5]` of a document with three
  variants loads its second. **Only what is written is compared.**

- `showsOf`: what single drawn components show, each `{ name, shows }`: `name` the
  component, a path from the root as a step's name is (`p`, `sec.p`, `r[2].m`); `shows` what that
  component's part of the document shows, in the form below. A component the document draws no
  element for (in a `<setup>`, hidden, inside something hidden, or drawing only its children, as
  a `<group>` does) fails the check. A component inside a graph is read from what its element is
  sent with, which the cores don't send alike: check its value, or what it `renders`, instead.

- `renders`: what components render, by name: what a graph draws, the graph itself, and,
  outside a graph, how an answer, an input or a container shows a submission's correctness, how
  an input is presented, what a division, a solution and a hint draw around their content, and
  what a tabular and a table draw (below). Each name, a path from the root as a step's name is,
  maps to the fields of its description that the case checks. **Only the fields written are
  compared**; the others aren't checked, so a case names what it is about:

  ```yaml
  renders:
      P: { coords: [1, 2], label: A, movable: false }
      Q:
          labelPosition: lowerleft
          style: { markerColor: "#D4042D", markerStyle: square }
  ```

  The description is the same for every core, made by one function (`graphics.ts`, beside the
  runner) from the props the core sends the component's element in its flat DAST: what a reader
  sees, not how a core spells it. A `<point>`'s fields, which an `<endpoint>` and an
  `<equilibriumPoint>` have too (they are drawn as points):
    - `kind`: `point`.
    - `coords`: its coordinates, numbers (`null` for one that isn't a number), each compared to
      within 1e-9 (1e-9 of its size, for a number larger than 1), as every number is.
    - `label`: its label as typeset, math in `\(…\)` (`'\(\alpha^2\)'`), `""` when it has
      none; `labelHasLatex`: whether it has math.
    - `labelPosition`: where the label is drawn, in lowercase (`upperright`, the default,
      `lowerleft`, `top`, …).
    - `movable`: whether a reader can drag it: not when `draggable="false"`, `fixLocation` or
      `fixed` holds it.
    - `style`: its style as resolved, not its `styleNumber`: `markerColor` and
      `markerColorDarkMode` (the light and dark themes), `markerStyle` (`circle`, `square`, …;
      `triangleup`, which a core sends for `triangleUp`, the same shape as `triangle`, is
      `triangle`),
      `markerSize` (as written, before a renderer scales it by shape), `filled` (whether the
      marker is drawn filled: not when `markerFilled="false"` or it is open, nor for a `cross` or
      a `plus`), `markerOpacity`, and, when it has a label, `labelColor` and
      `labelColorDarkMode`, the label's text color. A color is compared without case.

  A `<vector>`'s fields:
    - `kind`: `vector`.
    - `tail` and `head`: the coordinates of its ends, numbers, as a point's `coords` are.
    - `label`, `labelHasLatex`: as a point's.
    - `labelPosition`: where the label is drawn along the arrow, in lowercase (`center`, the
      default, `upperright`, `upperleft`, `lowerright`, `lowerleft`, `top`, `bottom`, `left`,
      `right`).
    - `movable`: whether a reader can drag the whole vector, by the arrow: not when
      `draggable="false"`, `fixLocation` or `fixed` holds it. `headMovable` and `tailMovable`:
      whether a reader can drag the head or the tail alone: not when `headDraggable="false"`
      (`tailDraggable="false"`), `fixLocation` or `fixed` holds it.
    - `style`: its line's style as resolved: `lineColor` and `lineColorDarkMode`, `lineWidth`,
      `lineStyle` (`solid`, `dashed` or `dotted`; any other is drawn `solid`), `lineOpacity`, and,
      when it has a label, `labelColor` and `labelColorDarkMode`, the label's text color (the
      line's color with `applyStyleToLabel`).

  A line, a line segment, a ray, a circle, a polygon and a polyline each have `kind`, `label`,
  `labelHasLatex` and `movable` (whether a reader can drag it whole: not when `draggable="false"`,
  `fixLocation` or `fixed` holds it), and a `style`: its line's, as a vector's (`lineColor`,
  `lineColorDarkMode`, `lineWidth`, `lineStyle`, `lineOpacity`, and `labelColor` and
  `labelColorDarkMode` when it has a label), and, for a circle or a polygon that is filled, its
  fill's (`fillColor`, `fillColorDarkMode`, `fillOpacity`; a fill named for one that isn't filled
  fails the check, saying so). Then each its own fields:
    - A `<line>`'s, `kind: line`: `points`, the two points it is drawn through, as the core
      sends them (a list of points, each a list of numbers); `labelPosition` along it, `center` by
      default. A line written as an equation is drawn through points a core picks: check its
      `equation`, not its `points`.
    - A `<lineSegment>`'s, `kind: lineSegment`: `endpoints`; `labelPosition`, as a line's;
      `endpointsMovable`, whether a reader can drag an end alone: not when
      `endpointsDraggable="false"`, `fixLocation` or `fixed` holds it.
    - A `<ray>`'s, `kind: ray`: `endpoint`, and `through`, a point it passes through beyond its
      endpoint (its endpoint plus its `direction`, when it is written so); `labelPosition`, as a
      line's.
    - A `<circle>`'s, `kind: circle`: `center`, `radius` (a number, `null` for one that isn't), and
      `filled`. It has no `labelPosition`: its renderer reads none.
    - A `<polygon>`'s, and a `<triangle>`'s, a `<rectangle>`'s and a `<regularPolygon>`'s (each
      its own `kind`, drawn by the polygon's renderer): `vertices`, `filled`, and
      `verticesMovable`, one entry per vertex, whether a reader can drag that vertex alone (it is
      drawn with a handle): none when `verticesDraggable="false"`, `fixLocation` or `fixed` holds
      it. Only the first vertex of a regular polygon offers one, and of a polygon with
      `rigid` or `preserveSimilarity` (polygon.rigid): each core sends it alone
      (`vertexIndicesDraggable`). No `labelPosition`.
    - A `<polyline>`'s, `kind: polyline`: `vertices` and `verticesMovable`, as a polygon's. No
      fill and no `labelPosition`.
    - An `<angle>`'s, `kind: angle`, which has no `movable`, as a reader never drags one: `vertex`;
      `arc`, the directions of its two sides, `[from, to]`, in degrees counterclockwise from the
      positive x-axis, from 0 up to 360, its arc drawn counterclockwise from the first to the second
      (so `[270, 0]` and `[0, 270]` are different angles), or `null` when it isn't drawn, a side
      having no direction (a point or a measure that isn't a number); `radius`, its arc's (a number,
      `null` for one that isn't; the renderer draws no arc for one that isn't more than 0); and
      `square`, whether it is drawn with the square of a right angle in place of the arc. Its `style`
      has its line's colors, its fill's and its label's (`lineColor`, `lineColorDarkMode`,
      `fillColor`, `fillColorDarkMode`, `fillOpacity`, `labelColor`, `labelColorDarkMode`). No
      `labelPosition`.
  - A `<function>`'s, `kind: curve`, drawn as the curve of its values: `label`, `labelHasLatex`,
    `labelPosition` (`upperright` by default) and `style` (its line's, as a line's), with no
    `movable`; `extent`, `[a, b]`, the `x` range it is drawn over, its domain within the graph,
    `null` for an end at or past the graph's edge (so `[null, null]` with no domain, whatever the
    graph's bounds), and `null` itself when it is drawn over no `x` range within the graph (its
    domain empty, or past an edge of the graph); and `passesThrough`, points `[x, y]` it is drawn through, compared to within
    1e-2 (1e-2 of `y`'s size, for a `y` larger than 1), `y` `null` where it isn't drawn at `x`.
    A `<curve>`'s are the same. One that isn't the graph of a function of `x` (a curve through
    points, a parametrized one, a function's with `flipFunction`) has no `extent` a case can check,
    and its `passesThrough` says that it comes within the tolerance of each point, measured in any
    direction (1e-2 of the larger of `x` and `y`, past 1), or with `null` that it is nowhere at `x`.
    A curve through points has `handles` too, one entry per point, for which of its two controls a
    reader has a handle to drag: `previous` (the one on the side of the previous point), `next`,
    `both` or `none`; every one is `none` on a curve a reader can't drag. That the JavaScript
    renderer shows them only once the curve or the point is pressed, unless `alwaysVisible`, isn't
    in the description.
    The JavaScript core draws a function through a curve of its own, with its formula; the cells
    core sends 200 points along it, read between them on a line. On the JavaScript core,
    a function's curve is the element its flat DAST records as adapted from the function
    (`adapted_from`).

  A circle's and a polygon's `filled` is a field of its own, not of its `style` as a point's
  `filled` is: it says whether the shape is filled, which is written on it, not how a marker is
  drawn. A shape is described even where the JavaScript renderer draws nothing (a circle whose
  radius isn't more than 0, a polygon with fewer than two vertices, a line in three dimensions):
  a case about such a shape checks its values, not what it `renders`.

  Each point in a shape's fields (a line's `points`, a segment's `endpoints`, a ray's `endpoint` and
  `through`, a polygon's or a polyline's `vertices`, an angle's `vertex`) is a list of numbers, as a point's `coords`:
  a coordinate that is blank or isn't a number is `null`, and the others are kept, so a vertex
  `($mi,7)` with `mi` empty is `[null, 7]`.

  A `<legend>`'s fields, `kind: legend`:
    - `position`: the corner it is drawn in, in lowercase: `upperright` (the default),
      `upperleft`, `lowerright` or `lowerleft`.
    - `boxed`: whether it is drawn in an opaque box.
    - `entries`: one per label drawn, in order (a label that found no object to stand for isn't
      drawn), each `{ swatch, label, labelHasLatex, style }`: `swatch`, the kind of its swatch
      (`line`, `marker` or `rectangle`); `label` and `labelHasLatex`, as a point's; and `style`,
      the swatch's style: for a `line`, `lineColor`, `lineColorDarkMode`, `lineWidth`,
      `lineStyle` (`solid`, `dashed` or `dotted`) and `lineOpacity`; for a `marker`,
      `markerStyle` (`triangle` where a core sends `triangleup`, the same shape, as for a point),
      `markerColor`, `markerColorDarkMode` and
      `markerSize`; for a `rectangle`, a line's, `filled`, and, when it is filled, `fillColor`,
      `fillColorDarkMode` and `fillOpacity`. `entries` is compared as a list: first how many
      are drawn, then each entry by the fields the case writes for it, so a case says which
      object a label went to by its swatch and color:

      ```yaml
      renders:
          lg:
              entries:
                  - { swatch: line, label: first }
                  - { swatch: marker, style: { markerColor: "#D4042D" } }
      ```

  A `<graph>`'s own fields, `kind: graph`, where it is drawn outside a graph:
    - `xMin`, `xMax`, `yMin`, `yMax`: the visible ranges, numbers (`null` for one that isn't a
      number), as a reader's pan or zoom leaves them.
    - `xAxis`, `yAxis`: whether each axis is drawn; `xAxisPortion`, `yAxisPortion`: which part of
      it is, `full`, `positiveOnly` or `negativeOnly`; `xTicks`, `yTicks`: whether it has tick
      marks; `xTickLabels`, `yTickLabels`: whether its ticks are numbered.
    - `xLabel`, `yLabel`: each axis's label as typeset, math in `\(…\)`, `""` when it has none
      or its axis isn't drawn (the renderers draw the label on the axis); `xLabelHasLatex`,
      `yLabelHasLatex`: whether it has math.
    - `xLabelPosition` (`right`, the default, or `left`), `yLabelPosition` (`top`, the default,
      or `bottom`) and `yLabelAlignment` (`left`, the default, or `right`): where the labels are
      drawn, in lowercase.
    - `grid`: `none`, `medium`, `dense`, or the spacings `[dx, dy]`, two numbers.
    - `renderer`: what draws it, `doenet` or `prefigure`.
    - `border`: whether its border is drawn.
    - `navigable`: whether a reader can pan and zoom it: not when `fixAxes` (or `fixed`) holds.
      `navigationBar`: whether the zoom buttons are drawn: with `showNavigation`, and not when
      it isn't navigable. Both are `false` for a graph PreFigure draws, from its `renderer`.
    - `width`: the width it is drawn at, a CSS length (`425px`): the pixels of its `size` (70,
      255, 425, 595 or 850 for `tiny` … `full`), which a `width` is snapped to. Its `size` isn't
      a field: check `$g.size` with a reference check.
    - `aspectRatio`: its width over its height, a number, `null` for one that isn't.
    - `displayMode` (`block` or `inline`), `horizontalAlign` (`center`, `left` or `right`).
    - `description`, `shortDescription` and `decorative`, below.

  A graph drawn in a graph is drawn in its parent's board, with its parent's bounds: it is
  described by its `kind` alone, and a check of another field fails, saying so; what is drawn in
  it is checked by name, as in any graph.

  A component not drawn (hidden, or inside something hidden) fails the check, and so does a style a
  core doesn't send (`style.markerColor is not sent, expected "#D4042D"`), and a field its kind
  doesn't have (`coords` of a vector): a mismatch names the field that differs. What else a core
  doesn't send is read as its renderer draws it without it: no label (`label: ""`), the default
  `labelPosition` (a point's `upperright`, a vector's, a line's, a line segment's and a ray's
  `center`), `movable`, `headMovable` and `tailMovable` from `draggable`, `headDraggable` and
  `tailDraggable`, `endpointsMovable` and `verticesMovable` from `endpointsDraggable` and
  `verticesDraggable`, and, for an object the cells core sends no `draggable` for (a line, a ray, a
  circle), movable, as its renderer drags it; for a graph, no axis label (`""`) and the default
  placements (`right`, `top`, `left`), which the cells core doesn't send; for a legend, the
  default `position` (`upperright`) and not `boxed`, which the cells core doesn't send. A
  legend entry's style a core doesn't send is not sent, as a point's is.

  What a graph places at an anchor (a `text`, a `math`, a `number`, a `label`, an input, a button,
  an `image`; `kind` is its element's name) has these fields:
    - `anchor`: where it is anchored, `[x, y]` (`null` for a coordinate that isn't a number, or in
      place of the pair when the anchor isn't a point). The renderers draw nothing at an anchor with
      a `null` in it.
    - `positionFromAnchor`: which side of its anchor it is drawn on, in lowercase (`center`, the
      default, `upperright`, `left`, …).
    - `text`: what it shows, written and compared as `shows` is.
    - `movable`: whether a reader can drag it: not when `draggable="false"`, `fixLocation` or
      `fixed` holds it.

  - A `<pegboard>`'s, `kind: pegboard`: `dx`, `dy`, `xOffset` and `yOffset`, its lattice, the points
    a whole number of `dx` and `dy` from its offsets (`null` for one that isn't a number).
  - A `<slopeField>`'s and a `<vectorField>`'s, `kind: slopeField` and `vectorField`: its lattice, as a
    pegboard's; `markLength`, in pixels, and `maxMarks`; a vector field's `normalize`; and `marks`,
    checked at the points a case names, each `[x, y, mark]`. The mark is a slope field's slope
    there, or `upright` where that is infinite; a vector field's vector, `[u, v]`; or `null` where none is
    drawn: the function has no value there, a part of its vector is infinite, the vector has no length, or
    `markLength` is 0 or not a number. Numbers are compared to within 1e-9 (1e-9 of its size, for one larger
    than 1). A point that isn't on the lattice fails the check. Which marks are in view, and which are left
    out past `maxMarks`, aren't described.
  - A `<cobwebPolyline>`'s, `kind: cobwebPolyline`: `vertices`, as a polyline's; `label` and
    `labelHasLatex`; `lastVertexMovable`, whether a reader can drag its last vertex, the one drawn
    with a handle; `lastVertexLabel`, what that handle is labeled with, as LaTeX
    (`"(x_{0}, x_{1})"`), `""` when it isn't drawn; `passesThrough`, as a curve's, for the curve of
    its function; and `style`, the path's `lineColor`, `lineWidth` and `lineStyle`. The diagonal
    every cobweb draws isn't described.

  An `<equilibriumPoint>`, an `<equilibriumLine>` and an `<equilibriumCurve>` have the fields of a
  point, a line and a curve, whose renderers draw them: an unstable point's `style.filled` is
  `false`, and an unstable line's or curve's `style.lineStyle` is `dashed`, whatever its style.

  Every other kind has no description yet: `renders` can check only its `kind`.

  Outside a graph, `renders` describes how a submission's correctness is shown, how an input is
  presented, and what a division, a solution and a hint draw, as the renderers draw it from what
  each core sends (`correctness.ts` and `divisions.ts`, beside `graphics.ts`):
    - An `<answer>`'s, `kind: answer`, and a container's with section-wide check work (`kind` its
      element's name, a sectioning tag's `division` (a `<section>`, a `<problem>`, a `<subsection>`, …); a `p`, a `document`): `checkWork`, the
      check-work button it draws, or `null` when it draws none (an answer whose container's check
      work submits it). Its fields: `state`, what it says (`unsubmitted` before a submission is
      checked, or once what was submitted is changed; then `correct`, `incorrect`, `partial`, or
      `submitted` where correctness isn't shown, as a hand-graded answer's); `percent`, the credit
      shown as a percent, rounded, only when `partial` (not whether it reads "Correct" or, under
      `creditByAttempt`, "Credit"); `label`, its text before a submission (`Check Work`, `Submit
      Response`), or its accessible name where it is drawn small, as an icon; and `disabled`, whether it takes no click (disabled, or no
      attempts left, when it still shows the last result). An answer's button is the one drawn for
      it, beside its one input or on its own.
    - An input's, `kind` the tag written (`mathInput`, with `list` too; `textInput`,
      `choiceInput`, …): `correctness`, the correctness of the submission of the answer it belongs
      to (inside it, or naming it in `forAnswer`) that the core tells its renderer to show:
      `correct`, `incorrect`, `partial`, or `none` (not just submitted, correctness not shown, or
      `colorCorrectness` off). Which inputs draw it as a color is the renderer's: on the JavaScript
      core a `<mathInput>`, a `<textInput>` and an inline `<choiceInput>` do, a `<booleanInput>`, a `<matrixInput>` and a `<fractionInput>` don't. An input drawn in a graph is described by its anchor instead (above).

      The same description says how an input is presented, each size as the CSS length its
      renderer draws it at (`300px`, `50%`, `10em`): a `<textInput>`'s `expanded`, whether it is a box of
      several lines; its `width`; and, when it is expanded, its `height` (a one-line input is a
      line tall: a check of its `height` fails saying so). A `<mathInput>`'s `minWidth`, the least
      width of its box. A size a core doesn't send fails the check as not sent
      (`width is not sent, expected "300px"`).

      It says how an input is labeled too: `label`, its label's text, with math in `\(…\)`;
      `labelHasLatex`; and `labelPosition`, the side of its box the label is on, `start` or `end`.
      A choice input has `inline` too, whether it is a dropdown; drawn as a list of buttons, it has
      no `labelPosition`, as its label is above them, nor has a boolean input drawn as a toggle
      button, whose label is in it. An answer's description has these of the one input drawn in it,
      so that the input an answer makes, which has no name, is read by the answer's: `a: { label:
      "Speed:", labelPosition: start }`. An answer with no input, or several, has none. They are
      what a core sends its renderer: whether the viewer draws the label on that side is not
      checked here (a Cypress test's to check, as #4200's).
    - A `<slider>`'s (`kind: slider`): `value`, the value its handle is at; `valueShown`, that value
      as it is written beside the slider (`""` when `showValue` is off); `label` and
      `labelHasLatex`; `ticks`, whether tick marks are drawn; and `width`, a CSS length. A field a
      core doesn't send fails the check as not sent. `shows` doesn't show a slider.
    - An image's, a video's, a graph's, a chart's, an input's and an answer's (its input's)
      `description`, the text of the `<description>` it is drawn with (`descriptions.ts`); an input or
      an answer with none has no such field.
    - What the same components are named by, their accessible name (`descriptions.ts`):
      `shortDescription`, the text of the `<shortDescription>` they are drawn with (an answer's, its
      first input's), its spaces collapsed and trimmed as a browser reads an accessible name, `""`
      with none; one a core doesn't send at all fails a check as not sent, apart from one sent
      empty. A graph's, an image's and a chart's `decorative`, whether it is drawn as decoration,
      `false` when not sent. A `<matrixInput>`'s and a `<fractionInput>`'s `boxesNamed`, whether
      each of its boxes is sent a name of its own (none blank, no two the same; the words aren't
      compared).
    - The boxes of a `<matrixInput>` and a `<fractionInput>`, in the order drawn, row by row or the
      numerator and the denominator: `boxCorrectness`, what each shows of a submission, read as an
      input's `correctness` is (neither core colors a matrix input's: each is `none`); and
      `boxWidths`, the least width of each, as a math input's `minWidth`. A matrix input's
      `sizeControls`, whether the buttons that add and remove rows and columns are drawn.
    - A `<slider>` drawn outside a graph (`kind: slider`): only its `shortDescription`, read as an
      input's is.
    - A list item's (`kind: li`) `marker`, the text before it: `1.`, `b.`, `ii.` in an `<ol>`, by
      its style and its place among the items drawn; `•`, `◦`, `▪` in a `<ul>` (`listItems.ts`).
    - A boxed or collapsible container's title, drawn in a bar: `titleColor` and
      `titleColorDarkMode`, the bar's color in the light and dark themes, which shows the progress
      of a container that tracks it (`var(--mainGray)` until it is complete, then
      `var(--lightGreen)`, by default). A title not drawn in a bar has none, and a check of one fails
      saying so.
    - A division's heading and frame (`divisions.ts`): `division`, its kind (`section`,
      `subsection`, `problem`, `part`); `heading`, the words of its heading, read as `shows` reads
      text (its title, with its name and number where they are drawn; a list item's marker, `1.`,
      then its title); `depth`, its heading's level; `boxed` (a collapsible division is drawn in a
      box too); `collapsible`; and `open` (a division that isn't collapsible is always open). A
      `<solution>`'s and a `<hint>`'s, `kind: solution` or `kind: hint`: `heading` (its title,
      else "Solution" or "Hint") and `open`. A `<givenAnswer>` is a solution, headed "Answer" with no title.

  Outside a graph, `renders` also describes the rows an `<orbitalDiagram>` draws
  (`orbitalDiagrams.ts`, beside `graphics.ts`), `kind: orbitalDiagram`: `orbitals`, its rows whole,
  from the bottom up, each `{ label, boxes }`: the label at its left, and what each box holds, its
  arrows from left to right as `U` and `D` (`UD`), `""` for an empty one.

  Outside a graph, `renders` also describes the table a `<summaryStatistics>` draws
  (`statisticsTables.ts`, beside `graphics.ts`), `kind: summaryStatistics`: `statistics`, its columns
  whole, from left to right, each `[name, value]`, the value as it is written there (`"1.50"`), `""`
  for an empty cell. Its caption, in the reader's language, isn't described.

  Outside a graph, `renders` also describes what a `<tabular>` and a `<table>` draw, as their
  renderers draw it from what each core sends (`tables.ts`, beside `graphics.ts`):
    - A `<tabular>`'s, `kind: tabular`: `width` and `height`, as CSS draws them (`100%`, `300px`;
      `null` when unset); `topBorder`, the line drawn over it; `numColumns`, how many columns are
      drawn (the furthest a row reaches, or the number of columns the core sends, whichever is
      larger); `columns`, one entry per column, each with `width` and `topBorder` (`none` when it
      draws none; a column's alignment and end border are drawn on its cells), and no entry when no
      `<column>` lands at a column; and `rows`, in the order drawn, leaving out a hidden row or cell. A row has `vAlign` (`top`, `middle`, `bottom`; the
      cells core's `center` is drawn as `middle`), `startBorder` and `cells`. A cell has `text`,
      what it draws as `shows` reads it (an empty cell draws the text its core sends for it, as the
      JavaScript core's renderer does with a `prefill`); `col`, the column it starts in, counted
      from 1, one past the last column the cell before it covers; `span`, the columns it covers,
      from 1 to 1000 as HTML draws a `colspan`; `header`, whether it is drawn as a header cell; and
      `hAlign`, `bottomBorder` and `endBorder`. A border is `none`, `minor`, `medium` or `major`.
    - `rows`, `cells` and `columns` are lists, compared entry by entry: **their length is always
      compared**, and each entry in the fields it names (`{}` checks only that it is there).
      Anything drawn in a tabular or a row that isn't a row or a cell (the commas of a list between
      rows, an element, an error box) is an entry of its own in its place, with `kind` (`text`,
      `error`, or the element's name) and `text`; an entry written with no `kind` is a row, a cell
      or a column.
    - A `<table>`'s, `kind: table`: `heading`, what it draws above its content (its name and
      number with the separator before a title, as the core composes them, then the title:
      `Table 2: Results`; `Table 2` with no title; the title alone, or `""`, with
      `suppressTableNameInTitle`); `title`, the title drawn, `null` with none; `tabular`, the
      tabular drawn in its content, described as a named tabular is and compared field by field
      the same way, `null` when it draws none; and `caption`, the text of the `<caption>` drawn in
      its content, outside any tabular, `null` with none. (Its content is drawn below the heading,
      its children in the order written; no renderer draws a table's caption anywhere but in its
      place there.) A table whose content draws no tabular (rows drawn bare, a graph) or several,
      or no caption or several, fails a check expecting one, saying what its content draws:
      `renders t: tabular: no tabular drawn, expected one (it draws a row, a row)`; one expecting
      `null` fails when one is drawn.

    A text (`text`, `heading`, `title`, `caption`) is compared as `shows` compares it, spaces aside:

    ```yaml
    renders:
        t:
            numColumns: 3
            rows:
                - cells: [{ text: A, col: 1, span: 2, header: true, hAlign: center }, { col: 3 }]
                - { vAlign: top, cells: [{ text: "7", bottomBorder: minor }] }
        tb: { heading: "Table 1: Data", title: Data, caption: Totals, tabular: { numColumns: 2 } }
    ```

    A mismatch names the path to what differs, its indices counted from 1: `renders t:
    rows[2].cells[1].text is "", expected "7"`; a list of another length says what is drawn there:
    `renders t: rows: 3 drawn (a row, the text ",", a row), expected 2`; in a table's tabular,
    the path starts `tabular.`: `renders tb: tabular.rows[1].cells[2].text is "E", expected
    "F"`.

  A name drawn outside a graph that is none of these (a `<text>`, and today a `<matching>`, a
  `<parsons>` or a `<pretzel>`, which draw check-work buttons of their own) has no description
  yet, and fails the check saying so, but for its text colors (below).

  Any name drawn as text or as a container outside a graph, and a text, a math, a number or a
  label in a graph, also has four fields for the colors its words are drawn in, beside whatever
  else describes it (`textStyles.ts`, beside `graphics.ts`): `textColor` and `textColorDarkMode`,
  the color of its words in the light and the dark theme, and `backgroundColor` and
  `backgroundColorDarkMode`, the color drawn behind them, `none` when none is. A color is read as
  the renderers draw it: from the element's own style, where its renderer reads one (outside a
  graph, a text, a math, a number, a label, and a point, a line, a vector or an angle drawn as
  math; in a graph, a text, a math, a number or a label); else from the nearest enclosing
  element whose color is read so, as CSS inherits it (not in a graph, whose board draws each text
  on its own, and not past a footnote or a `<prefigure>`, which draw their content in the page's
  color); else the page's text, style 0's colors, `black` and `white`. No renderer reads a
  container's style today, so a `<p styleNumber="2">`'s own words read as the page's (#911). A
  division's title is read inside its division, where its heading is drawn. The background is the
  element's own, else `none`. A color is compared without case:

  ```yaml
  renders:
      p: { textColor: "#D4042D", textColorDarkMode: "#FF7A7A", backgroundColor: none }
  ```

  A mismatch names the field: `renders p: textColor is "black", expected "#D4042D"`. What an
  input, a button or an answer draws, and anything inside one, isn't described (their renderers
  draw a label's and a choice's words in colors of their own), nor words drawn in a link's color,
  inside a `<ref>`, nor a graph or a graphical object in one (its colors are its `style`'s): a
  check of one fails saying so. Which renderers read a style is one list in `textStyles.ts`,
  checked against the renderers' sources by `textStyles.test.ts`.

  A few fields are read on their own (`drawnFields.ts`), and may be named beside a component's others, in a
  graph or not:

  | Field | Of | What it is |
  |---|---|---|
  | `clickable` | a text, a number, a label, an image | whether a click on it acts: an action names it, it isn't `fixed`, and there is something there to click. In a graph that is all. Elsewhere it is drawn as a button, unless the button would have no name (it is blank, or an image that is `decorative` or has no short description), or it is in a control or holds one (a link, a choice, an input's or a button's label, a title that a click opens), where it is drawn plain. A `click` step on one drawn plain fails, as a reader's click does nothing |
  | `values` | anything drawn, a container or a value | each value drawn in it, in order, with a name or not (an entry of a list, what a reference draws): how it is set, `text`, or typeset `inline`, `display` (on a line of its own), `numbered` or `aligned` (rows). An entry written as a mapping checks the fields it names, `as`, `textColor`, `textColorDarkMode` and `clickable`: `p: { values: [text, { as: inline, textColor: red }] }`. A division's title is in it. What is in a graph, an input, an answer or a picture isn't listed, nor a figure's caption |
  | `link` | a `<ref>` | where it leads: a web address; `#` and the name of a component (`#pl:2` for the second entry of the list `pl`); `doenet:`, another activity's id and what follows it; `null` where it leads nowhere, drawn as plain text |
  | `markerAt` | an `<li>`, a section or a problem drawn as a list's item | where its number or bullet is: `firstLine`, on its first line of text, or `top`, at the top of the block it starts with |
  | `inputsDrawn` | an `<m>`, `<me>`, `<men>`, `<md>`, `<mdn>` | how many inputs are drawn as boxes in the math |
  | `feedbacksDrawn` | anything drawn | how many feedbacks are drawn in it, each in its box with its heading, whatever shows them (a `<feedback>`, a reference): `shows` has a feedback's words, but not that they are in one |
  | `functionNames` | a `<mathInput>` | whether its editor turns each name a check writes into a function name as it is typed: `{ sin: true, erf: false }` |
  | `columnWidths` | a spreadsheet (with `kind: spreadsheet` or not) | the width written for each column, `200px` or `30%`, `null` for none, to the last that has one |
  | `controls` | a graph | the controls beside it that `addControls` asks for, in the order drawn, each its object's kind and the parts it moves, in lowercase: `point both`, `circle centerandradius` |
  | `page` | a `<paginatorControls>` | the page it says it is on and of how many: `[1, 3]` |
  | `canBeClosed` | a solution | whether a click on its open heading closes it |
  | `markedLang` | a `<document>` | the language it is marked as being in, where that isn't the language around it; else `null` |
  | `imageId` | an image | the id of the uploaded file it draws, `null` for an image from elsewhere |
  | `foundOn` | an error's box, by the name of the tag in error | the lines it says its error is on, the first and the last: `[2, 2]` |
  | `fillPattern`, `fillPatternOpacity` | a filled shape, an angle, a region | `solid`, or the pattern drawn over its fill (`none` for a shape not filled), and how opaque the pattern is; only in a graph |
  | `buttonColor` | an `<updateValue>`, a `<callAction>`, a `<triggerSet>` | the color its button is filled with, the same in the light and the dark theme |

  A check that says `kind: spreadsheet` reads what a `<spreadsheet>` draws, its grid as a reader
  sees it (`spreadsheets.ts`, beside `graphics.ts`): on both cores a grid (Handsontable) with
  headers, hidden and fixed rows and columns, its formulas computed, and cells a reader can type
  into. (A core that sends a `tabular` for a spreadsheet, as the cells core did before it had a grid,
  is described as the table of its rows, with none of these.) Its fields:
    - `numRows`, `numColumns`: the size of the grid, hidden rows and columns included; of a
      table, its rows, and the most columns a row covers.
    - `rows`: the rows drawn, each a list of the texts of the cells drawn in it, a hidden row or
      column left out (`[["1", "2"], ["", ""]]`; write each text quoted). A grid's cell draws its
      text, a formula (`=A1+1`) as its value and an error as its code (`#DIV/0!`), as its formula
      engine computes them; a table's cell draws its children, read as `shows` reads them (a
      `<math>` as the text of its LaTeX, where the grid draws the cell's text, `x²`), a cell that
      spans columns once. **The number of rows, and of each row's cells, is always compared**, and
      each text as `shows` compares it, spaces aside.
    - `rowHeaders`, `columnHeaders`: the labels drawn beside the rows drawn and above the columns
      drawn (`["1", "3"]` with row 2 hidden; `["A", "B"]`), `null` when none are drawn.
    - `hiddenRows`, `hiddenColumns`: the rows and columns hidden, counted from 1, each once, in
      order (a number outside the grid hides nothing).
    - `fixedRowsTop`, `fixedColumnsLeft`: how many rows at the top, and columns at the left, stay
      in view when it scrolls.
    - `width`, `height`: as CSS draws them (`100%`, `300px`), `null` when unset.
    - `editable`: whether a reader can type into it at all (not when it is `disabled` or `fixed`);
      `fixedCells`: of one a reader can type into, the cells drawn they can't, by address (`B4`);
      `headerCells`: the cells drawn as headers, by address.

  ```yaml
  renders:
      s: { kind: spreadsheet, numRows: 2, rows: [["1", "2"], ["", ""]], columnHeaders: [A, B] }
  ```

  Every field but `rows` is compared whole. A mismatch names the field (`renders s: numRows is 4,
  expected 2`), or, in `rows`, how many rows are drawn (`renders s: rows: 4 drawn, expected 2`),
  how many cells a row draws (`renders s: rows[2]: 3 cells drawn (["a","b","c"]), expected 2`),
  or a cell, by its row and column among those drawn, from 1 (`renders s: rows[1][2] is
  "=A1+1", expected "2"`). No step types into a cell: the JavaScript core's renderer sends the
  edit (`onChange`), and the cells core has no action for it.

  A check that says `kind: chart` reads what a `<chart>` draws (`charts.ts`, beside `graphics.ts`), in
  the chart's own coordinates and words. PreFigure draws a chart from a diagram, which the JavaScript
  core sends and the cells core's renderer makes from what the core sends; the description is read
  from that diagram on both. It says nothing of how the diagram is written, nor of what is measured
  in pixels: how much room is left around the drawing, and where in it the title, the names and the
  legend go. Its fields:
    - `drawn`: whether anything is; with no `type` it can draw, nothing is, and a check of a field
      below `aspectRatio` here fails, saying so.
    - `description`, `shortDescription` and `decorative`, as above; `width`, a CSS length (`425px`),
      and `aspectRatio`.
    - `title`, `""` with none.
    - `xRange`, `yRange`: the numbers each axis runs between, `[0, 80]`; `xNumbers`, `yNumbers`: the
      numbers along it, the one where the axes cross among them, though PreFigure doesn't draw it;
      `xNames`: the names under the positions 1, 2, 3, … of the horizontal axis (quote a number:
      `"1"`). Each is `null` where there is none: a pie has no axes, and an axis has numbers or names.
    - `xLabel`, `yLabel`: the axes' labels, math in `\(…\)`, `""` with none; `null` in a pie.
    - `bars`: each `{ x, y, color }`, what it covers of each axis, `x: [0.6, 1.4]` and `y: [0, 41]`
      (`[-3, 0]` for one that hangs from 0), cut off at the axes' ends; one that lies past them
      isn't there.
    - `points`: each `{ at, color }`; `lines`: each `{ through, color }`, the points it goes through,
      in order, those past the axes' ends too, though the line is cut off there.
    - `slices`: each `{ from, to, color }`, in degrees clockwise from the top.
    - `boxes`: each `{ over, box, median, whiskers, outliers, color }`, a box plot's: the position it is
      over; what its box covers of the vertical axis, `[2.25, 4.75]`; its median; what its box and its
      whiskers cover together, `[1, 6]`; and the outliers drawn as points, a list. What lies past the
      axis's ends is left out: `box`, `median` or `whiskers` is `null` when all of it does, and a box
      with nothing left isn't there.
    - `printed`: each `{ text, at, side }`, a value or a pie's name printed beside a mark, the place
      it is printed at (`at`, in the axes' numbers, or in a pie, whose center is `[0, 0]` and radius 1)
      and the side of it, as `positionFromAnchor` says it (`top`, `upperright`, …). One that a bar is drawn over isn't there.
    - `legend`: `null`, or `{ position, entries }`: `outsideright`, `outsidebottom`, or a corner, as a
      `<legend>`'s; and each entry's `swatch` (`line` or `rectangle`), `label` and `color`.
    - `spoken`: what a screen reader says at each mark, in order, `["North: 41", "South: 63"]`; in a
      chart of several series, each series' `{ series, marks }`: its name, and its marks'.

  `bars`, `points`, `lines`, `slices`, `boxes`, `printed` and `entries` are in the order drawn, series by
  series. **How many there are is always compared**, and of each entry the fields the case writes
  (`{}` checks only that it is there). The other lists are compared whole, and numbers to within 1e-9
  (1e-9 of its size, for a number larger than 1). A drawing that is wrong whatever the case expects
  fails every check of it: a diagram that isn't as large as its `width` and `aspectRatio` say, or that says another
  short description; a pie that isn't one round circle; an axis of no length, too long to draw (its ends
  further apart than the largest number), or with numbers of
  PreFigure's own; a box plot whose median is drawn before its box, or whose whisker doesn't run out from
  an end of its box to a short line across it; a number that isn't finite; a point cut off, or a bar or a line that isn't, at the
  axes' ends. A `color` is the one it is
  filled with, a line's its stroke's, in the light theme, compared without case. A mismatch names the
  field and the entry, from 1: `renders c: bars[2].y is [0,63], expected [0,60]`, `renders c: bars: 4
  drawn (…), expected 3`.

  ```yaml
  renders:
      c: { kind: chart, yRange: [0, 80], xNames: [North, South], bars: [{ y: [0, 41] }, { y: [0, 63] }] }
  ```

  A check that says `kind: prefigure` reads what PreFigure draws for a `<graph renderer="prefigure">`
  (`prefigureGraphs.ts`, beside `charts.ts`), in the graph's own coordinates and words, from the diagram
  PreFigure draws it from on both cores, as a chart is read. It says nothing of how the diagram is
  written. It is what PreFigure is given to draw, but for some of what PreFigure 0.7.6, the version the viewer uses, doesn't draw of it: a
  curve up a y-axis whose bounds are reversed, and one from where a power in it has no real value on. The check doesn't know
  the rest of what it doesn't draw, such as grid lines across an axis with reversed bounds, a region from a
  whole number to another with a power of `x` in it, and a vector field that divides by a function's 0 (`1/sin(x)`), nor what it draws where a slope or a part of a vector is a complex number (`sin(y)^(1/3)`), or a region's function compares one (`max(0, sin(x)^(1/3))`), or where a slope is a function's 0 divided by another's (an upright mark, for `sin(y)/sin(x)`). (Without `kind: prefigure`, a graph's check reads what the core sends for it, whatever draws
  it.) Its fields:
    - `width` (`425px`) and `aspectRatio`; `xRange` and `yRange`, `[-10, 10]`; `xAxis` and `yAxis`,
      whether each is drawn, and `xAxisPortion` and `yAxisPortion`, how much of one that is (`full`, as
      PreFigure draws no half of an axis yet); `xLabel` and `yLabel`, math in `\(…\)`, `""` with none.
    - `grid`: `none`, `medium` (the spacing PreFigure picks), or the spacings across and up,
      `[0.5, 5]`, `null` for one with no line in the graph.
    - Which end of its axis a label is at isn't described: PreFigure puts it there.
    - `draws`: the objects drawn, in order, a later one painted over those before it. Each has its
      `kind`, and:
        - a `point` (an endpoint and an equilibrium point too): `at`, `marker`, `size`, `filled`, `color`,
          `opacity`, its `label` and the `side` its label is on (`null` with none).
        - a `text` (a text, a number, a math or a label at its anchor): `at`, `text`, `side` and `color`.
        - a `line`: `through`, two points of it, any two; a `lineSegment`, or a ray, as far as the graph shows it:
          `ends`, in either order; a `vector`: `tail` and `head`. Each has its `label`, the `side` of it the label
          is on, `top` or `bottom` (of an upright one, its left and its right), and which part of it the label
          is near, of what the graph shows of it, `labelNear`: `left`, `middle` or `right`, or, of an upright
          one, `bottom`, `middle` or `top`; `outside` for a label out of the graph. With no label, both are `null`.
        - a `circle`: `center` and `radius`; a `polygon` (a triangle and a rectangle too) and a `polyline`:
          `vertices`.
        - an `angle`: its `vertex`, its `arc`, the directions of its sides in degrees, `[0, 90]`, drawn
          counterclockwise from the first to the second, its `radius` and its `label`, but not where that is.
        - a `curve` (a function's too), one for all its pieces: `passesThrough`, a list of points `[x, y]`, `y` `null`
          where it isn't drawn, compared as a graph's curve is.
        - a `regionBetweenCurves`: `covers`, a list of `[x, low, high]`, the heights it is between at `x`, or
          `[x, null, null]` where it isn't.
        - a `slopeField` and a `vectorField`: `marks`, a list of `[x, y, mark]`, as a field's are: `null` where it
          draws none, as at a point that isn't in its lattice. A slope field's is the mark's slope, or
          `upright`; a vector field's is how far its arrow goes on the screen, `[right, up]` in pixels.

      All but a point and a text have their line's `color`, `opacity`, `lineWidth`, in pixels, and `lineStyle`
      (`solid`, `dashed` or `dotted`), and `fillColor`, `fillOpacity` and `fillStyle`, `null` with no fill, as a
      line and a curve have. Whatever has a label has its `labelColor`. A side is as `positionFromAnchor` says it, in lowercase, and a marker and a
      pattern as `markerStyle` and `fillStyle` do. The page's text color is `black`.
    - `spoken`: what a screen reader says as a reader steps through the picture, from the graph's
      `<annotations>`: `{ about, text, speech, sonify, circular, parts }`, the first annotation and in
      its `parts` those in it. `about` is what is highlighted: `graph`, the number of an object in
      `draws`, from 1, or `null`. `spoken` is `null` when nothing is said.

  **How many are in `draws`, and in `parts` where the case writes it, is compared** (`parts: []` says there
  are none), and of each entry the fields the case writes. Numbers are compared to within 1e-9 (1e-9 of
  its size, for a number larger than 1), a color without case, and spaces that change nothing in
  math don't count. A drawing that is wrong whatever the case expects fails every check of it: a grid
  line that isn't at a multiple of its spacing, or a multiple with none; a grid or an axis over an
  object; an annotation of something not drawn; two objects with one name; a curve in pieces that aren't
  alike; a point whose inside isn't in the color of its outline; a number that isn't finite; a line's label upside down; a formula that
  PreFigure can't read; a region, a curve of two functions or a field with a place where one has no value, or a vector field whose vectors are all 0, at which PreFigure stops; an object that isn't described yet. A mismatch names the field and the entry, from 1: `renders g:
  draws[2].at is [3,4], expected [3,5]`.

  ```yaml
  renders:
      g:
          kind: prefigure
          draws: [{ kind: point, at: [1, 2], label: P, side: upperright }]
          spoken: { about: 1, text: A point }
  ```

- `references`: what references are, written where the document doesn't have them, each
  `{ ref, at, value }`:
    - `ref`: the reference, as an author writes it (`$P.x`, `$m.x[3].y`).
    - `at` (optional): where it is written, a path from the root (`$sec2`, `$r[2]`). It means
      the same as writing the reference as the last child of that component, so one case can
      check that `$x` is one thing in one scope and another in another. Without it, the reference
      is written at the end of the document. `at` names an element written in the document, a
      container (a section, a `<p>`, a graph, a repeat): a setup in a component made from its
      content may change it with no diagnostic (on the cells core a `<text>`'s value takes in the
      setup's text; on the JavaScript core a self-closing `<point>` loses its coordinates). In a
      repeat, the reference is written in the template and read in the iteration the path names.
    - `value`: what it is, exactly, compared in a form both cores share: a number at
      full precision (`32.252609`, where `shows` would read `32`; an infinity, `.inf`, only as
      itself); a math, written as text,
      compared as math through math-expressions (`"(2,3)"`), a math that is a number, or a
      coordinate that is, within the tolerance a number gets (1e-12, or 1e-12 of its size), so a
      rounding error a core leaves near 0 doesn't count; a boolean or a text as it is; a
      list, entry by entry (`[2, 3]`).

  Before the document is loaded, the runner writes each of the case's reference checks into the
  source, in a `<setup>` that is the last child of the element `at` names, or at the document's
  end (`<setup><span name="referenceCheck_1">$P.x</span></setup>`), and loads that source; a check
  reads the values of what the span holds (`getChildren`, `readProperties`), after the load and
  after each step. A setup isn't drawn, so a reference check has no `shows` (the runner refuses
  one): write the reference in the document and check `shows` or `showsOf`. The injected setup is
  part of the source the core loads: what it saves on a `reload` is that source's state, a
  reference in error draws its error box at the setup's place, and the diagnostics the injected
  text causes are left out of `diagnostics`, the others marked in the case's own source. The
  limits of reference checks are listed in [the tag specs' README](../tags/README.md#limits).

### `shows`

The rendered document as one line of text, in document order:

- Text is as written. **Whitespace is ignored** when comparing (but a no-break space), so `1, 2, 3 [0] ＿` is
  `1,2,3[0]＿`: how a math spaces its terms is not what these cases check. **Commas are
  compared**: the commas between a list's entries are part of what it shows, so `1, 2, 3` is not
  `1 2 3`, and `(1, 23)` is not `(12, 3)`. A list the JavaScript core sends as one element, around
  the items of a tag that repeats, picks or gathers them, shows them with `, ` between them, as its
  renderer draws them.
- A value (a math, a number, a text, a list) shows its text, `＿` for a blank. So does an operator
  whose value is a math, a number, a boolean or a text (`<variance>`, `<and>`, `<pluralize>`), a
  function (`<function>`, `<derivative>`), drawn as its formula, and any other element drawn as
  math (`<interval>`, `<atom>`, a `<line>` outside a graph, the names in a line's `variables`). A
  `<displayDoenetML>` shows its DoenetML as characters.
- An input shows its value in brackets: `[2]`, `[]` when empty, `[true]` for a checked boolean
  input. A `<choiceInput>` shows the texts of the choices selected, in the order it sends them,
  with `, ` between them (`[dog]`, `[cat, dog]`), and `[]` with none selected: its choices
  themselves aren't shown.
- A `<graph>` shows as `[graph: ` the kinds of what it draws, in document order, `]`:
  `[graph: point, point, circle]`, with no coordinates, labels or styles (those are `renders`'
  part), and `[graph:]` when it draws nothing. What is hidden is left out; a list the JavaScript
  core sends as one element lists its items, and a `<stickyGroup>` what is in it. A kind is the name of the element a core draws,
  but for what the point's renderer draws: a `<point>`, an `<endpoint>` and an
  `<equilibriumPoint>` are each a `point` on both cores, and an `<equilibriumLine>` a `line` and an
  `<equilibriumCurve>` a `curve`, for the same reason. A `<curve>` and a `<function>` are each
  a `curve`: the JavaScript core sends a `curve`, and the cells core a `polyline` of points along
  it with no `draggable`, which its renderer draws as a curve (a `<polyline>` it sends with
  `draggable`). A `<triangle>`, a `<rectangle>` and a `<regularPolygon>` keep their own kinds. A case lists
  only kinds both cores agree on. **`[graph]` written in a case
  matches any graph**, whatever it draws: a case that doesn't check a graph's contents writes
  `[graph]`.
- A button (`<updateValue>`, `<callAction>`, `<triggerSet>`) shows its label, as either core sends
  it (a `<label>` child, or the cells core's `label` prop). A titled division (a `<section>`, a
  `<problem>`, an `<aside>`, a `<part>`, …) or `<table>` shows its title first, as its renderer draws
  it, whether a core sends the title among its children or apart from them (a `title` prop naming
  the title's element). A collapsible division that is closed shows its `<title>` only, if it has one. A
  `<hint>` shows its `<title>`, if it has one, and its content after it only while it is open; a
  hint the host hides shows nothing. (The "Section 2" or "Hint" heading drawn for an untitled one
  isn't read by `shows`; `renders` reads it.) A
  `<solution>` or a `<givenAnswer>` shows its content only while it is open, its heading not at all.
- A character entity shows the character both viewers draw: `<mdash/>` `—`, `<ndash/>` `–`,
  `<ellipsis/>` `…`, `<lq/>` `“`, `<rq/>` `”`, `<lsq/>` `‘`, `<rsq/>` `’`, `<nbsp/>` a no-break
  space (kept when compared, unlike other whitespace), `<br/>` a line break (compared as
  whitespace is). A `<q>` shows its content between
  `“` and `”`, an `<sq>` between `‘` and `’`.
- A blank in typeset math shows as `＿`, whether a core writes `＿` or the line the JavaScript core
  draws for an empty input written there (`\underline{\hspace{2em}}`).
- A `<pretzel>` shows its problems in the order drawn, each as the answer beside it, its box in
  brackets as an input's (`[]` when empty) and its statement. Its answers are text the reader sees.
- Any other `<answer>` shows as `[answer]`: a reader works with it, and its content is not text.
- A `<feedback>` shows its `feedbackText`, which its renderer draws before its children (a
  feedback made from an award's or a choice's `feedbackText` or `feedbackCodes`), then its
  children.
- An error box shows as `⟦` its code, without `doenet-`, `⟧`: `⟦e0104⟧`, or `⟦⟧`. The code is a
  note for readers: every error box compares as `⟦⟧`, so a case checks where an error box is, not
  which code it shows.
- An error box is where the document draws it: in place of a child in error, before content that
  isn't shown, after a tag. An error box the core draws inside a value, an input, a graph or an
  answer shows right after it, since none of them shows an error box among its own content. One
  the JavaScript core draws below a graph for an error inside a point isn't read yet: the graph's
  element is sent it apart from its children (`errorsLeftOutBelow`).
- Content not shown (hidden, a `<setup>`, a case not chosen) shows nothing, but an error box drawn
  at its place shows there.

- A value the DoenetML leaves to chance, such as a random draw, is written `«a»` (any word
  between `«` and `»`): it stands for any text, the same text wherever `«a»` appears in the case's
  checks, after the load and after every step. A `load` step doesn't unbind it: a `«name»` bound
  before a `load` keeps its value after it, even when the load is in another variant, so a load
  can say what stays the same (and, with `«≠a»` below, what changes). Each variant the case lists in `variants` binds its own values. So
  `«a» |«a»|` holds for `595 |595|` and not for `595 |596|`. The text it stands for keeps its
  commas: `«a» |«a»|` holds for `1, 2 |1, 2|` and not for `1, 2 |12|`. It never starts or ends
  with a comma, so a comma written next to a `«name»` is checked rather than taken into its
  value: `|«a», |«b»`
  holds for `|5, |7` and not for `|, 5, |, 7`. A `«name»` can still stand for several values
  and the commas between them, so `«a», «b»` holds for `1, 2, 3` too: it doesn't say how many
  values there are.
- A value that must differ from one bound before is written `«≠a»`: it stands for any text but
  the one `«a»` stands for, under the same rules (it keeps its commas, and never starts or ends
  with one), and binds nothing. `«a»` must be bound before it in the case: earlier in the same
  check, or in a check before it. A `«≠a»` with no `«a»` written before it is an error of the
  case, not a failure; if the check that would bind `«a»` fails, the `«≠a»` is a failure too, since
  it can't be checked. So after `«a»` binds `0.27, 0.91`, `|«≠a»|` holds for `|0.27, 0.95|` and
  not for `|0.27, 0.91|`. It says that a draw changed: after a `resample()`, or in another variant
  (a `load` in another variant keeps `«a»`). It may be used only where a repeat of the text shown
  is negligible by chance, or impossible by a principle, and the case says which, in its name or a
  comment.
  - Negligible by chance: several draws compared together, or a draw from a continuous range shown
    to enough digits (a sampler shows three, so a single draw from 0 to 1 repeats about once in a
    thousand: compare several).
  - Impossible by a principle: for example, with unique variants (the default, CHOICES-2.10),
    variants 1 and 2 are different combinations, so they can't show the same picks. That holds only
    when the selections compared are the only ones that create the document's variants, so that
    each variant is a combination of exactly these; the options show as different text; and the
    case keeps unique variants on and says, in its name or a comment, that it relies on them.

  It is never used on a single chance draw from a small discrete set, such as one die roll, which
  repeats by chance. No case pins what a draw is.

So `<p>a <bogus/> b</p><p>c</p>` shows `a ⟦e0002⟧ b c`, and
`<math>1 + $nothing</math><p>c</p>` shows `1 + ＿ ⟦e0104⟧ c`.

The runner computes this the same way for both cores, by one function (`shows.ts`, beside the
runner), from what each core gives its renderers: the document as flat DAST (`getFlatDast`). A
`shows` states the whole document, so a case states what the rest of the document shows as well,
and a principle that speaks of one part (DIAGNOSTICS-2.4's "the `<p>` shows `＿`") has its other
parts filled in from the principles that cover them.

### Comparing the cores on many documents

`compareCoresRun.mjs` looks for bugs rather than checking a rule: it runs documents on both cores,
can act in each as a reader would, and prints only what differs. Build the cells core first
(`node scripts/build-wasm.mjs` in `packages/cells-core`). Then, from the repository's root:

```bash
node packages/doenetml-worker-javascript/src/test/principles/compareCoresRun.mjs --reload docs/tags/line.md my-documents/
```

It takes files and folders: a document (`.doenet`, `.doenetml`, `.xml`, `.txt`), a spec file (`.md`),
whose cases it runs without what they expect, or a `.json` list of documents,
`[{ "name": "a", "doenetML": "…", "steps": [{ "do": "click", "name": "b" }], "variants": [1, 2] }]`,
with steps as cases write them.

- It compares what is shown, each object drawn in a graph, each answer's credit, the diagnostics (by
  level and the text marked), and whether a core throws or stops answering.
- `--act N`: after the document's own steps, act in everything drawn that a reader can use, N times over
  (2 by default, 0 for none): type, choose, slide, click, drag, open, turn the page, submit. In every second round
  it types the values the document grades against. `--steps N` is the most such steps (40), and
  `--seed N` changes what is typed and where things are dragged.
- `--reload`: save and reload after the load and each step, and compare each core with itself.
- `--variants N`: run the first N variants.
- `--part 2/3`: run the second third of the documents. Each run takes up to 4 GB: run at most two at once.
- `--timeout S`: a core that says nothing for S seconds (60) is stopped, and the run goes on after it.
- `--out file.json`: also write every difference of each document. `--groups N` is how many groups to print (60).

Differences that look alike are one group, with the number of documents and the line from the smallest. A
difference isn't a bug of the cells core until the spec says which core is right. In a document that
draws at random the cores draw differently: its numbers and credit aren't compared, and the rest of its
text comes last, as `(random document)`. It doesn't act in a `<matching>`, a `<cardSort>` or a
`<parsons>`, and nothing it runs is drawn in a browser.

## How to use these documents

- **For a rewrite.** Port the Tier 1 and Tier 2 principles first. Use the test lists under
  each principle as the acceptance set. Treat the Tier 3 lists as tests to rewrite against
  observable behavior, or to retire. Settle a principle's open questions (its `needs-discussion`
  issues) before porting the tests they touch.
- **For reviewers.** When a PR changes behavior, ask which principle id it touches. A change
  to a Tier 1 principle needs a maintainer decision and a changeset. A new special case
  should be recorded as an exception on its principle, or as an inconsistency.
- **For tests.** [testing-principles.md](testing-principles.md) proposes a `principles/` test
  layer with native Vitest tags (`{ tags: principle("REFERENCES-1.5") }`), schema-driven sweeps that
  test every component against the cross-cutting rules, and a black-box test API that any core
  can implement.
- **For writers.** Each principle is read on its own, often by following a link to it. So each
  example stands alone: every name it uses is defined in the same principle, in a short
  DoenetML block or inline (`$h` of `<section name="S"><math name="h">x</math></section>`), and
  says what type the component is. Don't rely on an example in an earlier principle.

## Status

This is a first survey, not a ratified contract. The tier given to each principle is a
proposal. Its open questions are `needs-discussion` issues, each named in
the Status of the principle it concerns.
