# Choices: selections, conditional content and variants

What a selection chooses and when, what a `<conditionalContent>` shows, names inside a choice,
and what a variant decides.

Part of the [DoenetML principles](README.md). `CHOICES-1.n` are Tier 1, author guarantees;
`CHOICES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case in [cases/choices.json](cases/choices.json), run on the JavaScript core and
the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a blank; an
input shows its value in brackets, `[x]`. A value the DoenetML
leaves to chance is written `«a»`: whatever the selection draws, the same wherever `«a»` appears
in one example. "In every variant" means the result holds whichever variant is loaded. A
diagnostic is given by its level and the text it marks; its code and words are today's
(DIAGNOSTICS' Tier 3 note).

A **selection** is a `<select>`, `<selectFromSequence>`, `<selectPrimeNumbers>`,
`<selectRandomNumbers>`, `<shuffle>`, `<pretzel>` or a `<choiceInput shuffleOrder>`. A
**sampler** is a `<sampleRandomNumbers>`, `<samplePrimeNumbers>` or
`<sampleMultivariateRandomNumber>`.

---

## Selections

### CHOICES-1.1: a selection is made once, from the variant, and never again

**Rule.** A selection chooses once, from the document's variant, and never chooses again: not
when content it is in is hidden and shown again, not on a reload, not when a requested or saved
variant would not choose it now, and not to recover from a problem (a selection that can't be
made is an error, CHOICES-2.5). An `extend` and a `copyWithState` of a selection show the same
picks, however deeply the selection is nested in what they reach. What a picked option holds
stays live: the pick is fixed, not its content.

A sampler is not a selection. It draws from the variant too, but it draws again when what it
reads changes and when it is resampled, so it may read what the reader changes. A reload still
brings back the draws it had.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="s" from="1" to="1000"/><p>\|$s\|<selectFromSequence extend="$s"/>\|<selectFromSequence copyWithState="$s"/>\|</p>` | shows `«a» \|«a»\|«a»\|«a»\|`, in every variant; after a reload, the same |
| `<mathInput name="mi" prefill="x"/><select><option><p>a $mi</p></option><option><p>b $mi</p></option></select>` | shows `[x] «o» x`, `«o»` the option's letter. Type `y` in `mi`: `[y] «o» y` |
| `<booleanInput name="b"/><conditionalContent condition="$b"><selectFromSequence from="1" to="1000"/></conditionalContent>` | shows `[false]`. Check `b`: `[true] «a»`. Uncheck it and check it again: `[true] «a»`; after a reload, the same |
| `<sampleRandomNumbers from="1" to="1000" type="discreteUniform"/>` | shows `«a»`; after a reload, the same |

**Exceptions.**
- A `copy` is a new selection, written again, which chooses for itself: COPIES-1.1. A
  `copyWithState` keeps the source's choices: COPIES-1.3.
- What a selection may read: CHOICES-2.1. A choice made in an iteration: CHOICES-2.3.
- A requested or saved variant from another version of the DoenetML: taken as given (Tier 3).

**Why.** A reader's problem must not change under them, and a reload must show what they saw.

**Related.** CHOICES-1.2, CHOICES-1.6, CHOICES-2.1, CHOICES-2.3, COPIES-1.3, SAVING-1.1.

**Status.** Holds.

### CHOICES-1.2: the reader decides whether a selection appears, never what it chooses from, and every selection can be made

**Rule.** What a selection chooses from comes from what the author wrote, never from what the
reader enters or does. The reader can make a selection appear (a case shown, iterations added),
and a selection that appears later is made then, but nothing a reader does changes what an
existing or future selection draws from. **Every selection that can appear can be made as
written**: if DoenetML can't show that, the document has an error, the same in every variant.
The guarantee covers every variant the DoenetML allows, not only the ones today's algorithm
makes, so checking today's variants is a regression aid, never the guarantee.

