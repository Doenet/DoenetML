# Types are the author's: a tag makes that tag, and a value converts only as the principles allow

Status: proposed 2026-11-24. Aligns the core with the DoenetML principles
on types (Doenet/DoenetML `docs/principles/`, branch
`claude/wizardly-cray-9tas6j` at `e88b27e`): TYPES-1.1 and TYPES-2.1 to TYPES-2.5,
REFERENCES-2.2, VALUES-1.1, the type mixes of VALUES-1.4 and
VALUES-1.4, values with entries (NAMES-1.3; LISTS-1.3) and DIAGNOSTICS-2.3.
Builds on ADR 0032 (plans are typed ports), ADR 0043 (an operator is
numeric or symbolic by its operands' types), ADR 0046 (missing is a value
of its own) and ADR 0041 (every list is a sequence).

## Context

The principles separate two things this core runs together:

- **The author's type**: what a component *is*, decided from the DoenetML
  before anyone reads the document (TYPES-1.1). A tag you write makes that tag
  (REFERENCES-1.1): `<math>` is always a math, whatever it holds. A conversion
  between types happens only where the principles allow it (REFERENCES-2.2's
  table), and a value of one type where another is wanted is either
  converted (VALUES-1.1) or a *type mix*: a blank in its place and a warning at
  load (VALUES-1.4).
- **The core's representation**: which cells hold the value and whether
  each is a number, a string id or an engine handle (`PortType`,
  ADR 0032).

Here the representation decides the type. Probes of the core at `6a6c5a5`
(each a document loaded with `testing::test_utils::load`):

| Written | Principles | This core |
|---|---|---|
| `<math>(1,2)</math>` | a math holding a tuple | a `<point>` (`settled_type`); `(1,2,3)` a `<tuple>` |
| `<math>(x,1)</math>` | a math | a point at `(NaN, 1)`, silently |
| `<math extend="$m"/>` of that math | the math again | "cannot extend a `<point>` as a `<math>`" |
| `<math>$P</math>`, `<text>$P</text>`, `$m + (1,1)` | the tuple | "a reference inside math must name one cell" |
| `<boolean>$P = (1,2)</boolean>` | compares the coordinates | the document failed to load |
| `<number>$t</number>` of the text `hi` | `NaN` (VALUES-1.1) | `5`: the string id read as a number |
| `<math>$b+1</math>`, `<number>$b</number>` | blank, `w0203` (VALUES-1.4) | `2`, `1` |
| `<boolean>$n</boolean>`, `<boolean>$t</boolean>` | blank, `w0203` (VALUES-1.4) | `false`, silently |
| `<boolean>$b = 1</boolean>` | type mix, `w0203` | `true` |
| `$t > $n`, `$t = $n` | `w0204` / compares | refused |
| `<number convertBoolean>$b</number>` | `1` | refused: nothing reads `convertBoolean` |
| `<text extend="$n"/>`, `<number extend="$t"/>` | allowed (REFERENCES-2.2) | refused |
| `<point extend="$v"/>`, `<math extend="$P"/>`, `<point extend="$m"/>` | allowed (REFERENCES-2.2) | refused |
| `<number extend="$a"/>` of an angle, `<math extend="$l"/>` of a line | allowed (REFERENCES-2.2) | refused |
| `<mathInput extend="$m"/>` | `e0062`, an input is not its value | allowed |
| `$v[1]`, `$mi[1]`, `$mv[1]` of `⟨8,9⟩`, `$m.value[2]` | an entry (NAMES-1.3) | "cannot be indexed" |
| `$ms[1]` of a scalar | `w0100`, "has no entries" | `cells-not-indexable` |
| diagnostic for `<label extend="$t"/>` | names `<label>` (DIAGNOSTICS-2.3) | names `<group>` |

## Decision

### 1. A component's type is its tag's, decided at load

Outlining settles each element's **author type** from its tag (and a
parent's declaration, ADR 0055), never from what it holds. Every check
the principles state in types reads the author type: an extend's type
change, a branch interface (CHOICES-1.5), a list's entry type, an answer's
type, a diagnostic. How the value is held is the planner's choice, read
only by the build.

A `<math>` whose text is a numeric tuple keeps its entries in cells of
their own, as a point's coordinates are, but it is a `<math>`: its type
is `Math`, it has a math's props, and a reference, a renderer and a
diagnostic see a math. `ComponentType::Tuple`, and a `<math>` settled as
a `<point>`, go away.

