# Copies: `copy` and `copyWithState`

What `copy` and `copyWithState` mean. Every rule a copy shares with an `extend` has its own id
here, with its own examples; [references.md](references.md) states the `extend` side.

Part of the [DoenetML principles](README.md). `COPIES-1.n` are Tier 1, author guarantees;
`COPIES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### COPIES-1.1: a copy behaves as the source's DoenetML pasted in place, unlinked from it
`<T copy="$x" …/>` and `<T copyWithState="$x" …/>` behave as if x's DoenetML were pasted at that
spot:
- attributes written on the copy override x's, as in REFERENCES-1.5;
- children written inside it are appended, as in REFERENCES-1.6, except that on a value or an object the
  children that make its value replace the source's (D78.2): `<number copy="$n">5</number>` is
  `5`. A `<label>` or description replaces only the source's (REFERENCES-1.7). **Done by #2705**
  (closing #2677). **Left** (#2707): a child the copy doesn't take (`<point/>` on a `<number>`
  copy, a `<label>` on a `<text>` copy) still replaces, or joins, the content with no warning;
  **a tag whose children are a set of like things it holds adds children on a copy**, as a
  container does (decided December 2026, #2707 item 1): `<styleDefinitions>`,
  `<feedbackDefinitions>`, `<annotations>`, `<considerAsResponses>`, `<constraintUnion>`, and
  `<answer>`, `<choiceInput>`, `<triggerSet>`, and **the lists** (`<list>`, the typed lists;
  decided December 4: `<list copy="$l">3 4</list>` is `l`'s entries as written, then `3 4`),
  marked by a class flag (`holdsItems`) in place of
  today's hand-written exceptions. A set of definitions or actions is many things, as a
  container's children are, so adding the written ones is the same rule. The flag doesn't change
  the tag's kind (LISTS-2.5); what an `extend` takes stays as D71 says;
- the link to x itself is cut, so later changes to x do not reach the copy, and the copy's
  changes do not reach x.

**`copy` is only that** (D33): it carries no reader state and no random choices, and starts as
written content does. `<mathInput copy="$mi"/>` starts at mi's prefill, whatever the reader typed.
Its random components draw their own values, fixed for a given variant and kept through a
reload; two copies of one source differ (#2467). A copy of a choosing tag chooses again, and a copy
of a `<conditionalContent>` or `<repeat>` decides its own case or iterations.
**`copyWithState` adds** the reader's current state (COPIES-1.2) and the source's random choices
(COPIES-1.3).

**Both keep what they were made from through a reload** (SAVING-2.1). A `copy` carries no state, but
its shape depends on what it was made from: `copy="$cc.p"` pastes the `p` of the case active
then. After a reload it is made from the same source (#2443's held case and type-change decision;
B35, #2446). Only the state snapshot is `copyWithState`'s alone. Implementation: #2459.

**Done by #2467** (closing #2459). A `copy` is reseeded from the variant's seed and its own
`stateId`, so two copies differ and each is stable through a reload. A `copy` of a repeat
makes its iterations from the template, with its own choices. New diagnostics:
- **`doenet-e0068`** (error at load): a `copyWithState` that writes an attribute deciding what a
  choosing tag chooses, by name, listed per class (`attributesDeterminingChoices`);
- **`doenet-e0069`** (error at load): a `copyWithState` that adds options: an `<option>` to a
  select, anything to a shuffle, a `<problem>` to a pretzel, a `<choice>` to a choiceInput whose
  source shuffles (decided: only when shuffled);
- **`doenet-w0186`**: a `copyWithState` whose written attribute reaches a nested choice at run
  time; the carried choices win;
- **`doenet-w0185`**: `copyWithState` of a URI, which behaves as `copy`.

The `v07-to-v08` converter, still to come, renames existing `copy` to `copyWithState`, except
copies of a URI, copies of a module, and copies that change what is chosen (#2457).

**Known violations:**
- **fixed by #2571** (closing #2531): an `<answer>` decides its input for an `<award copy>` from
  the children the copy will hold, as for the award written out (`copiedAwards.ts`). **Left**
  (#2580): a copy whose source isn't known at load (`$r[1].aw`), and an `<award copy>` written in
  an `<answer copy>`, still get the added `<mathInput>`; `<Award copy>` (another case) isn't seen
  as an award by the sugar, which wraps it again;
- fixed by #2549 (closing #2477): a `copyWithState` carries a sampler's draws through a reload, and a
  module attribute reaching a nested choice through any list of values keeps the carried choices,
  with `w0186`. **Fixed by #2597** (closing #2553): a sampler or selection whose parameters come
  from a composite written after it draws once, and its copy carries those draws; a one-entry
  math list whose entry's text holds a space (`2x`) is held, with `w0186`. **Fixed by #2611:** a
  one-entry `<textList>` whose entry holds a space is held (written with comma splitting). A
  `copyWithState` of an input with an edit not entered starts with the edit entered (SAVING-2.4);
- #2476 was not a defect: `condition` on a `<conditionalContent>` with an `<else>` is ignored with a
  warning, and the blank came from a name declared twice. #2481 made `<conditionalContent copy>`
  a new `<conditionalContent>` that decides its own case, also through a reload.

Evidence:
- `T/copying/unlinked copy.test.ts:285` "copy no link, base test";
- `T/copying/context_attributes.test.ts:441` "an unlinked copy is its source pasted: it keeps the
  source's attributes, not where the source sits";
- `T/copying/list_extend_attributes.test.ts` (#2231);
- PRs #559, #2240, #2259.

Code: `W/components/abstract/Copy.js:1564-1576` (`copyAll`, `copyPrimaryEssentialIfShadow`,
`copyEssentialStateIfShadow`, `copyVariants`) and `BaseComponent.serialize`
(`W/components/abstract/BaseComponent.js:1453-1840`).

What the copy does *not* take from x:
- **x's surroundings.** A point fixed only by its graph is not fixed when copied elsewhere
  (`context_attributes.test.ts:525`, `:563`).
- **`labelIsName`.** It is deliberately not pasted (`Copy.js:1566`), an exception noted in D19.

### COPIES-1.8: a tag you write with `copy` makes that tag
**Rule.** `<T copy="$x"/>` and `<T copyWithState="$x"/>` make a T, whatever x holds, as an
`extend` does (REFERENCES-1.1). Where a T can't be made from x, it is an error at load
(COPIES-2.2).

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">x+1</math><math copy="$m"/>` | a math, `x + 1` |
| `<p name="p">hi</p><p copyWithState="$p"/>` | a paragraph, "hi" |

