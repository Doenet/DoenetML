# Aligning the cells core with the DoenetML principles

A review of the cells core (`packages/cells-core`, branch `cells` at
`a3aec1b`) against `docs/principles/` on Doenet/DoenetML's branch
`claude/wizardly-cray-9tas6j` at `7deb68b` (D1 to D85). The principles
distill DoenetML's behavior into tiered rules: Tier 1 are author
guarantees a new core must hold before it ships, Tier 2 consistency
invariants it should hold, Tier 3 incidental behavior it may drop.

This replaces the review against the principles at `cf6c3df` (D1 to D67;
see this file's history). Since then the principles decided D68 to D85
and D46 part 1. They also rewrote VAL-5, COLL-1 to COLL-4, REF-1a, REF-5,
REF-7, ACT-2a, INT-1 and DIAG-1 around those decisions. Three directions
matter for this core:

- **More is an error at load.** A reference the DoenetML proves names
  nothing is an error (D75), and so is a reference whose meaning depends
  on the branch shown (D74). So are an attribute the tag doesn't have
  (D76), children inside an extend of a value or an object (D71), a
  written input where a value is read (REF-1a, `e0100`), and a top-level
  comma in a math (D81).
- **Types are stricter.** A text is never a boolean (D68), and a
  component becomes only what it stands in as (D69). A comparison with a
  missing operand is missing (D70, revising D40).
- **Lists.** One `<list>` with a `type` decided at load replaces the typed
  lists (D46 part 1). A math is one value, and several values are a list
  (D81). Lists have brackets (D82) and a record of responses (D84), and a
  list is set as a whole (D85). An index into a list reads one entry
  (D79), and an index after a property selects entries (D80).

Method: the rule documents' changes since `cf6c3df` were read against the
code. Every claim marked **[probe]** was checked by loading a document
through `testing::test_utils::load` and reading the diagnostics and the
core's `rendered_text`. The open items of the earlier review were probed
again.

The probes ran at `a3aec1b`. `cells` then took about 350 commits that
change rows below and were not probed again: `copy` and `copyWithState`
(ADR 0056, so NAME-3 and CPY-1 to CPY-8 hold where they were N/A), a
bare reference to a container as a copy of it (ADR 0093, REF-1 for `$p`
and `$g`), `<list>` settled at load as a typed list, and a math as one
entry (the list plan, steps 1 and 2; D46 part 1, D81). The type rows of
§2 were probed again and are fixed (§2).

## 1. The short version

The model still fits the principles well where it is built: D79 holds
with no special code, since a list entry is a row and a cycle is checked
per entry (ADR 0041, ADR 0012). D80 holds for `coords`, `<m>` shows a
list with commas (COMP-2), and D74's names are errors at load, as the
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

Three ADRs now differ from a decided principle and need a maintainer
call (§4): ADR 0046 against D75 and D70, ADR 0021's boxing against
D76.5, and the typed lists with `mergeMathLists` against D46 part 1 and
D81.

## 2. Silent wrong answers

Ordered by how badly an author is misled. Each is **[probe]**. "New"
means wrong under the principles at D67 too.

**Rows 1 to 5 are fixed** by ADR 0064's migration, most of it merged
after `a3aec1b`, and its 2026-12-02 step, which reached a value list's
entries, a `hide` given a number or a text (it failed a debug assertion),
and a `<text>` of a math (`NaN`). Row 3's mix, a sort of a text and a
number, is `doenet-e0076` since (COLL-4). Row 9 is fixed since as well:
a comma outside brackets in a type's one math value is `doenet-e0098`,
and a plain `<mathInput>` refuses one typed (D81 items 1 and 3).

| # | Written | Shows | The principles want | Where |
|---|---|---|---|---|
| 1 | `<text>$n</text>` of `<number>3</number>`; `<text>$b</text>` of a boolean | `name`; `document` (string ids 3 and 1). **New** | `3`; `true` (REF-5, D68.4) | `components/values/text.rs` `plan`: a lone reference is aliased with no type check; `PortType::join` |
| 2 | `<number>$t</number>` of `<text>7</text>` | `5`, a string id. **New** | `7`; `hello` missing with `i0053` (D69, REF-5) | the same join |
| 3 | `<sort><text>b</text><text>a</text></sort>`; with `<number>1</number>` | `7, 8`; `1, 7`. **New** | `a, b`; a mix is `e0076` (COLL-4) | the sort's operands; README says sort is "of numbers", but texts are not refused |
| 4 | `<boolean>$t</boolean>` of `true`; `<booleanList>true <text>true</text></booleanList>` | `false`; `true, false` | a blank with `w0203`, suggesting `$t = true` (D68.2) | boolean content and list entries |
| 5 | `<math>$b+1</math>`; `<number>$bi</number>`; `<boolean>$n</boolean>` of 3 | `2`; `1`; `false` | a blank with `w0203` (D47 decisions 3 and 4) | a boolean is a `Num` port |
| 6 | `$$f(3)`, `$$f(1,2)`, `$$f($l)` | nothing, no diagnostic. **New** | the value; a list spreads into arguments (D81.5) | `dast/json.rs` maps the DAST `function` node to `NodeKind::Other`, which `stages/outline/mod.rs` skips |
| 7 | `$s[1]`, `$s[2]` of a one-pick `<select>` holding `<math>(5,6)</math>` | `(5, 6)`, `＿` | `5`, `6`: an index reaches into the pick (D72) | the select's index reading; right under D41, changed by D72 |
| 8 | `<number extend="$n">5</number>` of 2; `<math extend="$m">+1</math>` of `x`; `<point extend="$P">(3,4)</point>`; `<number extend="$n"><label>L</label></number>` | `5`; `1`; `(3, 4)`; accepted | `e0057`, suggesting `<math>$m+1</math>` or `copy` (D71, REF-7) | children of a value or object extend replace its content |
| 9 | `<math>1,2</math>`; `<number>1,000</number>`; `<mathInput prefill="1,2"/>` | `1, 2`; `NaN`; accepted | an error suggesting a `<list>`, or the number without the comma (D81.1); the input refuses the comma (`i0066`) | math text reading |
| 10 | `<mathList>x+1, y, z</mathList>`; `<numberList>1, 2, 3</numberList>` | `x + 1, ＿, y, ＿, z`; `NaN, NaN, 3` | commas split (VAL-12) | ADR 0041 decision 9 (§4) |
| 11 | `$l[0]`, `$l[5]` of `<numberList>1 2 3</numberList>` | `＿` with **no diagnostic**. **New** | an error at the reference (D75); ADR 0046 itself says a warning | the literal-index path reports nothing |
| 12 | `<boolean>$l[$i] = 1</boolean>`, `not (…)`, while the index names nothing | `false`, `true` | `＿`, `＿`; a condition reading it is false (D70) | ADR 0046 follows D40; pinned by `val_5_missing_propagates_and_is_not_nan` |
| 13 | `<mathList><mathInput prefill="3"/> 4</mathList>`; `<sum><mathInput prefill="3"/> 4</sum>`; `<ref to="$s">go <mathInput/></ref>` | `3, 4`; `3 + 4`; accepted | `e0100` at the input (REF-1a, D46 part 2 item 1) | `<math>`, `<boolean>` and `<point>` already refuse one |

Still open from the earlier review, probed again:

- **ANS-2.** `<when>$mi = $c</when>` with `x+y` and `y+x` earns 0.
- **VAL-3.** `<boolean>$P = (1,2)</boolean>` fails the load as an internal
  error: "a build after the load found an error the load did not report".
- **VAL-1.** `$P.coords` in content shows `1`.
- **COMP-1.** `<selectFromSequence>` in a paragraph shows nothing.
- **ACT-3.** A triggerSet doing `$n+10` and then `$n+100` from 3 gives
  103, not 113.
- **COMP-11, now D74.** A name some branch lacks is an error, as D74 asks,
  but the error boxes the whole `<conditionalContent>`: its shown case
  disappears, where DIAG-5 puts the error at the reader.

## 3. Status of the new decisions

"Holds" means probed and right. "Refused" means a located diagnostic where
the principle wants the feature, so it is a coverage gap, not a wrong
answer. "Departs" means a different answer.

| id | status |
|---|---|
| D68 | `<boolean extend="$t"/>` is refused (holds). The content form is silent (§2.4). Text from a boolean is refused (`<text extend="$b"/>`, `cells-extend-type-mismatch`) and wrong in content (§2.1) |
| D69 | Holds where D69 wants `e0065`: a number from a line, an angle from a point. Refused where it allows: `<math extend="$line"/>` (its equation), `<number extend="$t"/>` (missing with `i0053` when not a number), `<angle extend="$t"/>` (D78.3). `<label extend="$m"/>` is refused with two errors that name a `<group>` |
| D70 | **Departs** (§2.12) |
| D71 | **Departs** for values and objects (§2.8). For containers, `<p extend="$p"> there</p>` appends, and a section extend's `<title>` is a second title, which the bridge reads last-wins (REF-4a) |
| D72 | `$cc[2]` is refused (`cells-not-indexable`, a warning and a blank); `$s[k]` is wrong (§2.7); `$cc.numItems` names nothing, as D72.2 says |
| D73 | `$cc` and `$g` written bare are refused (`cells-banned`, `cells-uncopyable-type`): REF-1's gap. `<math extend="$cc"/>` is refused |
| D74 | **Holds** for names: a name some branch lacks and a name with two types are errors at load (`cells-not-in-interface`, one code for `e0093` and `e0094`). **Departs** in where: the choice is boxed, not the reader. An index into branches is refused as a warning, where D74.2 reaches in when the branches qualify and is `e0095` when not |
| D75 | **Departs by ADR 0046**: a typo (`w0104`), an ambiguous name (`w0105`), a missing property (`cells-unknown-prop`), an index into a group of several (`cells-not-indexable`) and `$n.value[1]` (`cells-path-too-deep`) are warnings with a blank. A literal index that names nothing is silent (§2.11). The blank in the reference's place is what D75 asks (DIAG-5); the level is not |
| D76 | **Partial.** An unknown attribute is an error, plainly and on an extend (ADR 0021), but it boxes the element: `<math foo="1">x</math>` shows nothing, where D76.5 shows `x`. One code, `cells-unsupported-attribute`, covers both "the tag has no such attribute" (`e0004`) and "this core does not read it yet". An attribute with no effect in its mode (`mean` on a uniform sampler) is refused, which is stricter than `w0217` |
| D77 | `<group extend="$m"/>` is refused, with two errors (type mismatch, "cannot copy a `<group>`"); D77 wants one `e0065` naming `<group>$m</group>` |
| D78 | 1 holds trivially: every repeat extend is refused (REF-7). 2 is N/A (`copy`). 3 is refused |
| D79 | **Holds**: `<numberList name="L"><number>3</number><number>$L[1]+1</number></numberList>` is `3, 4`, a `<mathList>` likewise, and entries reading each other are `e0005` |
| D80 | **Holds** for `$P.coords[1]`, `$v.displacement[1]` and `$v.head[2]`. `$P.xs` names nothing (`cells-unknown-prop`), and `$n.value[1]` is `cells-path-too-deep` (D80.2: `w0100`) |
| D81 | **Departs** (§2.9). `<math>$l + 1</math>` is refused as `cells-bad-math` (D81.5 wants a blank with `w0203`), with a message that doesn't say it is a list. `<point>1, 2</point>` is refused (holds). `<evaluate input="$l">` is refused (arity) and `$$f($l)` is silent (§2.6) |
| D82 | **Partial**: a list of one holds (`($l)` is `5`, `{$l}` is `{5}`); a list of 0 or several in brackets is refused (`cells-bad-math`), and so is `(<sequence/>)` |
| D46 part 1 | `<list>` is `e0002`. `mergeMathLists` is supported, where D46.9 removes it. A `<math>(1,2)</math>` entry of a `<mathList>` is refused, with the message "cannot parse math '`<math>`'". The typed lists have `numComponents` and no `numItems` (item 10). An empty `<numberList>` inside a `<textList>` is no `e0076` (item 16) |
| D84 | N/A: `$a.submittedResponse` names nothing, and `$a.submittedResponses.mi` is "too deep" |
| D85 | Refused: `<updateValue target="$l">` is `cells-arity-mismatch`; an entry target `$l[2]` loads. D85.6 is N/A, since a `<mathInput>` bound to a point is refused |
| REF-1a | **Partial** (§2.13). Holds in a `<setup>`: `$mi` is the value |
| COMP-2 | **Holds** in `<m>`: `<m>$l</m>` is `1, 2, 3`, and `<m>$l + 1</m>` is `1, 2, 3 + 1` |
| VAL-12 | **Departs**: `<mathList>3 / 4</mathList>` is `3, ＿/＿, 4` and `<numberList>3 / 4</numberList>` is `3, NaN, 4`, with no warning. The JavaScript core has the same known violation |
| D9, D65 | N/A: `hide` is refused on `<number>` and `<mathInput>` (CTX-5) |

The rows of the earlier review not named here or in §2 were not probed
again. They stand as written there: NAME-0, NAME-4, NAME-5, DIAG-3,
DIAG-4, VAL-4, CTX-5, CTX-10, INT-3, COLL-1, REF-1 and COLL-3. REF-4 for a
math is now §2.8: D71 makes those children an error, not an append.

Diagnostics that tell an author nothing: a one-pick `<select>` of a
`<math>` or `<number>` option reports, at load, two infos
`cells-request-meets-no-inverse` about a request on `<point>.x` or
`<number>.anchorX`, which no one made.

## 4. What to do

### 4.1 No decision needed

Sizes are estimates: S is under about 50 lines, M a few files.

1. **Type the value ports (§2.1 to §2.5).** Done by ADR 0064's
   migration, without `PortType::Bool`, which ADR 0064 §4 still plans,
   and a `<sort>` or `<shuffle>` of mixed types is `e0076` (COLL-4). A
   number reads a text as the number it writes, and a math as the
   expression it writes (ADR 0064 §3).
2. **`$$f(…)` (S to refuse, M to honor).** Read the DAST `function` node.
   Until it is evaluated, refuse it with a location.
3. **A literal index that names nothing (S; §2.11).** Report `$l[0]` and
   an index past a fixed end, as ADR 0046 already says.
4. **Children inside a value or object extend (S; §2.8).** `e0057` with
   D71's suggestions; a `<label>` only on a tag that takes one.
5. **A top-level comma in math (§2.9).** Done: `doenet-e0098` in the
   content of a `<math>`, `<function>`, `<number>`, `<integer>`, `<point>`,
   `<vector>`, `<interval>` and `<mathInput>`, and in a point's or a
   vector's coordinates and a `prefill`, the element boxed (ADR 0021's
   convention; #2748 keeps the tag, the attribute a blank); typed into a
   plain `<mathInput>`, refused; a text read as math, the blank. Left:
   `newValue` for a math target, `assumptions` (not read here), and
   answers, which wait on `<mathInput list>`.
6. **A written input where a value is read (S; §2.13).** Extend the
   refusal `<math>` and `<boolean>` have to lists, operators and `<ref>`,
   as `e0100`.
7. **D72 for a one-pick choice (S to M; §2.7).** Reach into the pick, or
   refuse `$s[k]` until then.
8. **The carried defects:** ANS-2, VAL-3, VAL-1, COMP-1 and ACT-3, as the
   earlier review sized them.
9. **D74 at the reader (S then M).** Box the reader, not the choice; then
   index into branches that qualify.
10. **Messages:** one error for D77 and for `<label extend="$m"/>`; say
    "a list" where `cells-bad-math` refuses one in math; drop the load-time
    `cells-request-meets-no-inverse` infos; split
    `cells-not-in-interface` into `e0093` and `e0094`.

### 4.2 Coverage, refused today

Each is located, so none misleads: `<list>` (D46 part 1), lists in
brackets and in functions (D82, D81.5), a list target set as a whole
(D85), the response record (D84), `$cc[k]` (D72), `$cc` and `$g` bare
(D73, REF-1), `<math extend="$line"/>` and `<number extend="$t"/>` (D69),
`<angle extend="$t"/>` (D78.3), `hide` (D9, D65), and everything §4.2 of
the earlier review listed (`copy`, `disabled`, `newValue` as an
expression, extends of a select or a conditionalContent).

### 4.3 Decisions first

- **ADR 0046 against D75 and D70.** ADR 0046 made a reference that names
  nothing a warning and a comparison with a blank false, following D37 and
  D40; D75 and D70 revise both. D75 keeps the blank in the reference's
  place (DIAG-5), which the core already does, so only the level changes.
  But `DiagnosticKind::Error` here means "the element did not build". An
  error that leaves its element built needs that meaning amended, or a
  kind of its own. D70 is S once decided, and the test that pins `false`
  changes with it.
- **ADR 0021 against D76.5.** An attribute nothing reads boxes its
  element, so a feature this core lacks is never silently ignored. D76.5
  makes the tag without an attribute the tag doesn't have. The two can
  split: an attribute the tag doesn't have (`e0004`) is dropped and
  reported, and one the tag has but this core doesn't read yet keeps
  boxing.
- **The typed lists against D46 part 1 and D81.** ADR 0041 already
  decides each list's entry kind at load, so `<list type>` can map onto
  it. `mergeMathLists` goes (D46.9), and a math holding a list becomes
  D81's error. Amend ADR 0041 with VAL-12's commas (decision 9) at the
  same time.
- **Carried:** rounding an index (NAME-2 against ADR 0041 §3), credit
  (ANS-1 and D16 against ADR 0017), `$a + $b` typed into (INT-3 against
  ADR 0026), `<mathInput extend="$n"/>` (REF-5 against ADR 0025), and
  value-driven infos (DIAG-2 against ADR 0013).

## 5. Feedback to the principles documents

- **D14 and NAME-7.** `diagnostics.md` still lists, under "Left", a cycle
  after an update or first reached after load stopping the document "for
  the cells core". That is not so: every count is checked at load, a
  cycle boxes its component and the rest renders, and no cycle can appear
  after an update. The line can go.
- **D75.3, "proves".** The cells core decides every count at load (ADR
  0012, ADR 0041), so it can prove more than the JavaScript core, such as
  `$l[5]` of a literal list. The principles could say that a core proving more reports more errors, and
  that this is conformance, not a difference.
- **D70's one rule.** The cells core already reads a missing condition as
  false where it decides something (an award earns no credit); only a
  comparison's own value differs. So D70 is a small change here.
- **D17, VAR-3 and D7** stand as the earlier review wrote them: seeding
  from (seed, stable key) is implemented, and D7 cannot arise.
