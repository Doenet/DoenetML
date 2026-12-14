# Lists and collections

`<list>`, what a tag repeats, picks or gathers seen as a list, `<sort>` and `<shuffle>`, the type
of a list's items, list entries, and a list written as text.

Part of the [DoenetML principles](README.md). `LISTS-1.n` are Tier 1, author guarantees;
`LISTS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case in [cases/lists.json](cases/lists.json), run on the JavaScript core and the
cells core, except LISTS-2.6's (Coverage gaps). A result reads "shows" for what the rendered document shows, "a box" for an error box,
and `＿` for a blank; an input shows its value in brackets, `[x]`, and a graph shows as `[graph]`.
A math shows its LaTeX (`\{1, 2\}`). "Type `x` in `mi`" is a reader entering `x` in the input
`mi`. A diagnostic is given by its level and the text it marks; its code and words are today's
(DIAGNOSTICS' Tier 3 note). The cases compare text without its commas and spaces, so where a
result's commas are the point, the example states them and the case checks the rest.

Every list is written with `<list>`. The typed list tags (`<mathList>`, `<numberList>`,
`<pointList>`, …) are being phased out; until they are removed, each acts as a `<list>` of its type
(Tier 3).

---

## Lists, and how they show

### LISTS-1.1: several items a tag repeats, picks or gathers show separated by commas; a `<group>` only with `displayWithCommas`

**Rule.** The items of a `<list>`, a `<sequence>`, a `<repeat>` or `<repeatForSequence>`, a
selection of several, a `<collect>`, a `<sort>` or a `<shuffle>` are shown separated by commas: in
text, on screen, inside a `<math>`, and inside `<m>`, `<me>` and `<md>`. `displayWithCommas="false"`
shows them with spaces instead. It only changes how the items are shown, never what they are: in
brackets a list is its items, with commas or without (LISTS-2.9).

A `<group>` and a `<module>` are never lists. Their value is their content, so in a `<math>` the
items of a `<group>` multiply. `displayWithCommas` on a group puts commas between its items when
shown, and changes nothing else. A `<conditionalContent>` has no `displayWithCommas`.

An `<m>`, `<me>` or `<md>` shows LaTeX and computes nothing, so a list there is shown as if its
items were written there, with commas (spaces under `displayWithCommas="false"`), and is never
judged as a type: `<m>$l + 1</m>` shows the items and then `+ 1`, with no diagnostic. An empty
list shows nothing.

`displayWithCommas` was written `asList` before; `asList` is still read, with a deprecation
warning, until the cells core. The `<asList>` tag is gone: write `<group displayWithCommas>`.

**Examples.**

| Written                                                                | Result                      |
| ---------------------------------------------------------------------- | --------------------------- |
| `<math>(<repeat for="2 3" valueName="v">$v</repeat>)</math>`           | shows `(2, 3)`              |
| `<math simplify>(<group><math>2</math><math>3</math></group>)</math>`  | shows `6`                   |
| `<math>(<sequence from="2" to="3" displayWithCommas="false"/>)</math>` | shows `(2, 3)`              |
| `<p><group displayWithCommas><text>a</text><text>b</text></group></p>` | shows `a, b`                |
| `<list name="l">1 2 3</list><m>$l + 1</m>`                             | shows `1, 2, 3 1, 2, 3 + 1` |

**Exceptions.**

- A list alone in a `<math>`, outside brackets, is a type mismatch: LISTS-1.7.
- Commas in nested lists, and around items that can't be in a list: LISTS-2.1.
- A `<group>` holding one component stands for it: LISTS-2.4.

**Why.** An author who repeats or gathers values means several values; one who writes a group
means its content.

**Related.** LISTS-2.1, LISTS-2.9, LISTS-1.7, PLACEMENT-1.1.

**Status.** Known violations: #2845 (`displayWithCommas` is not a name yet: it is an error, and
`asList` is read with no warning), #2747 (`asList` makes a `<group>` in a `<math>` a list).

### LISTS-2.1: in nested lists the innermost decides its commas, and each item of the outer list is one item

**Rule.** Where lists and groups nest, each list puts commas between its own items:

- the innermost tag decides for what it holds; a list inside a `<group>` keeps its commas, and a
  group's items stay without them;
- an inner list, and each iteration of a repeat, is one item of the outer list: a repeat whose
  template holds a list of two shows `1, 9, 2, 9`;
- one item that can't sit in a list (a block such as a `<p>`) turns the list's commas off;
- an empty item and a hidden item are skipped, so no comma is doubled;
- whitespace between items becomes the comma;
- a reference to a list keeps its commas;
- inside a `<math>`, a list beside anything but a bracket or a comma is wrapped in parentheses.

`hide` decides what is shown, never what a list holds (LISTS-1.5).

**Examples.**

| Written                                                                                         | Result             |
| ----------------------------------------------------------------------------------------------- | ------------------ |
| `<p><group><list>1 2</list><list>3 4</list></group></p>`                                        | shows `1, 23, 4`   |
| `<p><repeatForSequence from="1" to="2" valueName="v"><list>$v 9</list></repeatForSequence></p>` | shows `1, 9, 2, 9` |
| `<p><list><number hide>1</number><number>2</number><number>3</number></list></p>`               | shows `2, 3`       |

**Related.** LISTS-1.1, LISTS-1.5.

**Status.** Holds.

### LISTS-1.2: a list is read, shown and indexed as its entries

**Rule.** Any tag that reads a list reads one child per entry, whether the list is written, a
`<sequence>`, or a `<collect>`, `<sort>` or `<shuffle>` of values. `$l[2]` is the second entry, and
`$l.numItems` the number of entries. A change written to an entry goes to where the entry comes
from: an input bound to `$s[1]` of `<sort>5 3 1</sort>` changes the `1`, and the sort sorts again.

**Examples.**

| Written                                                                         | Result                                               |
| ------------------------------------------------------------------------------- | ---------------------------------------------------- |
| `<list name="l">5 3 1</list><p>$l[2] $l.numItems</p>`                           | shows `5, 3, 1 3 3`                                  |
| `<list name="l">1 2 3</list><list name="m" type="number">$l</list><p>$m[2]</p>` | shows `1, 2, 3 1, 2, 3 2`                            |
| `<sort name="s">5 3 1</sort><mathInput name="mi">$s[1]</mathInput>`             | shows `1, 3, 5 [1]`. Type `7` in `mi`: `3, 5, 7 [3]` |

**Exceptions.** An index past the end: VALUES-1.2. An index after a tag that is one thing:
LISTS-1.3.

**Related.** LISTS-1.3, LISTS-2.3, LISTS-1.4, INTERACTION-1.2.

**Status.** Holds.

### LISTS-2.2: how a list is built never shows

**Rule.** A repeat, a collect, a sort or a shuffle may be built as one list or as its items, and
nothing an author can observe depends on which: values, text and commas, drags and saved state,
variants and the random draws after it, and what an index, a name or a property after it reaches.
A `<sort>` or `<shuffle>` only reorders its items and never changes one: a point keeps its own
dimension beside points of another.

**Examples.**

| Written                                                                                             | Result                            |
| --------------------------------------------------------------------------------------------------- | --------------------------------- |
| `<repeat name="r" for="1 2 3" valueName="v"><number>$v^2</number></repeat><p>$r[2] $r.numItems</p>` | shows `1, 4, 9 4 3`               |
| `<sort><point>(1,2)</point><point>(3,4,5)</point><point>(0,1)</point></sort>`                       | shows `(0, 1), (1, 2), (3, 4, 5)` |

**Related.** LISTS-1.3, LISTS-2.5.

**Status.** Known violations: #2569 (`<collect fixed|disabled|hide>` passes them to what it
collects in one build; a name after a collect differs between the builds).

### LISTS-1.3: one thing or many things

**Rule.** What an index, a name or a property after a tag reaches depends on what the tag is to
an author, never on how it is built or on how many items it holds as the document runs.

- **One thing** (a point, a vector, a matrix, a math holding a tuple, a math or matrix input,
  `<solveEquations>`) has its own properties. An index reaches an entry of its value.
- **Many things**, a collection (a `<list>`, a `<sequence>`, a `<collect>`, a `<sort>` or
  `<shuffle>`, a `<repeat>` or `<repeatForSequence>`, `<functionIterates>`, the list operators, a
  selection or sampler of several): an index picks an item; a name or a property after it is the
  tag's own (LISTS-2.3). To reach into an item, index it: `$r[2].P`, `$l[1].x`. This holds even
  when it holds one item.
- **One shown thing** (a `<conditionalContent>`, and a selection that picks one) stands for what it
  shows: CHOICES-1.8.
- **A `<group>`** holding one component stands for it; holding several, it only holds them
  (LISTS-2.4).

Which of these a tag is comes from the tag as written. A selection is many things when
`numToSelect` (or `numSamples`) is written as anything but a literal `1`. A set would be one thing,
with no index.

**Coordinates.** `.x`, `.y` and `.z` are coordinates, and exist only on a tuple or vector, as its
first, second and third entries. On a scalar, or on any matrix (a row or column matrix too), they
name nothing, as does a coordinate past the last (`.z` of `(1, 2)`): the result is a blank with the
index diagnostic, an error when the DoenetML proves it can never name anything and an info when the
value may change (NAMES-1.3, DIAGNOSTICS-2.7). An index into a matrix gives a row: `$M[1]` is its
first row. The value's shape decides, not the tag it came from, so a `<math>` holding a matrix and
a `<matrix>` behave the same.

**Examples.**

| Written                                                                                                                           | Result                                                                                                |
| --------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `<point name="P">(1,2)</point><p>$P[2] $P.x</p>`                                                                                  | shows `(1, 2) 2 1`                                                                                    |
| `<list name="l" type="point">(1,2) (3,4)</list><p>$l[2].x $l.numItems</p>`                                                        | shows `(1, 2), (3, 4) 3 2`                                                                            |
| `<list name="l" type="point">(1,2)</list><p>$l.x</p>`                                                                             | shows `(1, 2)` and a box; an error at `$l.x` (today `w0200`, suggesting `$l[1].x`)                    |
| `<solveEquations name="s">x^2=1</solveEquations><p>$s[1]</p>`                                                                     | shows `＿`, with a warning at `$s[1]` (today `w0182`, suggesting `$s.solutions[1]`)                   |
| `<math name="m">x+1</math><p>$m.x</p>`                                                                                            | shows `x + 1` and a box; an error at `$m.x`                                                           |
| `<math name="v">(1,2)</math><p>$v.z</p>`                                                                                          | shows `(1, 2)` and a box; an error at `$v.z`                                                          |
| `<math name="M" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><p>$M.x</p><p>$M[1]</p>`                            | shows the matrix, a box, then its first row `\begin{bmatrix} 1 & 2 \end{bmatrix}`; an error at `$M.x` |
| `<matrix name="M"><row><cell>1</cell><cell>2</cell></row><row><cell>3</cell><cell>4</cell></row></matrix><p>$M.x</p><p>$M[1]</p>` | the same                                                                                              |

**Exceptions.** A one-shown thing: CHOICES-1.8. A tag made from a collection keeps its kind:
REFERENCES-2.2.

**Why.** `.x` after a tag must always mean the same thing. If it reached into the items of some
collections and not others, or changed with the number of items, an author could not tell what
it reaches. For the same reason an author reading `$M.x` shouldn't have to know whether the matrix
came from a `<math>` or a `<matrix>`: one rule, coordinates only on a tuple or vector, applies
everywhere.

**Related.** LISTS-2.3, LISTS-2.4, CHOICES-1.8, NAMES-1.3, DIAGNOSTICS-2.7.

**Status.** Known violations: #2674 (a name or property after a collection is a warning, or an
error with no box), #3241 (`.x` of a scalar or a matrix is the whole value, or a matrix's first row,
with no error; `.z` past the last coordinate is a silent blank; `$M[1]` of a `<matrix>` is nothing
in JavaScript, and a `<matrix>` of `<row>`s fails to load on cells).

### LISTS-2.3: a collection is indexed by item; a name or property after it is its own

**Rule.**

- **Index:** an item. The item reached is the component itself, with all its properties, so what
  follows an index works as on the item named alone: `$l[2].x`, `$r[2].P`.
- **Property:** the collection's own, never an item's. A collection's own properties are
  `numItems` (its entries, iterations or picks), the settings every component has (`hide`,
  `fixed`, `disabled`), and the ones that describe it as a whole: `<tally>`'s `categories`, a
  sampler's distribution (`type`, `from`, `to`, `mean`, `variance`, …, and the computed ones such
  as the expected mean), `<sampleMultivariateRandomNumber>`'s `means` and `variances`, and a
  list's `maxNumber` and `unordered`. A list's `text`, `latex` and `value` are not its own: write
  `<text>$l</text>`, `$l`, or `$l[2].text`.
- **Name:** a name after a collection is an error, suggesting an index: `$r.P` → `$r[1].P`. A
  name written inside a `<list>`, `<sort>` or `<shuffle>` is that component (`$l.P`), found as any
  name is.
- **Anything else** names nothing: an error at the reference, decided at load, which suggests an
  index in the item's spelling (`$l.x` → `$l[1].x`) or the collection's own (`numItems`). A
  collection reached through a branch or an item (`$cc.r.P`, `$o[1].t.T`) follows the same rule.
- **Counts:** `numItems` is the one name for how many items a collection has. The older count
  names (`numComponents`, `numPoints`, `numVectors`, `numValues`, …) name nothing on a `<list>`,
  and the error suggests `numItems`.

A property of every item will be written as a slice, `$r[:].P`, if authors need it; that keeps a
name or property after a collection free for the collection's own.

**Examples.**

| Written                                                                                                         | Result                                                                                    |
| --------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `<repeat name="r" for="1 2" valueName="v"><point name="P">($v, 0)</point></repeat><p>$r.numItems $r[2].P.x</p>` | shows `(1, 0) (2, 0) 2 2`                                                                 |
| `<repeat name="r" for="1 2" valueName="v"><point name="P">($v, 0)</point></repeat><p>$r.P</p>`                  | shows `(1, 0) (2, 0)` and a box; an error at `$r.P` (today `w0200`, suggesting `$r[1].P`) |
| `<list name="l">x y</list><p>$l.text</p>`                                                                       | shows `x, y` and a box; an error at `$l.text`                                             |
| `<list name="l">1 2 3</list><p>$l.numComponents</p>`                                                            | shows `1, 2, 3` and a box; an error at `$l.numComponents`, suggesting `$l.numItems`       |
| `<list name="l" hide>1 2</list><p>$l.hide</p>`                                                                  | shows `true`                                                                              |
| `<list name="l" maxNumber="2">1 2 3</list><p>$l.maxNumber</p>`                                                  | shows `1, 2 2`                                                                            |
| `<list name="l" unordered>1 2</list><list name="l2" extend="$l"/><p>$l.unordered $l2.unordered</p>`             | shows `1, 2 1, 2 true true`                                                               |
| `<tally name="t">1 3 1</tally><p>$t.categories</p>`                                                             | shows `2, 1 1, 3`                                                                         |
| `<list name="l"><point name="P">(1,2)</point><point>(3,4)</point></list><p>$l.P.x</p>`                          | shows `(1, 2), (3, 4) 1`                                                                  |

**Exceptions.** A target of an action is named the same way: ACTIONS-1.4. A one-shown thing
reaches what it shows: CHOICES-1.8.

**Related.** LISTS-1.3, LISTS-2.4, NAMES-1.3, NAMES-1.4, DIAGNOSTICS-2.7.

**Status.** Known violations: #2674 (an error here is a warning, or has no box: `$l.numComponents`
is a blank), #2652 (`$g.P[1]`
through a group holding a list, and `$r[2].g.P` from outside a repeat, are silent blanks), #2569
(`<collect fixed|disabled|hide>` gives them to what it collects).

### LISTS-2.4: a tag holding one component stands for it; holding several, it only holds them

**Rule.** A `<group>`, and each iteration of a repeat, pick of a selection and case shown, is a
wrapper of what it holds.

- **One component:** a tag made from the wrapper, an index or a property after it, and a bare
  reference where a value is read apply to that component (`<math extend="$g"/>`, `$g[2]`, `$g.x`,
  `<math>$g</math>`). Where content is shown (`<p>$g</p>`), a bare reference shows the wrapper's
  content again. "One component" ignores blank text, comments and a `<setup>`, and is decided at
  load.
- **Several:** reach a component by name (`$g.P`). An index or a property after the wrapper names
  nothing: an error, which says to name the component.
- **None:** the wrapper shows nothing, bare or by reference (VALUES-1.2).
- **Its own settings** are its own either way: `$g.hide` is the group's.

A `<conditionalContent>` or a selection that picks one stands for what it shows, a wrapper. A
property after it that what some branch holds lacks is a warning at load, at the reference, and a
blank while that branch is shown.

**Examples.**

| Written                                                                                                                                                                  | Result                                                                                 |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------- |
| `<group name="g"><point>(1,2)</point></group><p>$g.x $g[2]</p>`                                                                                                          | shows `(1, 2) 1 2`                                                                     |
| `<group name="g"><point>(1,2)</point><point>(3,4)</point></group><p>$g.x</p>`                                                                                            | shows `(1, 2) (3, 4)` and a box; an error at `$g.x` (today `w0193`, suggesting a name) |
| `<group name="g"><point name="P">(1,2)</point><point>(3,4)</point></group><p>$g.P.x</p>`                                                                                 | shows `(1, 2) (3, 4) 1`                                                                |
| `<group name="g"/><p>\|$g\|</p>`                                                                                                                                         | shows `\|\|`                                                                           |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><text>a</text></else></conditionalContent><p>\|$cc.x\|</p>` | shows `[false] a \|＿\|`, with a warning at `$cc.x`. Check `b`: `[true] (1, 2) \|1\|`  |