**Related.** REFERENCES-1.1, COPIES-1.1, COPIES-2.2.

**Status.** See REFERENCES-1.1.

### COPIES-1.9: an attribute written on a copy replaces the source's; the rest are as written in the source
**Rule.** An attribute written on a copy replaces the source's. Every other attribute is as
written on the source, since the copy is the source's DoenetML pasted (COPIES-1.1).

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" displayDigits="3">1.23456</math><math copy="$m" displayDigits="5"/>` | the copy shows `1.2346` |
| `<point name="P" styleNumber="2">(1,2)</point><point copy="$P" x="5"/>` | `(5, 2)`, with style 2 |

**Related.** REFERENCES-1.5, COPIES-1.1, INHERITANCE-1.7.

**Status.** See COPIES-1.1.

### COPIES-1.10: children written inside a copy come after the source's; on a value, those that make its value replace the source's
**Rule.** Children written inside a copy come after the source's. On a value or an object, the
children that make its value replace the source's instead. A tag whose children are a set of
like things it holds (a list, an `<answer>`, a `<choiceInput>`, `<styleDefinitions>`, …) adds
the written children, as a container does.

**Examples.**
| Written | Result |
|---|---|
| `<p name="p">a</p><p copy="$p">b</p>` | "ab" |
| `<number name="n">3</number><number copy="$n">5</number>` | `5` |
| `<numberList name="l">1 2</numberList><numberList copy="$l">3 4</numberList>` | `1, 2, 3, 4` |

**Related.** REFERENCES-1.6, COPIES-1.11, COPIES-1.1.

