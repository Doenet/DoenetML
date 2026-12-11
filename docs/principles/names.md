# Names

How a name in a reference finds what it names: matched exactly, the nearest
wins, paths through names and indices, names that are private, and cycles.

Part of the [DoenetML principles](README.md). `NAMES-1.n` are Tier 1, author guarantees;
`NAMES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### NAMES-1.1: every name is matched exactly, as written
A tag, an attribute, a property and a component's name are each matched with their case as
written. `<math>`, `simplify`, `$P.x` and `$Mm` (of `name="Mm"`) work; `<MATH>`,
`SIMPLIFY`, `$P.X` and `$mm` don't. A name written in a different case is
an unknown name. It gets the same error as a misspelling, with a suggestion of the
name it differs from only in case:

```xml
<MATH>x</MATH>                           <!-- error: no <MATH> tag; did you mean <math>? -->
<math SIMPLIFY="full">x+x</math>         <!-- error: no SIMPLIFY attribute; did you mean simplify? -->
<math extend="$m" Simplify="full"/>      <!-- the same error, on an extend -->
<Label copy="$l"/>                       <!-- error: no <Label> tag; did you mean <label>? -->
```

The rule is the same whether the tag is written alone or with `copy` or `extend`, and for
every attribute (`name`, `for` and `valueName` included). An author learns one rule for
everything they type: names in DoenetML are exact, as `$x` always was.

**Values are words, not names,** unless they name a tag or a property (`componentType="point"`,
`sortByProp="x"`, `type="math"`), which are names and matched exactly (D62, D63 decision 4). An attribute's value is read without
case where it is a keyword: `simplify="FULL"`, `hide="True"`, `<boolean>TRUE</boolean>`. The value can come
from what a reader types (`<boolean>$ti</boolean>` reading `True`), which can't be held to a case.

**Done by #2624** (closing #2605; #2580 item 3):
- a tag written with `copy`, `extend` or `copyWithState` is matched exactly, so `<MATH extend="$m"/>`
  and `<Label copy="$l"/>` are `e0002`, with "Did you mean `<math>`?". In an `<answer>`,
  `<Award copy>` no longer gets a second award;
- a property is matched exactly: `$P.X` names nothing, with `w0104` "Did you mean `$P.x`?";
- **for one release, a wrong-case attribute is applied, with `doenet-w0197`** (D51's fallback). The
  warning names the right spelling and says it will be an error later. The scan found about 1,500
  wrong-case names in the repo's docs and tests (780 of them `<graph xmin …>`), so course content
  very likely has many. This holds for every attribute, `name`, `extend`, `copy`, `for` and
  `valueName` included, so the example above shows `SIMPLIFY` applied with a warning for now;
- the repo's own wrong-case names are fixed.

**Known violations** (#2627, #2647):
- **fixed by #2632** (D60): the all-lowercase compound names are camelCase (`hAlign`, `vAligns`,
  `xIntercept`, `circumRadius`, `xOffset`, `xThreshold`, `rightHandSides`, and `xScale`, `yScale`,
  `xLabel` found by its scan). An old attribute spelling gets `w0197`; an old property spelling
  names nothing, with the suggestion (`$l.yintercept` → `$l.yIntercept`). A test lists every
  all-lowercase name, so a new compound fails it;
- **fixed by #2628:** a `<module>`'s declared attributes and an external reference's content are
  matched exactly (with `w0197` for the fallback release); `w0104` for an array entry or alias in
  another case suggests the index form (`$poly.Vertex2` → `$poly.vertices[2]`), and `w0044` the
  property; a `sortByProp` naming no property is **`doenet-w0198`** at load; `w0065` and `e0003`
  are retired;
- **fixed by #2641** (D62): the language server matches tag names and a module's declared
  attributes exactly, with the core's suggestions and `w0197`; an attribute written twice in the
  same case is **`doenet-w0201`** at the second, the first kept; a value naming a tag or property
  (`<collect componentType="Point">`, `<sort sortByProp="X">`) is given its spelling with
  `w0197`, and so is an attribute a `<collect>` passes on (`DisplayDigits`); the load checks
  compare attribute names exactly; an attribute read at load written with a reference
  (`sortByProp="$t"`, `<sort type="$t">`) is **`doenet-e0090`** at the attribute, also on an
  `extend` or `copy`, where it used to stop the document;
- left (#2647): `<collect componentType="$t">` is allowed and matched only as the document runs
  (decided, D63: `e0090`, TYPES-2.5); `<select type="Math">` is `w0145`, though a `type` from a
  fixed list was a keyword (decided, D63 decision 4: a type named in an attribute is a tag name,
  so `type="Math"` gets `w0197` like `componentType="Math"`); on a `<collect>`, a passed-on
  attribute no tag has, or one written beside its right spelling, is ignored silently;
  `sortByProp=" x "` isn't trimmed;
- `w0197` becomes `e0004` in a later release.

### NAMES-1.2: the nearest match wins; a tie is an error, not a guess
`$x` means the `x` in the nearest enclosing scope that contains one. If that scope contains two,
the reference is ambiguous: it reports `doenet-w0105` "Multiple referents" and is missing, shown
as a blank `＿` (VALUES-1.2, D37, #2458).

```xml
<section><number name="n">10</number><p>$n</p></section>   <!-- 10 -->
<section><number name="n">20</number></section>
<p>$n</p>                                                  <!-- ambiguous -->
```

Sub-rules. All three are Tier 2: they rarely matter, but they keep the rule total.
- A reference can always name its own ancestor, even where the name is ambiguous elsewhere.
  For example, `$p.creditAchieved` inside `<problem name="p">` works with a second `p` in the
  section (`RS/resolve.test.rs` `resolve_to_parent_in_ambiguous_case`).
- An ancestor's name beats a descendant with the same name
  (`parent_name_supersedes_unique_descendant`).
- Children of `repeat`, `repeatForSequence` and the options of a select with several picks are
  invisible from outside. They are reached only through the container: `$r[2].x`, `$s[2].x`
  (`elements_with_children_invisible_to_their_grandparents`, `RS/resolve.rs:64`). The privacy
  is needed, because these make several instances of a name.
  - **Names in a `case` or `else`, or in the options of a one-pick select, are visible** when
    every branch declares them with the same type. If a branch lacks the name, the reference
    names nothing (a blank, VALUES-1.2), with a warning. If the types differ, it is an error, bare or
    on a tag (CHOICES-1.5; D13, D22). Branches of one choice don't make a name ambiguous.
  - Done by #2451: `Ref::Branches` in the resolver merges the same name in sibling branches
    into one entry, and an `x` beside the container still makes it ambiguous.

Evidence:
- `packages/docs-nextra/content/concepts/references.mdx` ("Resolving to the nearest match",
  "When a reference is ambiguous");
- `T/copying/extend_references.test.ts:2908` "references to parent";
- `T/diagnostics/diagnosticCodes.test.ts` (w0104, w0105).

Code: Rust resolver, `RS/resolve.rs:170` and `search_parents` at `:462`.

### NAMES-1.3: a path walks down through names, copies and indices
- `$a.b` is the `b` inside `a`.
- `$a[2]` is the second item that `a` produces.
- `$a[2].b[3]` chains the two.
- Whatever part of the path does not match a name is read as a property.

An index is read live and rounded like an integer: `$l[$i]` follows `i`. An index of 0, a
negative index, or one past the end names nothing. Since #2410 (B17), an index below 1 on
something that exists gives `doenet-w0104` quoting the whole reference, literal or dynamic. Past
the end is silent while the length can change (#1499). An index that cannot apply, such as
`$n.value[1]`, and an index into a scalar (`$ms[1]` of `<math name="ms">5</math>`, `$n[1]` of a `<number>`), give `doenet-w0100` and name
nothing (#2431). List entries (#2431) and function references (#2432) follow the same rule.
A reference that names nothing is missing, shown as `＿`, bare or as a tag (VALUES-1.2, D37, #2458).

**An entry of a property is reached by index:** `$a.currentResponses[2]`, `$t.categories[1]`,
`$line.points[1]`. A property's entries also have names of their own today
(`$a.currentResponse2`, `$t.category1`, `$line.point1`), but those are Tier 3: the cells core
may not keep them. Docs, examples, messages and new tests use the index form.

Evidence:
- `T/copying/extend_references.test.ts`: `:2401` "extending repetitively" (`$g12.Pa` four levels
  down), `:6408` "recursive extends", `:5773` "dot and array notation, recurse to subnames of
  composite replacements".
- `T/tagSpecific/repeatForSequence.test.ts:156`: nested repeats, `$a[2].b[3].c` and the
  positional `$a[2][1][3]`. Under D27 the positional form becomes `$a[2][3]`.
- `T/copying/value_references.test.ts`: `:286` "an index into a list resolves itself and
  re-resolves as the index changes", and `:333`, rounding 2.6→3, 1.5→2, 4.4→4, −1 → nothing.

Code: `RS/resolve.rs:310-330` (`unresolvedPath`); `W/core/dependencies/refResolutionDependencies.ts`
finishes the path after composites expand.

**What an index selects (D27, decided; #2420, #2421).**
- **Instances a tag produces:** entries of a list or array property, iterations of a repeat, and
  picks of a select, `selectFromSequence`, `shuffle`, `sort` or `collect`.
- **Entries of a value:** the coordinates of a point, vector or coords; the entries of a math
  whose value is a tuple or vector; and the rows (as 1×n matrices) and entries of a matrix. An
  input follows its value's type, and `$x.value[i]` is the same as `$x[i]`. A scalar has no
  entries. A `<spreadsheet>` is indexed through `.cells`.
- **Never a container's children.** `$g[2]` on a group, `$s[1][2]` into a picked option,
  `$cc[1][2]` into a case and `$r[1][2]` into an iteration with several components name nothing,
  with a warning and a blank, like any reference that names nothing (D37). The child is reached
  by name instead: `$s[1].x`. There is no deprecated form (D27 revised). The warning is
  `doenet-w0188`, which says how many components the holder has and suggests the name to write
  (`$g.b`, or "give it a name").
- **Pass-through: one component stands for its holder.** A `<group>` (written by the author, or
  an extend or copy of one) and an instance (a pick, a shown case, an iteration, or an extend or
  copy of one) whose whole content is one component pass the next index to it. That component
  decides what the index means: an entry of a list or of a value, an instance, or nothing with a
  warning (`w0100` for a scalar, `w0180` for a `<p>`). So with `<group name="g">$nl</group>`,
  `$g[2]` is the list's second entry; with `<option><math>(1,2,3)</math></option>`, `$s[1][2]` is
  `2`; nested repeats take one index per level (`$r[1][2]` is iteration 2 of the inner repeat in
  iteration 1).
  - "One component" ignores blank text, comments and a `<setup>`; other text counts. It is
    decided at load.
  - A composite inside passes the index to its own instances: with `<group>$cc</group>`, `$g[1]`
    is the shown case.
  - A group stands for its content for a tag and a property as well (`<math extend="$g"/>`,
    `$g.value`); a `<span>`, `<p>` or `<div>` does not (`e0065`, `w0104`).
  - A further index goes on into what the first reached: `$g[2][1]` of
    `<group name="g">$ml</group>` is `$ml[2][1]`.
  - A reference as the one component (`<group>$x</group>`) stands for what it makes: a list or a
    composite of instances takes the index among its instances; one component takes it; several
    name nothing (`w0188`, counting what it made, so `<group>$g</group>` of a group of four says
    4). A value reference passes the index to its value (`$g[2]` of `<group>$m</group>` is
    `$m[2]`).
  - D27 revised again (#2517). **Done by #2518.**

**Done by #2518** (closing #2517, #2166, #1942): the resolver decides it once, from the group's
children, for every group (`IndexKind::of_node` / `of_content` in `RS/index_resolutions.rs`): at
load for an authored group, and when made for a group the worker adds. A group that extends or
copies something waits (`Pending`) until its content is made. For a reference as the one
component, the worker says what it made (`referenceContentOf` in `W/utils/indexInstances.ts`)
and updates it as that changes. `w0179` is retired, never released. #2166's leak is gone: an
index after a group is never passed to several items as a property. #1942's documents no longer
trap the resolver.

Root names follow a pass-through only into a component that produces instances. A math or a
nested group keeps the name its place gives it (`g:1`), and an unnamed component in an iteration
keeps `r:1:2`. Some renderer ids changed: the iterations of a repeat that is a group's whole
content can be `g:1` (was `r:1`). The id is also the `rootName` an answer's `submitted` event
reports (Tier 3).

**Done by #2547** (#2520 items 1–4, 6, 7):
- options or cases that differ, some holding one component and some several, are **`doenet-w0191`**
  at load, naming the branches that hold several and suggesting a name (`$s.P.x`, `$s[1].P[2]`);
- an index past a `<conditionalContent>`'s shown case names nothing (`$cc[2]` is `＿`, `w0104`), and
  isn't passed to what the case holds;
- an index past the iterations of a repeat reached through a group is `w0181` with the count;
- `<option>$g</option>` and `<option>$m</option>` give the same level;
- `w0188`'s suggestion skips a `<setup>`; a `ReplaceRange` past the end panics in tests.

Known violations (from #2520):
- **fixed by #2645:** an index after a select or conditional whose every branch holds several is
  `w0191` at load, a `<group>` written as the one component counted by what it holds, so a
  `<select>` with options of different shapes is warned in every variant (DIAGNOSTICS-1.1);
- **fixed by #2660:** `$e2[2]` of `<math name="e2" extend="$r[1]"/>`, an iteration holding
  `$cc.x`, follows the case after each switch (DIAGNOSTICS-2.6); an option that is a group read through a
  reference (`<group extend="$g2"/>`, `copy`, `$g2`) beside one holding several gets `w0191` at load;
- **done by #2850:** an index after a pick or a case that may hold nothing (an empty group or
  option beside one holding something) is an info in the variants that pick the empty one, as
  after an empty `<else>`; when every one holds nothing, or only text, it is a warning in every
  variant. `w0191`'s and `e0095`'s advice through a group read by reference names the group too
  (`<group name="h" extend="$g"/>`, `$s.h.P.x`), as a name inside `g` is the copy's own. Leftovers
  #2854: a property after the empty pick (`$s.x`) is still a silent blank, `w0193`'s advice still
  names `$s.P.x`, and the advice when the options hold different sources.

Done by #2424 (instances) and #2431 (values). Diagnostics, each quoting what was written:
- **`doenet-w0188`:** an index after a group or instance that doesn't hold one component (#2518;
  it replaced the deprecation `w0179`, which gave the child);
- **`doenet-w0180`:** an index on something that takes none (`$sec[2]` of a `<section>`);
- **`doenet-w0181`:** past the end of a repeat, select, `selectFromSequence`, shuffle, sort or
  collect that stays a composite ("the `<select>` made only 2 picks"). Past the end of a list is
  silent (#1499);
- **`doenet-w0182`:** `$ss[1]` of a spreadsheet, pointing to `.cells`.

Pass-through took its new meaning with no compatibility mode: `$a[2][1][3]` became `$a[2][3]`.
Root names follow it (`r:1:2`).

Evidence: `T/copying/indexSelectsInstances.test.ts`, `T/copying/index_into_value.test.ts`.

**Done by #2472** (closing #2438; B26, B27, B28, B34):
- an extend or copy of an iteration indexes as the iteration: `$g[2]` of
  `<group name="g" extend="$r[1]"/>` is `$r[1][2]`, unless the group adds children;
- an index past an array's dimensions names nothing with `w0100` (`$P[1][1]` of a point,
  `$M[1][2][3]` of a matrix, `$poly.vertices[1][2][1]`). A math value is indexed at every level,
  so `$m[1][2]` of `((1,2),(3,4))` is `2`;
- list entries are indexed the same way, and `$l.value[2]` is `$l[2]` of a `<mathList>` `l`. `$l.coords[1]` is `＿` with
  `w0100`, as `$P.coords[1]` is. **Revised by D80:** an index after any property selects the
  entries of its value, so `$P.coords[1]` is `3` and `$pl[2].coords[1]` of a `<pointList>` an
  entry (done by #2844, closing #2702). `$l.coords[1]` after a list names the list's own
  property instead (D59, `w0200`);
- an index never reaches the `<setup>` a repeat adds;
- an index into a scalar entry of a `<mathList>` is missing with `w0100`, and refuses a write;
- an index past the content of an iteration that holds something other than one list or repeat
  is the deprecated child index, `w0104` (it used to be silent). Since #2518 it is `w0188`, or
  passes through when the iteration holds one component.

**Done by #2518** (closing #2478): `$nl[2][1]` of a `<numberList>`, `<textList>` or
`<booleanList>` entry, an extra index on an array entry named directly (`$line.point1[2][1]`),
`$pl[2].xs[1][1]` of a `<pointList>` `pl`, and an index into a selector's or sampler's pick give `w0100`.
`$pl[2].value[$one]`, with `one` a `<number>` holding 1, reads as `$pl[2].value[1]`. `<group extend="$r[1]"/>` of an iteration
missing at load follows it as it appears. Past the end, `$nl[4][1]` gives `w0100` (the entry type
decides), while `$ml[4][1]` stays silent. An alias of an array's first entry still selects among
the entries (`$P.x[2]`, `$P.x1[2]` is `x2`, `$ode.numericalSolution[2]`), as before.
**Superseded by D80** (the maintainer's decision on #2844; done by #2844): an index after an
alias of an array's entry, or after the entry named directly, selects the entries of that
entry's value, never the array's other entries. `$P.x[2]`, `$P.x1[2]` and `$P.x[1]` of a point
name nothing (`w0100`; an info where the reader can change the value, DIAGNOSTICS-2.2);
`$ci.selectedValue[2]` of a choice holding `(7,8)` is `8`; `$ode.numericalSolution[2]` names
nothing, and `$ode.numericalSolutions[2]` is the second solution.

Known violations:
- `w0181` is a warning even when the count comes from a value that can change, such as a repeat
  of `length="$n"`, which DIAGNOSTICS-2.2 makes an info (#2422).

Cost (Tier 3): `$m[i]` of a `<math>` is now a copy rather than a value reference, one more
component per reference (#2431).

Limits:
- **Deep property chains** (`$l.points[1].coords`, `$l.points[1].xs[1]` of a `<line>` `l`,
  `$Q.x.latex`, and after an entry of a list, `$pl[2].coords.latex`). **Decided (D19, December
  2026): they are a guarantee.** Each step after a property is a property of the value so far
  (PROPERTIES-1.1); a step that names nothing gets a single property's warning (`w0104`, naming the
  whole reference). A list's own properties come first (D59): `$l.points.x` is still `w0200`.
  Was `＿` with info `i0018` for anything past a coordinate after a property, and `＿` with
  `w0180` after an entry of a list. **Done by #2834** (closing #2810): the `XXX: restore` assertions
  in `T/copying/extend_references.test.ts` are back, and
  `T/tagSpecific/deepPropertyChains.test.ts` checks each case. Leftovers #2852 (levels and messages).

### NAMES-1.4: names inside a copy or a repeat's iteration are private
A copy brings its content's names into existence only beneath the copy's own name:

```xml
<section name="S"><math name="h">x</math></section>
<section copy="$S" name="S2"/>
<p>$h, $S2.h</p>
```

The copy holds a `<math>` named `h` too, but a bare `$h` still means `S`'s `h`, and the copy makes
nothing ambiguous. Reach the copy's `h` as `$S2.h`.

- **[probe]** A bare `$h` next to one or two copies or extends of `S` resolves to `S.h` with no
  warning. Typing into `S2.h` does not change it.
- **Evidence:** the Rust test `add_nodes_does_not_make_previous_resolution_ambiguous`
  (`RS/build_resolver.test.rs:89`), and the docs example "References in a copy's attributes".
- **JavaScript test:** `T/copying/unlinked copy.test.ts` "names inside a copy are reached only
  through the copy's own name (NAMES-1.4)", added by #2367. It checks that:
  - `$R.h` of an unnamed `<p copy>` inside `<section name="R">` names nothing;
  - `$R2.P2.h` and `$Q2.h` (a copy of a copy) resolve;
  - a bare `$h` beside the copies stays the original's.
- **Lists.** #2367 also brings copies of lists into line with this rule:
  - the source list's name no longer leaks into the copy (`$c.l` and `$c2.c1` name nothing);
  - `$c2.h` works for a copy of a copy;
  - `$c.h` works when written before the copy.

### NAMES-1.5: a reference resolves where it is written, among what is written
A reference's first name resolves only to components written in the DoenetML. Content a copy,
extend, repeat iteration or external document makes is reached only through the name of the
component that made it. This holds wherever the reference is, with no rule specific to copies.
The examples use this document:

```xml
<section name="S"><math name="h">x</math></section>
<section copy="$S" name="S2"/>
```

- **beside a copy:** a bare `$h` beside `S2` means `S`'s `h`, and `$S2.h` the copy's (NAMES-1.4);
- **in an attribute on a copy, extend or `<module copy>`:** the attribute resolves as any
  attribute does. It sees the children written inside the tag, but not the copied content. In
  `<section copy="$orig" hide="$h"><boolean name="h">true</boolean></section>`, `$h` is the inner
  `h`. `xmin="$xmin"` on `<module copy="$m">` resolves outside the copy, because the copied
  `<moduleAttributes>` are not written there. The module's *definition* is written, though: a
  `<module name="g">` at the document root puts its `<number name="xmin">` in the same scope as
  an outer `xmin`, so `$xmin` there is ambiguous (`w0105`), bare or in the copy's attribute.
  Write the copy where the intended `xmin` is nearer (#2470, closing #2403; D6 kept);
- **in a child added inside a copy:** it does not see the copied content. In
  `<section copy="$S" name="S3"><p>$h</p></section>`, `$h` is `S`'s `h`, as it would be beside
  the copy, and `$S3.h` reaches the copied `h`. That includes the names a source tag binds for
  what is written inside it (D48): with `<repeat name="r" for="1 2" valueName="v">`, a child
  written in `<repeat copy="$r">` doesn't see `v`. To use it, the copy writes its own
  attribute, which overrides the source's as any attribute written on a copy does:
  `<repeat copy="$r" valueName="v"><number>2$v</number></repeat>`.

The point of the rule is that how a reference resolves can be seen directly from the DoenetML
where it is written, with no logic about what a copy brings and no surprises.

Before #2401, attributes on a copy resolved from the copy's parent, skipping even the children
written inside the tag, and a child added inside a copy saw the copied content first.

**An attribute on a module's own definition** sees what is written inside the module.
`<module name="g" xmin="$a">` with a `<number name="a">` inside it finds that `a`. When the attribute
names the module's own attribute (`xmin="$xmin"`), it would depend on itself, and gives error
`doenet-e0055`. The module attribute keeps its own value, and the rest of the document renders.
Two forms are still a circular dependency that stops the document (DIAGNOSTICS-2.5): a self-reference
through another component (`xmin="$p"` with `<number name="p">$xmin</number>` inside), and
`xmin="$m4.xmin"` on `<module copy="$g" name="m4">`.

- **Docs:** `concepts/references.mdx` "References in a copy's attributes".
- **Tests:**
  - `T/copying/extend_references.test.ts`, "a reference resolves where it is written, among what
    is written" (#2401), and "references in a copy's attributes resolve where the copy is
    written";
  - `T/tagSpecific/module.test.ts`, "sees what is written inside the module", "refers to the
    module's own attribute", and the NAMES-1.5 tests before them;
  - Rust: `copied_content_is_found_only_through_the_copy` (`RS/build_resolver.test.rs`).
- **Code:** the resolver records names that reach copied content (`copied_names`) and skips them
  in `search_parents`, so they are reached only by a path step through the copy's name.
  `ModuleAttributes.js` gives a module attribute's reference the `<moduleAttributes>` as its
  origin.

**Names in the arguments of a function reference that names nothing (decided, D40; #2489).** In
`$$f(<math name="m">x</math>)` where `f` names nothing, `m` is still made, as if written in a
`<setup>`: `$m` is `x`, and an outer `m` in the same scope makes it ambiguous (`w0105`), as a
`<setup>` name would. **Done by #2518** (closing #2489): `ref_expand.rs` puts the arguments in a
`<setup>`, and `compactify`'s redirect of their names is gone. Accepted consequences: that setup
takes a position among its parent's children, so a stateful sibling after it gets a new
`stateId` (state saved before it doesn't reload into it, which is fine: SAVING-2.3), and a choice in the arguments counts
toward the document's variants, as one in a written `<setup>` does.

### NAMES-2.1: an attribute resolves as if it were written in a child of its tag
The search order is NAMES-1.2's nearest scope, from a child and from an attribute alike:
1. the component's written descendants;
2. the component's own name, ahead of a same-named sibling;
3. outward.

In `<p hide="$h"><boolean name="h"/></p>`, `$h` is the inner `h`. In
`<point name="P" styleNumber="$P.x">(2, <number name="P">3</number>)</point>`, `$P` is the inner
number. Tested on ordinary elements and on copies by #2401.

### NAMES-1.6: content from outside the document is sealed
- Names inside content loaded with `copy="doenet:…"` are invisible to the document, and the
  document's names are invisible to it.
- You reach in by naming each document's root in turn: `$s.s1.s2.p3`. Each path part crosses
  at most one document boundary.

This is the one place where "pasted DoenetML" deliberately does not hold, and that is
principled: shared content is a sealed scope.

Evidence: `T/copying/external_references.test.ts`:
- `:97`, three source documents;
- `:159`, fails without the parent name;
- `:221`, local names supersede external ones;
- `:272`, external content cannot see local names;
- `:324`, `:364`, `:409`, extend and copy of external content.

### NAMES-1.7: a cycle stops and is reported
These are reported as circular dependencies, and loading never hangs:
- a component that extends itself or its ancestor;
- a self-referential attribute;
- mutually recursive texts.

Today there are two failure modes (DIAGNOSTICS-2.5):
- Composite cycles report a diagnostic, and the rest of the document loads.
- State-variable cycles throw. The whole document fails to load, and
  `<p name="p" copy="$p"/>` reports an internal `<_copy>` (**[probe]**).

A copy of a component that references itself loads too (#2412, closing #2405, B15):
`<section copy="$S"/>` of `<section name="S"><p>[$S]</p></section>` reports `doenet-e0005` and
renders, and a copy of a point whose label holds `$P` shows its own coordinates.

A loop among composites that keep re-queuing each other is reported too (#2425, B21): the
composites on the loop get `doenet-e0005` at their positions and stop updating, and the rest
renders.

**Done by #2471** (closing #2439, #2453, #2430, #387): a reference cycle through what is
written is found at load, over every branch and option, the same in every variant. Each
reference on it is `doenet-e0005` where it is written, and the rest renders. An edge is a
reference to a whole component, an index into a `<math>`, a composite or branch to its children,
and a tag made from its children (math, text, number, boolean, label, `m`, the lists, inline
containers). A property, an attribute, an index into a composite, list or scalar, `<setup>`, and
a component's own `<label>` are not edges, so `$P` in a point's label stays allowed (#1384).
B29 (`<math name="m">(1, $m[2])</math>`), B32, B40, `<math name="z" extend="$z"/>` and two maths
reading each other are now `e0005` at load.

**Done by #2513** (closing #2473): the edges `W/utils/dast/referenceCycles.ts` adds, each an
`e0005` at load at every reference on the cycle, in every branch and variant:
- a property made from what is written (`<number name="n">$n.value</number>`), from the table
  `PROPERTIES_READ`. A property not made from it (`$x.hide`) is no edge;
- an input's starting value (`<mathInput name="mi" prefill="$mi.value"/>`, `bindValueTo`,
  `preselectChoice`, `initialValue`; `INPUTS`);
- an index into a composite or list of values reads what it is made from: its attributes
  (`<sequence name="a" from="1" length="$a[1]"/>`), a case's `condition` and an option's
  `selectWeight` (`MADE_FROM_ATTRIBUTES`), but not what is written in it, so
  `<group name="g">…$g[1]…</group>` stays valid;
- an index component, an index into a `<mathList>`/`<numberList>`, and an index into a tag
  written with `extend` (no longer an internal error). **Revised by D79:** an index into a list
  reads the entry it names and what decides its place, not the whole list, so an entry may read
  an earlier entry of its own list (`<numberList name="L"><number>3</number><number>$L[1]+1</number></numberList>`
  is `3, 4`, as in 0.7). **Done by #2696** (closing #2685). #2704 fixed a `<textList>` entry
  reading its own list beside a `<sequence>` (it stopped the document) and counts a property or
  an index from a value as one entry. #2708 (PR 69) places each entry by the counts of
  the children before it, also in a list holding lists, and reads point and vector lists one entry
  at a time; the load check reads the counts the DoenetML decides (a written `<sequence>` length, a
  list written in a list), and one per-entry variable keeps the cost near what it was (#2697,
  closed). **Left** (#2699): a property reference leading back to the list is found only by the
  run-time backstop;
- a name every branch declares (`branchReads`). A reference inside a branch reads only its own
  branch's names, so two cases reading each other's names stay valid;
- a tag whose content is its children (`<p>`, `<div>`, `<section>`, `<li>`, `<title>`;
  `CONTENT_FROM_CHILDREN`). A point's or input's `<label>` still isn't, so `$P` there stays
  allowed;
- a `copy` or `copyWithState` in what it is of becomes the `_error` at load.

A section whose title is on a cycle shows its default title. A v0.6 document holding one of these
cycles in a case not shown keeps its `<copy>` tags in the converter.

**Done by #2618** (#2614 item 2): a section's number waits for the composites before it that may
make a section (a composite that, by the DoenetML, can make none is marked and passed over). So a
reference to a section's `sectionNumber`, `enumeration`, `title` or `titlePrefix` has an edge to
the *expansion* of each composite its numbering waits for: what the composite is made from, not
the values of what it holds. A cycle through it is `e0005` at the reference, and the rest renders:

```xml
<repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence>   <!-- e0005 at $s.sectionNumber -->
<conditionalContent condition="$s.sectionNumber = 1"><p>first</p></conditionalContent>  <!-- loads -->
<section name="s"/>
```

**Done by #2625** (DIAGNOSTICS-2.5, #2623 item 1): a circular dependency thrown while the document loads is
caught once. One authored node on the cycle is blamed (a reference to a section's number on the
cycle, else the first reference or composite, else the first component written), and the
document is rebuilt with it as `e0005`; the rest renders. Every shape the load check missed now
loads this way: `$r[1].x` of a point reading `$s.sectionNumber`, `$cc.hidden` with
`hide="$s.sectionNumber=1"`, a composite in a section reading its own `$s.title`, a `<collect>`
inside the group it collects from, and the seven shapes #2515 listed (`$n.hide` in `n`, `$P.x`
in `P`, `$l.slope` in a line through a point reading it, …). A generated differential test pins
the section-number check against the run time (`sectionNumberingDifferential.test.ts`).

**Done by #2639** (DIAGNOSTICS-2.5, closing #2633):
- a section's number has a load-time edge only to what a composite *counts* (a
  `<repeatForSequence>`'s `from`/`to`/`length`, a `<repeat>`'s `for`, a `<select>`'s
  `numToSelect`). A `condition` or `selectWeight` that can only choose a case gets no edge: the
  run time settles, reports a loop at the composite, or throws and the backstop blames the
  reference. The differential test now asserts no false `e0005` in its sample;
- the backstop repeats, up to 5 rebuilds, so up to five independent cycles at load are each
  `e0005`;
- in a chain of copies, the copy that writes the attribute the cycle runs through is blamed;
  within one attribute, the reference the run time names on the cycle.

**Known violations:** a cycle that appears only after an update, or that the load never reaches
(a hidden point reading its own coordinate in a repeat, read later), still stops the document
(DIAGNOSTICS-2.5, for the cells core); so does a sixth independent cycle at load. In
`<group name="g" hide="$g.hidden"><number name="n" hide="$n.hidden"/></group>` only `$n.hidden` is
reported.

Known violations:
- **fixed by #2547** (#2515's eight items, #2521 item 4), each `e0005` at load, with the attributes
  and properties that count found by running every one: an attribute a value is made from
  (`ATTRIBUTES_READ`: `<math simplify="$m=1">`, `$$f($n)` through `<evaluate>`); a literal index
  into a composite in its own content, also followed by a name (`$r[1].m`, `for="$r[1].v"`); a
  graphical component read as content in its own `<label>` (`<label><p>$P</p></label>`; a bare
  `$P` in the label stays valid); a text or boolean list holding an index into itself; an
  answer's response in its own award (`ANSWER_PROPERTIES_READ`; `$a.submittedResponse` stays
  valid); an input prefilled from the list entry it makes; a branch condition reading a name its
  container declares; an index into a `<shuffle>`/`<sort>` in its own children; a list-form
  `<collect>` inside its own source;
- **now `e0005` at load through the load backstop** (#2625, DIAGNOSTICS-2.5; checked after #2639): a shape
  whose points read the shape (`$p.vertex1`, `$l.slope`, `$a.radians`, `$P.x` in `P`, a point
  constrained to a line through it), `$n.hide` in `n`, and a non-literal index into a composite in
  its own content (`$r[$n]`). Left for the cells core: a composite-form `<collect>` in its own
  source, an error only after load when it is in a case shown later;
- **fixed by #2645:** `<point name="a"><label>$b</label></point><point name="b" extend="$a"/>`
  hung the worker; `$b` in the label now reads `b`'s value (VALUES-2.2), so it loads, both labels
  showing the coordinates. `<group name="s">$ls[$i]</group>` shown by `$s` is `＿` only while `i`
  is past the end of `ls`. Two components each reading their own `hidden` in `hide` are both
  `e0005` at load;
- **fixed by #2660:** a cycle through a `<caption>`, and through each container whose content is
  its children (`<figure>`, `<table>`, a row or cell, `<hint>`, `<feedback>`, `<graph>`, …), hung
  the worker; it is `e0005` at load. Cycles through `fixed` and `fixLocation` are both found. A
  point made with `copy` in its own label loads;
- **done by #2850:** a group extended with children of its own in an option or a template loads
  (the children are the extend's own and shadow nothing); a composite between the container and
  the tag, and a point's own label in a container (`$q` in the label of a point in `<p
  name="q">`), are `e0005` at load, also in a case not shown. A point extended in a `<p>` read in
  a `<text>` in a label is a true cycle (the copy of the `<p>` holds the point, label and all),
  as the run time finds it too; `$q.text` there is none. The copies a copy makes are followed
  apart from values, through a `<group>`, a `copy` of any tag, a tag extending a container, a
  `<collect>` (also of what a copy or another `<collect>` in what it collects from makes) and an
  index into a `<repeat>` or a `<collect>` or an extend of one (`$r[1]`), so a copy of `q` made so
  in that label, which ran away or overflowed the stack, is `e0005` at load; what reads the
  value of a tag reads no label in it, so `$t` of `<text name="t">$q</text>` in the label of a
  point that `q` holds or extends is no cycle, nor is `$t` in a `<text>` in `q` (a `<text>` drops
  a `<p>`); where a value is read, a reference to a `<sort>`, `<shuffle>` or `<collect>` reads
  each point it makes as its value, and a `<sort>` of values made a list, one in error, or an
  `extend` of a `<module>` (or of an extend of one) setting a module attribute copies nothing,
  so none of these is a cycle there. Leftovers #2854 (an index into an extend of a
  `<module>`, and a copy of a `<callAction>` or `<updateValue>` with its label, still run away;
  a run-time guard is proposed there);
- **left** (#2854): `disabled` and `styleNumber` cycles report one of two (a `<p>` in a
  `<panel>` threw; `<panel>` is removed by #2681);
- a loop where no composite can be singled out still stops the document (#2425).

Tests: `T/diagnostics/circularReferences.test.ts:27-67` (asserts `rejects.toThrow`), `:115-175`,
`:755`. A reference to a point inside its own label is allowed and means "my value" (#1384).

How a cycle is reported (which component is blamed, the order of the
reports) is Tier 3.