**Exceptions.** A `<group>` made with `extend` or `copy` from anything but a wrapper is an error:
REFERENCES-2.2. A group holding a list, as an item of a list: LISTS-2.11. A `<group>` given to a
function: LISTS-1.7.

**Related.** LISTS-1.3, LISTS-2.3, PLACEMENT-1.2, VALUES-1.2, CHOICES-1.8.

**Status.** Known violations: #2674 (an index or property after a wrapper of several is a
warning), #2569 (a reference whose one item goes away keeps its value in a `<text>`, a `<math>`,
an attribute or `bindValueTo`, where a `<p>` and a reload show nothing).

### LISTS-2.5: a list, `<sort>` and `<shuffle>` take items of one type, decided at load

**Rule.** The items of a `<list>`, a `<sort>` and a `<shuffle>` (and a `<sortIndices>`, and a
repeat's `for`, REPEATS-2.1) are found the same way:

- a list or collection among them is its items, so several lists sort together;
- a wrapper of one component is that component; a wrapper of several is one item, moved whole by a
  `<shuffle>`.

They have one type, decided at load from what is written. Items of more than one type are an
error at load, at the tag, and it shows a box. The types are:

- **a value** (`<math>`, `<number>`, `<integer>`, `<text>`, `<boolean>`, and a reference to an
  input, `$mi`) has its value's type. **Integer, number and math are one type**, the widest
  present (a math, if any item is one); so they are wherever one type is asked for: a list, a
  `<sort>`, a repeat's `for`, the branches of a choice (CHOICES-1.5), an `<updateValue>`'s target;
- **an object** (`<point>`, `<line>`, `<circle>`, `<function>`, `<interval>`, `<matrix>`,
  `<angle>`, `<atom>`, `<answer>`, …) has its tag, taking the tags built on it (a `<triangle>` is
  a `<polygon>`);
- **content** (`<p>`, `<div>`, sections, `<feedback>`, `<graph>`, `<image>`, `<table>`, `<m>`,
  `<label>`, and a wrapper of several) is one type.

Text beside components is read as their type. Values compare pair by pair, for ordering and
equality alike: two that have a numerical value by value (a number and a math alike: `0.5` equals
`1/2`); when only one has, it comes first; when neither has, by their text as shown. Ties keep
their written order. A blank equals nothing, and a value holding a blank goes after every other
value, in the order written; `<argMin>`, `<argMax>` and `<searchSorted>` skip blanks, though the
position still counts them. Points and vectors sort as they are. Objects and content have nothing to compare, so a
`<sort>` of them needs `sortByProp`, and without it is an error at load. An `<m>` is content, not
a math: to sort it with maths, write `<math><m>…</m></math>`.

**An input written as an item is an error** at load, at the input: it is shown where it is
written, and a list shows no children. Write it outside with a name and put `$name` in the list.
This holds for every tag that reads its children rather than showing them (REFERENCES-1.3).

**Examples.**

| Written                                                                                                                                                | Result                                                                                |
| ------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------- |
| `<sort><number>3</number><math>2.5</math><integer>1</integer></sort>`                                                                                  | shows `1, 2.5, 3`                                                                     |
| `<sort><math>b</math><number>10</number><math>a</math><math>2</math></sort>`                                                                           | shows `2, 10, a, b`                                                                   |
| `<sort><number>3</number><text>a</text></sort><p>c</p>`                                                                                                | shows a box, then `c`; an error at the `<sort>` (today `e0076`)                       |
| `<list name="a">5 1</list><list name="b">3</list><sort>$a $b</sort>`                                                                                   | shows `5, 1 3 1, 3, 5`                                                                |
| `<shuffle><group><math>1</math><math>2</math></group><group><math>1</math><math>2</math></group><group><math>1</math><math>2</math></group></shuffle>` | shows `1 2, 1 2, 1 2`, in every variant                                               |
| `<sort><group><math>1</math><math>2</math></group><math>3</math></sort>`                                                                               | shows a box; an error at the `<sort>` (today `e0077`)                                 |
| `<sort><p>b</p><p>a</p></sort>`                                                                                                                        | shows a box; an error at the `<sort>` (today `e0080`, suggesting `sortByProp="text"`) |
| `<sort sortByProp="text"><p>b</p><p>a</p></sort>`                                                                                                      | shows `a b`                                                                           |
| `<sort>$nothing 3 1</sort>`                                                                                                                            | shows `1, 3, ＿` and a box; an error at `$nothing`                                    |
| `<list><mathInput/></list>`                                                                                                                            | shows a box; an error at `<mathInput/>` (today `e0100`)                               |
| `<mathInput name="mi" prefill="2"/><list>$mi 1</list>`                                                                                                 | shows `[2] 2, 1`                                                                      |

**Exceptions.** How plain text in a `<sort>` is typed: TYPES-2.6. How text is cut into items:
LISTS-1.6. A list's own `type`: LISTS-2.8, and the entries of another type it converts: LISTS-2.13.
Points among vectors: LISTS-2.10. A list as an item of a list: LISTS-2.11.

**Why.** Sorting `10` and `a` together, or a `<p>` by nothing, gives an order nobody asked for;
one type is what makes an index, a property after an item and a sort mean one thing.

**Related.** LISTS-1.8, LISTS-2.8, LISTS-2.11, TYPES-1.1, TYPES-2.6, REPEATS-2.1, CHOICES-1.5.

**Status.** Known violations: #2569 (a `copy` with another `type` and a wrapper of several the
DoenetML doesn't reveal are not checked at load; text beside a reference isn't read as its type;
`e0077`'s suggested `<collect>` names one tag), #2581 (a `<math>` whose content doesn't parse is a
blank with no diagnostic).

