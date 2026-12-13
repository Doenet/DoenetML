# Types

This document covers the type of every value a reference reaches: what decides it, and when.

Part of the [DoenetML principles](README.md). `TYPES-1.n` are Tier 1, author guarantees;
`TYPES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case in [cases/types.json](cases/types.json), run on the JavaScript core and
the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a blank. A
diagnostic is given by its level and the text it marks; its code is
today's, and a maintainer may change it (DIAGNOSTICS, Tier 3).

---

### TYPES-1.1: every value a reference reaches has one type, decided from the DoenetML

**Rule.** Whether a value is a math, a number, a text, a boolean, a point or any other type is
decided from what the author wrote, when the document loads. What a reader enters, the variant,
the case shown and saved state never change a type. So whether `<point extend="$x"/>` is allowed,
and what `$x` gives in a `<math>`, is known before anyone reads the document, the same in every
variant, and a tag made from a value of a type it can't be made from is an error at load
(REFERENCES-2.2).

**Examples.**
| Written | Result |
|---|---|
| `<select name="s" type="text">a b</select><point extend="$s"/>` | error at `<point extend="$s"/>` (a text can't make a point), in every variant: shows the text picked, then an error box |
| `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hi</when></award></answer><point extend="$a.currentResponses.ti"/>` | error at `<point extend="$a.currentResponses.ti"/>` at load, before anything is typed: the response `ti` is a text |
| `<choiceInput name="c"><choice><math>(1,2)</math></choice><choice>cat</choice></choiceInput><point extend="$c.selectedValue"/>` | error at `<point extend="$c.selectedValue"/>` at load, whichever choice is selected: one choice is a text, so the value is a text |

**Exceptions.**
- Which tag may be made from which type: REFERENCES-2.2.
- A value of the right type that can't be used now (a point from a math that isn't a tuple yet)
  is missing, with an info (VALUES-1.2, DIAGNOSTICS-2.2), not an error.

**Why.** An author who loads a document and sees no error must be able to trust that no reader,
in any variant, meets one (DIAGNOSTICS-1.1). That needs every type to be known at load.

**Related.** TYPES-2.1, TYPES-2.3, TYPES-2.4, REFERENCES-2.2, DIAGNOSTICS-1.1.

**Status.** Known violations: #2646 (some types the DoenetML decides are still `e0091`, TYPES-2.3).

---

## What decides a type

### TYPES-2.1: a property's type is fixed by its tag, or worked out at load from what is written

**Rule.** A property has the type its tag gives it, or, where that depends on the document, the
type worked out when the document loads from what is written: the attributes that say a type
(`type`), and the tags of the components it is made from. A part's type is its tag, as
REFERENCES-2.2 types parts: a bare `$y` is y's tag, a list's entry its entry type, and a part
inside a choice follows CHOICES-1.5's every-branch rule. Never from a value.
- A selectable type (`<select>`, `<selectFromSequence>`, a `<slider>`'s `value` and `items`,
  `<animateFromSequence>`'s `value`) is typed by its `type`.
- A `<choiceInput>`'s values are maths when every choice holds one `<math>`, and texts otherwise,
  also when a `<repeat>` makes the choices.
- A property made into points or vectors (`$c.center`, `$pl.vertices[2]`, `$v.displacement`) has
  that type: a point or a vector, not a math.
- A property whose type would follow its value is not a property: `$g.grid` of a `<graph>` names
  nothing.

**Examples.**
| Written | Result |
|---|---|
| `<circle name="c" center="(1,2)"/><point extend="$c.center"/><text extend="$c.center"/>` | shows `(1, 2)`, then an error box; error at `<text extend="$c.center"/>` (a point can't make a text) |
| `<choiceInput name="c"><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput><point extend="$c.selectedValue"/>` | no error: the values are maths, so a point can be made. Nothing is selected, so the point is missing |
| `<graph name="g"/><p>$g.grid</p>` | error at `$g.grid`: an error box in the `<p>` |

**Exceptions.**
- Plain text, typed by where it is written: TYPES-2.6.
- An answer's responses, each with its own type: TYPES-2.2.
- How a value's type converts when a tag of another type is made from it: REFERENCES-2.2.

**Related.** TYPES-1.1, TYPES-2.2, TYPES-2.6, REFERENCES-2.2, CHOICES-1.5, LISTS-2.5.

**Status.** Known violations: #2646 (`<text extend="$pl.vertices"/>` of all a polyline's vertices
is an empty text with no error).

### TYPES-2.2: an answer's responses may differ in type, each decided at load

**Rule.** An answer's responses are reached by name, and each has its own type, decided at load:
an input's type, or the tag of the component that is the response. `$a.currentResponses.ti` of a
`<textInput name="ti">` is a text beside a `<mathInput>`'s math. A response missing now has the
type it has when it is there: a text `＿`, a math `＿`, a number `NaN`, a boolean `false`. A
response from a `<conditionalContent>` has the type every case gives it, as CHOICES-1.5 types a
name; a math in one case and a text in another is an error at the `<conditionalContent>`, with
its error box in place of it.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi" prefill="x"/><textInput name="ti" prefill="hi"/><answer name="a"><award><when>$mi = x and $ti = hi</when></award></answer><p><math extend="$a.currentResponses.mi"/> <text extend="$a.currentResponses.ti"/></p>` | shows `[x] [hi] [answer] x hi`; no error |
| `<list name="l" type="text">a b</list><answer name="a"><award><when>$l[3] = c</when></award></answer><p><boolean extend="$a.currentResponse"/></p>` | error at `<boolean extend="$a.currentResponse"/>`: the response is a missing text, and a text can't make a boolean |
| `<booleanInput name="b"/><answer name="a"><award><when><conditionalContent><case condition="$b"><math isResponse>x</math></case><else><text isResponse>a</text></else></conditionalContent> = x</when></award></answer>` | error at the `<conditionalContent>`: shows `[false]`, then an error box in its place, then `= x` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>x</math></case><else><math>y</math></else></conditionalContent><answer name="a"><considerAsResponses>$cc</considerAsResponses><award><when>$cc = x</when></award></answer><p><text extend="$a.currentResponse"/></p>` | shows `[false] y [answer] y`; no error: the response is a math in every case, and a text can be made from a math |

**Exceptions.**
- An answer's own type, which decides how its awards are read: ANSWERS-1.3.
- A response whose type can't be decided at load: TYPES-2.3.

**Related.** TYPES-2.1, TYPES-2.3, TYPES-2.4, ANSWERS-1.2, ANSWERS-2.1, CHOICES-1.5, VALUES-1.2.

**Status.** Known violations: #2646 (`forAnswer` inputs of different types, a response
reached through an index, and a response from a `<conditionalContent>` whose cases are all maths
are `e0091` though written; a missing list response isn't given its entry type).

### TYPES-2.3: a type that can't be decided is an error at load

**Rule.** Where what is written doesn't decide a type, a reference that needs it is an error at
load, at the reference. In practice it is an answer's responses of more than one type, in places
known only as the document runs: made by a `<repeat>` or a `<select>` in an award, or beside a
list whose length can change. The reference is the error, whether it is bare, made into a tag or
in an expression; the answer still grades, and its inputs can still be read.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi"/><textInput name="ti"/><answer name="a"><award><when><repeat for="1 2" valueName="v"><math isResponse>$v$mi</math></repeat><text isResponse>$ti</text></when></award></answer><p>$a.currentResponses</p>` | error at `$a.currentResponses`: shows `[] [] [answer]`, then an error box in the `<p>` |

