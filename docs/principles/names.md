# Names

How a name in a reference finds what it names: matched exactly, the nearest wins, paths through
names and indices, names that are private, and cycles.

Part of the [DoenetML principles](README.md). `NAMES-1.n` are Tier 1, author guarantees;
`NAMES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case in [cases/names.json](cases/names.json), run on the JavaScript core and the
cells core, except NAMES-1.6's (Coverage gaps). A result reads "shows" for what the rendered
document shows, and `＿` for a blank; an input shows its value in
brackets, `[x]`, and a graph shows as `[graph]`. "Type `x` in `mi`" is a reader entering `x` in
the input `mi`. `«a»` is a value drawn at random, the same wherever `«a»` appears. A diagnostic is
given by its level and the text it marks; its code and words are today's (DIAGNOSTICS' Tier 3
note).

---

## Spelling

### NAMES-1.1: every name is matched exactly, as written

**Rule.** A tag, an attribute, a property and the `name` given to a component are each matched with
their case as written: `<math>`, `simplify`, `$P.x` and `$Mm` (of `name="Mm"`) work; `<MATH>`,
`SIMPLIFY`, `$P.X` and `$mm` don't. A name written in another case is an unknown name, with the
error a misspelling gets and a suggestion of the name it differs from only in case. This holds for
a tag written alone or with `copy` or `extend`, and for every attribute (`name`, `for` and
`valueName` included).

A value that names a tag or a property (`componentType="point"`, `sortByProp="x"`, `type="math"`)
is a name too, matched exactly (TYPES-2.5).

For one release, while course content is converted, an attribute, or a value naming a tag or a
property, written in another case is applied, with a warning at it that names the right spelling
and says it will be an error. A tag and a property have no such fallback.

**Examples.**
| Written | Result |
|---|---|
| `<p><MATH/> a</p>` | an error at `<MATH/>` (`e0002`, "did you mean `<math>`?"): shows an error box, then `a` |
| `<math name="m">x</math><MATH extend="$m"/><p>a</p>` | an error at `<MATH extend="$m"/>`: shows `x`, an error box, then `a` |
| `<point name="P">(1,2)</point><p>$P.X</p>` | an error at `$P.X` (`e0106`, "did you mean `$P.x`?") |
| `<math name="Mm">x</math><p>$mm $Mm</p>` | an error at `$mm` (`e0104`) |
| `<math SIMPLIFY="full">x+x</math>` | shows `2x`, with a warning at `SIMPLIFY="full"` (`w0197`) |
| `<graph name="g" xmin="-5"/><p>$g.xMin</p>` | shows `[graph] -5`, with a warning at `xmin="-5"` |
| `<group name="g"><point>(1,2)</point><text>a</text></group><p><collect componentType="Point" from="$g"/></p>` | shows `(1, 2) a (1, 2)`, with a warning at `componentType="Point"` |

**Exceptions.** A keyword in an attribute's value (`simplify="FULL"`, `hide="True"`) is read
without case: ATTRIBUTES-1.1. An attribute written twice: DIAGNOSTICS-2.8.

**Why.** Names can't be matched without case (`$Mm` and `$mm` are different), so tags, attributes
and properties follow them: an author learns one rule for everything they type. A suggestion gives
the forgiveness without hiding the mistake.

**Related.** NAMES-2.2, ATTRIBUTES-1.1, TYPES-2.5, DIAGNOSTICS-2.7, DIAGNOSTICS-2.8, EDITOR-2.1.

**Status.** Holds; the fallback becomes an error in a later release (#2627). Known violations:
#2647 (`<collect componentType="$t">` is matched only as the document runs, `<select type="Math">`
isn't given its spelling, a `<collect>`'s passed-on attribute that no tag has is ignored silently,
`sortByProp=" x "` isn't trimmed).

### NAMES-2.2: a name made of several words is camelCase

**Rule.** Every tag, attribute and property name made of several words is written in camelCase, as
`xMin`, `numItems`, `yIntercept`, `hAlign` and `circumRadius` are. An all-lowercase spelling of
such a name is another case of it (NAMES-1.1): as an attribute it is applied with the warning, for
the fallback release; as a property it names nothing, with a suggestion. A single word
(`endpoints`, `eigenvalues`) is one word.

**Examples.**
| Written | Result |
|---|---|
| `<line name="l" through="(0,1) (1,2)"/><p>$l.yIntercept</p>` | shows `1` |
| `<line name="l" through="(0,1) (1,2)"/><p>$l.yintercept</p>` | an error at `$l.yintercept`, suggesting `$l.yIntercept` |

**Why.** With names matched exactly, two conventions would make an author remember which one each
name follows.

**Related.** NAMES-1.1.

**Status.** Holds.

---

## Finding a name

### NAMES-1.2: the nearest match wins; a tie is an error, not a guess

**Rule.** `$x` means the `x` in the nearest scope around where the reference is written that holds
one: the reference's own component and what is written in it first, then its parent's, and so on
outward. If that scope holds two, the reference is ambiguous: an error at the reference.
- A reference can always name a component it is inside, even where the name is ambiguous
  elsewhere.
- From outside, a component named inside a component of the same name is behind it: `$y` names
  the outer one.
- What a repeat or a selection of several makes is reached only through it: `$r[2].x`, `$s[1].x`.
  Each iteration or pick holds its own `x`, so a bare `$x` names none of them.

**Examples.**
| Written | Result |
|---|---|
| `<div><number name="n">10</number><p>$n</p></div><div><number name="n">20</number></div><p>$n</p>` | shows `10 10 20`, then an error box; an error at the last `$n` (`e0105`) |
| `<p name="x">a $x.hidden</p><p name="x">b</p>` | shows `a false b` |
| `<group name="y"><math name="y">1</math><math>2</math></group><p>$y</p>` | shows `1 2 1 2` |
| `<repeat name="r" for="1 2" valueName="v"><math name="x">$v</math></repeat><p>$r[2].x</p><p>$x</p>` | shows `1 2 2`, then an error box; an error at `$x` |
| `<select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p>$s[1].x</p><p>$x</p>` | shows `«a» «b» «a»`, then an error box; an error at `$x` |

**Exceptions.**
- Names in a `<conditionalContent>`'s cases, or in the options of a selection that picks one, are
  visible when every branch declares them with one type, and two branches don't make a name
  ambiguous: CHOICES-1.5.
- Names inside a copy or an extend: NAMES-1.4. Content from another document: NAMES-1.6.
- A name or property after a collection: LISTS-2.3.

**Why.** An author can tell where a reference lands by reading the DoenetML around it. Picking one
of two would be a guess that changes silently when content moves.

**Related.** NAMES-1.3, NAMES-2.1, CHOICES-1.5, DIAGNOSTICS-2.7, REPEATS-1.2.

**Status.** Holds.

### NAMES-2.1: an attribute resolves as if it were written in a child of its tag

**Rule.** A reference in an attribute finds names in the same order as a reference written inside
the tag: what is written inside the tag first, then the tag's own name, ahead of a same-named
sibling, then outward (NAMES-1.2). So a component's own child shadows the component's name, in its
attributes and in its content alike.

**Examples.**
| Written | Result |
|---|---|
| `<p hide="$h">a<boolean name="h">true</boolean></p><boolean name="h">false</boolean>` | shows `false`: `$h` is the `<p>`'s own `h` |
| `<p name="P">a <number name="P">3</number> $P</p>` | shows `a 3 3` |

**Exceptions.** On a copy or an extend, what the copy brings is not written there: NAMES-1.5.

**Related.** NAMES-1.2, NAMES-1.5.

**Status.** Holds.

### NAMES-1.3: a path walks down through names and indices

**Rule.** `$a.b` is the `b` inside `a`, `$a[2]` is the second item `a` makes, and the two chain:
`$a[2].b[3]`. A part of the path that names nothing inside is read as a property (PROPERTIES-1.1,
PROPERTIES-1.3).

An index selects:
- **what a tag makes:** the entries of a list, the iterations of a repeat, and the picks of a
  selection, `<shuffle>`, `<sort>` or `<collect>`;
- **the entries of a value:** the coordinates of a point or vector, the entries of a tuple, and the
  rows (each a 1×n matrix) and entries of a matrix. An input's value is indexed the same way, so
  `$mi[2]` is `$mi.value[2]`. An index after any property selects the entries of the property's
  value: `$P.coords[1]` is P's first coordinate, and `$P.x[2]` names nothing, since one coordinate
  has no entries. A change through such an index changes that entry;
- **never a container's children.** `$q[1]` of a `<p>` names nothing; name the child and write
  `$q.m`.

A scalar has no entries. An index is read as the document runs and rounded to an integer, so
`$l[$i]` follows `i`. An index that names nothing gives a blank; it is an error when the DoenetML
proves it can never name anything (a scalar, a container, an index below 1, past an end the
DoenetML fixes), and an info where it may name something later (DIAGNOSTICS-2.7). `.x`, `.y` and
`.z` follow the same rule: coordinates exist only on a tuple or vector (LISTS-1.3).

**Examples.**
| Written | Result |
|---|---|
| `<p name="p">a <math name="m">x</math></p><p>$p.m</p>` | shows `a x x` |
| `<list name="l">10 20 30</list><mathInput name="i" prefill="1"/><p>$l[$i]</p>` | shows `10, 20, 30 [1] 10`. Type `2.6` in `i`: `… [2.6] 30`; then `1.5`: `… [1.5] 20` |
| `<repeat name="r" for="1 2" valueName="v"><point name="P">($v,0)</point></repeat><p>$r[2].P[1]</p>` | shows `(1, 0) (2, 0) 2` |
| `<point name="P">(3,4)</point><math name="m">((1,2),(3,4))</math><p>$P[2] $m[2][1]</p>` | shows `(3, 4) ((1, 2), (3, 4)) 4 3` |
| `<mathInput name="mi" prefill="(5,6)"/><p>$mi[2] $mi.value[2]</p>` | shows `[(5, 6)] 6 6` |
| `<point name="P">(3,4)</point><p>$P.coords[1]</p>` | shows `(3, 4) 3` |
| `<point name="P">(3,4)</point><mathInput name="mi" bindValueTo="$P.coords[1]"/>` | shows `(3, 4) [3]`. Type `5` in `mi`: `(5, 4) [5]` |
| `<list name="pl"><point>(1,2)</point><point>(3,4)</point></list><p>$pl[2].coords[1]</p>` | shows `(1, 2), (3, 4) 3` |
| `<number name="n">5</number><p>$n[1]</p>` | an error at `$n[1]` |
| `<point name="P">(3,4)</point><p>$P.x[2]</p>` | an error at `$P.x[2]` |
| `<p name="q"><math>1</math><math>2</math></p><p>$q[1]</p>` | an error at `$q[1]`, saying to name the child |

**Exceptions.**
- An index after a `<group>`, an iteration, a pick or a shown case holding one component passes to
  that component; after one holding several it names nothing: LISTS-2.4, CHOICES-1.8.
- An index after a repeat, and nested repeats: REPEATS-1.2. An index or a name after a collection:
  LISTS-2.3.
- A property after a property: PROPERTIES-1.3.
- An answer's responses are reached by name, not by index: ANSWERS-1.2.
- A `<spreadsheet>` is indexed through `.cells` (`$ss.cells[1][2]`); `$ss[1]` names nothing, with a
  warning that says so.

**Why.** An index means one thing however the current core builds a tag, and adding a child to an
option or a template never shifts what an index reaches.

**Related.** NAMES-1.2, PROPERTIES-1.3, LISTS-2.3, LISTS-2.4, REPEATS-1.2, CHOICES-1.8,
DIAGNOSTICS-2.7.

**Status.** Known violations: #2674 (an index that can never name anything is a warning, not an
error), #1499 (an index past the end of a list whose length can change is silent), #2853 (an
action's target with an index after a property, an index then a property, a vector's value),
#2854 (a property after a pick that may hold nothing is a silent blank).

---

## Names in copies and other documents

### NAMES-1.4: names inside a copy, an extend or an iteration are reached through its name

**Rule.** A copy, an extend and an iteration hold components with the same names as their source,
but those names exist only beneath the holder's own name. A bare `$h` still names the source's
`h`, and the copy makes nothing ambiguous; the copy's `h` is `$S2.h`, and a change to it is the
copy's.

**Examples.**
| Written | Result |
|---|---|
| `<p name="S"><mathInput name="h" prefill="x"/></p><p copy="$S" name="S2"/><p>$h $S2.h</p>` | shows `[x] [x] x x`. Type `y` in `S2.h`: `[x] [y] x y` |
| `<p name="S"><math name="h">x</math></p><p extend="$S" name="S2"/><p>$h</p>` | shows `x x x` |

**Exceptions.** An iteration's names: REPEATS-1.2. What the copy's names hold: COPIES-1.13,
REFERENCES-1.10.

**Related.** NAMES-1.2, NAMES-1.5, COPIES-1.13, REFERENCES-1.10.

**Status.** Holds.

### NAMES-1.5: a reference resolves where it is written, among what is written

**Rule.** A reference's first name finds only components written in the DoenetML. Content a copy,
an extend, an iteration or another document makes is reached through the name of what made it.
This holds wherever the reference is written:
- **beside a copy:** a bare name means the source's (NAMES-1.4);
- **in an attribute on a copy, an extend or a `<module copy>`:** the attribute sees the children
  written inside the tag (NAMES-2.1), but not the copied content, which isn't written there;
- **in a child written inside a copy:** it doesn't see the copied content either, so `$h` there is
  the `h` outside, and `$S3.h` reaches the copied one. An unnamed copy's content can't be reached
  from inside it: name the copy. That includes the names a tag binds for its content: a child
  written in a copy of a repeat doesn't see the source's `valueName`; the copy writes its own.

An attribute on a `<module>`'s own definition sees what is written inside the module. One naming
the module's own attribute (`xmin="$xmin"`) would depend on itself: an error at the attribute, and
the module attribute keeps its own value. One that reaches itself another way is a cycle
(NAMES-1.7).

The components named in the arguments of a function reference that names nothing are still made,
as if written in a `<setup>` at the reference's place: `$m` names them, and a second `m` there
makes it ambiguous.

**Examples.**
| Written | Result |
|---|---|
| `<boolean name="h">false</boolean><p name="orig">hi</p><p copy="$orig" hide="$h"><boolean name="h">true</boolean></p>` | shows `false`: the copy is hidden by its own `h` |
| `<p name="S"><mathInput name="h" prefill="x"/></p><p copy="$S" name="S3"><math>$h+1</math></p>` | shows `[x] [x] x + 1`. Type `y` in `h`: `[y] [x] y + 1` |
| `<p><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat></p><p><repeat copy="$r"><number>2$v</number></repeat></p>` | an error at `$v` in the copy |
| `<p><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat></p><p><repeat copy="$r" valueName="v"><number>2$v</number></repeat></p>` | shows `1, 2 1, 2, 2, 4` |
| `<module name="g" xmin="$xmin"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><p>a</p>` | shows `1 a`; an error at `$xmin` in the attribute |
| `<p>$$f(<math name="m">x</math>)</p><p>$m</p>` | shows an error box, then `x`; an error at the function reference |

**Exceptions.** References inside the copied content keep their meaning in the copy:
COPIES-1.4, COPIES-1.6, REFERENCES-1.8. Content from another document: NAMES-1.6.

**Why.** How a reference resolves can be seen from the DoenetML where it is written, with no logic
about what a copy brings.

**Related.** NAMES-1.4, NAMES-2.1, NAMES-1.7, COPIES-1.12, REPEATS-1.1.

**Status.** Known violations: #3233 (the error for a module attribute naming itself marks the
`<moduleAttributes>`, not the attribute; `xmin="$m4.xmin"` on `<module copy="$g" name="m4">` stops
the document).

### NAMES-1.6: content from another document is sealed

**Rule.** Names inside content loaded with `copy="doenet:…"` are invisible to the document, and the
document's names are invisible to it. Reach in by naming each document's root in turn,
`$s.s1.s2.p3`; each part of the path crosses at most one document's edge. A local name beats an
external one.

**Why.** Shared content is a scope of its own: pasting it in must not change what either side's
references mean.

**Related.** NAMES-1.5, COPIES-1.2.

**Status.** Holds.

---

## Cycles

### NAMES-1.7: a reference that reads itself is an error there, and the rest renders

**Rule.** A reference that, through what it reads, comes back to itself is a cycle: an error at
each reference on it, decided at load over every branch and variant, and the rest of the document
renders (DIAGNOSTICS-2.5). What a reference reads:
- a component's value reads its content, and a container reads its children;
- a property reads what it is made from, and an input reads its starting value (`prefill`,
  `bindValueTo`);
- an index into a list reads the entry it names, and the entries before it that decide its place,
  so an entry may read an earlier entry of its own list;
- a section's number reads what decides how many sections come before it.

A point's own label is not its content: a reference to the point there shows the point's value. A
reference inside one branch reads only that branch's names.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">$m+1</math><p>a</p>` | an error at `$m` (`e0005`), and `a` shows |
| `<math name="z" extend="$z"/><p>a</p>` | an error at the tag |
| `<number name="n">$n.value</number><p>a</p>` | an error at `$n.value` |
| `<list name="L"><number>3</number><number>$L[1]+1</number></list>` | shows `3, 4` |
| `<list name="L"><number>$L[2]</number><number>$L[1]</number></list><p>a</p>` | an error at `$L[2]` and at `$L[1]` |
| `<graph><point name="P">(1,2)<label>$P</label></point></graph><p>$P</p>` | shows `[graph] (1, 2)` |
| `<repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence><section name="s"/>` | an error at `$s.sectionNumber` |
| `<module name="g" xmin="$p"><moduleAttributes><number name="xmin">1</number></moduleAttributes><number name="p">$xmin</number></module><p>a</p>` | an error at `$p` |
| `<module name="g"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><module copy="$g" name="m4" xmin="$m4.xmin"/><p>a</p>` | an error at `$m4.xmin` |