### LISTS-1.6: a list written as text is split by one rule: commas if there is one, spaces otherwise

**Rule.** Every list written as text (a `<list>`, an attribute made as a list such as `vertices`
or `exclude`, a `<select>`'s options, a repeat's `for`, the operands of an operator, a grid,
variant names) is split the same way:

- **the separator:** if the text has a comma outside brackets, commas separate the entries and the
  spaces around each are trimmed. Otherwise spaces separate them, a run of spaces counting as one.
  `x + 1, y` is two entries, `x y z` three, and `x y, z` two: the product `x y`, and `z`;
- **brackets** `( [ {` and `) ] }`, and `⟨ ⟩`, keep their contents together, any closer closing
  any opener: `(1, 2], [3, 4)` is two intervals. If they don't balance, they are ignored for the
  whole list, with a warning at the list, or an info in a list of texts, where such text is valid
  and often meant (`a) apple, b) banana`);
- **empty entries:** with commas, every comma separates two entries, so `a,,b` has an empty entry
  in the middle. Spaces never make one;
- **only written text counts.** A comma in a reference's value never chooses commas, and in an
  operator each reference is an operand of its own (`<sum>$a$b$c</sum>` adds three). A space beside
  a reference decides the entries as it does beside text: `2$a` is one entry, `2 $a` two (the
  editor hints at it);
