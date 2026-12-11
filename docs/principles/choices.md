# Choices: conditional content, selections and variants

What a `<conditionalContent>` shows, what a selection chooses and when, names inside a choice,
and what a variant decides.

Part of the [DoenetML principles](README.md). `CHOICES-1.n` are Tier 1, author guarantees;
`CHOICES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### CHOICES-1.1: a selection is made once, from the variant, and never again
`<select>`, `<selectFromSequence>`, `<selectPrimeNumbers>`, `<selectRandomNumbers>`, `<shuffle>`,
`<pretzel>` and a `<choiceInput shuffleOrder>` choose once, from the document's variant. **Changing a
selection after it has been made is prohibited, for any reason:**
- **not when what it was made from changes.** `numToSelect`, a range, `exclude`, weights and the
  options are read once, when the selection is made, and fixed with it. A later change to them
  is ignored;
- **not on a reload.** The selection, and what it was made with, come back as they were. Where a
  value decided it, the selection is saved like the reader's own work (#2468);
- **not when a requested variant no longer fits.** Choices a requested or saved variant gives are
  taken as given, even if the current DoenetML would not choose them (only possible while the
  DoenetML is edited; doenet.org does not let assigned content change);
- **not to recover from a failure.** A selection that can't be made is reported (DIAGNOSTICS-1.1, D39),
  never repaired by choosing again or differently. Code that cannot proceed with a selection
  must report the problem, not re-draw.

Choosing again is what a new select does: a `copy` is a new select, written again, which
chooses for itself (D33). An `extend` and a `copyWithState` show the same selection.
- **References agree.** Copies and extends show the same picks, however deeply the choice is
  nested in what was copied (COPIES-1.3; #2344 fixed the nested-group case, #2342).
- **Content stays live.** The *content* of a chosen option still updates.

**Samplers are not selections.** `<sampleRandomNumbers>`, `<samplePrimeNumbers>` and
`<sampleMultivariateRandomNumber>` draw from the variant too, but they are meant to draw again:
when what they read changes, and when they are resampled (`resample()`). So a sampler may read
what a reader changes, and redrawing when a parameter changes is correct. A reload still brings
back the draws it had (SAVING-1.1), also for a `copyWithState` and for draws made at load (#2549). Because a sampler can draw again,
a selection may not read one (CHOICES-2.1).

Evidence:
- `T/tagSpecific/select.test.ts:432` (copies do not resample), `:544` ("does not change
  dynamically"), `:643`;
- `selectfromsequence.test.ts:567`, `:667`, `:753`;
- `shuffle.test.ts:47`.

Code: `Select.js:263` (`selectedIndices` is immutable and stored), and `:693` (no replacement
changes). Since #2468 the attributes that decide a selection are `immutable` state variables
(`StateVariableDefinitionFactory`), `numToSelect` is the count the selection was made with
(the attribute feeds `specifiedNumToSelect`), and a selection a value decided is saved with it
(`definitionEssentialValuesReproducible`, `keptSelection`).

Differences in the cells core:
- Picks are derived from the seed rather than stored. Tier 3.
- **A non-literal `numToSelect` is banned there (ADR 0009). That is a flaw in the cells core, to
  be fixed eventually, not an accepted change to DoenetML.**
  - A reference in `numToSelect` is allowed when CHOICES-2.1 allows it: to another random choice or to
    fixed content, never to anything the reader can change. It is read once, when the choice is
    made.
  - These tests stay binding, in each of `select.test.ts`, `selectfromsequence.test.ts`,
    `selectprimenumbers.test.ts` and `selectsamplerandomnumbers.test.ts`:
    - "numToSelect from selectFromSequence": `numToSelect` taken from another random choice;
    - in all but `selectsamplerandomnumbers.test.ts`, the "…initially unresolved" tests (for
      example `select.test.ts:283`): `numToSelect` read through a chain of references.
  - "select doesn't change dynamically" (`numToSelect="$numToSelect"` from an input) changes:
    under CHOICES-2.1 a parameter from an input is an error at load (D39).
  - PR #2281's rewrite of the select test to use a literal does not replace them.
- Stable `stateId`s on shuffle and sort keep saved state on the right item. The *property* is
  Tier 2. The id format asserted in `shuffle.test.ts:791`, `sort.test.ts:1008` and
  `collect.test.ts:3710` is Tier 3.

### CHOICES-1.2: what a random choice chooses from is the author's, and every choice can be made
> **The reader can decide whether a random choice appears, but never what it chooses from.** What
> a choice chooses from comes from what the author wrote, never from what the reader enters or
> does. **Every choice that can appear can be made as written.** If DoenetML can't show that, the
> document has an error, the same in every variant.

A "random choice" here is a selection (CHOICES-1.1). A sampler is not one: it is meant to draw again
when what it reads changes, so it may read what the reader changes, and no choice may read it.

That is the whole author-facing rule. Revealing a case or adding iterations can make a new
choice appear; nothing a reader does changes what an existing or future choice draws from. The
guarantee covers every potential variant, not only the ones today's algorithm makes, so checking
today's variants is a regression aid, never the guarantee (DIAGNOSTICS-1.1).

The Tier 2 rules below say how it is checked. They can grow (more operators, more analysable
sources) without changing the statement above.

Outside the guarantee: valid values that make later content degenerate (a random 0 in a
denominator), which authors exclude; constraints on derived values such as `$b^2 - 4$a$c > 0`, a
wanted future extension; saved variants from another version of the DoenetML; and samplers,
which aren't choices.

**Known violations** (#2508; CHOICES-2.1, CHOICES-2.3's test and CHOICES-2.4 done by #2511; CHOICES-2.5 to CHOICES-2.7 by
#2555, whose leftovers are #2563):
- **fixed by #2573 and #2576:** CHOICES-2.1 read a component whole where a parameter named a property
  of it. Now `$sec.sectionNumber` reads what decides the number, a graph's properties read its
  attributes (its axes are fixed by a literal `fixAxes` or `fixed`), and a component placed in a
  graph (a `<number>`, `<math>`, `<text>`, `<label>`, `<image>`, an input) counts as dragged only
  in its `anchor`. Such parameters are still `e0074` where CHOICES-2.6 applies. **Left** (#2578):
  - a placed component inside a `<group>` or `<repeat>` in a graph still counts as dragged, and a
    reference that reads a graph whole is an error through the graph's own dynamic children;
  - `fixAxes="$b"` counts as not fixed; `$ml[2].anchor` counts as changeable when any entry is
    placed; a `draggable="false"` component's `anchor` counts as changeable; what a point's label
    holds counts as dragged with the point;
  - a `$cc` copy of a `<conditionalContent>` holding a section, written before the section, isn't
    looked through, so a section number it changes is allowed (a missed error);
  - state a reader sets by an action (a hint opened) isn't checked at all, the other way;
- **fixed by #2573:** a property of a selection in error (`$s.value`), and of any component in
  error, reports nothing more (DIAGNOSTICS-2.5);
- `<selectFromSequence extend="$r"/>` of a sampler loads with `e0071` (REFERENCES-2.2) since #2542;
- `e0044`/`e0051` reject a selection once 70% of combinations are excluded, even when valid ones
  remain (CHOICES-2.4). Since #2555 this is an error rather than an info. So when the range comes from
  another selection, it is an error **only in the variants where it happens** (DIAGNOSTICS-1.1);
- **fixed by #2555:** a failure a value decided was a missing selection with an info in some
  variants (#2468). Every selection failure is now an error;
- left by #2555 (#2563). Each is an error in some variants only, or a false error:
  - **A `<selectRandomNumbers>`'s parameters aren't checked at load.** So `from="$a" to="2"`
    (`discreteUniform`, with `a` up to 3) is `e0036` only in the variants where `a` is 3.
  - **A selection whose parameters read nothing from the variant is left to fail when it is
    made.**
    - In a case not shown, the failure is an error after load.
    - In a `<select>` option, it is an error **only in the variants that pick the option**
      **[probe]**. `<select><option><selectFromSequence from="1" to="2"
      numToSelect="3"/></option><option>ok</option></select>` is `e0036` in variants 2 and 3,
      and clean in variant 1.
    - Its parameters are constants, and the check already has the failure test, so this can be
      decided at load (CHOICES-2.8).
  - **A `copy` of a selection with parameters of its own isn't checked** **[probe]**.
    `<selectFromSequence copy="$c" numToSelect="3"/>`, with `c` ranging up to `$b`, chooses
    again (D33). It fails in the variants where `b` < 3.
  - **The `variantOptions` kind of `e0073` gives false errors** **[probe]**. It is meant for an
    option copied by an index, beside options that name variants. It also fires for a literal
    index (`$g[1]`), and when the options naming variants are in another `<select>`. The
    DoenetML decides both, so neither should be an error.
  - **Under an index with no end, an error can name a pair of values that can't occur.** With
    `a` from `$i` to `$i+1.5`, a selection that can always be made gets "when `$a` = 3, `$i` =
    1".
  - **`discreteUniform` counts its range differently from a sequence.** A
    `<selectRandomNumbers type="discreteUniform">` has no floating-point tolerance, so
    `from="1000" to="1000.3" step="0.1"` gives 3 values where a sequence gives 4. Every range
    should count the same way.
  - **A constant `<math simplify>` read by a compiled math parameter is held as a number.** So it
    shows as a decimal: `0.833…` where it showed `5/6`.
- CHOICES-2.8 since #2547: reference and conversion warnings (`w0104`, `w0187`, `e0004`) are reported at
  load in a case not shown, an iteration not made and an option not picked, and an authored
  warning is a warning there, not an info. **Left** (#2506): a warning a component decides is
  reported only once its content is made;
- **fixed by #2549** (closing #2477): a `copyWithState` of a sampler carries its draws, and draws
  made as the document loads are saved even with no update before a reload. **Fixed by #2597**
  (closing #2553): a sampler whose parameters come from a composite written after it draws once,
  its `copyWithState` shows those draws, and both are kept through a reload; a `copyWithState` of
  a `<selectRandomNumbers>` or `<selectFromSequence>` whose range comes from a group written
  later selects from that range (it was a false `e0075` or `e0036`);

### CHOICES-2.1: what a choice chooses from comes from the DoenetML, the variant and the choice's position
Its parameters (`numToSelect`, ranges, `step`, `exclude`,
`withReplacement`, `coprime`, excluded combinations, weights, `selectForVariants`, the options)
may reference:
- other selections and fixed content (`exclude="$a"` keeps two numbers apart);
- the iteration it is in: a repeat's `indexName`, always;
- a repeat's `valueName`, when what the repeat iterates over is itself one of these (a
  `<repeatForSequence>` whose `from` and `step` are, or a `<repeat for>` of a literal list or a
  selection).

A parameter that reaches anything that can change is an error at load (`e0070`), even where
its effect could be worked out:
- what a reader can change: an input (even its prefill), an answer, a slider, a draggable
  component or a value one depends on (`a` in `<point>($a, 2)</point>`), a target of
  `bindValueTo`, `updateValue` or another action;
- a sampler, whatever its own parameters read, since it can be resampled;
- anything reading these, including a `valueName` of a sequence whose `from` reads an input.

"Can change by a reader" is DIAGNOSTICS-2.2's definition, whose write index
(`buildReaderWritableIndex`, #2495) the check reuses.

**Done by #2511** (`W/utils/dast/choiceParametersAtLoad.ts`, `CHOICE_PARAMETERS`). The
selection in error becomes an `_error` that selects nothing, reported at load wherever it is
(DIAGNOSTICS-1.1), and isn't counted as a variant. An extend or copy of it is the same error, reported
once. `selectForVariants` takes no reference (`w0106`), and `<shuffle>`, `<pretzel>` and
`shuffleOrder` take only literals, so none of them needs the check. Where the check can't tell,
it allows: a false error is worse than a missed one.

### CHOICES-2.2: whether a choice exists may depend on the reader
A choice in a case whose condition reads an input, or in an iteration of `<repeatForSequence to="$n">` with `n` from an
input, is made when the reader causes it. The count or condition is not a parameter of the
choice.

### CHOICES-2.3: a choice made later is the one its position gives
Iteration *k*'s choice depends only on the variant and *k*, not on when or in what order the iteration was made: a
reader going 1 → 5 sees the same iteration 5 as one going 1 → 3 → 5, and as a reload. Shrinking
and growing a repeat brings an iteration's choice back; it is never made again (CHOICES-1.1, SAVING-1.1).
This is D17's seeding by stable key, applied to template instances. Tested by #2511
(`T/diagnostics/selectionParameters.test.ts`); iteration seeds already follow position. A
sampler reading the `valueName` draws again when its iteration is removed and made again,
since its parameter changed, as a sampler should.

### CHOICES-2.4: a choice never fails by chance
If a valid choice exists, the select finds one, drawing among valid choices rather than retrying with a limit. Which values a variant gets
may change for this. **Done by #2511** (`W/utils/validCombinations.ts`): the existing rejection
draws run first, so a variant that succeeded before keeps its values, and only when they find
nothing is the selection drawn exactly among the valid combinations. A `coprime` request with
no coprime combination is `e0045` at load. `e0052`, `e0053` and `i0057` are retired.

### CHOICES-2.5: that a choice can be made is proven at load, over every value its parameters can take
From the parameters' ranges, not by trying variants. `to="$a" numToSelect="3"` is fine when `a` ranges over 5..10, and an error in every variant when `a` can be 1, naming the value. An
iteration index ranges over every iteration that can exist: 1..10 for `to="10"`, and 1, 2, 3, …
with no end when the count comes from an input. So `to="$i"` with one value drawn is fine in
every iteration, and `numToSelect="3"` with `to="$i"` is an error, since iterations 1 and 2
can't draw 3.

**Done by #2555** (`W/utils/dast/choiceFeasibilityAtLoad.ts`) for `<select>`,
`<selectFromSequence>` and `<selectPrimeNumbers>`:
- **The error.** A selection that can't always select is `e0073` in every variant. It names
  the value that fails ("when `$a` = 1, it has 1 value to select 3 from"), or says the
  selection can't be shown to always select and gives the ranges. The selection becomes an
  `_error`, as CHOICES-2.1's does.
- **Shared code.** The check and the run time share it. Each parameter is compiled at load
  into arithmetic over references (`_selectionParameter`). The run time evaluates it with what
  the references hold; the check evaluates it with each value they can take. Both use one
  failure test (`W/utils/selectionFailure.ts`).
- **How it searches.** Ranges are bounded first. Only what the bounds don't prove is
  enumerated, up to 20 000 combinations.

With it, **a selection's failure is always an error**, wherever it happens:
- #2468's info is removed: a failure a value decides was a missing selection;
- a failure after load goes through DIAGNOSTICS-1.1's after-load path;
- a `numToSelect` that isn't a number is `e0075`, not an empty selection, and one of 0 or below
  selects nothing;
- a `<selectRandomNumbers>` can fail too (`e0075`, `e0036`);
- a `discreteUniform` range that counted without end no longer freezes the document.

It also changed how every sequence tag counts (`<sequence>`, `<selectFromSequence>`,
`<repeatForSequence>`, `<animateFromSequence>`), so the check and the run time count alike:
- a count that floating point leaves just below a whole number is that number:
  `from="1000" to="1000.3" step="0.1"` has 4 values;
- a count rounded up ends at `to` exactly: 0.3, not 0.30000000000000004.

### CHOICES-2.6: a choice's parameters are in a form the load can check
A literal; a reference CHOICES-2.1 allows, with a known range (a selection, a literal `<number>`, an index); and `+ − ×`, integer
division, `min`, `max`, `abs` of these. A `<number>`, `<integer>` or `<math>` whose content is
in these forms counts too, so `<number name="m">$a + 2</number>` and `numToSelect="$m"` is
fine; an error there names that component and the part that isn't analysable. Anything else is an error.
The list of forms may grow.

**Done by #2555** (`e0074`, at the parameter, naming the part, and the `<number>` it is in if
any). The list grew:
- `/`, `floor`, `ceil` and `round`;
- a repeat's `valueName`, and a module attribute;
- an entry of a literal list at an analysable index;
- a part that reads nothing from the variant or an iteration, which is its value in any form
  (`$a + 2^3`).

A boolean parameter (`withReplacement`, `coprime`) is a constant, or one reference to another
selection. A parameter that can't keep a selection from being made, such as `selectWeight`,
isn't held to this rule. `<math>` is read like `<number>` (D39, decided after #2555).

### CHOICES-2.7: choices depending on each other form an order, with no cycle
Choices depending on each other form an order, with no cycle (`e0005`), and ranges flow forward through it. Done by #2555 for the check: a selection another reads is
checked first, wherever it is written. **Done by #2597** (closing #2553) for the run time: a
reference to what a composite written later holds (`$g.n` before `<group name="g">`) waits for
that composite to expand, so a random choice reads its parameters once they are there,
whatever order the document is written in.

### CHOICES-2.8: every option, case and repeat's content is checked, picked or not
Every option, case and iteration template is checked, picked or not: its errors and its warnings, each at its line.

### CHOICES-1.3: `<conditionalContent>` shows the first case whose condition is true, else the `<else>`
The single-case form `<conditionalContent condition="…">` shows its children or nothing.

Evidence: `T/tagSpecific/conditionalcontent.test.ts:66-227`, `:416`, `:670`, `:1064`, `:1139`,
`:1441`, `:1603`, `:1651`.

### CHOICES-1.4: what a reader entered in a case stays with that case, through switches and reloads
This was merged on 2026-10-24 (#2318) and matches ADR 0009. A case's random content is reseeded
the same way each time (**[probe]**).

Evidence: `T/tagSpecific/conditionalcontent_case_state.test.ts:105`, `:117`, `:215`, `:247`,
`:277-342`, `:509`.

The mechanism is not a principle. It deletes the case, stashes its saved state and re-applies it,
and the *format* of the stashed keys is asserted at `:385-478`. One test, `:188`, pins an
evaluation-order artifact: a copy is still a `mathInput` after its source switched to a
`textInput` case. A core in which every branch is built cannot reproduce that, and should not.
Both are Tier 3.

Kept state no longer goes stale after an outside change: since #2549 a value restored when a case
is shown again is compared again, not trusted (SAVING-2.1).

### CHOICES-1.5: a name inside a choice is visible when every branch declares it, with the same type
- **A name inside a `<conditionalContent>` is visible outside it**, as a `<group>`'s is. A plain
  `$x` from outside finds the `x` in the active case, and `$cc.x` still works.
- **It resolves only if every case declares it, with the same type.**
  - "Every case" means each `<case>` written, and the `<else>` if there is one. With no
    `<else>`, `x` in every case is enough: while no case is active, `$x` names nothing.
  - If a case or the `<else>` has no `x`, it is an **error** at the reference, bare or on a tag,
    decided at load (D74): there is nothing reasonable to show in the branches without it:
    **`doenet-e0093`** (done by #2679; it was warning `w0183`).
  - If two of them declare `x` with different types, it is an **error** at the reference, bare
    or on a tag, decided at load (`e0094` bare, `e0066` on a scalar tag; DIAGNOSTICS-1.1). A collection's
    type is "a collection of T", not its tag: a `<repeat>` and a `<select>` of maths match (D74
    amendment; done by #2698). A type error is
    the same in both forms (REFERENCES-1.2). It is not a deprecation: the reference doesn't work.
  - So a reference's type, and whether a parent accepts it as a child, never change with the
    active case.
- **An index after a `<conditionalContent>` or one-pick chooser follows the same rule** (D74): it
  reaches into the shown component (D72) only if every branch holds at most one component, all of
  one type. A branch holding several, or single components of different types, is an **error** at
  the reference, decided at load. While the shown branch holds nothing, or no case is shown, the
  index names nothing (a missing value, as `<math extend="$cc"/>` is). The same holds for a
  one-pick `<select>`'s options. **Done by #2679:** **`doenet-e0095`**, decided at load, also
  through names that reach one in each option, case or item. A tag made from a case or pick
  that holds a `<conditionalContent>` or one-pick `<select>` stands for what that shows (done by
  #2698). D74 also holds through an iteration or a copy (`$outer[1].cc.r`, `$sec2.cc.r`; #2698).
- **Two cases declaring `x` don't make it ambiguous**, since only one can be active. An `x`
  beside the `<conditionalContent>` does (`doenet-w0105`).
- **On a tag**, `<math extend="$x"/>` is decided by REFERENCES-1.1: a mix of types is an error. A missing
  `x` gives the same warning as the bare form, and the tag is missing. An `x` that can be absent
  because there's no `<else>` gives a missing tag with an info while no case is active (D37).
- **A `<select>` with one pick** (`numToSelect` written as `1`, or left out) works the same way,
  with every option in place of every case. **With several picks**, names stay private, as in a
  repeat: `$s[2].x`, under the same every-option, same-type rule (D27).

**Done by #2451** (closing #2450 and #2454). Before it, names inside cases were private: a plain
`$x` gave `w0104`, and `$cc.x` followed the active case whatever the others held, so
`<math>$cc.x+1</math>` could become `h i + 1`. Now:
- **Diagnostics:** a branch with no `x` is **`doenet-w0183`** ("the `<else>` of `cc` has no `x`.
  Give it one, or use a name every case has"). Two tags are **`doenet-w0184`** ("`x` is a
  `<math>` in one case of `cc` and a `<text>` in another"). Both name the reference, which names
  nothing.
- **Since #2679 (D74):** both are errors and both codes are retired: a branch with no `x` is
  `doenet-e0093`, two tags `doenet-e0094`, an index into branches that don't qualify
  `doenet-e0095`. The items below are the history.
- **Since #2458 (D37):** `w0183` is a warning, bare or on a tag, and the reference is missing
  (`＿`). A mix of types is an **error in both forms**: a bare reference the branches declare
  with different types (`w0184`) is an error shown in its place at load, as `<math extend="$x"/>`
  is `e0066`. That makes a type error the same bare or as a tag (REFERENCES-1.2) and decided at load
  (DIAGNOSTICS-1.1). Decided: mixed types stay an error in both forms.
- **Indexed forms follow the same rule:** `$s[1].x` of a one-pick select, `$s[2].x` of a
  multi-pick one, and `$cc[1].x`.
- **Names after the name are held to it too.** `$h.x`, of a `<group name="h">` in every case,
  resolves only if each branch's `h` declares `x` with one tag.
- **A property after a name of mixed types** is `w0184` as well: `$x.value` with a math `x` in
  one case and a text `x` in another. On a tag, #2447's rule can allow it: `<number
  extend="$x.value"/>` of an `<integer>` and a `<number>` `x`.
- **On a tag** (D37 reverses the first, fourth and fifth items: they become the bare form's
  warning or an info, and a missing tag):
  - a missing `x` is `w0183` at error level;
  - a mix of types is `e0066`;
  - an `x` that can be absent because there's no `<else>` is `e0064`;
  - a composite tag (`<group extend="$x"/>`, `<sort>`, `<shuffle>`) with a mix of types is
    `w0184` at error level, since it would hold whatever the case has. `<sort>` and `<shuffle>`
    were `e0065`;
  - a literal index past what a selector picks, `<math extend="$s[2].x"/>`, is `w0181` at error
    level, as #2447 made it for `$s[2]`.
- **What counts as one pick:** `numToSelect` written as `1` or left out. `numToSelect="01"` picks
  one but keeps its names private. A copy of a select counts only when it writes
  `numToSelect="1"`.
- **An error decided at load stays** through every replacement change of a linked copy (#2454).
  Before, a case that became inactive again replaced it with a blank tag (`NaN`).
- **Integer cases:** `<number extend="$cc.x"/>` of an `<integer>` case now shows the integer's
  value. It used to be `NaN` after the case changed (`verifyReplacementsMatchSpecifiedType`).

**Known violations and gaps:**
- a container reached by a name after an index into a repeat (`$r[1].s.x`) isn't checked at load;
- autocomplete follows the rule since #2469 (closing #2455) and #2522 (closing #2479): it leaves
  out a name some branch lacks or declares with another tag, lists the branch names after
  `$rep[n].`, and offers nothing after an index on what takes none (`$v[1].head.` of a `<vector>` `v`). Left:
  `$ml[1].a` of a `<mathList>`, `$sh[1].a` of a `<shuffle>` and `$vl[1].v.head.` of a
  `<vectorList>` offer a name after an index into a list, though
  `[n]` picks the entry and the runtime gives `＿`;
- `<group extend="$cc.x"/>` going empty after the case changes (B40) was fixed by #2471;
- root names, and so HTML ids, of components in the branches are unchanged: one in an unnamed
  container has none.

Evidence: `T/copying/branch_names.test.ts`; `resolve.test.rs` and `build_resolver.test.rs` in the
Rust resolver.

ADR 0009's rule, accepted as modified above (D13), was:

> A name is visible outside a choice only if every branch declares it, with the same type.

ADR 0009 also bans several forms that main's tests use (D13):
- `extend` of a `select`, `conditionalContent` or `case`. D32 decides a principle in its place (#2409):
  an extend can be bare, named or restyled, but cannot change what a tag makes. Extending a
  `case` stays banned;
- references into a branch from outside, other than interface names;
- positional references into options (`$s[2][1]`), which D27 generalizes;
- a branch-dependent type fed to a typed parent;
- a non-literal `numToSelect`. **Not accepted:** that is a flaw in the cells core, and main's
  tests of it stay binding (CHOICES-1.1).

---

## Variants

### CHOICES-1.6: the same variant gives the same selections
Evidence: `T/variants/specifySingleVariant.test.ts:348-1306`; `uniqueVariants.test.ts`.

### CHOICES-1.7: adding content that isn't random doesn't change a variant's selections
Evidence: `specifySingleVariant.test.ts:1421`. Its own TODO notes that this holds only with
`uniqueVariants` on.

---

## Tier 3

**With unique variants (the default), adding any random component re-maps every variant.**
The variant index is spread as a mixed-radix number over all random descendants
(`W/utils/variants.ts:15-56`). **[probe]**: appending a five-way `<selectFromSequence>` *after*
two existing selections changes both of them.

Seeding each random component from (variant index, its stable key) would make additions safe, at
the cost of exact unique-variant enumeration (D17). The exact value tables in
`uniqueVariants.test.ts` are Tier 3 under either choice.

The other Tier 3 candidates and coverage gaps of choices are in [placement.md](placement.md).