**Status.** See COPIES-1.1 (a child the copy doesn't take still replaces or joins its content
with no warning, #2707).

### COPIES-1.11: of a child a tag uses only one of, the last written wins
**Rule.** Of a child a tag uses only one of (a `<label>`, a description), the one written on the
copy replaces the source's.

**Examples.**
| Written | Result |
|---|---|
| `<point name="P"><label>A</label>(1,2)</point><point copy="$P"><label>B</label></point>` | the copy's label is B |

**Related.** REFERENCES-1.7, COPIES-1.10.

**Status.** See COPIES-1.1.

### COPIES-1.12: what a copy may change that an extend can't: a `<module>`'s attributes, an `<answer>`'s content
**Rule.** A copy is written again, so it may change what an `extend` can't
(REFERENCES-1.9): a `<module>`'s declared attributes, the content an `<answer>` holds, and the
attributes that decide a repeat's or a case's content.

**Examples.**
| Written | Result |
|---|---|
| `<module copy="$m" item="banana"/>` of a module declaring `item` | the module with `item` banana |
| `<module extend="$m" item="banana"/>` | `doenet-e0060` (REFERENCES-1.9) |

**Related.** REFERENCES-1.9, PLACEMENT-1.3, COPIES-1.1.

**Status.** See COPIES-1.1 and PLACEMENT-1.3.

### COPIES-1.13: what a copy holds is reached through the copy's own name
**Rule.** What a copy holds is reached through the copy's own name, and is the copy's, not the
source's. A copy with no name adds no names to the document.

**Examples.**
| Written | Result |
|---|---|
| `<p name="p"><text name="t">hi</text></p><p name="c" copy="$p"/>` | `$c.t` is the copy's `t` |

**Related.** REFERENCES-1.10, NAMES-1.4, COPIES-1.4.

**Status.** See COPIES-1.1.

### COPIES-2.2: a copy may make a different tag only between related types, by the same table as an extend
**Rule.** A copy may make a tag other than its source's only between related types, by the same
table as an `extend` (REFERENCES-2.2). Any other pair is an error at load.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><text copy="$n"/>` | the text "3" |
| `<text name="t">hi</text><point copy="$t"/>` | an error at load |

**Related.** REFERENCES-2.2, COPIES-1.8, TYPES-1.1.

**Status.** See REFERENCES-2.2.

### COPIES-2.3: writing either spelling of an attribute that has two replaces both of the source's
**Rule.** When an attribute has an alternative spelling (`displayDigits`/`displayDecimals`,
`variable`/`variables`, `derivVariable(s)`), writing either one on a copy replaces both of the
source's.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" displayDecimals="1">1.23456</math><math copy="$m" displayDigits="3"/>` | the copy shows `1.23`, by `displayDigits` alone |

**Related.** REFERENCES-2.5, COPIES-1.9.

**Status.** See REFERENCES-2.5.

### COPIES-1.2: `copyWithState` starts from the source's current reader state, and keeps that snapshot
A `copyWithState` made after the reader has interacted with x starts where x is now, not from
x's prefill. (Below, "copy" in this principle means `copyWithState`; examples written with `copy`
show behavior through 0.7, D33.)
- **[probe]** `mi` was typed to 5 and `P` dragged to (7,8). A `<conditionalContent>` then
  revealed `<mathInput copy="$mi"/>` and `<point copy="$P"/>`. They show 5 and (7,8).