- **an entry that can't be a value on its own is a warning** at load, at the entry: in a list of
  maths or numbers split by spaces, an entry that is only an operator (`/`, `+`, `=`) or otherwise
  half an expression. The warning says the spaces split one expression and suggests writing it
  without spaces (`3/4`), with commas, or as a `<math>` child. The entry stays as it is. A list of
  texts is exempt, as a lone `+` is valid text.

Several angles in `<constrainToAngles>` or `<attractToAngles>` are such a list: `$a $b` is two
angles, not their product. An entry that is no angle is dropped, with a warning (an info when the
angle comes from a value that can change).

**Examples.**

| Written                                                                   | Result                                                      |
| ------------------------------------------------------------------------- | ----------------------------------------------------------- |
| `<list name="l">x + 1, y</list><p>$l.numItems</p>`                        | shows `x + 1, y 2`                                          |
| `<list name="l">x y z</list><p>$l.numItems</p>`                           | shows `x, y, z 3`                                           |
| `<list name="l">x y, z</list><p>$l[1] $l.numItems</p>`                    | shows `x y, z x y 2`                                        |
| `<list name="l">(1, 2), (3, 4)</list><p>$l.numItems</p>`                  | shows `(1, 2), (3, 4) 2`                                    |
| `<list name="l" type="vector">⟨1,2⟩ ⟨0,3⟩</list><p>$l.numItems</p>`       | shows `(1, 2), (0, 3) 2`                                    |
| `<list name="l" type="text">a,,b</list><p>$l.numItems</p>`                | shows `a, , b 3`                                            |
| `<list name="l">(1, 2</list><p>$l.numItems</p>`                           | shows `＿, 2 2`, with a warning at the `<list>`             |
| `<list name="l" type="text">a) apple, b) banana</list><p>$l.numItems</p>` | shows `a) apple, b) banana 2`, with an info at the `<list>` |
| `<math name="a">2</math><list name="l">2$a 2 $a</list><p>$l.numItems</p>` | shows `2 2 2, 2, 2 3`                                       |
| `<list name="l">3 / 4</list><p>$l.numItems</p>`                           | shows `3, ＿/＿, 4 3`, with a warning at `/`                |

**Exceptions.** `removeStrings` on a `<mathInput>` splits on spaces only, since a comma there is
usually a thousands separator; it applies to `prefillLatex` and not to `prefill`. A tuple or
interval list's own entry brackets take only `( [ {` (Tier 3).

**Why.** One rule an author can learn once. Text with a comma meant one thing in one place and
another elsewhere before.

**Related.** LISTS-1.8, TYPES-2.6, REPEATS-2.1, DIAGNOSTICS-2.2.

**Status.** Known violations: #2747 (an entry that is half an expression is silent, except in
`<constrainToAngles>`; an empty angle entry and a `<number>` child among angles).

### LISTS-1.7: a math is one value; several values are a `<list>`

**Rule.** A `<math>` holds one value. Text read as one value (the content of `<math>`, `<number>`
and `<integer>`, the content and `coords` of `<point>`, `<vector>` and `<interval>`, a math
attribute) with a comma outside brackets is an error at load, at the tag, which suggests a
`<list>`, brackets for a tuple, or, for a number, writing it without a thousands separator. A
comma in `assumptions` is the error too, suggesting `and`. A `<math>` in error is not a list.

Several values are a `<list>`, and each math in a list is one entry, whatever its value.

- **A list in a math**, outside brackets, is a type mismatch: a blank in its place, with a warning
  at the reference, whatever its count. In brackets it is its items (LISTS-2.9).
- **A function given a list**, or anything else that is many things (`$$f($l)`, `$$f($P.xs)`),
  takes its items as its arguments. An entry, a property of one value, a math, a tuple and a
  wrapper of one are each one argument. A `<group>` of several is not a value: given to a function
  it is a type mismatch, a blank with a warning; collect its maths into a list first. Too many or
  too few arguments is a warning, or an info when a value decides the count.
- **`<mathInput list>`** (written as a literal) holds a list of maths: `$mi[2]` is an entry. A
  plain `<mathInput>` refuses an entry with a comma outside brackets, with an info. On an `extend`,
  `list` can't be written (the extend is the same input); a `copy` decides it for itself, or keeps
  its source's.

**Examples.**

