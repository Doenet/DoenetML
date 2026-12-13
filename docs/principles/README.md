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
toward. `decisions.md` is a working log. It records why each rule was chosen and the work in
progress. Once a decision is settled, its rule is stated in a principle file, so a review never
has to read the log.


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
| [values.md](values.md) | VALUES: a reference read as a value, missing values, number formatting |
| [types.md](types.md) | TYPES: every value a reference reaches has one type, decided from the DoenetML |
| [inheritance.md](inheritance.md) | INHERITANCE: `fixed`, `fixLocation`, `draggable`, `disabled`, `hide`, `styleNumber`, display settings, labels |
| [interaction.md](interaction.md) | INTERACTION: inputs, dragging, inverse updates and `bindValueTo` |
| [saving.md](saving.md) | SAVING: what a reload restores, what is saved, and how saved state is keyed |
| [actions.md](actions.md) | ACTIONS: `<updateValue>`, `<callAction>` and triggers |
| [answers.md](answers.md) | ANSWERS: an answer's responses, its type, its credit, and when submission stops |
| [diagnostics.md](diagnostics.md) | DIAGNOSTICS: what errors, warnings and infos mean, what a diagnostic says, and where it is reported |
| [editor.md](editor.md) | EDITOR: what autocomplete and context-sensitive help offer, and what the editor shows as a document is edited |
| [decisions.md](decisions.md) | the inconsistencies found, each with a proposed rule. Temporary: each decision is being folded into the principles it settles, and the file will then be deleted. Don't cite it |
| [testing-principles.md](testing-principles.md) | how the suite is organized today, and how to tag, sweep and encode principles so they keep holding |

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

- **Inconsistency.** Current behavior does not follow a clean rule. Each one is listed in
  [decisions.md](decisions.md) with a proposed rule.
- **Changed.** A decision, for example in a cells-core ADR, deliberately replaces the current
  behavior. The old tests then count as expected failures, not parity gaps.

## How a principle is written

Every principle has the same parts, in this order. The ids and families are in place (December
2026); the principles take this form one family at a time, as the decisions behind them are folded
in. [diagnostics.md](diagnostics.md) was the first in this form, [types.md](types.md) the
second, [attributes.md](attributes.md) the third, [properties.md](properties.md) the fourth,
[placement.md](placement.md) the fifth, [repeats.md](repeats.md) the sixth,
[actions.md](actions.md) the seventh, [answers.md](answers.md) the eighth,
[saving.md](saving.md) the ninth, [interaction.md](interaction.md) the tenth,
[inheritance.md](inheritance.md) the eleventh, [values.md](values.md) the twelfth,
[choices.md](choices.md) the thirteenth, [lists.md](lists.md) the fourteenth,
[copies.md](copies.md) the fifteenth, [names.md](names.md) the sixteenth,
[references.md](references.md) the seventeenth and [editor.md](editor.md) the eighteenth:

```markdown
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
```

- **Id: `FAMILY-tier.n`.** The family is a word (`REFERENCES`, `DIAGNOSTICS`); the first number is the
  tier, 1 or 2; the second counts the family's principles of that tier. A new principle takes the
  next free number, wherever it sits in its document, so an id never changes unless its tier does.
  Tier 3 behavior gets no id: it is listed at the end of its document.
- **Title:** one sentence, in author words. The words the core uses for how it is built
  (composite, replacement, shadow, state variable, …) stay out, as in author-facing text.
- **Rule:** says nothing about any core, so a new core can be checked against it.
- **Examples:** exact. Each one names everything it uses, and gives the result an author sees.
  Examples are what the tests of a new core are written from: each family's examples are cases in
  [cases/](cases/), run on both cores. Two rules keep them about the principle:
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
   - something that isn't there right now shows as a blank, `＿`, written bare or as a tag: an
     index past the end, `$ans.submittedResponse` before a submission. A reference that can never
     name anything, such as a typo, is an error (DIAGNOSTICS-2.7). Only what is empty shows nothing: an
     empty list, a repeat with no iterations, an empty `<group>` or case, a `<conditionalContent>`
     with no case shown (VALUES-1.2). A blank never equals anything, so it never earns
     credit. (VALUES-1.2, VALUES-1.3)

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
9. A reference written where a value is read (`<math>$n+1</math>`, `xMin="$n"`) acts like
   the referent's current value written there. (VALUES-1.1) Every value a reference reaches has one
   type, decided from the DoenetML; what the reader enters, and saved state, never change it.
   (TYPES-1.1) A boolean is never read as a number, nor a number or a text as a boolean:
   written where the other is wanted, it is a blank with a warning. (VALUES-1.4)
10. An attribute is read in one of three ways:
   - plain text is parsed as the attribute's type;
   - exactly one reference *is* that reference, in both directions;
   - an expression is recomputed from its references.

   (ATTRIBUTES-1.1 to ATTRIBUTES-1.3)

**Grouping, repeating and choosing**

These rules are stated per tag, in terms of what the reader sees. "Composite" is an
implementation term, and authors do not need it ([decisions.md](decisions.md), D24).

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

    The word "fixed" suggests a constant value, which is not what it means.
    (INHERITANCE-1.1 to INHERITANCE-1.4)

**Interaction**

16. An input shows the value it is bound to. Typing into it changes that value if a formula
    can be run backward (`2$n+1`, `($a,$b)`). Otherwise it snaps back, and a binding that can
    never write is a warning. (INTERACTION-1.1 to INTERACTION-1.3)
17. A reader's work survives a reload, and survives content being hidden and shown again.
    (SAVING-2.1, SAVING-1.1)

## How to use these documents

- **For a rewrite.** Port the Tier 1 and Tier 2 principles first. Use the test lists under
  each principle as the acceptance set. Treat the Tier 3 lists as tests to rewrite against
  observable behavior, or to retire. Settle the [decisions](decisions.md) before porting the
  tests they touch.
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
proposal. The decisions in [decisions.md](decisions.md) are open questions for the
maintainers, though each one carries a recommendation.