Outside the guarantee are values that are valid but make later content degenerate, such as a
random 0 in a denominator, which the author excludes (`exclude`), and constraints on derived values,
such as `$b^2 - 4$a$c > 0`: a wanted extension, once such a constraint can be proven or rejected at
load like any other. How the guarantee is checked is Tier 2 (CHOICES-2.1 to CHOICES-2.8), and can
grow, with more forms and more sources the load can analyse, without changing this rule.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="3"/><selectFromSequence from="1" to="$n"/>` | shows `[3]` and an error box; an error at `to="$n"` (today `e0070`: "reaches a `<mathInput>` that a reader can change") |
| `<booleanInput name="b"/><conditionalContent condition="$b"><selectFromSequence from="5" to="5"/></conditionalContent>` | shows `[false]`. Check `b`: `[true] 5` |
| `<selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a" numToSelect="3"/>` | shows `«a»` and an error box, in every variant; an error at the second tag (today `e0073`: "when `$a` = 1, it has 1 value to select 3 from") |

**Exceptions.** Samplers, which are not selections, and a requested or saved variant from another
version of the DoenetML: CHOICES-1.1. How the guarantee is checked: CHOICES-2.1 to CHOICES-2.8.

**Why.** A student should never get a variant the author didn't know was broken. A selection that
selects nothing, or values that contradict what the author wrote, breaks the activity as surely as
an error does.

**Related.** CHOICES-1.1, CHOICES-2.1, CHOICES-2.2, CHOICES-2.5, DIAGNOSTICS-1.1.

**Status.** Known violations: #2563 (failures still an error in some variants only, and false
errors), #2578 (what counts as changeable by a reader), #2506 (a warning decided once content is
made).

### CHOICES-2.1: what a selection chooses from comes from the DoenetML, the variant and its position

**Rule.** A selection's parameters (`numToSelect`, ranges, `step`, `exclude`, `withReplacement`,
`coprime`, excluded combinations, weights, the options) may read:
- literals, content that can't change, and other selections (`exclude="$a"` keeps two numbers
  apart; a `<select>`'s options may read another selection);
- the iteration they are in: a repeat's `indexName`, always;
- a repeat's `valueName`, when what the repeat iterates over is itself one of these (a
  `<repeatForSequence>` whose `from` and `step` are, or a `<repeat for>` of a literal list or a
  selection).

A parameter that reaches anything that can change is an error at load, at the parameter, even
where its effect could be worked out, and the selection selects nothing:
- what a reader can change: an input (even its prefill), an answer, a slider, a draggable
  component or a value one depends on (`a` in `<point>($a, 2)</point>`), a target of `bindValueTo`,
  `<updateValue>` or another action;
- a sampler, whatever its own parameters read, since it can be resampled;
- anything reading these, including a `valueName` of a sequence whose `from` reads an input.

`selectForVariants` takes no reference, and `<shuffle>`, `<pretzel>` and `shuffleOrder` take only
literals. Where the load can't tell whether a parameter can change, it allows it: a false error is
worse than a missed one.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="a" from="1" to="2" hide/><selectFromSequence name="b" from="1" to="2" exclude="$a" hide/><number>$a+$b</number>` | shows `3`, in every variant; an info at the second tag that its variants may repeat (CHOICES-2.10) |
| `<repeatForSequence from="1" to="3" indexName="i"><selectFromSequence from="$i" to="$i"/></repeatForSequence>` | shows `1 2 3`; an info at the `<selectFromSequence>` that variants may repeat (CHOICES-2.10) |
| `<graph><point name="P">(3,2)</point></graph><selectFromSequence from="1" to="$P.x"/>` | shows `[graph]` and an error box; an error at `to="$P.x"` (today `e0070`) |
| `<sampleRandomNumbers name="r" from="1" to="5" type="discreteUniform"/><selectFromSequence from="1" to="$r"/>` | shows `«r»` and an error box; an error at `to="$r"`: "a sampler, which draws again" |

**Exceptions.** Whether a selection exists may depend on the reader: CHOICES-2.2. The forms a
parameter may take: CHOICES-2.6. What "can change by a reader" means is DIAGNOSTICS-2.2's.

**Related.** CHOICES-1.2, CHOICES-2.2, CHOICES-2.6, DIAGNOSTICS-2.2, INTERACTION-1.2.

**Status.** Known violations: #2578.

### CHOICES-2.2: whether a selection exists may depend on the reader

**Rule.** A selection in a case whose condition reads an input, or in an iteration of a
`<repeatForSequence to="$n">` whose `n` comes from an input, is made when the reader causes it.
The condition and the count are not parameters of the selection.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="1"/><repeatForSequence to="$n"><selectFromSequence from="7" to="7"/></repeatForSequence>` | shows `[1] 7`. Type `3` in `n`: `[3] 7 7 7` |

