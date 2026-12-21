# Aligning the cells core with the DoenetML principles

A review of the cells core (`packages/cells-core`, branch `cells`)
against `docs/principles/` on Doenet/DoenetML's branch
`claude/wizardly-cray-9tas6j`: at `7deb68b` for §2 to §4, and
at `1bd0d9662` for §6, which reviews what changed since. The principles
distill DoenetML's behavior into tiered rules: Tier 1 are author
guarantees a new core must hold before it ships, Tier 2 consistency
invariants it should hold, Tier 3 incidental behavior it may drop.

This replaces the review against the principles at `cf6c3df` (see this
file's history). Since then the principles decided more rules, LISTS-1.8 among them. They also rewrote VALUES-1.2, LISTS-1.3 to LISTS-2.5, REFERENCES-1.3, REFERENCES-2.2,
REFERENCES-1.9, ACTIONS-1.3, INTERACTION-1.1 and DIAGNOSTICS-2.1 around those decisions. Three directions
matter for this core:

- **More is an error at load.** A reference the DoenetML proves names
  nothing is an error (DIAGNOSTICS-2.7), and so is a reference whose meaning depends
  on the branch shown (CHOICES-1.5). So are an attribute the tag doesn't have
  (DIAGNOSTICS-2.8), children inside an extend of a value or an object (REFERENCES-1.9), a
  written input where a value is read (REFERENCES-1.3, `e0100`), and a top-level
  comma in a math (LISTS-1.7).
- **Types are stricter.** A text is never a boolean (VALUES-1.4), and a
  component becomes only what it stands in as (REFERENCES-2.2). (A comparison with a
  missing operand was made missing too, a rule since reversed: VALUES-1.3.)
- **Lists.** One `<list>` with a `type` decided at load replaces the typed
  lists (LISTS-1.8). A math is one value, and several values are a list
  (LISTS-1.7). Lists have brackets (LISTS-2.9) and a record of responses (ANSWERS-1.2), and a
  list is set as a whole (ACTIONS-1.4). An index into a list reads one entry
  (NAMES-1.7), and an index after a property selects entries (NAMES-1.3).

Method: the rule documents' changes since `cf6c3df` were read against the
code. Every claim marked **[probe]** was checked by loading a document
through `testing::test_utils::load` and reading the diagnostics and the
core's `rendered_text`. The open items of the earlier review were probed
again.

The probes ran at `a3aec1b`. `cells` then took about 350 commits that
change rows below and were not probed again: `copy` and `copyWithState`
(ADR 0056, so NAMES-1.4 and COPIES-1.1 to COPIES-1.3 hold where they were N/A), a
bare reference to a container as a copy of it (ADR 0093, REFERENCES-1.2 for `$p`
and `$g`), `<list>` settled at load as a typed list, and a math as one
entry (the list plan, steps 1 and 2; LISTS-1.8, LISTS-1.7). The type rows of
§2 were probed again and are fixed (§2).

§6 adds the principles from `7deb68b` to `1bd0d9662`: one blank (VALUES-1.2, VALUES-1.3,
VALUES-2.4, VALUES-2.5, ANSWERS-1.9), a section's completion (ANSWERS-1.5), style 0
(INHERITANCE-1.5), set answers (ANSWERS-1.6), point and vector lists (LISTS-2.10), the editor
(EDITOR-2.1 to EDITOR-2.6), DIAGNOSTICS-1.2, and the amendments to PROPERTIES-2.1 and
DIAGNOSTICS-2.8 (item 5). It was probed
at `ade3cc06`. VALUES-1.3 (logic over a blank is two-valued) reverses the rule this review was
probed against, so §2's row 12 and §3's VALUES-1.3 row now conform; §6 says which other rows it changes.

## 1. The short version

The model still fits the principles well where it is built: NAMES-1.7 holds
with no special code, since a list entry is a row and a cycle is checked
per entry (ADR 0041, ADR 0012). NAMES-1.3 holds for `coords`, `<m>` shows a
list with commas (LISTS-1.1), and CHOICES-1.5's names are errors at load, as the
principle now asks.

The probes found **thirteen kinds of silent wrong answer**, five of them
new under the old principles too (§2). The worst shared one cause, now
fixed: a value of one type read where another is wanted was not checked.
At `a3aec1b`, `<text>$n</text>` of the number 3 showed `name`, the
interned string with id 3; `<number>$t</number>` showed a string id, and
a `<sort>` of texts sorted string ids. In `compile/ir/port.rs` a port's
type is `Num`, `Text` or `Math`: a boolean is a `Num`, and `Num` is also
the bottom ("what a port is until something it reads says otherwise").
So a text that aliased a number joined to `Text`. ADR 0064's migration
now decides each such read while planning, from what the referent is
(`ref_value_kind`), on every path these probes reach.

Three ADRs differed from a decided principle (§4): ADR 0046 against DIAGNOSTICS-2.7
and VALUES-1.3, ADR 0021's error boxes against DIAGNOSTICS-2.8, and the typed lists with
`mergeMathLists` against LISTS-1.8 and LISTS-1.7. The first two now follow the
principles, and the ADRs are amended (§6.2).

## 2. Silent wrong answers

Ordered by how badly an author is misled. Each is **[probe]**. "New"
means wrong under the principles at `cf6c3df` too.

**Rows 1 to 5 are fixed** by ADR 0064's migration, most of it merged
after `a3aec1b`, and its 2026-12-02 step, which reached a value list's
entries, a `hide` given a number or a text (it failed a debug assertion),
and a `<text>` of a math (`NaN`). Row 3's mix, a sort of a text and a
number, is `doenet-e0076` since (LISTS-2.5). Row 9 is fixed since as well:
a comma outside brackets in a type's one math value is `doenet-e0098`,
and a plain `<mathInput>` refuses one typed (LISTS-1.7).

| # | Written | Shows | The principles want | Where |
|---|---|---|---|---|
| 1 | `<text>$n</text>` of `<number>3</number>`; `<text>$b</text>` of a boolean | `name`; `document` (string ids 3 and 1). **New** | `3`; `true` (REFERENCES-2.2, VALUES-1.4) | `components/values/text.rs` `plan`: a lone reference is aliased with no type check; `PortType::join` |
| 2 | `<number>$t</number>` of `<text>7</text>` | `5`, a string id. **New** | `7`; `hello` missing with `i0053` (REFERENCES-2.2) | the same join |
| 3 | `<sort><text>b</text><text>a</text></sort>`; with `<number>1</number>` | `7, 8`; `1, 7`. **New** | `a, b`; a mix is `e0076` (LISTS-2.5) | the sort's operands; README says sort is "of numbers", but texts are not refused |
| 4 | `<boolean>$t</boolean>` of `true`; `<booleanList>true <text>true</text></booleanList>` | `false`; `true, false` | a blank with `w0203`, suggesting `$t = true` (VALUES-1.4) | boolean content and list entries |
| 5 | `<math>$b+1</math>`; `<number>$bi</number>`; `<boolean>$n</boolean>` of 3 | `2`; `1`; `false` | a blank with `w0203` (VALUES-1.4) | a boolean is a `Num` port |
| 6 | `$$f(3)`, `$$f(1,2)`, `$$f($l)` | nothing, no diagnostic. **New** | the value; a list spreads into arguments (LISTS-1.7) | `dast/json.rs` maps the DAST `function` node to `NodeKind::Other`, which `stages/outline/mod.rs` skips |
| 7 | `$s[1]`, `$s[2]` of a one-pick `<select>` holding `<math>(5,6)</math>` | `(5, 6)`, `＿` | `5`, `6`: an index reaches into the pick (CHOICES-1.8) | the select's index reading; right under LISTS-1.3, changed by CHOICES-1.8 |
| 8 | `<number extend="$n">5</number>` of 2; `<math extend="$m">+1</math>` of `x`; `<point extend="$P">(3,4)</point>`; `<number extend="$n"><label>L</label></number>` | `5`; `1`; `(3, 4)`; accepted | `e0057`, suggesting `<math>$m+1</math>` or `copy` (REFERENCES-1.9) | children of a value or object extend replace its content |
| 9 | `<math>1,2</math>`; `<number>1,000</number>`; `<mathInput prefill="1,2"/>` | `1, 2`; `NaN`; accepted | an error suggesting a `<list>`, or the number without the comma (LISTS-1.7); the input refuses the comma (`i0066`) | math text reading |
| 10 | `<mathList>x+1, y, z</mathList>`; `<numberList>1, 2, 3</numberList>` | `x + 1, ＿, y, ＿, z`; `NaN, NaN, 3` | commas split (LISTS-1.6) | ADR 0041 decision 9 (§4) |
| 11 | `$l[0]`, `$l[5]` of `<numberList>1 2 3</numberList>` | `＿` with **no diagnostic**. **New** | an error at the reference (DIAGNOSTICS-2.7); ADR 0046 itself says a warning | the literal-index path reports nothing |
| 12 | `<boolean>$l[$i] = 1</boolean>`, `not (…)`, while the index names nothing | `false`, `true` | **Conforms to VALUES-1.3**: `false`, `true` | ADR 0046 follows VALUES-2.3, which VALUES-1.3 restores; pinned by `values_1_2_missing_propagates_and_is_not_nan` |
| 13 | `<mathList><mathInput prefill="3"/> 4</mathList>`; `<sum><mathInput prefill="3"/> 4</sum>`; `<ref to="$s">go <mathInput/></ref>` | `3, 4`; `3 + 4`; accepted | `e0100` at the input (REFERENCES-1.3, REFERENCES-1.11) | `<math>`, `<boolean>` and `<point>` already refuse one |

Still open from the earlier review, probed again:

- **ANSWERS-1.2.** `<when>$mi = $c</when>` with `x+y` and `y+x` earns 0.
- **VALUES-1.1.** `<boolean>$P = (1,2)</boolean>` fails the load as an internal
  error: "a build after the load found an error the load did not report".
- **PROPERTIES-1.1.** `$P.coords` in content shows `1`.
- **PLACEMENT-1.1.** `<selectFromSequence>` in a paragraph shows nothing.
- **ACTIONS-2.1.** A triggerSet doing `$n+10` and then `$n+100` from 3 gives
  103, not 113.
- **CHOICES-1.5.** A name some branch lacks is an error, as CHOICES-1.5 asks,
  but the error replaces the whole `<conditionalContent>` with an error box: its shown case
  disappears, where DIAGNOSTICS-2.5 puts the error at the reader.

## 3. Status of the new decisions

"Holds" means probed and right. "Refused" means a located diagnostic where
the principle wants the feature, so it is a coverage gap, not a wrong
answer. "Departs" means a different answer.

| id | status |
|---|---|
| REFERENCES-2.2 | `<boolean extend="$t"/>` is refused (holds). The content form is silent (§2.4). Text from a boolean is refused (`<text extend="$b"/>`, `cells-extend-type-mismatch`) and wrong in content (§2.1) |
| REFERENCES-2.2 | Holds where REFERENCES-2.2 wants `e0065`: a number from a line, an angle from a point. Refused where it allows: `<math extend="$line"/>` (its equation), `<number extend="$t"/>` (missing with `i0053` when not a number), `<angle extend="$t"/>` (REFERENCES-2.2). `<label extend="$m"/>` is refused with two errors that name a `<group>` |
| VALUES-1.3 | **Holds** (§2.12, §6) |
| REFERENCES-1.9 | **Departs** for values and objects (§2.8). For containers, `<p extend="$p"> there</p>` appends, and a section extend's `<title>` is a second title, which the bridge reads last-wins (REFERENCES-1.7) |
| CHOICES-1.8 | `$cc[2]` is refused (`cells-not-indexable`, a warning and a blank); `$s[k]` is wrong (§2.7); `$cc.numItems` names nothing, as CHOICES-1.8 says |
| VALUES-1.2 | `$cc` and `$g` written bare are refused (`cells-banned`, `cells-uncopyable-type`): REFERENCES-1.2's gap. `<math extend="$cc"/>` is refused |
| CHOICES-1.5 | **Holds** for names: a name some branch lacks and a name with two types are errors at load at the reference (`e0093`, `e0094`), which is boxed while the choice shows what it shows (2026-12-21, #3840); a `<group>` of one component stands for it. A choice with no `<else>` still fails at the choice (`cells-not-in-interface`), and a `<select>` or `<conditionalContent>` of one component in a branch is not compared as that component. An index into branches is refused as a warning, where CHOICES-1.5 reaches in when the branches qualify and is `e0095` when not |
| DIAGNOSTICS-2.7 | **Departs by ADR 0046**: a typo (`w0104`), an ambiguous name (`w0105`), a missing property (`cells-unknown-prop`), an index into a group of several (`cells-not-indexable`) and `$n.value[1]` (`cells-path-too-deep`) are warnings with a blank. A literal index that names nothing is silent (§2.11). The blank in the reference's place is what DIAGNOSTICS-2.7 asks (DIAGNOSTICS-2.5); the level is not |
| DIAGNOSTICS-2.8 | **Partial.** An unknown attribute is an error, plainly and on an extend (ADR 0021), but it replaces the element with an error box: `<math foo="1">x</math>` shows nothing, where DIAGNOSTICS-2.8 shows `x`. One code, `cells-unsupported-attribute`, covers both "the tag has no such attribute" (`e0004`) and "this core does not read it yet". An attribute with no effect in its mode (`mean` on a uniform sampler) is refused, which is stricter than `w0217` |
| REFERENCES-2.2 | `<group extend="$m"/>` is refused, with two errors (type mismatch, "cannot copy a `<group>`"); REFERENCES-2.2 wants one `e0065` naming `<group>$m</group>` |
| REFERENCES-2.2 | 1 holds trivially: every repeat extend is refused (REFERENCES-1.9). 2 is N/A (`copy`). 3 is refused |
| NAMES-1.7 | **Holds**: `<numberList name="L"><number>3</number><number>$L[1]+1</number></numberList>` is `3, 4`, a `<mathList>` likewise, and entries reading each other are `e0005` |
| NAMES-1.3 | **Holds** for `$P.coords[1]`, `$v.displacement[1]` and `$v.head[2]`. `$P.xs` names nothing (`cells-unknown-prop`), and `$n.value[1]` is `cells-path-too-deep` (NAMES-1.3: `w0100`) |
| LISTS-1.7 | **Departs** (§2.9). `<math>$l + 1</math>` is refused as `cells-bad-math` (LISTS-1.7 wants a blank with `w0203`), with a message that doesn't say it is a list. `<point>1, 2</point>` is refused (holds). `<evaluate input="$l">` is refused (arity) and `$$f($l)` is silent (§2.6) |
| LISTS-2.9 | **Partial**: a list of one holds (`($l)` is `5`, `{$l}` is `{5}`); a list of 0 or several in brackets is refused (`cells-bad-math`), and so is `(<sequence/>)` |
| LISTS-1.8 | **Since done** (§6.4): `<list>` replaces the typed tags, which are `e0002`. At `a3aec1b`: `<list>` is `e0002`. `mergeMathLists` is supported, where LISTS-1.7 removes it. A `<math>(1,2)</math>` entry of a `<mathList>` is refused, with the message "cannot parse math '`<math>`'". The typed lists have `numComponents` and no `numItems`. An empty `<numberList>` inside a `<textList>` is no `e0076` |
| ANSWERS-1.2 | **Since loads** (§6.4): the record is reached by name. At `a3aec1b`: N/A, `$a.submittedResponse` names nothing, and `$a.submittedResponses.mi` is "too deep" |
| ACTIONS-1.4 | **Since loads** (§6.4), not probed further. At `a3aec1b`: refused, `<updateValue target="$l">` is `cells-arity-mismatch`; an entry target `$l[2]` loads. INTERACTION-1.6 is N/A, since a `<mathInput>` bound to a point is refused |
| REFERENCES-1.3 | **Partial** (§2.13). Holds in a `<setup>`: `$mi` is the value |
| LISTS-1.1 | **Holds** in `<m>`: `<m>$l</m>` is `1, 2, 3`, and `<m>$l + 1</m>` is `1, 2, 3 + 1` |
| LISTS-1.6 | **Departs**: `<mathList>3 / 4</mathList>` is `3, ＿/＿, 4` and `<numberList>3 / 4</numberList>` is `3, NaN, 4`, with no warning. The JavaScript core has the same known violation |
| INHERITANCE-2.4 | N/A: `hide` is refused on `<number>` and `<mathInput>` (INHERITANCE-1.5) |

The rows of the earlier review not named here or in §2 were not probed
again. They stand as written there: NAMES-1.1, NAMES-1.5, NAMES-2.1, DIAGNOSTICS-2.3,
DIAGNOSTICS-2.4, VALUES-2.1, INHERITANCE-1.5, INHERITANCE-1.8, INTERACTION-1.3, LISTS-1.3, REFERENCES-1.2 and LISTS-2.4. REFERENCES-1.6 for a
math is now §2.8: REFERENCES-1.9 makes those children an error, not an append.

Diagnostics that tell an author nothing: a one-pick `<select>` of a
`<math>` or `<number>` option reports, at load, two infos
`cells-request-meets-no-inverse` about a request on `<point>.x` or
`<number>.anchorX`, which no one made.

## 4. What to do

### 4.1 No decision needed

Sizes are estimates: S is under about 50 lines, M a few files.

1. **Type the value ports (§2.1 to §2.5).** Done by ADR 0064's
   migration, without `PortType::Bool`, which ADR 0064 §4 still plans,
   and a `<sort>` or `<shuffle>` of mixed types is `e0076` (LISTS-2.5). A
   number reads a text as the number it writes, and a math as the
   expression it writes (ADR 0064 §3).
2. **`$$f(…)` (S to refuse, M to honor).** Read the DAST `function` node.
   Until it is evaluated, refuse it with a location.
3. **A literal index that names nothing (S; §2.11).** Report `$l[0]` and
   an index past a fixed end, as ADR 0046 already says.
4. **Children inside a value or object extend (S; §2.8).** `e0057` with
   REFERENCES-1.9's suggestions; a `<label>` only on a tag that takes one.
5. **A top-level comma in math (§2.9).** Done: `doenet-e0098` in the
   content of a `<math>`, `<function>`, `<number>`, `<integer>`, `<point>`,
   `<vector>`, `<interval>` and `<mathInput>`, and in a point's or a
   vector's coordinates and a `prefill`, the element replaced by an error box (ADR 0021's
   convention; #2748 keeps the tag, the attribute a blank); typed into a
   plain `<mathInput>`, refused; a text read as math, the blank. Left:
   `newValue` for a math target, `assumptions` (not read here), and
   answers, which wait on `<mathInput list>`.
6. **A written input where a value is read (S; §2.13).** Extend the
   refusal `<math>` and `<boolean>` have to lists, operators and `<ref>`,
   as `e0100`.
7. **CHOICES-1.8 for a one-pick choice (S to M; §2.7).** Reach into the pick, or
   refuse `$s[k]` until then.
8. **The carried defects:** ANSWERS-1.2, VALUES-1.1, PROPERTIES-1.1, PLACEMENT-1.1 and ACTIONS-2.1, as the
   earlier review sized them.
9. **CHOICES-1.5 at the reader (S then M).** Replace the reader with an error box, not the choice; then
   index into branches that qualify.
10. **Messages:** one error for REFERENCES-2.2 and for `<label extend="$m"/>`; say
    "a list" where `cells-bad-math` refuses one in math; drop the load-time
    `cells-request-meets-no-inverse` infos; split
    `cells-not-in-interface` into `e0093` and `e0094`.

### 4.2 Coverage, refused today

Each is located, so none misleads: `<list>` (LISTS-1.8), lists in
brackets and in functions (LISTS-2.9, LISTS-1.7), a list target set as a whole
(ACTIONS-1.4), the response record (ANSWERS-1.2), `$cc[k]` (CHOICES-1.8), `$cc` and `$g` bare
(VALUES-1.2, REFERENCES-1.2), `<math extend="$line"/>` and `<number extend="$t"/>` (REFERENCES-2.2),
`<angle extend="$t"/>` (REFERENCES-2.2), `hide` (INHERITANCE-2.4), and everything §4.2 of
the earlier review listed (`copy`, `disabled`, `newValue` as an
expression, extends of a select or a conditionalContent).

### 4.3 Decisions first

- **ADR 0046 against DIAGNOSTICS-2.7 and VALUES-1.3.** ADR 0046 made a reference that names
  nothing a warning and a comparison with a blank false, following VALUES-1.2 and
  VALUES-2.3; DIAGNOSTICS-2.7 revises the first, and VALUES-1.3 keeps the second. DIAGNOSTICS-2.7 keeps the blank in the reference's
  place (DIAGNOSTICS-2.5), which the core already does, so only the level changes.
  But `DiagnosticKind::Error` here means "the element did not build". An
  error that leaves its element built needs that meaning amended, or a
  kind of its own.
- **ADR 0021 against DIAGNOSTICS-2.8.** An attribute nothing reads replaces its
  element with an error box, so a feature this core lacks is never silently ignored. DIAGNOSTICS-2.8
  makes the tag without an attribute the tag doesn't have. The two can
  split: an attribute the tag doesn't have (`e0004`) is dropped and
  reported, and one the tag has but this core doesn't read yet still
  replaces its element with an error box.
- **The typed lists against LISTS-1.8 and LISTS-1.7.** ADR 0041 already
  decides each list's entry kind at load, so `<list type>` can map onto
  it. `mergeMathLists` goes (LISTS-1.7), and a math holding a list becomes
  LISTS-1.7's error. Amend ADR 0041 with LISTS-1.6's commas (decision 9) at the
  same time.
- **Carried:** rounding an index (NAMES-1.3 against ADR 0041 §3), credit
  (ANSWERS-1.1 against ADR 0017), `$a + $b` typed into (INTERACTION-1.3 against
  ADR 0026), `<mathInput extend="$n"/>` (REFERENCES-2.2 against ADR 0025), and
  value-driven infos (DIAGNOSTICS-2.2 against ADR 0013).

## 5. Feedback to the principles documents

- **DIAGNOSTICS-2.5 and NAMES-1.7.** `diagnostics.md` still lists, under "Left", a cycle
  after an update or first reached after load stopping the document "for
  the cells core". That is not so: every count is checked at load, a
  cycle replaces its component with an error box and the rest renders, and no cycle can appear
  after an update. The line can go.
- **DIAGNOSTICS-2.7, "proves".** The cells core decides every count at load (ADR
  0012, ADR 0041), so it can prove more than the JavaScript core, such as
  `$l[5]` of a literal list. The principles could say that a core proving more reports more errors, and
  that this is conformance, not a difference.
- **VALUES-1.3.** The cells core already reads a blank condition as false where it
  decides something (an award earns no credit), and a comparison with a blank is
  `false`, as VALUES-1.3 says.
- **CHOICES-2.11 and INHERITANCE-1.6.** #3216 kept the JavaScript core's unique variants (CHOICES-2.11),
  so the cells core's seeding from (seed, stable key) is now a difference, under #3163. `fixed` through a
  reference is checked in one place (its known violation, #3204, is shared with the JavaScript core).

## 6. Since `7deb68b`: one blank, styles, set answers, point and vector lists, the editor, and DIAGNOSTICS-1.2

Probed at `ade3cc06` against the principles at `1bd0d9662`, the same way
(**[probe]** throughout). VALUES-1.3 is the decision with most reach here: `＿`
is one value, "no usable value"; logic over it is two-valued, and a
boolean is never blank; an answer with nothing entered earns no credit.

### 6.1 Silent wrong answers

| # | Written | Shows | The principles want | Where |
|---|---|---|---|---|
| 14 | `<answer><award><when>$mi != 1</when></award></answer>` submitted with `mi` empty; so `not ($mi = 1)`, and `$ti != hello` with an empty `<textInput>` | credit 1 | credit 0: an answer with nothing entered earns none unless `matchBlanks` (ANSWERS-1.9) | the answer has no `nothingEntered` guard |
| 15 | `<boolean>$mi and true</boolean>`, `$mi or true`, `<boolean>$mi</boolean>`, `not $mi`, `<boolean>not 1</boolean>`, `mi` empty | `＿` each | `false`, `true`, `false`, `true`, `true`: a blank operand is not true, and a boolean is never blank (VALUES-1.3) | logic over a type mix or a blank keeps the blank |
| 16 | `<boolean>isblank($mi)</boolean>`, `mi` empty | `＿`, no diagnostic; `<math>isblank(2)</math>` is `i s b l a n k * 2` | `true` (VALUES-2.5) | `isblank` is not a function here, so it parses as a product |
| 17 | `x = {x}`; an award `$mi = {HT}` with `HT` typed, and `$mi = HT` with `{HT}`; `<answer>{HT}</answer>` with `HT` | `true`; credit 1 each | `false`, no credit: a lone value never matches a set (ANSWERS-1.6) | math equality reads a lone value as a set of one |
| 18 | `{HT, TH, TH} = {HT, TH}` under `symbolicEquality`, in a `<boolean>` and in an answer | `true`; credit 1 | `false`: each element counts as often as written (ANSWERS-1.6) | sets drop repeats in every mode |
| 19 | `<boolean>2 elementof {1,2}</boolean>`, `3 notin {1,2}`, `{1} subset {1,2}` | `false` each; with `mi` empty, `$mi notin {1,2}` is `＿` | `true`, `true`, `true`; a negated relation with a blank is `true` (VALUES-1.3, ANSWERS-1.6 amended) | the relations parse (`<math>` shows `2 ∈ {1, 2}`) but a boolean does not evaluate them. `x elementof x` and `x subset x` show `false`, as ANSWERS-1.6 asks, likely for this reason |
| 20 | A `<cascade revealAll>` in an `aggregateScores` section: step A with two answers, step B with one, only B's correct | `0.5` | `1/3`: a cascade tracks its steps' progress and does not change scoring; a step aggregates only when its author says so (ANSWERS-1.5, amended by #2808) | `components/containers/cascade.rs`: "each step aggregates its own scores, as the current core's `childrenAggregateScores` makes it" |

Since fixed, each with spec cases: row 14 in `cfcaf46af` (an award
over a response credits only once a response holds something), row 15
in `a1c4a46c3`, rows 17 to 19 in `30a25bdf5` (`∈`, `∉`, `⊂`, `⊆`, `⊃`,
`⊇` and their word forms; text operands refused), row 16 in
`f031e2221` (`isblank(...)` in a condition), row 20 in `e35409866`.
Row 14's leftover, an outside `<textInput>` read in a math answer's
`<when>` crediting before a submission, is fixed with §6.5's last batch:
a text input a when reads is a response, as a math input is.

### 6.2 Departures with a diagnostic, or in presentation

All fixed except one property, following DIAGNOSTICS-2.2 and DIAGNOSTICS-2.7 where they
differ from ADR 0046 and ADR 0013 (both amended):

- **DIAGNOSTICS-2.7 and DIAGNOSTICS-2.2, diagnostic levels** (`7d99481b4`). A reference that
  names nothing (`$zz`, `extend="$zz"`, a literal index below 1 or past
  a fixed end) is an error at the reference, the element still made
  (DIAGNOSTICS-2.5). An author's math that does not parse (`<math>@</math>`,
  `x="1+"`, `<number>1+</number>`) is a warning, and its value `＿`. An
  attribute nothing reads is an error, and the tag is made without it
  (DIAGNOSTICS-2.8).
- **DIAGNOSTICS-1.2, error boxes** (`611b1e319`). Every error shows as an error box:
  in place of a reference that names nothing, after a tag whose
  attribute is in error, after a math or a graph that cannot hold one,
  and before the outermost content not shown (a `<setup>`, a hidden
  element, a case not shown). The core gives them
  (`Document::error_boxes`); the viewer draws them.
- **INHERITANCE-1.5, style 0.** Style 0 is the page's text, black and white in dark
  mode, which no table or palette restyles. It is the default of every
  component but a graphical object (one drawn only in a graph, or one
  that takes a line, marker or fill setting) and what is inside one, so
  a label takes its object's style; the nearest written `styleNumber`
  wins. Style 1 of every palette has a text color matching its graphics
  (its high-contrast color), as every other style has. **Left:**
  `$t.styleNumber` still names nothing (`cells-unknown-prop`): every
  type would need a `styleNumber` prop planned as an inherited setting,
  with a copy's referent's, as `fixed` is.

### 6.3 Coverage, refused today

Now modelled: `<isBlank>` (true for a value wholly `＿`, or a text that
is `＿` or empty), `isblank()` on a text, `valueOnBlank` on `<math>`,
`<number>`, `<integer>` and `<text>` (a math holding a blank part
keeps it; on a `<number>`, a NaN from a computation stays), an answer's
`matchBlanks` (a blank part matches a blank part, and nothing entered
may credit), a `<text>`, `<math>` or `<number>` alone inside a
`<boolean>` (a type mix, `w0203`, and `false`, VALUES-1.4), and `hide` as a
condition (`hide="not $sel"`). `xs` as an attribute of a point or a
vector loads.

**Left:** `<list type="vector">` (`cells-unsupported`): the core has no
vector list, so LISTS-2.10's vector lists from points wait on one; and `$v.xs`,
`$P.xs` (PROPERTIES-2.1): a combined prop is a tuple, so a list-valued one
needs new plumbing. `valueOnBlank` on a `<text>` or `<math>` makes its
value computed, so a request no longer writes through it (VALUES-2.5 keeps
writes unchanged); a `<number>`'s writes through. A blank written into a
`<when>` by hand (`$mi = x + ＿`) parses as a symbol, so `matchBlanks`
matches blanks between responses and values, not against a written `＿`.

### 6.4 What holds

- ANSWERS-1.2: `$a`, `$a.submittedResponse` and `$a.submittedResponses.mi` are
  `＿` before the first submission (§3's ANSWERS-1.2 row: the record now loads).
- VALUES-1.3 for comparisons: with `mi` empty, `$mi = 1` and `$mi < 1` are
  `false`, `$mi != 1` and `not ($mi > 1)` `true`. VALUES-1.3 and VALUES-2.4 for a
  blank text: `$t != $t` is `true`, `$t = $t` `false`. A `<number>` or
  `<math>` of an empty `<textInput>` is `＿`.
- ANSWERS-1.6's default: `{HT, TH, TH} = {HT, TH}` is `true`, and credits.
- LISTS-2.10 for point lists: `<list type="point">` takes a vector, by
  reference or as a child, at its displacement (`$V` with tail `(1,1)`
  and head `(3,4)` is `(2, 3)`), and `<point>$V</point>` too. LISTS-2.10: a
  `<list>` without `type` of points and vectors is `e0076`.
- LISTS-1.8: the typed tags are `e0002`, "no longer a tag: write
  `<list type=…>`" (§3's LISTS-1.8 row). `<updateValue target="$l">` of a whole
  list loads (§3's ACTIONS-1.4 row; what it sets was not probed).

Not probed: ANSWERS-1.5 (a section's `colorCorrectness="false"` on its title
color is the renderer's), and the EDITOR family, which governs the editor.

### 6.5 What to do

No decision needed:

1. **Done.** ~~The answer's guard (S; row 14).~~ No credit while every response is
   wholly blank, an empty text included, unless `matchBlanks`; `credit="0"`
   awards still fire.
2. **Done.** ~~Two-valued logic (S to M; rows 15, 19).~~ A boolean is never blank;
   `not`, `and`, `or` read a blank as not true; evaluate `∈`, `∉`, `⊂`,
   `⊆`, `⊃`, `⊇` in a boolean, each negation `not` of its relation.
3. **Done.** ~~Sets (S to M; rows 17, 18).~~ A lone value never equals a set;
   under `symbolicEquality` repeated elements count.
4. **Done.** ~~The cascade (S; row 20).~~ Drop the steps' own aggregation; a step's
   progress gates the cascade, and scoring is as if the cascade were not
   there.
5. **Done.** ~~VALUES-2.5's tags (M).~~ `<isBlank>`, `isblank()` on a text,
   `valueOnBlank`, `matchBlanks`.
6. **Done but one property.** ~~INHERITANCE-1.5's style 0 (M).~~ Style 0 as the default of every
   non-graphical component, style 1's text color, and a palette that
   restyles from 1; a readable `styleNumber` is left (§6.2).
7. **Done.** ~~DIAGNOSTICS-1.2 (M).~~ An attribute in error drops the attribute and
   keeps the tag, with an error box after it; an error in unrendered content gets
   an error box at the nearest rendered place.
8. **Coverage, left:** `<list type="vector">` (LISTS-2.10), `xs` as a property of a
   vector and a point (PROPERTIES-2.1).

**Done.** ~~Decisions first: DIAGNOSTICS-2.2 and DIAGNOSTICS-2.7 make an unparsable math a warning and a
reference naming nothing an error, both against ADR 0046 and ADR 0013;
they belong with §4.3's first item.~~ Followed, as the principles say;
ADR 0046 and ADR 0013 are amended.