| Written                                                                                                                     | Result                                                          |
| --------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| `<math>1, 2</math><p>c</p>`                                                                                                 | shows a box, then `c`; an error at the `<math>` (today `e0098`) |
| `<number>1,000</number>`                                                                                                    | shows a box; an error at the `<number>`                         |
| `<point>1, 2</point>`                                                                                                       | shows a box; an error at the `<point>`                          |
| `<list name="l">1 2 3</list><math>$l + 1</math>`                                                                            | shows `1, 2, 3 ＿ + 1`, with a warning at `$l` (today `w0203`)  |
| `<function name="f" variables="x y">x+y</function><list name="l">1 2</list><math simplify>$$f($l)</math>`                   | shows `1, 2 3`                                                  |
| `<group name="g"><math>1</math><math>2</math></group><function name="f" variables="x y">x+y</function><math>$$f($g)</math>` | shows `1 2 ＿`, with a warning at `$g`                          |
| `<mathInput name="mi" list/><p>$mi[2]</p>`                                                                                  | shows `[] ＿`. Type `1, 2` in `mi`: `[1, 2] 2`                  |

**Exceptions.** An answer whose award is a list: ANSWERS-1.8. An input bound to a list:
INTERACTION-1.7.

**Why.** A math that is several values would be a second way to write a list, of a second type,
with special cases in every list, operator and answer.

**Related.** LISTS-1.8, LISTS-2.9, VALUES-1.4, ANSWERS-1.8, INTERACTION-1.7, DIAGNOSTICS-2.2.

**Status.** Known violations: #2747 (a list where one value is read, a list input bound to a
math), #2764 (`list` on an extend or copy of an input).

### LISTS-1.8: `<list>` is the tag for every list, and its type is decided at load

**Rule.** `<list>` is the one tag for a list of values, of objects, or of content. It is a
collection (LISTS-1.3): an index picks an item, `numItems` counts them, a `<sort>` or `<shuffle>`
reads its items, and a list written in a list is joined into it.

- **Its type** is decided at load from what is written: `type` when written (LISTS-2.8), else the
  components in it, else math. Pieces of text are maths unless `type` says otherwise:
  `<list>1, 2, 3</list>` is a list of maths, and `type="number"` asks for numbers (`1/4` is
  `0.25`).
- **Every list has a type, an empty one too:** `<list/>` is a list of maths, and takes part in
  every type check with that type, though it adds no items. A `<list>` with no `type` and nothing
  written, written as an item of a list, takes that list's type, so `<list>$a $b <list