**Related.** CHOICES-1.2, CHOICES-2.3.

**Status.** Holds.

### CHOICES-2.3: a selection made later is the one its position gives

**Rule.** The selection in iteration *k* depends only on the variant and *k*, never on when or in
what order the iteration was made: a reader going from 1 iteration to 5 sees the same iteration 5
as one going 1, 3, 5, and as a reload. Removing iterations and adding them back brings their
selections back; they are never made again (CHOICES-1.1). A sampler reading the iteration's
`valueName` draws again when its iteration is removed and made again, since its parameter
changed, as a sampler should.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="1"/><repeatForSequence to="$n">\|<selectFromSequence from="1" to="1000"/></repeatForSequence>` | shows `[1] \|«a»`. Type `3` in `n`: `[3] \|«a»\|«b»\|«c»`. Type `1`: `[1] \|«a»`. Type `3`: `[3] \|«a»\|«b»\|«c»`; after a reload, the same. Loaded again with `prefill="3"`: `[3] \|«a»\|«b»\|«c»` |

**Related.** CHOICES-1.1, CHOICES-2.2, REPEATS-1.3, SAVING-1.1.

**Status.** Holds.

### CHOICES-2.4: a selection never fails by chance

**Rule.** If a valid choice exists, the selection finds one, drawing among the valid choices
rather than retrying up to a limit. Which values a variant gets may change for this. A choice
with no valid combination at all (a `coprime` request whose values all share a factor) is an error
at load (CHOICES-2.5).

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="3" numToSelect="2" sort excludeCombinations="(1,2) (1,3) (2,1) (3,1)"/>` | shows `2 3`, in every variant; an info at the tag that variants may repeat (CHOICES-2.10) |
| `<selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/>` | shows an error box; an error at the tag, in every variant, and an info there that variants may repeat (CHOICES-2.10) |

**Related.** CHOICES-1.2, CHOICES-2.5.

**Status.** Holds.

### CHOICES-2.5: that a selection can be made is proven at load, over every value its parameters can take

**Rule.** The load finds the range of every parameter from the DoenetML, not by trying variants,
and checks that the selection can be made for every combination. If it can't for some combination,
or the load can't tell, the selection is an error in every variant, which names the failing value
or gives the ranges, and the selection selects nothing. An iteration index ranges over every
iteration that can exist: 1 to 10 for `to="10"`, and 1, 2, 3, … with no end when the count comes
from an input. So a failure is always an error, wherever it would happen. A `numToSelect` that
isn't a number is an error too; one of 0 or below selects nothing.

