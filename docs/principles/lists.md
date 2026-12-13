# Lists and collections

Lists (`<list>` and the typed lists), what a tag gathers or repeats seen as a list, `<sort>` and
`<shuffle>`, list entries, and a list written as text.

Part of the [DoenetML principles](README.md). `LISTS-1.n` are Tier 1, author guarantees;
`LISTS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### LISTS-1.1: several items a tag repeats, picks or gathers show separated by commas; a `<group>` only with `displayWithCommas`
The items of `repeat`, `repeatForSequence`, `select`, `collect`, `sort`, `shuffle`, `sequence` and
the value lists are separated by commas. That applies in text, on screen, and inside `<math>`.
- `asList="false"` turns it off. **It only changes how the list is shown, never what it is**
  (D82, decided December 2026; TYPES-2.1): in a math, `(<sequence asList="false"/>)` is the tuple of
  its items, as with commas, not their product; outside brackets a list is the same type mismatch
  either way (D81).
- `<group>` and `<module>` are never lists: `asList` puts commas between their items when shown,
  and their value is their content either way (D46 item 7, PLACEMENT-1.1). **Known violation** (#2747):
  `<math><group asList><math>x</math><text>t</text></group></math>` is the math list `x, t`, and
  in brackets the tuple `(x, t)`, where they are `x·t` and `(x·t)`.
- **`asList` is to be renamed `displayWithCommas`** (D92), a display setting only; until the cells
  core, `asList` is read as it with a deprecation warning.
- **In `<m>`, `<me>` and `<md>` (an `<mrow>`), a list shows its items separated by commas**
  (decided December 2026): `<m>$l</m>` of `1 2 3` is `1, 2, 3`, of a number, text or sequence
  likewise, and `<m>($l)</m>` is `(1, 2, 3)`. An `<m>` shows LaTeX and computes nothing (D46),
  so a list there is shown as if its items were written there, not judged as a type:
  `<m>$l + 1</m>` shows `1, 2, 3 + 1` with no diagnostic, where `<math>$l + 1</math>` is a type
  mismatch (D81). Since this is display, `asList="false"` applies there (items with spaces,
  not commas), unlike in a `<math>` (D82). An empty list shows nothing. Already so on main
  (`mathdisplay.test.ts:165`, sequences in an `<m>`).
- `conditionalContent` has no `asList` at all.

So a composite is not literal paste:

| Written | Result |
|---|---|
| `<math><repeat for="2 3" valueName="v">$v</repeat></math>` | `2, 3` |
| the same with a `<group>` | `2 * 3` |

(**[probe]**)

### LISTS-2.1: commas in nested lists, and the whitespace around them
Sub-rules, from `T/baseComponent/compositeCommas.test.tsx`, whose header lists them:
- **The innermost composite decides** (`:102`).
- **An inner composite is one item of the outer list** (`:122`).
- **Each repeat iteration is one item.** A two-component template gives `ab, ab` (`:139`).
- **One item that cannot sit in a list turns commas off** (`:175`).
- **Empty composites and hidden items are skipped** (`:211`, `:228`).
- **Whitespace becomes the comma** (`:241-300`).
- **References keep the commas** (`:301-382`).
- **Inside `<math>`, a list next to a non-delimiter is wrapped in parentheses** (`:403`).

Code: `compositeLists.ts` in `@doenet/utils`, used by four consumers: the renderer, `text.ts`,
`parseMath.ts`, and the prototype FlatDast.

Small inconsistencies:
- `<group>` defaults to `asList="false"` while every other multi-item composite defaults to
  true (D19).
- Lists used to treat a hidden child three different ways. Since #2368 every list leaves it out
  of what is drawn, and still counts it as a value (D29).

The rule worth stating is: "`hide` affects display, never the values a list holds" (D29).

### LISTS-1.2: a list is read, shown and indexed as its entries
Any parent reads a `<mathList>`, `<numberList>` or `<sequence>`, or a collect, sort or shuffle of
values, as one child per entry. `$l[2]` is the second entry. A write to an entry goes to its
source: a `<mathInput bindValueTo="$s[1]">` on `<sort>5 3 1</sort>` changes the 1, and the result
re-sorts.

Evidence:
- `T/tagSpecific/listcomponentvaluelists.test.ts:36`, `:113`, `:152`, `:253`, `:843`;
- `listcomponents.test.ts:71`;
- `listcomponentcollections.test.ts:93`, `:374`, `:569`, `:674`;
- `sort.test.ts:966-1006`.

### LISTS-2.2: whether a list is built as one component or as its items is invisible
Building a repeat, collect, sort or shuffle as a list component must not change anything an
author can observe:
- values, text and commas;
- drags and saved state;
- variants, and the random draws that come after it.

Evidence: `repeatValueLists.test.ts:57-95` (`compare`, which loads each document both ways),
`repeatPointLists.test.ts`, `fixedFalseDrags.test.ts`, and `repeatTemplateLists.test.ts:276`,
`:311`, `:362`.

This invariant exists only because main has two mechanisms. A core that stamps templates needs
neither the dual implementation nor the guard list of about 40 forms that must stay composites
(`repeatValueLists.test.ts:836-920`). Keep the observable expectations and drop the "which form
was built" assertions.

**Conformance matrix** (#2719, item 1 of #2712): `collections.test.ts` in the worker's
`src/test/conformance/` runs every source of several things (18, with 3, 2, 1 and 0 items, a
reference to each and an index into each) against every behavior below, each cell asserting what
the principles say. A gap still open is an `it.fails` group that names its principle; the fix
that closes one removes it from `gapOf`. Gap 1, a list in a math, closed by #2733 (248 cells); gap 9, a sort or shuffle typed at load, by #2758 (14 cells). Gaps 4–6, 8 and 10 by #2787 (closing #2732), and `$P.xs[1].text` by #2834 (#2810). A list a property makes has a list's own properties, not its owner's: `$P.xs.hide` names nothing (`w0200`, suggesting `$P.hide`; decided December 2026, #2794 item 2, done by #2833). `$P.xs[1].text` is the entry's text, as `$v.xs[1].text` is of a vector's `xs` (D19, done by #2834). A name, ambiguous name or property proved to name nothing is an error (`e0104`–`e0106`, DIAGNOSTICS-2.7, done by #2855, part of #2674). Open gaps: an index past the end, and the rest of #2674.

### LISTS-1.3: one thing or many things
> **What an index, a name or a property after a tag reaches depends on what the tag is to you,
> not on how it is built.**
> - **One thing** (a point, a vector, a matrix, a math holding a tuple) has its own properties.
>   An index reaches an entry of its value.
> - **Many things** (a list, a sequence, a collect, a sort or shuffle, a repeat, a select of
>   several): an index picks an item. A name or a property after it is the tag's own
>   (`$r.numItems`, `$r.hide`), never an item's. To reach into an item, index it: `$r[2].P`,
>   `$pl[1].x`. This holds even when it happens to hold one item.
> - **One shown thing** (a `<conditionalContent>`, and a `<select>` or other random chooser that
>   picks one) stands for what it shows: `$cc.x` is the shown case's `x`, and `$s.P` the pick's
>   `P`. A name must be declared in every case or option (CHOICES-1.5).
> - **A `<group>`** holding one component stands for it. Holding several, name the one you mean.
>
> Which of these a tag is comes from the tag as written, never from how many items it holds as
> the document runs. So `.x` after a tag always means the same thing.

How this is built from smaller rules is Tier 2: an item of a repeat, select or conditional is a
*wrapper* (an iteration, a pick or a shown case), as a `<group>` is. A conditional and a
one-pick chooser stand for their one wrapper, which stands for its component (LISTS-2.4). Authors
don't need the word.

**Reaching into every item later.** If authors need a property or name of every item, it will be
written as a slice, `$r[:].P` or `$pl[:].x` (D59), so a name or property after a collection stays
free for the collection's own (such as `maxNumber`, if attributes are exposed one day).

The kinds, precisely (Tier 2):
- **One thing:** a point, vector, coords, a math holding a tuple or vector, a matrix, a math or
  matrix input, and `<solveEquations>`. A set would be one thing with no index.
- **Many things:** the lists (`<mathList>` … `<intervalList>`), `<sequence>`, the random
  selectors and samplers with `numToSelect` (or `numSamples`) written as anything but a literal
  `1`, the list operators, `<collect>`, `<sort>`, `<shuffle>`, `<repeat>`, `<repeatForSequence>`
  and `<functionIterates>`.
- **One shown thing:** a `<conditionalContent>`, and a `<select>` or other random chooser with no
  `numToSelect`, or a literal `1`. It is not a collection (CHOICES-1.8): an index after it reaches into
  what it shows, as after a `<group>` of one (`$cc[2]` of a shown `(1,2)` is `2`), and through a
  case or pick of several it names nothing. It has no `numItems`. **Done by #2679** (closing
  #2673). A select written with `extend`, or with `copy` and no `numToSelect`, of a one-pick
  select picks one too, and a copy writing `numToSelect="1"` is read as one at load (done by
  #2698, closing #2682). The editor follows the source too (done by #2739).
- **Wrappers:** `<group>`, an iteration, a pick and a shown case. A wrapper is not indexable
  itself (LISTS-2.4).

Whether a tag is built as a composite or a list component never changes which kind it is
(LISTS-2.2).

### LISTS-2.3: a collection is indexed by item; a name or property after it is its own
- **Index:** an item (NAMES-1.3): `$r[2]`, `$r[2].P`, `$pl[1].x`. The item reached is the component
  itself, with all its properties, so what follows an index works as on the item named alone:
  `$g[2].list` and `$g[2].list[2]` of a `<mathList>` entry `(3,4)` are `3, 4` and `4`, as
  `$w.list` and `$w.list[2]` of a `<math name="w">` are, and `$g[2].xs` names nothing, as `$w.xs`
  does (a math has no `xs`). **Done by #2696** (closing #2684). `$g[2].matrix[1]` (a row) and
  `$g[2].xs`'s `w0104` follow the math written alone since #2704. Decided (D80): an
  index after any property whose value has entries selects them, so `$pl[2].coords[1]` is `3`,
  as `$P.coords[1]` is (done by #2844, closing #2702; both were `w0100`).
- **Property:** the collection's own, never an item's. Its own properties are `numItems`
  (entries, iterations, picks), the settings every component has (`hide`, `fixed`, `disabled`),
  and the properties the tag declares for itself. `$pl.x` of a `<pointList>` names nothing, with
  a warning suggesting `$pl[1].x`.
- **Name:** names nothing after a collection, with a warning suggesting an index: `$r.P` →
  `$r[1].P`. Names inside an item are reached through the item (NAMES-1.4).
- **A one-shown-thing tag** (a `<conditionalContent>`, a one-pick chooser) is not a collection
  for this: a name or property after it reaches the shown component, through its wrapper
  (LISTS-2.4). A name must be declared in every case or option, with one type (CHOICES-1.5). When
  options or cases differ (some holding one component, some several), a property after it works
  only for some, so the author gets a warning at load naming the ones that hold several
  (#2520 item 1).
- **Later:** every item's property or name would be a slice, `$r[:].P` (D59). Not implemented.

**Reverted by D59** (decided November 2026): D41 decision 1 had a name or property after a
collection reach into every item (`$pl.x` was `1, 3`, `$r.P` every iteration's `P`). Authors
found that confusing: `$r.fixed` was the repeat's own but `$r.x` each item's. #2565 and #2611
implemented it; the work to remove it is #2626.

**Done by #2565** (closing #2523 and #2271):
- `numItems` is on every collection, in both builds (`W/utils/numItems.ts`), and wins over an
  item's property of that name.
- A name after a collection is each item's: `$rmix.P`, `$rmix.P.x`, `$s.P.x`, `$c.P` of a collect
  holding `P` more than once. After a select of several it follows the every-option rule at load.
  **Reverted by D59** for collections (#2626); it stays for a one-pick select and a conditional.
- An item lacking a property gives a blank with `w0192` at load, for repeats too (`$rmix.x` over
  a point and a text is `1, ＿, 2`). **Reverted by D59** for collections: `$rmix.x` names nothing.
- A collection's settings are its own (`$s.fixed`, `$r.fixed`).
- A collection's attributes are not properties (`attributesAreProperties = false`): `$c.maxNumber`
  of a collect is each item's. A collect, sort or shuffle built as a list no longer inherits that
  list's aliases (`$cp.numPoints` of a `<collect componentType="point">` names nothing).
- A tag of a property after a collection of several is `e0064`, like a tag of the collection
  (`<point extend="$s.x"/>` was `(0, 0)`).

**Kept by #2565, for a decision (D41):**
- the older count names on authored lists (`numComponents`, `numPoints`, …);
- attributes that a reference page documents as properties: an authored list's `maxNumber`,
  `unordered` and `mergeMathLists`; `<tally>`'s `categories`; a sampler's distribution (`mean`,
  `variance`, …).

**Known violations** (#2569):
- **fixed by #2636** (D59, closing #2626): a name or property after a collection is the
  collection's own. Anything else names nothing, with **`doenet-w0200`** at load suggesting an index
  in the item's spelling (`$pl.x` → `$pl[1].x`, `$r.P` → `$r[1].P`, `$r.X` → `$r[1].x`). A tag
  made from one (`<point extend="$pl.x"/>`) is missing. A list's `text`, `latex` and `value` were
  its entries read together, not its own, so they name nothing too (`$ml.text` → `<text>$ml</text>`).
  A collection reached through a branch or an item (`$cc.r.P`, `$o[1].t.T`) follows the same rule,
  with CHOICES-1.5's every-branch rule deciding what a name in branches names. A name written inside a
  list, sort or shuffle is still that component (`$pl.P`). An action's `target="$r.mi"` names
  nothing. The older violations (a name each item lacks, `$c.P` latching onto one item) went with
  the per-item reach;
- **fixed by #2644** (closing #2638): two indices into an item holding a branch container that
  holds a list (`$o3[1][1].x`) name nothing, with `w0200` suggesting `$o3[1][1][1].x`; a name from
  a repeat or a select of several in a sort, shuffle or list (`$so.P`) is `w0200`, not `w0105`
  or a silent blank; a name that is an item itself (`$c.A` of a collected `A`) is told `$c[1]`,
  which works; nothing more is reported after an error (no `w0180` naming `<_error>`, no `w0200`
  beside a cycle's `e0005`); `w0191` speaks of a pick or the shown case, not each pick;
- **left** (#2652): `$g.P[1]` through a group holding a list is a silent blank, and so is
  `$r[2].g.P` from outside a repeat; some suggestions name nothing (`w0193` suggesting an internal
  tag, `w0200` for an index past what exists);
- `<collect fixed|disabled|hide>` passes these to the collected copies, so they aren't the
  collect's own;
- **fixed by #2624** (D51): a collection's own property spelled in another case (`$r.numitems`,
  `$g.Fixed`) names nothing in both builds, with a suggestion of `numItems` or `fixed`;
- a name after a collect differs between the builds (LISTS-2.2).

### LISTS-2.4: a tag holding one component stands for it; holding several, it only holds them
A wrapper is a `<group>`, or an item a repeat, select or conditional makes: an iteration, a pick
or a shown case. Authors see a `<group>` (LISTS-1.3's last bullet); the others they meet only as
"what you write for an item".
- **One component:** a tag, an index or a property after the wrapper applies to that component
  (`<math extend="$g"/>`, `$g[2]`, `$g.x`), and so does a bare reference where a value is read
  (`<math>$g</math>`; proposed, REFERENCES-1.3). Where content is shown (`<p>$g</p>`), a bare reference
  shows the wrapper's content again, an input as a linked input, whatever the count. "One component" ignores blank text, comments and a
  `<setup>`, and is decided at load (NAMES-1.3).
- **Several:** reach a component by name (`$g.P`). An index or a property after the wrapper names
  nothing, with a warning that says to name the component.
- **None:** the wrapper shows nothing, bare or by reference: an empty `<group>` or case says
  nothing is there (VALUES-1.2). A tag made from it (`<math extend="$g"/>`) is missing, since a tag needs
  one component (D37), and an index into it names nothing.
- **Its own settings** are its own either way: `$g.hide` is the group's.

**Done by #2547** (`W/utils/wrappers.ts`): a property after a wrapper of several names nothing,
with **`doenet-w0193`**, which names a child that has the property (`$g.A.x`), or suggests
`name="P"`, or writing a lone reference as a tag with a name. Its level follows DIAGNOSTICS-2.2: a `<group>`
the author wrote is a warning; when every option or case holds several, it is `w0191` at load. A
wrapper's own settings are its own: `$g.fixed` of a group of several is the group's (it was each
child's run together).

**Done by #2565** (#2548 items 1–5 and 7):
- `<group name="g">$r</group>` then `$g.x` is `$r.x`, with commas;
- a repeat whose template holds several gives `w0193` at load, also with 0 iterations;
- an `<option>` holding only a reference counts as what it names;
- a property some iterations lack through a `<conditionalContent>` gives a blank with `w0192`;
- `$r[1].x` at 0 iterations gives `w0181` live as after a reload.

**Done by #2644** (#2638 item 5): a `<group>` holding only a list stands for it for a name:
`$g.P` of `<group name="g">$pl</group>`, with `P` written in `pl`, is `P`, as `$pl.P` is (D59
decision 8). This holds when the group holds `<pointList extend="$pl"/>`, and in each iteration
of a repeat holding the group and the list.

**Known violations:**
- (#2569, from #2548 item 6) a reference whose one item goes away keeps its value in a `<text>`,
  a `<math>`, an attribute or `bindValueTo`, where a `<p>` and a reload show nothing;
- **done by #2670** (closing #2649; D64, D77): a `<group>` made from a collection, a list
  included, is `e0065` at load, naming `<group>$r</group>` or `<repeat extend="$r"/>`; so is one
  made from one component that isn't a composite, also as a property or a list's entry. #2683
  (closing #2676) added a one-pick chooser (`<group extend="$sfs"/>`), a name after an index
  inside a case, and checked the list forms of `<collect>`/`<sort>`/`<shuffle>` (LISTS-2.2).
  `<repeat extend="$cc"/>` and `<repeat extend="$cc.r"/>` are `e0071` (D78.1): a tag that makes
  its content is made only from a reference that always names the same written tag; show it
  (`$cc.r`) or, once `<list>` exists, `<list extend="$cc.r"/>`. **Done by #2683**, also through an
  iteration or a copy holding the branches (`$outer[1].cc.r`, `$sec2.s.r`). **Left** (#2686): a
  copy of a section reached through a case, and `$cc[1].r`, are allowed with no message.

### LISTS-2.5: `<sort>` and `<shuffle>` take one type, decided at load
- A child that is a list or a collection is flattened into its items, so several lists sort
  together.
- A wrapper is not flattened. A `<shuffle>` of wrappers shuffles them as units; a `<sort>` of
  wrappers with several components is an error, having nothing to compare. A wrapper with one
  component stands for it.
- **Lists are one-dimensional, and the forms that would make a list of lists are errors at load**
  (D93; two-dimensional lists may come later, #2846): as an item of a `<list>` (and the typed
  lists), a `<sort>` or a `<shuffle>`, a `<group>` holding one list or other collection, a
  `<group>` holding text the list would split into several entries, and a collection each of
  whose items (an iteration, a pick) holds one collection, such as `<list>$r</list>` of nested
  repeats. A list written directly in a list is joined, as before. Not done yet (#2847).
- Items of more than one type (a number and a text; a math and a group of several) are an error
  at load. Integer, number and math count as one type (D44).
- **Every list has a type, also when empty** (D46 part 1 item 16); a `<list>` with no `type` and
  no items is a list of maths. An empty list adds no items (D82) but takes part in every type
  check with its type: `<list>$e <text>hi</text></list>` of an empty `<list name="e"/>` is
  `e0076`, as is an empty `<textList>` beside an empty `<numberList>`. A reference that names
  nothing (`$nothing`) is not a list: it is a blank of no type. **Decided** (D46 item 16 amended, #2735; done by #2753): a `<list>`
  with no `type` and nothing written, written as an item of a list, takes that list's type
  (`<list>$a $b <list name="l2"/></list>` of texts makes `l2` a text list).
- **An input written as an item is an error** (`doenet-e0100`, D46 part 2 item 1, amended): an
  input is shown where it is written; a reference to it (`$mi`) is its value and may be an item.
  The same holds for every tag that reads its children rather than showing them (REFERENCES-1.3): a
  written input is never read as its value.
- **What a type is** (D46): a **value** (`<math>`, `<number>`, `<text>`, `<boolean>`, a reference to an input)
  has its value's type; an **object** (`<point>`, `<line>`, `<atom>`, `<answer>`, …) has its tag,
  with the tags built on it; **content** (`<p>`, sections, `<feedback>`, `<graph>`, `<image>`,
  `<table>`, `<m>`, `<label>`, and a wrapper of several) is one type. A `<sort>` of objects or
  content needs `sortByProp`; without it, it is an error at load.

**Done by #2565** (`W/utils/dast/reorderedItemsAtLoad.ts`), for `<sortIndices>` too:
- items of more than one type are **`e0076`**, and a `<sort>` of a wrapper of several is
  **`e0077`**, which suggests a `<collect>` or the name to sort by (`<sort>$r.n</sort>`). The sort
  or shuffle shows one `_error`;
- a `<shuffle>` moves a wrapper of several whole (`5 6, 1 2, 3 4`). This changes the variants of
  documents that shuffle groups (accepted; CHOICES-2.11);
- blanks are kept and placed last (`<sort>$nothing 3 1</sort>` is `1, 3, ＿`; VALUES-1.2);
- text beside components is read as their type, where it reads as that type
  (`<sort><math>d</math> a <math>b</math></sort>` is `a, b, d`).

**D46's kinds done by #2599** (closing #2570; `W/utils/componentKinds.ts`, `kindOfComponentType`):
- each author tag declares its kind (`static isValue`, `static isContent`; everything else is an
  object), and a test lists every author tag with its kind, so a new one must be placed;
- **an input stands for what it holds**: a `<mathInput>` is a math, a `<textInput>` a text, a
  `<booleanInput>` a boolean. A sort, shuffle and the list operators (`<argMin>`, `<tally>`, …)
  compare an input by its value, where they used to drop it;
- an object's type is the first author tag in its class chain that is still an object: a
  `<triangle>` or `<rectangle>` is a `<polyline>`, a `<circle>` a `<curve>`. A `<matrix>`,
  `<interval>`, `<subsetOfReals>` and `<periodicSet>` are objects, though built on `<math>`;
- a `<sort>` or `<sortIndices>` of content, or of objects other than points and vectors, without
  `sortByProp` is **`doenet-e0080`**, which suggests `sortByProp="text"` for content;
- `e0076` for an `<m>` beside a math (or a `<label>` beside a text) says to wrap it in
  `<math>` (or `<text>`), and an `<m>` whose LaTeX isn't math gives **`doenet-w0196`** when it is
  read as math.

**Fixed by #2602** (TYPES-1.1): a `<slider>` and a `<choiceInput>` are values of their load-time type,
so a `<choiceInput>` of text choices beside a `<number>` is `e0076` at load (it sorted `10` before
`9`).

**Known violation** (#2581): a `<math>` whose own content doesn't parse (`<math>(((</math>`) is a blank with no diagnostic. The same holds for written text read as math elsewhere, which D46 item 8 (amended) makes more common: `<indexOf target="x²">x² y</indexOf>` is `0` with no hint. Written text, so a warning (DIAGNOSTICS-2.2): it can't be read as math; write `x^2`, or `type="text"` to compare it as text.

**Known violations** (#2569):
- **fixed by #2599:** `<sort><p>b</p><p>a</p></sort>` showed nothing, silently; it is `e0080`;
- not checked at load: a `copy` with another `type`, a wrapper of several the DoenetML doesn't
  reveal, and items whose type isn't known at load (a `valueName`, until D44 and TYPES-1.1);
- text beside a reference isn't read as its type: `<sort>$A (0,1)</sort>` with `A` a point is
  `e0076`, where a written `<point>` works (TYPES-2.1 types `$A` at load);
- `e0077`'s suggested `<collect>` names one tag, so for a group of a `<number>` and a `<math>`
  it collects only some;
- `<sort sortByProp="atomicNumber">$g</sort>` of a `<group asList>` of atoms is now `e0077`.
  The fix is `<collect componentType="atom" from="$g"/>`; under D46 part 1 it becomes a
  `<list>` of the atoms, one tag that also replaces the typed lists.
- points of different dimensions in a sort are `(1, 2, 0)` as a list and `(1, 2)` as a
  composite. Decided (D53): each point keeps its own dimension, since a sort only reorders.

### LISTS-1.6: a list written as text is split by one rule: commas if there is one, spaces otherwise
Every list written as text (a value list, an attribute created as one such as `vertices` or
`exclude`, `<select>` options, `<repeat for>`, the operands of a math or boolean operator, a
grid, variant names) is split the same way:
- **the separator:** if the written text has a comma outside brackets, commas separate the
  entries and the spaces around each are trimmed. Otherwise spaces separate them, a run of
  spaces counting as one. `<mathList>x + 1, y</mathList>` is two entries,
  `<mathList>x y z</mathList>` three, and `<mathList>x y, z</mathList>` is `x y` (a product) and
  `z`;
- **brackets** `( [ {` and `) ] }` keep their contents together, any closer closing any opener:
  `(1, 2], [3, 4)` is two intervals. The vector brackets `⟨ ⟩` do too (D53): `⟨1,2⟩ ⟨0,3⟩` is two
  vectors (done by #2820; a tuple list's own entries, such as `excludeCombinations`, still take
  only `( [ {`). If they don't balance, they are ignored for the whole list,
  with **`doenet-i0058`**: a warning, since #2495, except in a list of texts (`type="text"`, a
  `<textList>`), where it is an info because such text is valid and often meant
  (`a) apple, b) banana`; DIAGNOSTICS-2.1, DIAGNOSTICS-2.2);
- **empty entries:** with commas, every comma separates two entries, so `a,,b` has a blank (`＿`)
  in the middle. Spaces never make one;
- **only written text counts.** A comma in a reference's or component's value never chooses
  commas, and in an operator each reference is an operand of its own (`<sum>$a$b$c</sum>` adds
  three).
- **An entry that can't be a value on its own is a warning** (decided December 2026, #2747):
  in a list of maths or numbers split by spaces, an entry that is only an operator (`/`, `+`,
  `=`) or otherwise half an expression gives a warning at load, at the entry, saying the spaces
  split one expression into several entries and suggesting writing it without spaces (`3/4`),
  separating entries with commas, or a `<math>` child. The entry stays as it is (`＿/＿`, `NaN`,
  `+`). This covers every such list: `<list>`, the typed lists, an operator's operands, a
  `for`, an attribute made as a list (`xs`), a select's options, and `<constrainToAngles>`. A
  list of texts is exempt, as a lone `+` is valid text. **Known violation:** today only
  `<constrainToAngles>` says anything (`w0222`); `<mathList>3 / 4</mathList>` is `3, ＿/＿, 4`
  and `<numberList>3 / 4</numberList>` `3, NaN, 4`, silently. The entries are not rejoined: how
  spaces split a list stays simple (D40), with the editor's hint `i0059`.
- **Several angles in `<constrainToAngles>` or `<attractToAngles>`** are such a list (decided
  December 2026, on review of #2733): `pi/4 3pi/4` and `0, pi/2, pi` are lists of angles, and
  `$a $b` is two angles whether or not a list is beside it, not their product. A single angle
  is written without spaces (`pi/4`) or as an `<angle>` or `<math>` child. (#2724 wrapped the
  text in one `<math>`, which D81 makes an error with commas.) **Done by #2733:** an entry that
  is no angle is dropped with `doenet-w0222`, naming it (a condition diagnostic). For a written
  piece that can't be a value on its own, the list-wide warning above replaces it; `w0222`
  stays for a value that is no angle. **Decided** (December
  2026, #2747 item 1): it is an info when the angle comes from a value that can change (an
  input, a case, a random choice) and a warning when it is written (DIAGNOSTICS-2.2). Left (#2747): an
  empty entry, a `<number>` child, naming a text as written.

**Kept as is (D40; #2168):** whether a space separates a reference from text beside it changes
the entries (`2$a` is one entry, `2 $a` two). The editor hints at it: `doenet-i0059`, a Hint in
the language server for an entry of a space-separated list tag where a reference meets text or
another reference outside brackets (#2522). It isn't given for `<sort>` or a `for` attribute,
which join the same way.

**The one exception:** `removeStrings` on a `<mathInput>` keeps spaces only, since a comma is
its common entry (thousands separators). Since #2534 it applies to `prefillLatex` too, so
`prefillLatex="\$10,000" removeStrings="$ ,"` is `10000` while the field still shows `$10,000`;
it doesn't apply to `prefill`.

The rule is `splitListItems` in `packages/parser/src/list-separation.ts`, shared by the parser
and the worker. A list records how it split its text (`_listSplitting`), so it splits it again
the same way. Evidence: `T/tagSpecific/listSeparation.test.ts`,
`packages/parser/test/list-separation.test.ts`.

Before #2494, lists split on spaces outside parentheses only, so text with a comma usually gave
something broken (`(a, ＿)`, `NaN`).

---

## List entries

### LISTS-1.4: a list entry has the value and label of the component it came from
`$pl[2]` is an entry of a `<pointList>`, `<collect>`, `<sort>` or `<shuffle>`. It stands for the
point it came from:
- it has that point's label, `fixed`, `draggable`, display settings and `hide`.

A *prop* point such as `$line.point1` has no label. That is consistent with PROPERTIES-1.1: an entry was
a component, while a prop is a value.

Evidence:
- `T/tagSpecific/listentrytargets.test.ts:97`, `:176`, `:222`, `:275`, `:527`, `:572`, `:589`;
- `listcomponentpointlists.test.ts` and `listcomponentcollections.test.ts` (#2187, #2193, #2195);
- **[probe]** `<point extend="$pl[1]">` and `<point copy="$pl[1]">` both carry the authored label.

`hide` holds for every list since #2368. LISTS-1.5 gives the full rule.

`styleNumber` holds since #2426 (closing #2374): an entry has its source's own style, and the
list's fills in where the source sets none.

Follow-up, not part of D29: a write through `$l[k].hide` does nothing in any family today
(`<booleanInput bindValueTo="$l[k].hide"/>`), while `$n.hide` is writable (**[probe]**). An entry
stands for its source, so the write should go to the source's `hide`, as a write to its value
does.

### LISTS-2.6: a list entry is a target for what targets the component it came from
A list entry such as `$pl[2]` of a `<pointList>`, `<collect>`, `<sort>` or `<shuffle>` stands for
the point it came from as a target too:
- it can be the target of a trigger, a legend label, a `<ref>` or a `<callAction>`;
- clicking it also counts as clicking the list.

Known rough edges:
- an action naming both a child and its entry (`$A $pl[1]`, where the `<pointList>` `pl` holds
  the point `A` first) fires twice;
- lists that are not authored (`<sequence>`, samplers, operators) take no entry click actions
  (#2203, "Not covered").

### LISTS-1.5: a hidden entry is not drawn but still counts; a list's own attributes act on its entries
The rules, for every list (the entry's `.hide` and `.hidden` are LISTS-2.7) (D29, done by #2367, #2368, #2388, #2391):
1. **A hidden entry is not drawn,** so it is not in the displayed text of what holds it, such as
   a `<p>`. It still counts for indices (`$l[k]` keeps its meaning), and wherever the list is read
   as a value: `<math>$l</math>` and `<text>$l</text>` include it (VALUES-2.2).
2. **A reference follows the entry's own `hide`, not `.hidden`.**
   - `$l[k]` placed elsewhere is hidden when its source has a `hide` of its own, unless the
     reference sets `hide` itself.
   - It is shown when only something holding it is hidden: the list, or a hidden inner list or
     group between the entry and the list (#2390). This is how `$n` of a number inside a hidden
     section is shown (INHERITANCE-2.4).
   - `$l` placed elsewhere keeps an entry hidden when that entry's source is hidden. `$l` of a
     hidden list is hidden with it (INHERITANCE-2.4).
3. **Properties are values and include hidden entries.** `$l.text`, `$l.maths`, the number of
   entries and indices all include them, and `$l.text[k]` is `$l[k].text`. A property has no
   `hide` (PROPERTIES-1.1).
4. **A copy hides the same entries as its source** (COPIES-1.1).
5. **A list's own attributes act on its entries as a container's do** (INHERITANCE-1.5). They fill in what an
   entry's source does not set, and never override or clear it.
   - `hide="false"` on a list does not reveal entries whose sources are hidden.
   - The entry's own `styleNumber` and display settings win, and the list's apply where the
     source sets none.
   - To override many entries, write an extend of each (INHERITANCE-1.5).
6. **A parent that ignores its own hiding counts a child exactly when the child would be drawn if
   the parent were shown.** This covers a `<choice>`'s text, the child an `<li>` leads with, and a
   `<chart>`'s series. Everything between the child and the parent counts toward it, including
   the list whose entry it is.

Evidence: `T/tagSpecific/listEntryHide.test.ts`. It is the sweep:
- 19 list forms with a hidden first entry;
- 22 contents where a choice's text must equal what a `<p>` draws;
- the rows of #2390, including a `<sort>` and a `<shuffle>` over a hidden inner list.

Rule 5 for `styleNumber` is done by #2426 (`T/tagSpecific/listEntryStyle.test.ts`). A source
"sets a style" when its `styleNumber` is not a default. For a list form, a style the source has
from where it sits (`<graph styleNumber="4">`) counts as set. A composite `<collect>` decides
when it makes each replacement, so a source that switches between setting a style and not
setting one is not followed (#2426, Tier 3).

Known violations:
- fixed by #2483 (closing #2480): an entry's properties are read through a composite sort or
  shuffle, also when the entry is a list entry. A composite sort or shuffle leaves out an entry hidden by a container since #2474
  (closing #2394); one inside `<group hide>` or `<conditionalContent hide>` counts all its
  entries as hidden, so `$s` placed elsewhere draws nothing, as the list forms do;
- **a write through `$l[k].hide`** does nothing (above).

### LISTS-2.7: `.hide` and `.hidden` of a list entry
The rules, for every list:
1. **An entry carries its source's own `hide`.** `$l[k].hide` is the source's attribute, and false
   for a generated entry, such as a sequence's. A list's own `hide` never becomes its entries'
   `hide`, including for `<collect hide>`.
2. **`$l[k].hidden`** is true when the entry's `hide` is true, or when anything holding it is
   hidden: the list, or a hidden list or group between the entry and the list.

Known violation: a write through `$l[k].hide` does nothing.

The Tier 3 candidates and coverage gaps of lists are in [placement.md](placement.md).