**Exceptions.** Which component a cycle the load can't find is blamed on, and how it is reported:
DIAGNOSTICS-2.5. A choice reading another: CHOICES-2.7.

**Why.** A cycle has no value to show; finding it at load, at the references the author wrote,
keeps one mistake from stopping the document.

**Related.** DIAGNOSTICS-2.5, NAMES-1.5, CHOICES-2.7, LISTS-1.2.

**Status.** Known violations: #3071 (a cycle that appears only after an update, or a sixth
independent one at load, stops the document), #2854 (`disabled` and `styleNumber` cycles report one
of two; an index into an extend of a `<module>`, and a copy of a `<callAction>` with its label, run
away), #2699 (a property reference leading back to a list is found only as the document runs),
#3233 (`xmin="$m4.xmin"` on a copy of a module stops the document).

---

## Tier 3

- **An entry of a property also has a name of its own today** (`$a.currentResponse2`,
  `$t.category1`, `$line.point1`). The cells core may not keep them. Docs, examples, messages and
  new tests use the index form (`$line.points[1]`).
- **The typed list tags** (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`,
  `<pointList>`, …), being phased out, have index behavior of their own: `$nl[2][1]` of an entry of
  a `<numberList>`, `<textList>` or `<booleanList>` is `w0100`, and past the end `$nl[4][1]` is
  `w0100` (the entry type decides) while `$ml[4][1]` of a `<mathList>` is silent; `$l.value[2]` of
  a `<mathList>` is `$l[2]`. Under `<list>`, LISTS-1.2 applies.
- **Root names and renderer ids.** A component's id follows where the DoenetML places it: an
  unnamed component in an iteration is `r:1:2`, and a pass-through gives the name its place
  gives it (`g:1`). The id is also the `rootName` an answer's `submitted` event reports.
- **Cost.** `$m[i]` of a `<math>` is a copy, one more component per reference.
- **How the JavaScript core resolves.** The Rust resolver (`resolve.rs`, `search_parents`) finds
  the first name; names that reach copied content (`copied_names`) are skipped there, so they are
  reached only through the copy's name; `Ref::Branches` merges a name every branch declares; and
  `IndexKind::of_node` (`index_resolutions.rs`) decides at load what an index after a group means.
  The worker finishes the path after composites expand (`refResolutionDependencies.ts`,
  `referenceContentOf` in `indexInstances.ts`). The load's cycle check is
  `utils/dast/referenceCycles.ts`, with tables of what each tag reads (`PROPERTIES_READ`,
  `INPUTS`, `MADE_FROM_ATTRIBUTES`, `CONTENT_FROM_CHILDREN`, `branchReads`). The arguments of a
  function reference that names nothing are kept in a `<setup>` (`ref_expand.rs`), which takes a
  position among its parent's children, so a stateful sibling after it gets a new `stateId`, and a
  choice in them counts toward the document's variants.
- **Migration.** The `v07-to-v08` converter (#2457) rewrites what changed meaning: `[1]` after a
  group or instance holding one component is dropped (`$s[1][1]` → `$s[1]`), nested repeats take
  one index per level (`$a[2][1][3]` → `$a[2][3]`), and an index after an alias of an array's entry
  goes on the array (`$P.x[2]` → `$P.xs[2]`). A v0.6 document holding a cycle in a case not shown
  keeps its `<copy>` tags.
- **Wrong-case names** are applied before anything reads them (`@doenet/parser/attribute-name-case`,
  with a backstop in the core). An all-lowercase compound is listed by a test, so a new one fails
  it.
- **A section whose title is on a cycle** shows its default title.
- **Diagnostic codes** today: `e0002` (unknown tag), `e0104`–`e0106` (no referent, ambiguous, no
  such property), `w0197` (another case, for one release), `w0100` (an index into what has no
  entries), `w0180` (an index into a container), `w0181` (past the end of what a tag picks),
  `w0182` (`$ss[1]`), `w0188` and `w0191` (an index after a wrapper), `e0055` (a module attribute
  naming itself), `e0005` (a cycle).

## Coverage gaps

- NAMES-1.6 is not a case: the runner loads no URI. `T/copying/external_references.test.ts` checks
  it.
- A `<spreadsheet>`'s index (NAMES-1.3's exception) is pinned by `spreadsheet.test.ts`, not a case.