Every sequence counts its values one way (`<sequence>`, `<selectFromSequence>`,
`<repeatForSequence>`, `<animateFromSequence>`): a count that floating point leaves just below a
whole number is that number (`from="1000" to="1000.3" step="0.1"` has 4 values), and a count
rounded up ends at `to` exactly.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="a" from="5" to="10"/><selectFromSequence from="1" to="$a" numToSelect="3"/>` | no error, in every variant; an info at the second tag that variants may repeat (CHOICES-2.10) |
| `<repeatForSequence from="1" to="10" indexName="i"><selectFromSequence from="1" to="$i" numToSelect="3"/></repeatForSequence>` | an error at the `<selectFromSequence>` (today `e0073`: "when `$i` = 1, it has 1 value to select 3 from") |
| `<repeatForSequence from="1" to="10" indexName="i"><selectFromSequence from="1" to="$i"/></repeatForSequence>` | no error; an info at the `<selectFromSequence>` that variants may repeat (CHOICES-2.10) |

**Related.** CHOICES-1.2, CHOICES-2.6, CHOICES-2.7, DIAGNOSTICS-1.1.

**Status.** Known violations: #2563 (a `<selectRandomNumbers>`'s parameters aren't checked; a
selection whose parameters read nothing from the variant, or a `copy` with parameters of its own,
fails when it is made, in some variants only; false errors).

### CHOICES-2.6: a selection's parameters are in a form the load can check

**Rule.** A parameter is one of:
- a literal;
- a reference CHOICES-2.1 allows whose range is known: another selection, a literal `<number>`, a
  repeat's index or value, a module attribute, an entry of a literal list at an index of these;
- a `<number>`, `<integer>` or `<math>` whose content is in these forms (`<number
  name="m">$a + 2</number>` and `numToSelect="$m"`);
- these combined with `+`, `−`, `×`, `/`, integer division, `min`, `max`, `abs`, `floor`, `ceil`
  and `round`;
- a part that reads nothing from the variant or an iteration, which is its value in any form
  (`$a + 2^3`).

Anything else is an error at the parameter that names the part that isn't analysable, and the
`<number>` it is in, if any. A boolean parameter (`withReplacement`, `coprime`) is a constant, or
one reference to another selection. A parameter that can't keep a selection from being made, such
as `selectWeight`, isn't held to this rule. The list of forms may grow.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a^2+5"/>` | shows `«a»` and an error box; an error at `to="$a^2+5"` that quotes `$a^2` |
| `<selectFromSequence name="a" from="3" to="3" hide/><number name="m">$a + 2</number><selectFromSequence from="1" to="$m" numToSelect="5" sort/>` | shows `5 1 2 3 4 5`; no error, and an info at the last tag that variants may repeat (CHOICES-2.10) |

**Why.** A selection that can't be analysed can't be proven at load (CHOICES-2.5).

**Related.** CHOICES-2.1, CHOICES-2.5.

**Status.** Holds.

### CHOICES-2.7: selections that read each other form an order, with no cycle

**Rule.** Selections that read each other form an order, and ranges flow forward through it: a
selection another reads is checked and made first, wherever it is written. A cycle among them is
an error at a component on it, and the rest renders (DIAGNOSTICS-2.5).

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="$a" numToSelect="3" sort/><selectFromSequence name="a" from="3" to="3"/>` | shows `1 2 3 3`; no error, and an info at the first tag that variants may repeat (CHOICES-2.10) |
| `<selectFromSequence name="a" from="1" to="$b"/><selectFromSequence name="b" from="1" to="$a"/>` | shows two error boxes; an error at `$b` and at `$a`, and an info at the first tag that variants may repeat (CHOICES-2.10) |

**Related.** CHOICES-2.5, DIAGNOSTICS-2.5, NAMES-1.7.

**Status.** Holds.

### CHOICES-2.8: every option, case and template is checked, picked or not

**Rule.** The errors and warnings of every option of a selection, every case of a
`<conditionalContent>` and every iteration template are reported at load, each at its place,
whichever is picked or shown, in every variant.

**Examples.**
| Written | Result |
|---|---|
| `<select><option><p>$nothing</p></option><option><p>b</p></option></select>` | an error at `$nothing`, in every variant |
| `<select><option><p><math simplify simplify="none">x+x</math></p></option><option><p>b</p></option></select>` | a warning at `simplify="none"`, in every variant |

**Why.** An author who tests one variant must see what another variant would show.

**Related.** DIAGNOSTICS-1.1, DIAGNOSTICS-2.4.

**Status.** Known violations: #2506 (a warning a component decides is reported only once its
content is made).

---

## Conditional content and names in a choice

### CHOICES-1.3: `<conditionalContent>` shows the first case whose condition is true, else the `<else>`

**Rule.** A `<conditionalContent>` shows the content of the first `<case>` whose condition is
true, or of its `<else>` when none is, or nothing. Written with `condition` and no cases, it shows
its children while the condition is true, and nothing otherwise. Which case is shown follows the
condition as it changes.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="2"/><conditionalContent><case condition="$n > 1">big</case><case condition="$n > 0">positive</case><else>other</else></conditionalContent>` | shows `[2] big`. Type `1` in `n`: `[1] positive`. Type `-1`: `[-1] other` |
| `<booleanInput name="b"/><conditionalContent condition="$b"><p>shown</p></conditionalContent>` | shows `[false]`. Check `b`: `[true] shown` |