**Exceptions.**
- A response whose type is decided, though only the run time orders it: TYPES-2.2 (it is to be
  typed, not an error).
- A type a reference reaches through a choice: CHOICES-1.5.

**Related.** TYPES-1.1, TYPES-2.2, REFERENCES-2.2, DIAGNOSTICS-1.1, DIAGNOSTICS-2.7.

**Status.** Known violations: #2646 (some of these errors are for types the DoenetML decides; a
reference to an undecided type that only the run time finds makes nothing, with no diagnostic).

### TYPES-2.4: saved state never decides a type

**Rule.** A type is the DoenetML's, so a reload gives the type the DoenetML gives, whatever was
saved, and saved state carries no type (SAVING-2.3).

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hi</when></award></answer><p><math extend="$a.currentResponses.mi"/></p><point extend="$a.currentResponses.ti"/>` | error at `<point extend="$a.currentResponses.ti"/>`. Typing `x` into `mi` shows `x` in the `<p>`; after a reload, it still shows `x` and the same error |

**Related.** TYPES-1.1, SAVING-2.1, SAVING-2.3.

**Status.** Holds.

### TYPES-2.5: a type, tag or property named in an attribute is written literally

**Rule.** An attribute that says what type a component's values are (`type` on `<select>`,
`<sequence>`, `<repeat>`, `<sort>`, `<list>`, `<answer>`, `<updateValue>`, …), which tag to take
(`<collect componentType>`, `<dataFrame columnTypes>`), which property to read
(`<sort sortByProp>`), or whether a value is one value or a list (`<choiceInput selectMultiple>`)
is read when the document loads, before any reference. A reference there is an error at the
attribute: `type="$t"` and `componentType="$t"` are errors alike, and the tag is made without
the attribute (DIAGNOSTICS-2.8). A type named this way is a tag name, matched exactly
(NAMES-1.1): `type="Text"` is applied as `text` with a warning for one release, as
`componentType="Math"` is, and then becomes an error.

**Examples.**
| Written | Result |
|---|---|
| `<text name="t">text</text><select type="$t">a b</select>` | error at `type="$t"` |
| `<text name="p">x</text><sort sortByProp="$p"><point>(2,1)</point><point>(1,2)</point></sort>` | error at `sortByProp="$p"` |
| `<group name="g"><math>x</math></group><text name="t">math</text><collect componentType="$t" from="$g"/>` | error at `componentType="$t"` |
| `<boolean name="b">true</boolean><choiceInput selectMultiple="$b"><choice>a</choice><choice>b</choice></choiceInput>` | error at `selectMultiple="$b"` |
| `<select name="s" type="Text">a b</select><point extend="$s"/>` | warning at `type="Text"`; the values are texts, so error at `<point extend="$s"/>` |

**Exceptions.** Three attributes named `type` choose a kind of something, not a type, and are
keywords that may be one reference (ATTRIBUTES-1.2), like `simplify`: `<chart type>` (`bar`, …),
a sampler's distribution (`<sampleRandomNumbers type="uniform">`) and `<extractMath type>`.

**Why.** So every type is in what is written (TYPES-2.1), and an author meets one rule wherever a
type is named.

**Related.** TYPES-2.1, NAMES-1.1, DIAGNOSTICS-2.8, ATTRIBUTES-1.2.

**Status.** Known violations: #2647 (`<collect componentType>` and `<dataFrame columnTypes>` take
a reference; a type in another case is `w0145` and read as no type), #2756 (`selectMultiple`
takes a reference).

### TYPES-2.6: plain text in a list is maths unless `type` says otherwise, typed at load

**Rule.** Plain text written as a list's items is cut into pieces and typed when the document
loads, by a `type` when one is written, which always wins, and otherwise as maths. This holds
wherever plain text gives items: a `<list>` (LISTS-1.8), a `<repeat>`'s `for`, `<select>`'s text,
and the tags that compare or count values (`<sort>`, `<sortIndices>`, `<shuffle>`, `<argMin>`,
`<argMax>`, `<indexOf>`, `<searchSorted>`, `<tally>`, `<binCounts>`). No kind is detected from
the pieces: numbers are floating point, so `1/3` would turn into `0.3333…`, and what a list shows
would change as one piece changed. Maths compare as LISTS-2.5 says: those with a numerical value
by value, before those without, which compare by their text. A math keeps its value only: `007`
is `7`. `type="number"` asks for numbers, and words need `type="text"`: as maths, `apple` is a
product of letters.

Components in those tags are typed by their tags, and a `<number>` beside a `<text>` in a
`<tally>` or `<markers>` is an error at the tag, as LISTS-2.5 makes it for `<sort>`. Plain text is
never such a mix.

**Examples.**
| Written | Result |
|---|---|
| `<sort>10 2 1</sort>` | shows `1, 2, 10` |
| `<sort>10 9 x</sort>` | shows `9, 10, x` |
| `<sort>b 10 a</sort>` | shows `10, a, b` |
| `<indexOf target="b">a b c</indexOf>` | shows `2` |
| `<sort type="text">10 2 1</sort>` | shows `1, 10, 2` |
| `<sort type="text">banana apple</sort>` | shows `apple, banana` |
| `<sort>007 3</sort>` | shows `3, 7` |
| `<sort type="text">007 3</sort>` | shows `007, 3` |
| `<tally><number>1</number><text>a</text></tally>` | error at the `<tally>`, an error box in its place |
| `<repeat for="1 x" valueName="v"><math>2$v</math></repeat>` | shows `2 1, 2 x`: both pieces are maths |

**Exceptions.**
- In an `<answer>`'s awards, plain text is read as the answer's type: ANSWERS-1.3.
- A `<sort>` or `<shuffle>` of components of more than one type: LISTS-2.5.
- How text is cut into pieces: LISTS-1.6.

**Related.** TYPES-2.1, LISTS-2.5, LISTS-1.6, LISTS-1.8, REPEATS-2.1, ANSWERS-1.3.

**Status.** Holds on the JavaScript core. Known violations: #3163 (the cells core reads the pieces
in a `<sort>` as texts, so `<sort>10 9 x</sort>` shows `10, 9, x`, and an `<indexOf>` of them
shows nothing; a number beside a text in a `<tally>` is counted, not an error).

---

## Tier 3

- **A `<dataFrame>`'s `auto` column type** is worked out from its data file as the document
  runs. A data file is not the DoenetML, so it is outside TYPES-1.1; `columnTypes` written as
  `number` or `string` is TYPES-2.5's.