name="l2"/></list>` of texts makes `l2` a list of texts. A written `type` always wins; a
  reference to an empty list doesn't take the type of the list it is in.
- **A list-valued attribute or property decides its own type:** `xs="1 2"` is a list of maths and
  `vertices` a list of points.
- **It shows** its items with commas when they are values or objects, and one after another, as a
  `<group>` does, when they are content.
- **`<ol>` and `<ul>` stay**, as content: a block moved whole by a `<shuffle>`. An `<li>` in a
  `<list>` is left out, with a warning suggesting `<ul>` or `<ol>`. A list shown as bullets is a
  repeat in a `<ul>`.
- **Hints:** an info when a math list's pieces are runs of letters, which a math reads as products
  (`red` is `r e d`), suggesting `type="text"`; and one for a math list of tuples in a `<graph>`,
  which draws nothing, suggesting `type="point"`. Where a list sits never changes its type.

**Examples.**

| Written                                                                                 | Result                                                       |
| --------------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| `<list name="l">1, 2, 3</list><p>$l[2]</p>`                                             | shows `1, 2, 3 2`                                            |
| `<list type="number">1/4 1</list>`                                                      | shows `0.25, 1`                                              |
| `<list><point>(1,2)</point> (3,4)</list>`                                               | shows `(1, 2), (3, 4)`                                       |
| `<list name="e"/><list>$e <text>hi</text></list>`                                       | shows a box; an error at the second `<list>` (today `e0076`) |
| `<list name="l"><text>a</text> <list name="l2"/></list><list>$l2 <text>b</text></list>` | shows `a b`                                                  |
| `<list type="content"><p>a</p><p>b</p></list>`                                          | shows `a b`                                                  |
| `<list><li>a</li></list>`                                                               | shows nothing, with a warning at `<li>a</li>`                |
| `<list>red, green</list>`                                                               | shows `r e d, g r e e n`, with an info at the `<list>`       |

**Exceptions.** How text is split: LISTS-1.6. Items of one type: LISTS-2.5. A list in brackets:
LISTS-2.9.

**Why.** Eight typed tags for one component drifted apart, and a `<group>` of several is one item,
so authors had no tag for a list of components.

**Related.** LISTS-1.3, LISTS-2.5, LISTS-2.8, LISTS-1.6, TYPES-2.1.

**Status.** Holds.

### LISTS-2.8: a list's `type` names a value type, an object tag, or `content`

**Rule.** `type` on a `<list>` is one of:

- **a value type:** `math`, `number`, `text` or `boolean`. It says how entries are read and held,
  not which tags may be items: a `<number>` or `<integer>` in a list of maths, or a `<math>` in a
  list of numbers (holding its numerical value), converts with no error. There is no
  `type="integer"`;
- **an object tag**, matched exactly: it takes that tag and the tags built on it, decided by the
  tag written, never by a value. `type="polygon"` takes a `<triangle>`; `type="triangle"` takes no
  `<polygon>`, however many vertices it has;
- **`content`**, since all content is one type.

Anything else (`integer`, a content tag such as `p`, `group`, an input) is an error at the
attribute, which suggests `number` or `content`, and the list's type is decided from what it
holds. `type` in another letter case is applied, with a warning at it.

**Examples.**

| Written                                                                                           | Result                                                                      |
| ------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| `<list type="math"><number>1</number><integer>2</integer></list>`                                 | shows `1, 2`                                                                |
| `<list name="l" type="polygon"><triangle vertices="(0,0) (1,0) (0,1)"/></list><p>$l.numItems</p>` | shows `1`                                                                   |
| `<list type="integer">1 2</list><p>c</p>`                                                         | shows `1, 2`, a box, then `c`; an error at `type="integer"` (today `e0099`) |
| `<list type="p"><p>a</p></list>`                                                                  | shows `a` and a box; an error at `type="p"`                                 |
| `<list type="Text">a b</list>`                                                                    | shows `a, b`, with a warning at `type="Text"`                               |

**Related.** LISTS-1.8, LISTS-2.5, LISTS-2.13, TYPES-2.5, DIAGNOSTICS-2.8.

**Status.** Known violations: #2825 (a tag with an attribute in error shows no box).

### LISTS-2.9: a list in brackets is its items written there

**Rule.** In a math, `($l)` is a tuple of the list's items, `[$l]` an array, `{$l}` a set and
`⟨$l⟩` a vector; `($l, 7)` and `{$l, 7}` append. Whether the list shows commas doesn't matter.

- **An empty list adds no items:** `($l)`, `[$l]` and `⟨$l⟩` are `＿`, with an info that the list
  is empty (there is no empty tuple); `{$l}` is the empty set; `($l, 7)` is `7`.
- **A list of one** adds one item: `($l)` is that item (there is no 1-tuple), `{$l}` a set of one.
- **`{$l}` is exactly the set written out**, duplicates and all.

The LaTeX spellings of the brackets (`\{ \}`, `\langle \rangle`, `\left( \right)`) are LaTeX, read
only where LaTeX is read: in a `<math format="latex">`, a text with `isLatex` or a `.latex`
property, and `<m>`, `<me>`, `<md>`.

**Examples.**

| Written                                                                                            | Result                                            |
| -------------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| `<list name="l">1 2</list><math>($l)</math><math>[$l]</math><math>{$l}</math><math>($l, 7)</math>` | shows `1, 2 (1, 2) [1, 2] \{1, 2\} (1, 2, 7)`     |
| `<list name="l"/><math>($l)</math><math>($l, 7)</math><math>{$l}</math>`                           | shows `＿ 7 \{\}`, with an info at the first `$l` |
| `<list name="l">5</list><math>($l)</math>`                                                         | shows `5 5`                                       |
| `<list name="l">1 2</list><math>⟨$l⟩</math>`                                                       | shows `1, 2 \langle 1, 2 \rangle`                 |

**Related.** LISTS-1.7, LISTS-1.1, VALUES-2.7.

**Status.** Holds.

### LISTS-2.10: a list of points takes vectors, and a list of vectors takes points

**Rule.** Every list of points takes vectors, and every list of vectors takes points, entry by
entry, as `<point>` and `<vector>` do: from a child, a reference, an index or a whole list. A vector
becomes the point at its displacement (not its head); a point becomes the vector from the origin
to it. A change goes back through the same conversion. A `<list>` with no `type` holding both
points and vectors is an error at load, which suggests writing `type="point"` or `type="vector"`.
A vector's head is `$v.head`.

**Examples.**

| Written                                                                    | Result                                                |
| -------------------------------------------------------------------------- | ----------------------------------------------------- |
| `<vector name="v" tail="(1,1)" head="(3,4)"/><list type="point">$v</list>` | shows `(2, 3) (2, 3)`                                 |
| `<point name="P">(3,4)</point><list type="vector">$P</list>`               | shows `(3, 4) (3, 4)`                                 |
| `<list><point>(1,2)</point><vector>(3,4)</vector></list>`                  | shows a box; an error at the `<list>` (today `e0076`) |

**Related.** LISTS-2.5, LISTS-2.8, LISTS-2.13, REFERENCES-2.2.

**Status.** Known violations: #2824 (a whole list of points written in a list of vectors is refused,
with a warning).

### LISTS-2.13: a list's `type` converts each entry of another type, as the type's own tag would

**Rule.** A `<list>` whose `type` is `math`, `number`, `text`, `boolean`, `point`, `vector` or
`interval` reads each entry that isn't of that type as the type's own tag would read it, as if the entry were
wrapped in that tag: `<list type="point">$mi (3,4)</list>` takes the tuple `$mi` holds, as
`<point>$mi</point>` does. This holds for an entry written as a component, as a reference, or as
text with references in it (`($a, 3)`). A change made through the entry, such as a drag, goes back
through the same conversion, as it does through the tag.

- **An entry of the type keeps its identity:** `$P` in a list of points is P, with P's properties
  (`$l[1].styleNumber` is P's). Integer, number and math are one type (LISTS-2.5), so a number
  among maths, or a math among numbers, is of the type, and so is a tag built on the type's (a
  `<matrix>` among maths). Text alone is read as the type, as every list's text is (LISTS-1.6).
- **What converts,** besides the type's own entries (an input counts as its value's type,
  REFERENCES-1.3). A value that isn't what the type wants is a blank, or not a number, with the
  diagnostic the tag gives (VALUES-1.4):

    | `type`    | converts                                                                                                                |
    | --------- | ----------------------------------------------------------------------------------------------------------------------- |
    | `math`    | a text, a point, a vector or an interval; a boolean is a blank with a warning                                           |
    | `number`  | a text, a point, a vector or an interval, each not a number unless it reads as one; a boolean is a blank with a warning |
    | `text`    | a math, a boolean, a point or an interval                                                                               |
    | `boolean` | a math or a text, each a blank with a warning suggesting a comparison                                                   |
    | `point`   | a math, or a vector at its displacement (LISTS-2.10); an interval is a blank                                            |
    | `vector`  | a math, or a point (LISTS-2.10); a boolean or an interval is a blank                                                    |

| `interval` | a math, read as an interval |

- **Beside its entries,** the list takes what the type's list takes: constraints in a list of
  points. A `<group>` written in it holds entries, each read so.
- **An entry with no conversion is an error at load**, at the list, as items of more than one
  type are (LISTS-2.5): a text among points, a vector among texts, a `<line>` in any of them.
  A list of any other object takes only its own (LISTS-2.8).
- **With no `type`,** items of more than one type are still an error (LISTS-2.5).

**Examples.**

| Written                                                                                                          | Result                                                                                                             |
| ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `<mathInput name="mi" prefill="(1,2)"/><list type="point">$mi (3,4)</list>`                                      | shows `[(1, 2)] (1, 2), (3, 4)`. Type `(5,6)` in `mi`: `[(5, 6)] (5, 6), (3, 4)`                                   |
| `<mathInput name="mi" prefill="(1,2)"/><graph><list name="l" type="point">$mi (3,4)</list></graph>`              | shows `[(1, 2)] [graph]`. Drag `$l[1]` to `(5, 6)`: `[(5, 6)] [graph]`                                             |
| `<list type="point"><math>(1,2)</math> (3,4)</list>`                                                             | shows `(1, 2), (3, 4)`                                                                                             |
| `<graph><list name="l" type="point"><math name="m">(1,2)</math></list></graph><p>$m</p>`                         | shows `[graph] (1, 2)`. Drag `$l[1]` to `(5, 6)`: `[graph] (5, 6)`                                                 |
| `<list type="point"><vector tail="(1,1)" head="(3,4)"/></list>`                                                  | shows `(2, 3)`                                                                                                     |
| `<graph><vector name="v" tail="(1,1)" head="(3,4)"/><list name="l" type="point">$v</list></graph><p>$v.head</p>` | shows `[graph] (3, 4)`. Drag `$l[1]` to `(4, 4)`: `[graph] (5, 5)`                                                 |
| `<number name="n">0.5</number><list name="l" type="math">$n x</list>`                                            | shows `0.5 0.5, x`                                                                                                 |
| `<math name="m">1/4</math><list type="number">$m <math>3/4</math></list>`                                        | shows `\frac{1}{4} 0.25, 0.75`                                                                                     |
| `<text name="t">x+1</text><list type="math">$t <text>2y</text></list>`                                           | shows `x+1 x + 1, 2 y`                                                                                             |
| `<math name="a">1</math><list type="point">($a, 3)</list>`                                                       | shows `1 (1, 3)`                                                                                                   |
| `<point name="P" styleNumber="2">(1,2)</point><list name="l" type="point">$P</list><p>$l[1].styleNumber</p>`     | shows `(1, 2) (1, 2) 2`                                                                                            |
| `<boolean name="b">true</boolean><list type="math">$b 2</list>`                                                  | shows `true ＿, 2`, with a warning at `$b` (today `w0203`)                                                         |
| `<list type="boolean"><number>1</number> true</list>`                                                            | shows `＿, true`, with a warning at the `<number>` (today `w0203`)                                                 |
| `<graph><list name="l" type="point">(1,2) (3,3)<constrainToGrid dx="2" dy="2"/></list></graph><p>$l</p>`         | shows `[graph] (2, 2), (4, 4)`                                                                                     |
| `<list type="point"><text>a</text></list><p>c</p>`                                                               | shows a box, then `c`; an error at the `<list>` (today `e0076`)                                                    |
| `<line name="k" through="(0,0) (1,1)"/><list type="point">$k (1,2)</list><p>c</p>`                               | shows a box, then `c`; an error at the `<list>` (today `e0076`)                                                    |
| `<list><math>1</math><text>a</text></list>`                                                                      | shows a box; an error at the `<list>` (today `e0076`)                                                              |
| `<list type="math"><group><mathInput/> 4</group> 3</list>`                                                       | shows a box, then `4, 3`; an error at the `<mathInput>`, as in any list of values (REFERENCES-1.11, today `e0100`) |

**Exceptions.** How text alone is read as the type: LISTS-1.6. A list of an object with no value,
or of content: LISTS-2.8. A whole list of points in a list of vectors: LISTS-2.10. Where a typed
tag leaves an entry out with a warning (a vector in a `<textList>`), `<list type>` is an error at
load instead (#3255).

**Why.** A typed list tag (`<pointList>`, `<mathList>`, …) takes these entries, and `<list
type="…">` is to do all a typed tag does, so that the tags can be retired. Reading an entry as its
tag reads it gives one rule for both.

**Related.** LISTS-2.5, LISTS-2.8, LISTS-2.10, LISTS-1.6, VALUES-1.4, REFERENCES-1.3,
INTERACTION-1.2.

**Status.** Holds. Open: #3254 (the edges of the table: a vector among texts, a point among
booleans, a text or a boolean among points, and points among numbers), #3255 (a child the typed
tag leaves out with a warning).

### LISTS-2.11: a list is one-dimensional: what would make a list of lists is an error

**Rule.** A list written directly in a list is joined into it (`<list>$a 3</list>`), and a
`<group>` of several is one item. The forms that would make a list of lists are an error at load,
at the item, shown as a box, as an item of a `<list>`, a `<sort>` or a `<shuffle>`, written or by
reference:

- a `<group>` holding one list or other collection (`<group>$l</group>`, `<group>$r</group>`, a
  selection of several);
- a `<group>` holding text the list would split into several entries (`<group>a, b, c</group>`);
- a collection each of whose items holds one collection: `<list>$r</list>` of a repeat whose
  iterations each hold a repeat or a list, and likewise picks.

The message says lists of lists aren't supported yet, and to write the list without the `<group>`.
Two-dimensional data is a repeat, or groups of several named components (`$l[2].x`).

**Examples.**

| Written                                                                                 | Result                                                |
| --------------------------------------------------------------------------------------- | ----------------------------------------------------- |
| `<list name="a">1 2</list><list>$a 3</list>`                                            | shows `1, 2 1, 2, 3`                                  |
| `<list><group><list>a, b</list></group><group><list>c, d</list></group></list><p>c</p>` | shows two boxes, then `c`; an error at each `<group>` |
| `<list><group>a, b, c</group></list>`                                                   | shows a box; an error at the `<group>`                |

**Why.** Joining a list inside a group would surprise whoever meant two dimensions, and treating it
as one item would decide a question not decided yet. As errors, nothing relies on either.

**Related.** LISTS-2.4, LISTS-2.5, LISTS-1.8.

**Status.** Known violations: #2847 (these forms are joined, with no error). Open: #2846
(two-dimensional lists: a `<group>` kept whole as one item).

### LISTS-1.9: an operator on one value, given a list, applies to each entry

**Rule.** An operator that takes one value (`<floor>`, `<ceil>`, `<abs>`, `<round>`, `<sign>`, …),
given a list, applies to each entry and gives a list of the results, in order, which an index
reads. Given lists of different lengths where it combines them entry by entry, an operator is an
error at load when the lengths are known from the DoenetML.

**Examples.**

| Written                                                               | Result                          |
| --------------------------------------------------------------------- | ------------------------------- |
| `<list name="l">1.5 2.5 -3.2</list><p><floor>$l</floor></p>`          | shows `1.5, 2.5, -3.2 1, 2, -4` |
| `<p><abs><list>-1 2</list></abs></p>`                                 | shows `1, 2`                    |
| `<list name="l">1.5 2.5</list><floor name="f">$l</floor><p>$f[2]</p>` | shows `1.5, 2.5 1, 2 2`         |

**Exceptions.** A list read where one value is read, as in a `<math>`, is a type mismatch: LISTS-1.7.

**Why.** Applying a function to each entry is what an author means by it, and it saves a repeat
for every list.

**Related.** LISTS-1.7, LISTS-1.2, LISTS-2.3.

**Status.** Known violations: #1954 (an operator given a list shows nothing, and an index into it
names nothing).

### LISTS-2.12: `<searchSorted>` and `<indexOf>` give `0` for a target that has no place

**Rule.** `<searchSorted>` gives the place a target would take among the sorted items, and
`<indexOf>` the place of the target among the items, both counted from 1. A target that has no
place gives `0`: for `<indexOf>`, one that isn't among the items; for `<searchSorted>`, one that
takes no part in the ordering, such as a symbol among numbers. A `<searchSorted>` target written in
the DoenetML that can never have a place is a warning at load, at `target`.

**Examples.**

| Written                                                                                    | Result                                    |
| ------------------------------------------------------------------------------------------ | ----------------------------------------- |
| `<p><searchSorted target="4">1 3 5</searchSorted> <indexOf target="3">1 3 5</indexOf></p>` | shows `3 2`                               |
| `<p><searchSorted target="x">1 3 5</searchSorted></p>`                                     | shows `0`, with a warning at `target="x"` |
| `<p><indexOf target="x">1 3 5</indexOf></p>`                                               | shows `0`                                 |

**Exceptions.** A `<sort>` of a value that takes no part in the ordering: LISTS-2.5.

**Related.** LISTS-2.5, LISTS-1.2.

**Status.** Known violations: #1965 (`<searchSorted>` gives a place past the end for such a
target, with no warning).

---

## List entries

### LISTS-1.4: a list entry stands for the component it came from

**Rule.** An entry of a list, a `<collect>`, a `<sort>` or a `<shuffle>` stands for the component
it came from: its value, its label, `fixed`, `draggable`, its display settings, its own `styleNumber`
and its own `hide` (LISTS-1.5). A property of a component, such as `$line.point1`, is a value, not
a component, so it has no label of its own (PROPERTIES-1.1).

**Examples.**

| Written                                                                                                                       | Result                     |
| ----------------------------------------------------------------------------------------------------------------------------- | -------------------------- |
| `<list name="l" type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><p>$l[1].styleNumber $l[1].x</p>` | shows `(1, 2), (3, 4) 3 1` |
| `<list name="l"><point fixed>(1,2)</point></list><p>$l[1].fixed</p>`                                                          | shows `(1, 2) true`        |

**Related.** LISTS-1.5, LISTS-2.6, LISTS-2.7, PROPERTIES-1.1.

**Status.** Holds.

### LISTS-2.6: a list entry is a target as the component it came from is

**Rule.** A list entry such as `$l[2]` stands for the component it came from as a target too: of
a trigger, a label, a `<ref>` or an action. Clicking the component counts as clicking the entry.

**Examples.**

| Written                                                                                                                                                                                                | Result                                    |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------- |
| `<graph><list name="l" type="point"><point name="A">(1,2)</point></list></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$l[1]" target="$n" newValue="$n+1" type="number"/>` | shows `[graph] 0`. Click `A`: `[graph] 1` |