**Related.** CHOICES-1.4, CHOICES-1.8, VALUES-1.2.

**Status.** Holds.

### CHOICES-1.4: what a reader entered in a case stays with that case, through switches and reloads

**Rule.** A case that is hidden and shown again comes back with what the reader entered in it,
and so does each case after a reload. Its selections are the ones it made (CHOICES-1.1).

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><mathInput name="m"/></case><else><mathInput name="m"/></else></conditionalContent>` | shows `[false] []`. Type `x` in `m`: `[false] [x]`. Check `b`: `[true] []`. Type `y`: `[true] [y]`. Uncheck `b`: `[false] [x]`; after a reload, the same. Check `b`: `[true] [y]` |

**Related.** CHOICES-1.1, SAVING-1.1, SAVING-2.1.

**Status.** Holds.

### CHOICES-1.5: a name inside a choice is visible when every branch declares it, with one type

**Rule.** A name inside a `<conditionalContent>`, or inside a selection that picks one
(CHOICES-1.8), is visible outside it, as a `<group>`'s is: `$x` finds the `x` in the case shown or
the option picked, and `$cc.x` works too. It names something only if every branch declares it,
with one type. "Every branch" is each `<case>` and the `<else>` if there is one, or each option.
- **A branch with no `x`** makes `$x` an error at the reference, decided at load, bare or on a tag.
  With no `<else>`, `x` in every case is enough: while no case is shown, `$x` is a blank.
- **Branches declaring `x` with different types** make `$x` an error at the reference, bare or on
  a tag (REFERENCES-1.2), decided at load. A `<number>` and a `<math>` are one type, the math; a
  `<group>` of one component is that component; a collection's type is "a collection of T", not
  its tag, so a `<repeat>` of maths and a `<select>` of several maths match. So a reference's type,
  and whether a parent takes it as a child, never change with the branch shown.
- **An index after the choice** (`$cc[2]`) reaches into what is shown only if every branch holds at
  most one component, all of one type; otherwise it is an error at the reference, decided at load.
- **The same holds after the name**: a name or index after `$x`, and through an iteration or a copy
  (`$r[1].cc.x`, `$copy.cc.x`).
- **Two branches declaring `x` don't make it ambiguous**, since only one is shown. An `x` beside the
  choice does (NAMES-1.2).
- **A selection that picks several** keeps its names private, as a repeat does: `$s[2].x`, under the
  same every-option, one-type rule.

Branches need not agree on anything else: only a reference that needs one type is checked.

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>$x $cc.x</p>` | shows `[false] 2 2 2`. Check `b`: `[true] 1 1 1` |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text>no</text></else></conditionalContent><p>$x</p>` | shows `[false] no` and an error box; an error at `$x` (today `e0093`: "the `<else>` … has no `x`") |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent><p>$x</p><math extend="$x"/>` | shows `[false] a` and two error boxes; an error at `$x` and at `<math extend="$x"/>` (today `e0094`) |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case></conditionalContent><p>[$x]</p>` | shows `[false] [＿]`. Check `b`: `[true] 1 [1]` |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><number name="x">1</number></case><else><math name="x">y</math></else></conditionalContent><p>$x</p>` | shows `[false] y y`. Check `b`: `[true] 1 1` |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><group name="x"><math>1</math></group></case><else><math name="x">2</math></else></conditionalContent><p>\|$x\|</p>` | shows `[false] 2 \|2\|`. Check `b`: `[true] 1 \|1\|` |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select></else></conditionalContent><p>$x[2]</p>` | shows `[false] 3 3 3`. Check `b`: `[true] 1 2 2` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent><p>$cc[1]</p>` | shows `[false] 3` and an error box; an error at `$cc[1]` |
| `<math name="x">3</math><booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>$x</p>` | shows `3 [false] 2` and an error box; an error at `$x` |
| `<select name="s"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p>\|$x\|$s.x\|</p>` | shows `«a» \|«a»\|«a»\|`, in every variant |
| `<select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">1</math></option></select><p>\|$x\|$s[2].x\|</p>` | shows `1 1 \|` an error box `\|1\|`; an error at `$x` |