- A copy made at load stays at the prefill after `mi` changes.
- Through a reload, the copy keeps the snapshot it was made with (#2234). Since #2443 that
  includes what decided its shape: the type-change decision of a copy written as another tag,
  and the case of a `<conditionalContent>` it was made from. A copy deleted and made again
  within a session keeps them too.
- Since #2481 a copy of a component named inside a case keeps that case through a reload (B35),
  and a saved value is restored only to a component of its own type (B36). **Known
  violations:** a source a composite in the case makes (`$cc.r[2].p`) is made from what the
  reference names now (#2485 item 1); `$e.p` through an extend of a `<conditionalContent>` is
  held since #2549.

This is how authors freeze a reader's work, and it is why `copyWithState` is "pasted DoenetML
*plus the current state*", not pure paste. `copy` is pure paste (COPIES-1.1).

A document loaded from a URI has no reader state, so `copyWithState="doenet:…"` carries nothing
more than `copy`: it behaves as `copy`, with a warning that says to write `copy` (D33).

Evidence:
- `T/copying/unlinked copy.test.ts:2112-2312` "create snapshot of group/repeat with
  conditionalContent/callAction";
- `T/copying/unlinked_copy_reload.test.ts:20-514`.

Which state is carried is inconsistent. A reader's write to a literal `hide` is carried; one to
`fixed` is not. See D2.

Cost: the reload half is expensive in the current core.
- Every unlinked copy is remade at save time and compared (`W/utils/copySnapshot.js`,
  `snapshotStillMade`).
- That runs inside `ProcessQueue.runExclusive`.
- It uses positional `stateId`s with type checks.

A core that records the copy's own state when it is made gets the same author-visible result
for free. Keep the behavior and drop the mechanism.

### COPIES-1.3: `copyWithState` keeps the source's random choices, however deep; a child added to it draws its own
Random choices are part of the state `copyWithState` carries (COPIES-1.2), so a `copyWithState` of anything holding a
`<select>`, `<selectFromSequence>`, `<shuffle>` or sampler shows the same values as its source.
That holds at any depth inside the copied content. A child written inside the copy is new
content: it draws its own value, which is fixed for a given variant, and never repeats one of
the source's.

Evidence:
- `T/copying/group_copy_variants.test.ts` (#2344), over variants 1–5:
  - a `<group copy>` keeps random values nested in divs and inner groups, including in a hidden
    group, a `<shuffle>` and a `<select>` with unique variants;
  - a random child added to a `<group copy>` gets its own value, the same for a given variant,
    and keeps it through a reload. A copy of that copy keeps it too;
  - an unlinked copy of a repeat keeps the random values in its template, and they are kept when
    the page is loaded again with the variant it generated;
- `T/tagSpecific/select.test.ts:432` (copies do not resample);
- `selectfromsequence.test.ts:567`;
- `shuffle.test.ts:47`.

Code: `copyVariants` in `W/components/abstract/Copy.js`. It gives each serialized component its
`generatedVariantInfo` as its desired variant.

**Fixed: #2342, by #2344.** A `<group copy>` used to break this rule in two ways:
- it drew a new value for a random component nested in a `<div>` and an inner group, because
  the group was serialized before its inner content had been expanded;
- a random child added to it repeated the source's first draw (`429 966` became `429 966 429`).

#2344 keeps the variant of each child of an unexpanded group, and gives a group copy with added
random children a seed of its own. **[probe]** on main, for variants 1–3: the nested value matches
its source, and an added child draws its own (`323 109` becomes `323 109 722`).

**Decided (D33): a copy that changes what is chosen (#2389, defect B11).** COPIES-1.3 says a copy keeps its
source's random choices, and D4 says the attributes written on a copy override. They conflict
when the copy changes what is chosen, as `<select copy="$x" numToSelect="4"/>` of a two-pick
select does. The copy cannot keep two picks and make four. Today (**[probe]**):
- `<select>` makes the whole document fail to load;
- `<selectFromSequence>` shows nothing, with error `doenet-e0037`;
- `<sampleRandomNumbers copy numSamples="4">` makes four new samples.

Decided in D33:
- **`copy` chooses again**: `<select copy="$x" numToSelect="4"/>` is a new select with four picks.
- **`copyWithState` always keeps its source's choices.** Writing on it an attribute that decides
  what is chosen (`numToSelect`, `withReplacement`, a range, `exclude`, a sampler's `numSamples`
  or distribution), or adding options, is an error that says to use `copy`. The check goes by
  attribute name, so `numToSelect="2"` and `"3"` behave the same. A change that reaches nested
  content, known only at run time (`<module copyWithState="$m" k="4"/>` where `k` sets a nested
  `numToSelect`), gives a warning, and the carried choices win (DIAGNOSTICS-2.1).

That replaces an earlier proposal that a copy changing what is chosen chooses again, which made
the result depend on the value written.

### COPIES-1.4: references inside a copy stay live; those into the source now point into the copy
```xml
<group name="g"><mathInput name="mi" prefill="1"/><p name="p">$mi</p></group>
<group copy="$g" name="gc"/>
```
Typing 7 into `gc.mi` changes `gc.p` to 7 and leaves `g.p` at 1 (**[probe]**). A reference to
something outside the copied part, such as `$n`, keeps following it.

Evidence:
- `T/copying/unlinked copy.test.ts`:
  - `:1056` "internal copy to source alias is linked";
  - `:981`;
  - `:1118` "copy no link containing external copies use absolute source" (#559).
- `T/copying/value_references.test.ts:843`.

Code: `remapRefResolutions` (`W/utils/componentIndices.ts:413-503`).

A reference into the source that goes **through the source's own name** keeps pointing at the
original. In a copy of `<p name="P"><math name="h"/>$P.h</p>`, `$P.h` still names P's `h`, because
`P` is not the copy's name. Only references by inner names, such as `$h`, move to the copy. Since
#2367 the same holds for lists: `$l.h` written inside `<mathList name="l">` refers to the original
`l` in a copy.

**Changed by #2397 (D1).** The rule goes by referent, not spelling: `$P.h` and `$l.h` name
something inside the copied part, so they now name the copy's counterpart. So does
`$P.sectionNumber` written inside a copied section `P`.

### COPIES-2.1: a copy of a reference pastes what the reference points to
`copy="$r"`, where `r` is `<T extend="$m" …/>`, pastes m's DoenetML with r's own attributes on
top. This is the "exception" from the recent PRs (#2259). It is principled: `r` has no
DoenetML of its own beyond its attributes.

Evidence:
- `T/copying/copy_of_extend.test.ts` (whole file): a point at `($a, 0)` copied through an
  extend follows `a` and writes `a`;
- `T/copying/unlinked copy.test.ts:2406` "a copy of a reference is what the reference is linked
  to, pasted", and `:1864-2000`;
- `T/copying/list_extend_attributes.test.ts:184`, `:226`;
- `T/copying/unlinked copy.test.ts:2477` (repeat).

How it is implemented:
- `copy="$r"` resolves to r's replacement, a shadow that has no attributes of its own.
- `serializeShadowedAttributes` walks back to `m` to paste them
  (`W/components/abstract/BaseComponent.js:2286`). That part is principled.
- The shadow's main value is then frozen (`copyPrimaryEssentialIfShadow`) unless one of these
  holds:
  - (a) the class lists the attribute that defines its value, in `attributesDefiningPrimaryValue`.
    Only `xs` on point and vector are listed (`Point.js:58`, `Vector.js:55`);
  - (b) the shadow serializes children. **[probe]**: a copy of an extend of
    `<math>$n+1</math>` follows `n`.
- So whether a copy of an extend stays live depends on where its class keeps its definition.
  Other classes that moved their definition into expression attributes (#2258, #2263: line
  `equation`, curve `parMin`/`parMax`) are untested.

D5 proposes doing the paste generically. One known violation remains: attributes written on a
copy of an extend do not reach the copy's descendants. See the TODO with a commented-out
assertion at `T/copying/unlinked copy.test.ts:1967-2002` (`g3.B` `styleNumber`).

### COPIES-1.5: a copy of a property or a list entry holds a value
`copy="$P.x"` has no DoenetML to paste, so it holds the value it had when the copy was made. This
holds for both forms: for `copy` the value is its only content. It
also keeps the display settings it showed. Attributes written on the copy still apply.

Evidence:
- `T/copying/unlinked copy.test.ts:1689` "copy no-link of a copy prop", and `:1757`;
- `T/copying/attribute_values.test.ts:187`, `:227`, `:608`;
- `T/copying/context_attributes.test.ts:525`.

Code: `replacementFromProp`, `W/components/abstract/Copy.js:1457-1545`.

A copy of an *authored value list* used to freeze its entries too, though the list has DoenetML
to paste. Since #2367 it is pasted like any other component (D3).

### COPIES-1.6: references to names outside the copied part keep their referents
A reference in copied content whose referent is outside the copied part keeps that referent. It
is not looked up again where the copy is written. An `extend` already does this (REFERENCES-1.8), so the
two agree. Author statement: a copy is the source's DoenetML pasted here, with its names still
meaning what they meant in the source.

**Before #2397** the copy was pasted DoenetML, so a `$n` inside it that pointed to something
*outside* the copied part was resolved again from the copy's new location. A nearer `n` there
captured it. Two equally near `n`s made it ambiguous. An `extend` at the same spot keeps the source's `n`
(REFERENCES-1.8).

The example, with what it showed before #2397:
```xml
<section name="A"><number name="n">1</number><group name="g"><p name="p">$n</p></group></section>
<section name="T"><number name="n">2</number>
  <group copy="$A.g" name="gc"/>     <!-- gc.p = 2: captured by T.n -->
  <group extend="$A.g" name="ge"/>   <!-- ge.p = 1 -->
</section>
<section name="U"><group copy="$A.g" name="gu"/></section>   <!-- gu.p empty: "Multiple referents" -->
```

Now `gc.p` and `gu.p` show 1, with no warning, and `copy="$r[2].p"` of repeat content showing
`$i` shows the iteration's value (B4).

Evidence: `T/copying/copy_keeps_referents.test.ts` (#2397): capture, ambiguity, chains at depths
1–3, references through the copied root's own name, repeat content, an attribute of a copied
reference, attributes a copy of a list entry or property takes from its source, and a reload.

#2400 (closing #2398, B14) extends this to a copy of an `extend`, and to a copy of part of one:
an outside referent is kept as a referent, not looked up again by name.

### COPIES-1.7: to start from another component's current value, copy its value, not the component
A copy is independent of the component it copied, but **not of what that component refers
to**. It pastes the component's definition, and references in that definition stay live
(COPIES-1.4). An author who wants "a new component that starts at x's value and then changes on
its own" must copy the value: `copy="$x.value"`. A value has no definition to paste (COPIES-1.5).

This comes up most with module attributes that set an initial value:

```xml
<module name="m">
  <moduleAttributes><number name="x0">5</number></moduleAttributes>
  <number name="x" copy="$x0"/>          <!-- intended: starts at x0, then changes on its own -->
  <graph><point name="P">($x, 0)</point></graph>
</module>
<module copy="$m" x0="$initial"/>
```

A module attribute supplied as `x0="$initial"` behaves like `<number name="x0">$initial</number>`.
So `copy="$x0"` pastes a live `$initial` into `x`. **[probe]** Dragging `P` gives:

| `initial` is | `x` defined by | Result of the drag |
|---|---|---|
| `<number>3</number>` | `copy="$x0"` | P moves, **and the caller's `initial` becomes 9** |
| `<number><number>1</number>+<number>2</number></number>` | `copy="$x0"` | P does not move: the pasted `1+2` has two changeable parts and cannot be inverted |
| `<number>$a+$b</number>` | `copy="$x0"` | P does not move, for the same reason |
| `<number>$a+1</number>` | `copy="$x0"` | P moves, **and the caller's `a` becomes 8** |
| any of these | `copy="$x0.value"` | P moves; `initial` and `a` are untouched |
| omitted (the default `5`), or a literal `x0="3"` | `copy="$x0"` | P moves; nothing outside changes |

So the same module works when tested with a literal, and fails or reaches outside itself once
a caller passes a reference. Copying the value avoids every one of these failures.

How to say it to authors:

> `copy` copies a definition. To start a new value from where something is now, copy its
> value: `copy="$x.value"`. (`copyWithState="$x"` also starts from where x is now, but it
> copies the definition too, so its references stay live.)

This belongs on the `<module>` and `<moduleAttributes>` reference pages, next to the existing
advice to use `copy` so that each instance is independent. No test pins any row of the table
above. D28 asks whether the model can make the natural spelling work.

The nesting of copies and extends, and the Tier 3 tests and critical tests of copies, are in
[references.md](references.md).