**Related.** LISTS-1.4, ACTIONS-1.4.

**Status.** Holds.

### LISTS-1.5: a hidden entry is not drawn but still counts; a list's own attributes act on its entries

**Rule.** For every list:

1. **A hidden entry is not drawn**, so it is not in the text shown by what holds it, such as a
   `<p>`. It still counts for indices (`$l[k]` keeps its meaning), and wherever the list is read
   as a value: `<math>($l)</math>` and `<text>$l</text>` include it (VALUES-2.2).
2. **A reference follows the entry's own `hide`.** `$l[k]` placed elsewhere is hidden when its
   source has a `hide` of its own, unless the reference sets `hide` itself, and shown when only
   something holding it is hidden: the list, or a hidden list or group between the entry and the
   list (INHERITANCE-2.4). `$l` placed elsewhere keeps an entry hidden when its source is hidden.
3. **Properties are values and include hidden entries:** `numItems`, an index, and `$l[k].text`.
4. **A copy hides the same entries as its source** (COPIES-1.1).
5. **A list's own attributes act on its entries as a container's do** (INHERITANCE-1.5): they fill
   in what an entry's source doesn't set, and never override or clear it. `hide="false"` on a list
   doesn't reveal entries whose sources are hidden; an entry's own `styleNumber` and display
   settings win, and the list's apply where the source sets none. To override many entries, write
   an extend of each.