**Exceptions.**
- Which names a `<case>` or an option itself can be reached by: an extend of a `case`, `else` or
  `option` is an error (REFERENCES-1.9).
- An index after a choice of what it shows: CHOICES-1.8. A tag made from the choice itself:
  REFERENCES-2.2.

**Why.** Authors think of a `<conditionalContent>` as "this or that content, shown here", so its
names join the page as a group's do. A name whose meaning or type changed with the branch shown
would have no meaning the author can rely on: `<math>$x+1</math>` would become `h i + 1` when a
branch holds a text.

**Related.** CHOICES-1.8, NAMES-1.2, NAMES-1.4, REFERENCES-1.2, TYPES-1.1, DIAGNOSTICS-2.7, LISTS-1.3.

**Status.** Known violations: #2686 (a container reached through a case, `$cc[1].r`), #2851 (a
`<repeat>` of lists compared by tag), #2796 (an index into branches of different shapes).

### CHOICES-1.8: a `<conditionalContent>` and a selection that picks one stand for what they show

**Rule.** A `<conditionalContent>`, and a selection written with no `numToSelect` or with
`numToSelect="1"`, is one shown thing: a reference to it is what it shows, and an index after it
reaches into that, as after a `<group>` of one (`$cc[2]` of a shown point `(1,2)` is `2`). Through
a branch holding several components, or none, an index names nothing. It is not a collection, and
has no `numItems`. A selection made with `extend` or `copy` of one that picks one, writing no
`numToSelect` of its own, picks one too. A selection with any other `numToSelect`, a literal or a
reference, is a collection of its picks (LISTS-1.3). Which of these a tag is comes from what is
written, never from how many things it shows as the document runs.

A selection's options need not agree: a selection between unlike content works, and only a
reference that needs one type is checked (CHOICES-1.5, REFERENCES-2.2). A `<select>`'s `type`
only says how bare text becomes options.

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point></else></conditionalContent><p>$cc[2]</p>` | shows `[false] (3, 4) 4`. Check `b`: `[true] (1, 2) 2` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case></conditionalContent><p>\|$cc[2]\|</p>` | shows `[false] \|＿\|`, with an info at `$cc[2]`. Check `b`: `[true] (1, 2) \|2\|`, and the info goes |
| `<select name="s"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select><p>\|$s[2]\|</p>` | shows `(«a», «b») \|«b»\|`, in every variant |
| `<select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(1,2)</point></option></select><p>\|$s[2]\|</p>` | shows `(1, 2) (1, 2) \|(1, 2)\|` |
| `<select name="s"><option><point>(1,2)</point></option><option><point>(1,2)</point></option></select><select name="t" extend="$s"/><p>\|$t[2]\|</p>` | shows `(1, 2) (1, 2) \|2\|` |
| `<conditionalContent name="cc" condition="true"><math>1</math></conditionalContent><p>$cc.numItems</p>` | shows `1` and an error box; an error at `$cc.numItems` |
| `<select><option><math>x</math></option><option><text>hi</text></option></select>` | shows `«a»`, with no diagnostic, in every variant |
| `<select name="s"><option><math>x</math></option><option><text>hi</text></option></select><math extend="$s"/>` | shows `«a»` and an error box; an error at `<math extend="$s"/>` |

**Related.** CHOICES-1.5, LISTS-1.3, LISTS-2.4, REFERENCES-2.2, VALUES-1.2.

**Status.** Known violations: #2674 (`$cc.numItems` is a warning and a blank).

---

## Variants

### CHOICES-1.6: the same variant gives the same selections