Amended 2026-12-25 (#3480): entry cells are for a tuple whose text names
something, `($a, 2)`, which writes to what it names and so keeps its size.
One that names nothing, `(1,2)`, is a value and takes any value given to
it. It is held as one expression, and its entry ports are read from that
(`SymKind::Entry`, then `SymKind::EntryNumber` where the entry is written
as a number), so they follow a value of another shape.

### 2. Values with entries are one shape, read alike

A **value with entries** is a point, a vector, coords, a math holding a
tuple or vector, a matrix, and an input holding one (LISTS-1.3's "one
thing"). Each exposes its entries the same way: an `entries` sequence
(ADR 0041) whose length is settled at load where the DoenetML settles
it (a point's two coordinates, a written numeric tuple) and read from the
value where it does not (a symbolic math, a `<mathInput>`), through an
engine instruction that takes entry `k` of an expression, missing past
the end.

From that one shape:

- **An index** `[k]` after any of them is entry `k`, `$x.value[k]` is the
  same, and an index after a scalar is warning `doenet-w0100` ("this
  value has no entries"), the same for every type.
- **Inside math**, a reference to a value with entries is a tuple leaf:
  a tuple of its entries' leaves. So `<math>$P</math>` is `(1, 2)`,
  `$m + (1,1)` adds entrywise in the engine, `$P = (1,2)` compares the
  coordinates, and `<text>$P</text>` shows `(1, 2)`.
- **A type change** between them (§3) maps entries to entries.

### 3. One conversion table (REFERENCES-2.2)

`ComponentType::conversion(from, to)` is the one table, declared by the
types and read by outlining (an extend, a copy), the type pass and the
bridge. Its answers:

| From → to | Conversion |
|---|---|
| same type | none |
| number, math ↔ number, math | the value (today's `extends_as`) |
| number, math, boolean → text | the value shown, as `rendered_text` shows it |
| text → number, math | the text parsed: a number, or `NaN` / a blank that doesn't parse (VALUES-1.1) |
| point, vector, coords ↔ each other | entries to entries |
| math → point, vector, coords | entries 1 and 2; missing with info `doenet-i0053` while the math is not a pair |
| point, vector, coords → math | a math holding the tuple of its entries |
| an input → its value type and what that converts to | the value's conversion (REFERENCES-1.3, REFERENCES-2.2) |
| angle → math, number, text | its measure (REFERENCES-2.2); an angle from a math, number or text |
| a type with an adapter → the adapter's type | the adapter's prop (`<math extend="$l"/>` is the line's equation), and nothing further (REFERENCES-2.2) |
| boolean ↔ number, math; text → boolean | **`doenet-e0065`**, suggesting `<number convertBoolean>`, `$n != 0`, `$t = true` (REFERENCES-2.2) |
| a value type → an input | **`doenet-e0062`**: "write `bindValueTo` to edit it, `prefill` to start from it" |
| a container with a `text` → another tag | **`doenet-e0063`**: "use `$p.text`" |
| any other pair | **`doenet-e0065`** |

A conversion that is run backward where it can be (`<point
extend="$v"/>` drags `v`, `<math extend="$n"/>` writes `n`) and one-way
where it can't (a text shown from a number is not written back).

### 4. A boolean is a port type of its own, so a mix is known at load

`PortType` gains `Bool`. A boolean's value, a comparison, `and`, `or`,
`not` and the tests are `Bool`; a number never becomes one and a `Bool`
never joins a `Num`. The type pass then decides every mix from the
DoenetML (TYPES-2.1), and each is a blank in its place (ADR 0046's missing
value) with a warning at load:

- a boolean where a number or a math is wanted (in a `<math>`, a
  `<number>`, an operator, a numeric attribute, a comparison with a
  number): **`doenet-w0203`**, suggesting `<number convertBoolean>`;
- a number, a math or a text where a boolean is wanted (a `<boolean>`'s
  or `<when>`'s content, a boolean attribute such as `hide`, a
  `<booleanInput bindValueTo>`), and a literal `1` or `0` written there:
  **`doenet-w0203`**, suggesting the comparison meant (`$n != 0`,
  `$t = true`);
- a text ordered against a number (`<`, `>`, `<=`, `>=`):
  **`doenet-w0204`**, which says it can never hold. `=` and `!=` between
  a text and a number compare the number's text with the text.

`<number convertBoolean>` reads a boolean, or a boolean expression, as
`1` or `0`, and is the one place that does. `credit` on an `<award>` or
`<choice>` is planned as one.

### 5. Diagnostics name what the author wrote

Every type diagnostic uses the principles' code where one exists
(`doenet-e0062`, `e0063`, `e0065`, `e0066`, `i0053`, `w0100`, `w0203`,
`w0204`), names the tags the author wrote, never a representation
(`<tuple>`, a `<label>` as `<group>`), and suggests the form that works
(DIAGNOSTICS-2.3).

The i18n registry on this branch (`packages/i18n/diagnostic-codes.lock.json`)
ends at `w0169`: these codes were added on Doenet's `main` after it
forked. Until the branch takes them, each situation has a `cells-` code of
its own, one per principle code, so the switch is a rename
(`cells-extend-type-mismatch` → `e0065`, `cells-type-mix` → `w0203`, …).

## Considered options

- **Keep the representation as the type and translate at the edges**
  (report `<point>` as `<math>` in diagnostics, allow point↔math
  extends). Rejected: every rule the principles state in types (REFERENCES-2.2,
  CHOICES-1.5, TYPES-2.2's entry types, ANSWERS-1.3's answer type) would need the same
  translation, and a `<math>(x,1)</math>` already showed that a type read
  off the text is wrong in a way a translation can't fix.
- **Decide a math's shape as it runs** (a tuple now, a scalar later).
  Rejected for written text, whose shape the DoenetML settles (TYPES-2.1);
  kept only where the value is a reader's (a `<mathInput>`) or a
  symbolic expression, through the entry instruction, which is a value
  that may be missing, never a change of type.
- **Booleans as `Num` with a flag on the prop.** Rejected: the mix is a
  property of the dataflow (a boolean's value aliased into a number, a
  comparison's result read by `+`), which the type pass already follows
  port to port; a flag on props would miss every path through an alias.

## Consequences

- A document the principles call valid that this core refused now loads
  (REFERENCES-2.2's pairs, `<math>$P</math>`, an index into a vector), and one
  that gave a silent wrong value gives the principles' blank and warning.
- Some documents that loaded now warn (`<math>$b+1</math>`) or are
  refused (`<mathInput extend="$m"/>`), as the principles decide.
- Tests that pin a `<math>` as a `<point>` (`$m.x` of `<math>(1,2)</math>`)
  change: a math holding a tuple has no `x`; `$m[1]` is its entry.
- The bridge sends a math holding a tuple as a math, which the prototype
  renderers already draw.

## Migration

1. **Done** (2026-11-24): no silent wrong value on the way.
   `<number>$t</number>` and `<boolean>$t</boolean>` of a text are refused
   in the type pass (`shows_as_number`) until §3's parse exists; a tuple
   with a free symbol is a math (`settled_type`); a reference in a
   condition's spelled operand is checked by the seal (`SymText::plans`),
   so `<boolean>$P = (1,2)</boolean>` is a located diagnostic, not a
   failed load. Tests in `tests/principles.rs`.
2. **Done** (2026-11-24), without `PortType::Bool`: every mix the tests
   reach is decided while planning, from what outlining settled of each
   reference's referent (`ref_value_kind`, which counts an input that
   reads as a boolean as one), and planned as the missing value with a
   warning where the reference is written (`Arenas::type_mix`,
   `Arenas::mix_ref`, ADR 0046's route for a reference that names
   nothing). `cells-type-mix` (`w0203`): a boolean reference in math text
   (`resolve_tokens`, unless `Arenas::booleans_in_math`, set for a
   condition and a `<number convertBoolean>`); a boolean child of a
   `<number>` (`plan_value_children`); a number, math or text alone in a
   `<boolean>`, and a literal number there (`boolean.rs`); in a condition,
   a lone operand that is not a boolean, a boolean compared with a value
   that is not, and a boolean inside arithmetic (`CondParser`); a text
   alone in a condition. `cells-type-mix-order` (`w0204`): a text ordered
   with `<` or `>`. `<number convertBoolean>` reads booleans as 1 or 0.
   Tests: `tests/principles.rs` (`d47_*`, `d58_*`); `tests/boolean.rs`,
   `tests/cycles.rs`, `tests/rebuild_cycles.rs` and `tests/text_input.rs`
   change to the principles (a literal `1` in a `<boolean>` is a mix; a
   count over a boolean writes `convertBoolean`).
   Left: a mix only the dataflow shows (an element child of an operator,
   `<sum><boolean>true</boolean> 3</sum>`, is still 4; a reference through
   an index or an interface name, which `ref_value_kind` can't type), for
   which §4's `PortType::Bool` in the seal is still the plan; a boolean
   attribute given a number (`hide="$n"`); `convertBoolean` over a
   condition (`$n > 2`); `credit` as a `<number convertBoolean>`; and `=`
   between a text and a number, still refused.
   ADR 0076 steps 4 and 5 (2026-11-25) close three of these without
   `PortType::Bool`: an element child of an operator and a referenced
   boolean among its operands are type mixes; a reference through an
   index or an interface name is typed by the typing stage; and a
   boolean attribute given a number (`hide="$n"`) is a type mix.
   2026-12-02, the paths those left: a value list's entry of another type
   (`plan_list_as`, `fit_entry`) is shown as a text in a text list, a type
   mix where a boolean meets a number or math or a number, math, text or
   point meets a boolean, and refused where a text would be a number or a
   math; `<textList>$n hi</textList>` showed `name` (the string id 3),
   and `<numberList>$b 2</numberList>` `1, 2`. A `hide` display setting
   given a number or a text is a type mix (`plan_display`, `fit_boolean`;
   `hide="$t"` failed a debug assertion in the type pass). A `<text>` of a
   math shows its expression (`text::shown`), `x + 1`, not the `NaN` it is
   lowered to. Tests: `tests/principles.rs` (`references_2_2_a_text_shows_*`,
   `references_2_2_d47_d68_a_list_entry_*`, `d47_d68_hide_*`).
   2026-12-02, §3's text parse for a number: a `<number>`, an
   `<integer>`, a number list's entry and `<number extend>` of a text or a
   `<textInput>` read it as the number it writes, as math reads text (VALUES-2.8:
   `1/2` is 0.5, `pi` is π, `1e3` no literal), and a text that
   is no number as NaN, a blank one as the missing value (VALUES-1.1,
   VALUES-2.8; a list's entry too since 2026-12-26), in the tick
   (`SymKind::TextAsNumber`, `Engine::number_of_text`), so a text that
   changes is read again. Still refused: a text inside math text
   (`<number>$t + 1</number>`) and a math made from a text, which need a
   text parsed as an expression. Test:
   `references_2_2_a_number_reads_a_text_as_math_does`.
   2026-12-02, §3's text parse for a math: a text inside symbolic math
   (`<math>$t + 1</math>`), a `<math extend>` of a text or a
   `<textInput>`, and a math list's text entry read it as the expression
   it writes, the blank where it is no math (`SymKind::TextAsMath`, a
   leaf the build and the template graph bind to the parse; the engine
   keeps one handle per expression). The type pass makes math with a text
   leaf symbolic (`math_leaf`); math lowered to numbers reads a text leaf
   as the number it writes (`SymKind::TextAsNumber`), so
   `<number>$t + 1</number>` is 4 for `3`. A condition still compares a
   text only as a text (VALUES-1.4): a text the typing tells but the reading by
   name misses, a text answer's response now among them (`ref_type`), is
   the order type mix alone and refused elsewhere. Test:
   `references_2_2_a_math_reads_a_text_as_the_expression_it_writes`.
5. Done (2026-11-30, ADR 0076 step 6): an answer's type comes from its
   input (ANSWERS-1.3): `<answer><textInput/>…</answer>` is a text answer
   (`answer_inputs_kind`).
3. Begun (2026-11-24): an input made from a value
   (`<mathInput extend="$m"/>`) is refused, `cells-input-from-value`
   (`e0062`), suggesting `bindValueTo` and `prefill`
   (`ComponentType::input_from_value`; `extends_as` no longer relates an
   input to a value it would hold).
   **Done** (2026-12-08). The table is ADR 0076's relations (`fit`,
   `extend_as`; `extends_as` and `extend_reads` are gone), each row
   built: math, number and text among each other (a text parsed by
   `SymKind::TextAsNumber`/`TextAsMath`); a text from a math, a number or
   a boolean, the value shown (a boolean as the word), planned as a
   `<text>` with the value written in it; points, vectors and maths, entry
   to entry; an input as its value; an angle as its measure, and made
   from a math, a number or a text (REFERENCES-2.2), planned as an
   `<angle>` with the value written in it; a line as its equation, the
   prop `equation` (`SymKind::LineEquation`, `0 = a x + b y + c` as the
   current core writes it), and nothing further (REFERENCES-2.2), the
   refusal naming `$line.equation`. §5's codes are the principles':
   `doenet-e0065` (an unrelated pair), `e0062` (an input from a value),
   `e0063` (a container), `w0203` (a boolean or number mix in content),
   `w0204` (a text ordered against a number). Test:
   `adr_0064_the_conversion_table`.
4. Done (2026-12-01, ADR 0076 step 8, `docs/math-entries-plan.md`): §1
   and §2: `<math>` is always `Math`, values with entries, the entry
   instruction, tuple leaves inside math, and indexes.