6. **A tag that reads its children while ignoring its own hiding** (a `<choice>`'s text, the
   child an `<li>` leads with, a `<chart>`'s series) counts a child exactly when it would be drawn
   if the tag were shown, counting everything between them, the list included.

**Examples.**

| Written                                                                                                                                    | Result                     |
| ------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------- |
| `<list name="l"><number hide>1</number><number>2</number></list><text>$l</text><p>$l[1]</p>`                                               | shows `2 1, 2`             |
| `<list name="l" hide><math>x</math><math>y</math></list><p>$l[1]</p>`                                                                      | shows `x`                  |
| `<list name="l"><math hide>x</math><math>y</math></list><p>$l</p><math>($l)</math>`                                                        | shows `y y (x, y)`         |
| `<collect componentType="math" from="$g" hide="false"/><group name="g"><math hide>x</math><math>y</math></group>`                          | shows `y y`                |
| `<list name="l" styleNumber="2"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><p>$l[1].styleNumber $l[2].styleNumber</p>` | shows `(1, 2), (3, 4) 3 2` |

**Why.** `hide` on an entry means what it means on any component, and every list is one family.

**Related.** LISTS-2.7, LISTS-1.4, INHERITANCE-1.5, INHERITANCE-2.4, VALUES-2.2.

**Status.** Holds.

### LISTS-2.7: `.hide` and `.hidden` of a list entry

**Rule.**

1. **An entry carries its source's own `hide`.** `$l[k].hide` is the source's attribute, and
   `false` for a generated entry, such as a sequence's. A list's own `hide` never becomes its
   entries' `hide`, including for `<collect hide>`.
2. **`$l[k].hidden`** is true when the entry's `hide` is, or when anything holding it is hidden:
   the list, or a hidden list or group between the entry and the list.
3. **A change to `$l[k].hide`** goes to the source's `hide`, as a change to the entry's value does.

**Examples.**

| Written                                                                                                                 | Result                                        |
| ----------------------------------------------------------------------------------------------------------------------- | --------------------------------------------- |
| `<list name="l"><math hide>x</math><math>y</math></list><p>$l[1].hide $l[1].hidden $l[2].hidden</p>`                    | shows `y true true false`                     |
| `<list name="l" hide><math>x</math><math>y</math></list><p>$l[1].hide $l[1].hidden</p>`                                 | shows `false true`                            |
| `<sequence name="s" from="1" to="2"/><p>$s[1].hide</p>`                                                                 | shows `1, 2 false`                            |
| `<list name="l"><math name="m">1</math><math>2</math></list><booleanInput name="b" bindValueTo="$l[1].hide"/><p>$m</p>` | shows `1, 2 [false] 1`. Check `b`: `2 [true]` |

**Related.** LISTS-1.5, LISTS-1.4, INHERITANCE-2.4.

**Status.** Known violations: #3226 (a change to `$l[k].hide` does nothing).

---

## Tier 3

- **The typed list tags** (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`,
  `<pointList>`, `<vectorList>`, `<intervalList>`, `<tupleList>`) are being phased out (#2678): the
  converter (#2457) rewrites each to a `<list>`, writing `type` only where the default differs, and
  a `<group asList>` sorted, shuffled or indexed as a list to a `<list>`. Until then each acts as a
  `<list>` of its type, with these differences: it keeps `numComponents` (and `numPoints`,
  `numVectors`, `numValues`, `numIntervals`) beside `numItems`, names that go with the tags
  (LISTS-2.3); it reads a `<group>`'s components as
  its items, where a `<list>` takes a group of several as one item (PLACEMENT's Tier 3); a
  `<tupleList>` checks that each piece is in brackets. A typed list's own entry brackets
  (`excludeCombinations`, a tuple or interval list) take only `( [ {`. Their tests that pin these
  (`listcomponentvaluelists.test.ts`, `listcomponentpointlists.test.ts`) keep their values once
  rewritten with `<list>`.
- **How commas are made.** One array the core builds for each composite's items, read by four
  consumers (the renderer, a text's value, the string a `<math>` parses, the flat DAST), through
  `compositeLists.ts` in `@doenet/utils`; `compositeCommas.test.tsx` pins the exact range array.
  Where implicit multiplication lands around a list in a math is not settled.
- **Which build a tag gets** (LISTS-2.2). The JavaScript core builds a repeat, collect, sort or
  shuffle as one list component when the result looks the same, and keeps a guard list of about 40
  forms that stay composites (`repeatValueLists.test.ts`); the cells core has one form. The census
  and "which form was built" assertions (`_repeatValueList`, `repeatPointLists.test.ts`,
  `listcomponentcollections.test.ts`), whether a reorder reuses or rebuilds the items
  (`sort.test.ts`, with its "more than half moved means rebuild" rule), the saved-state key formats
  of `<sort>` and `<collect>`, and the known differences between the forms (#2229, #2255) are not
  something an author can tell apart. The conformance matrix
  (`src/test/conformance/collections.test.ts`) runs every source of a collection against every
  behavior and reads private state.
- **How an entry reads its settings.** Each entry's display, presentation, `fixed` and
  `fixLocation` come from one variable that reads that entry's child once, and a list places an
  entry by the counts of the children before it, not their values (so an entry may read an earlier
  entry of its list, NAMES-1.7).
- **A composite `<collect>`** decides an entry's style when it makes each replacement, so a source
  that switches between setting a style and not setting one is not followed (#2426).
- **An action naming both a component and its entry** (`$A $l[1]`, with `A` the list's first
  point) fires twice. Lists that aren't written (a `<sequence>`, a sampler, an operator) take no
  entry click actions.
- **PreTeXt's `<list>`**, a titled, numbered block around an `<ol>` or `<ul>`, is not supported.
  If it is added, a tag's kind would no longer come from the tag alone (LISTS-1.3).
- **Diagnostic codes** (`e0076`, `e0077`, `e0080`, `e0098`, `e0099`, `e0100`, `w0193`, `w0200`,
  `w0203`, `i0058`, `i0064`) and their texts.

## Coverage gaps

- Commas in a `<math>` for a repeat, a select, a collect and a sequence.
- Commas themselves: the cases compare text without them.
- LISTS-2.6: a case's `click` names a component, so it can't click a list entry as it is drawn.