**Rule.** A document loaded in a variant makes the same selections every time it is loaded in that
variant, on any device.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="1000"/>` | shows `«a»`; loaded again in the same variant, `«a»` |

**Related.** CHOICES-1.1, CHOICES-1.7.

**Status.** Holds.

### CHOICES-1.7: adding content that isn't random doesn't change a variant's selections

**Rule.** Adding, removing or changing content that makes no random choice, anywhere in the
document, leaves every selection of every variant as it was.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="1000"/>` | shows `«a»`. Loaded again in the same variant as `<p>new</p><selectFromSequence from="1" to="1000"/>`: `new «a»`; as `<selectFromSequence from="1" to="1000"/><p>new</p>`: `«a» new` |

**Exceptions.** Adding a random component can change every variant's selections (CHOICES-2.11).

**Why.** An author fixes a typo or adds a hint without changing what each student was given.

**Related.** CHOICES-1.6, CHOICES-2.11.

**Status.** Holds.

### CHOICES-2.9: a `<variantControl>` that can't be honored is an error at its attribute, and the document still loads

**Rule.** A document's variants are decided before anything else in it, from what its
`<variantControl>` writes. An attribute there that can't be honored is an error at that attribute,
and the document loads with a fallback:
- a reference in `numVariants`, `variantNames`, `variantsToInclude`, `variantsToExclude` or
  `seeds` is ignored;
- an empty `variantsToInclude` is ignored;
- a name written twice in `variantNames` (compared without case) is kept where it is first
  written;
- valid names that exclude every variant include every variant, as when `variantsToInclude`
  names none.

**Examples.**
| Written | Result |
|---|---|
| `<variantControl numVariants="3" variantsToInclude=""/><p>hi</p>` | shows `hi`; an error at `variantsToInclude=""` |
| `<variantControl numVariants="3" variantNames="a b a"/><p>hi</p>` | shows `hi`; an error at `variantNames="a b a"` |
| `<variantControl numVariants="$n"/><number name="n">3</number><p>hi</p>` | shows `3 hi`; an error at `numVariants="$n"`: "references can't be read there" |

**Related.** DIAGNOSTICS-2.5, DIAGNOSTICS-2.8, CHOICES-2.10.

**Status.** Holds.

### CHOICES-2.10: unique variants are different combinations of the document's selections

**Rule.** With unique variants (the default), each variant is a different combination of the
document's selections, and the document has as many variants as it has combinations. Variants
named in `variantNames` without `numVariants` take that many combinations, as unique variants do.
A selection whose options or parameters read another selection is counted with it, so that each
variant is still a different combination. Where the combinations can't be counted, variants aren't
claimed to be unique, and naming variants then needs `numVariants`.

A selection whose parameter stops the count (a reference in `to`, `from`, `numToSelect` or
`exclude`, `excludeCombinations`, `selectWeight`, `selectForVariants`) has an info at that
selection, in plain words: some variants may repeat, quoting the parameter, with a link to the
page on unique variants (DIAGNOSTICS-2.1).

**Examples.**
| Written | Result |
|---|---|
| `<variantControl variantNames="apple banana cherry"/><select><option selectForVariants="apple">a</option><option selectForVariants="banana">b</option><option selectForVariants="cherry">c</option></select>` | shows `«v»`, with no error, in every variant; an info at the `<select>` that variants may repeat |

**Related.** CHOICES-1.6, CHOICES-2.9, CHOICES-2.11.

**Status.** Known violations: #2653 (variants named without `numVariants` are an error; a select
whose options depend on another selection claims more variants than it has), #3222 (the info's
wording and link).

### CHOICES-2.11: unique variants are the combinations in a fixed shuffled order, and a section with its own `<variantControl>` is one digit of them

**Rule.** With unique variants, the document's combinations are put in one fixed shuffled order,
and variant n is the n-th of them. A combination is read as a number whose digits are the
document's random components, each with as many values as it has variants. So each unique variant
is equally likely. Adding content that isn't random changes no variant (CHOICES-1.7); adding a
random component changes how many combinations there are, and can change every variant's
selections.

A section, or another sectioning component, decides its own variants only when it has a
`<variantControl>` child. It is then one digit of its parent's number, with as many values as its
own variants. What each of its own variants selects doesn't depend on anything outside it. Which
of its variants a variant of the document gets can change when anything random outside it changes:
a section isn't kept apart from the rest of the document.

**Examples.**
| Written | Result |
|---|---|
| `<section><variantControl numVariants="1"/><p>\|<selectFromSequence from="1" to="1000"/>\|</p></section><selectFromSequence from="1" to="1000"/>` | shows `\|«a»\| «b»`; in variant 2, `\|«a»\| «c»`; in variant 3, `\|«a»\| «d»` |
| `<section><variantControl numVariants="1"/><p>\|<selectFromSequence from="1" to="1000"/>\|</p></section>` | shows `\|«a»\|`. Loaded again in the same variant with `<selectFromSequence from="1" to="1000"/>` written before it: `«b» \|«a»\|` |

**Exceptions.** None.

**Why.** Each student is as likely to get any combination, and a teacher who names or numbers a
section's variants can rely on what each of them is, wherever the section is used.

**Related.** CHOICES-1.6, CHOICES-1.7, CHOICES-2.10.

**Status.** Holds on the JavaScript core. Known violations: #3163 (the cells core ignores
`<variantControl>` and reports one variant; it seeds each selection from the variant and the
selection's stable key, which isn't this scheme).

---

## Tier 3

- **Which combination each variant number gets** (CHOICES-2.11): the shuffle (Fisher–Yates with
  seed `"0"`) and the order of the digits (`W/utils/variants.ts`, `W/` being
  `packages/doenetml-worker-javascript/src/`), and so the exact value tables in
  `uniqueVariants.test.ts`. The first `numVariants` variants are a random sample of the
  combinations, not spread evenly over each component's values; spreading them evenly is a
  potential enhancement (#3223).
- **A requested or saved variant from another version of the DoenetML.** Its choices are taken as
  given, even if the current DoenetML would not choose them. That is only possible while the
  DoenetML is edited; doenet.org does not let assigned content change.
- **How a selection is kept.** The JavaScript core stores its picks and the values that decided
  them; the cells core derives picks from the seed. Stable ids on shuffled and sorted items keep
  saved state on the right item (SAVING-2.1), but their format (`shuffle.test.ts`, `sort.test.ts`,
  `collect.test.ts`) is incidental.
- **The cells core's ban on a `numToSelect` that is a reference** (its ADR 0009) is a flaw to fix
  (#3012), not a change to DoenetML: CHOICES-2.1 allows a reference to another selection or to
  content that can't change, read once, when the choice is made. The tests of it stay binding.
- **How a case keeps what was entered.** The JavaScript core deletes a hidden case, stashes its
  saved state and applies it again when the case is shown; the format of the stashed keys
  (`conditionalcontent_case_state.test.ts`) is incidental. One test there pins an evaluation-order
  artifact: a copy is still a `<mathInput>` after its source switched to a `<textInput>` case. A
  core in which every branch is built can't reproduce that, and shouldn't.
- **Forms the every-branch rule (CHOICES-1.5) rejects**, and tests that a plain `$x` from outside a
  choice finds nothing: tests of the behavior before CHOICES-1.5, to rewrite against it
  (`conditionalcontent.test.ts`, `select.test.ts`).
- **Tests that state their own behavior is undesired** (`select.test.ts`, encoding #246), and
  **crash regressions** in `conditionalcontent.test.ts`: keep them only as "loads without error"
  checks.
- **Diagnostic codes and texts** of the selection checks (`e0070`, `e0073`, `e0074` and the rest).

## Coverage gaps

- A selection or `<shuffle>` inside a case, and nested choices: a case inside a case, or a case
  inside a repeat inside a case.
- Attributes on a copy of a choice (`condition`, `numToSelect`).
- The extend warnings for `<selectFromSequence>` and `<conditionalContent>`.
- Samplers and `resample()`: no case draws again, since a case can't state that two draws differ.
