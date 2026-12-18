# Screening: the `<mathInput>` tests

Where each of the JavaScript core's `<mathInput>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`mathInput.md`](../mathInput.md), or under a principle; a principle or a tag statement with no case
yet; the JavaScript core's internals; a duplicate of another test; or open, with why. A test that
checks several things is sorted by the part least covered, and the cases that check the rest are
named beside it. `src/test/principles/screening.test.ts` checks the record against the tests and
the spec files.

**Covers:**

- [`mathinput.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/mathinput.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Most tests read `immediateValue` before an entry is made: a case does it with the `editMath` step,
a keystroke with no Enter. A test that reads `valueForDisplay`, which no component lists as a
property, is `internal`; what it checks is shown by `shows` here.

Not covered: the other test files that write a `<mathInput>` test other tags or principles with
it: [`listsInMathAndInputs.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/listsInMathAndInputs.test.ts)
checks LISTS-1.7 for every input, [`editKeepsDimension.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/editKeepsDimension.test.ts)
INTERACTION-1.6, [`updateValueList.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/updateValueList.test.ts)
INTERACTION-1.7 and ACTIONS-1.4, and [`unenteredEdits.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/unenteredEdits.test.ts)
SAVING-2.4.

## [`mathinput.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/mathinput.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 21 | mathInput references | principle case | `SAVING-2.2: an edit typed in one place of an input shown twice shows in the other before it is entered`, `SAVING-2.2: an input shown twice is one input, before and after a reload`, `mathInput.value: the value is the last entry; an empty entry is a blank`, `mathInput.value: what is typed and not entered is the immediate value, not the value` | An input and its extend are one input: an edit typed in either shows in both before it is entered, an entry changes both, and an empty entry is a blank. |  |
| 943 | mathInput references with invalid math expressions | open: pending a decision | #3604, `SAVING-2.2: an edit typed in one place of an input shown twice shows in the other before it is entered` | An entry that can't be read (`x~`, `x-y@`) makes the value a blank while the box keeps it: the cells core's core API refuses it instead. |  |
| 1236 | mathInput references with incomplete math expressions | open: pending a decision | #3490, `mathInput.entry: a part left empty is a blank in its place, with no diagnostic` | `x-` entered is one symbol, `x-`; whether a trailing sign makes one symbol outside a script is #3490. `x-y*` is a blank operand, as the case checks. |  |
| 1509 | downstream from mathInput | tag spec case | `mathInput.value: a bound input writes what is entered, not what is typed` | Bound by `bindValueTo` to a math: what is typed doesn't change the math, what is entered does. |  |
| 1686 | downstream from mathInput, prefill ignored | principle case | `INTERACTION-1.1: a bound input's prefill isn't used` | A bound input's prefill isn't used. |  |
| 1732 | downstream from mathInput, normal downstream rules apply | principle case | `INTERACTION-1.2: a change through a formula lands on the number it reads`, `mathInput.value: a bound input writes what is entered, not what is typed` | Bound to `1+<math>3x</math>`: an entry runs back through the sum into the inner math. |  |
| 1872 | downstream from mathInput via child | tag spec case | `mathInput.value: a bound input writes what is entered, not what is typed` | The same as the test at line 1509, bound by a reference as the content. |  |
| 2049 | downstream from mathInput via child, prefill ignored | principle case | `INTERACTION-1.1: a bound input's prefill isn't used` | The same as the test at line 1686, bound by the content. |  |
| 2095 | combination children including string | tag spec case | `mathInput.child-formula: an entry is written back through a formula` | Content `2$m+1` is a formula the input is bound to, and an entry runs back through it. |  |
| 2153 | child overrides bindValueTo | tag spec case | `mathInput.child-formula: content of text alone comes before bindValueTo` | Content `y` comes before `bindValueTo`, which is neither shown nor written. |  |
| 2211 | downstream from mathInput via child, normal downstream rules apply | principle case | `INTERACTION-1.2: a change through a formula lands on the number it reads`, `mathInput.value: a bound input writes what is entered, not what is typed` | The same as the test at line 1732, bound by the content. |  |
| 2351 | values revert if bind to value that is not updatable | principle case | `INTERACTION-2.2: a square doesn't run backward: a warning, and typing snaps back` | Bound to a product of two maths, which doesn't run backward: an entry snaps back. |  |
| 2566 | values revert if bind to fixed value | principle case | `INTERACTION-1.1: a binding to a fixed value is a warning, and typing snaps back` | Bound to a fixed math: an entry snaps back, in the input and its extend. | INHERITANCE-1.1 |
| 2782 | mathInput based on value of mathInput | tag spec case | `mathInput.value: an input bound to another's value or immediate value`, `INTERACTION-1.2: a change through a chain of inputs lands on the first` | An input bound to another's value takes what is entered there, and writes what is entered in it back. |  |
| 2970 | mathInput based on immediate value of mathInput | tag spec case | `mathInput.value: an input bound to another's value or immediate value` | An input bound to another's `immediateValue` follows its typing, and an entry in it is written back. |  |
| 3158 | accurately reduce vector length | tag spec case | `mathInput.value: a math read from the value follows a tuple of another size` | A tuple of three entered, then one of two: a math read from the value has two entries. |  |
| 3206 | function symbols | tag spec case | `mathInput.reading-settings: f and g are functions unless functionSymbols says which letters are` | `f` and `g` are functions by default; `functionSymbols="h q"` makes `h` and `q` the functions. |  |
| 3349 | mathInput text and references use number-display formatting; rawRendererValue preserves typed text | open: pending a decision | #3605, `mathInput.display: an input's display settings pass to its value, which keeps every digit` | The box keeps `0.0000000007` as typed after the entry, while `text` and references use the display settings: what the box shows after an entry is #3605. |  |
| 3437 | display digits | open: pending a decision | #3605, `mathInput.display: an input's display settings pass to its value, which keeps every digit`, `mathInput.box: when the value changes from elsewhere, the box shows it` | `displayDigits` on an input rounds its box after an entry (`\sin(345.15x)`) and passes to its value and immediate value; what the box shows after an entry is #3605. | internal |
| 4245 | display decimals | open: pending a decision | #3605, `mathInput.display: an input's display settings pass to its value, which keeps every digit` | The same as the test at line 3437, with `displayDecimals`. | internal |
| 4776 | display small as zero | open: pending a decision | #3605, `mathInput.display: an input's display settings pass to its value, which keeps every digit` | `displaySmallAsZero` on an input shows a tiny number as 0 in its box and its value; the box after an entry is #3605. | internal |
| 5484 | propagate larger default display digits | open: pending a decision | #3605 | A math input's default of 10 significant digits, passed to its value: the default is #3605. |  |
| 5566 | propagate false default display small as zero | open: pending a decision | #3605 | A math input's default `displaySmallAsZero`, off, passed to its value: the default is #3605. |  |
| 5649 | display digits, change from downstream | open: pending a decision | #3605, `mathInput.display: an input's display settings pass to its value, which keeps every digit`, `INTERACTION-1.2: a point written from inputs moves them when dragged, and they move it` | A drag of a point written from inputs writes full precision, and the box is rounded by the input's `displayDigits`; the rounding of the box is #3605. | internal |
| 5791 | display decimals, change from downstream | open: pending a decision | #3605, `mathInput.display: an input's display settings pass to its value, which keeps every digit` | The same as the test at line 5649, with `displayDecimals`. | internal |
| 5934 | substitute unicode | tag spec case | `mathInput.entry: unicode symbols are read as the symbols they are` | Unicode letters, minus, products, union, intersection, infinity, micro sign and prime typed are read as their symbols. |  |
| 6511 | exponent with numbers | tag spec case | `mathInput.entry: a script without braces takes one character, with braces the group` | A superscript without braces takes one character, with braces the group. |  |
| 6690 | subscript with numbers | tag spec case | `mathInput.entry: a script without braces takes one character, with braces the group` | The same for a subscript. |  |
| 6866 | rawValue is updated | tag spec case | `mathInput.box: when the value changes from elsewhere, the box shows it` | Bound to a point's coordinate constrained to a grid: an entry, and a drag, show the adjusted value in the box. |  |
| 7008 | chain update off mathInput | tag spec case | `mathInput.value: an action triggered with the input runs on an entry, not on a keystroke` | An `<updateValue triggerWith="$mi">` runs once per entry, not on a keystroke. |  |
| 7130 | split symbols in mathInput | tag spec case | `mathInput.reading-settings: words split unless splitSymbols is false` | `xy` is split unless `splitSymbols="false"`; `xy0` is one symbol. |  |
| 7236 | normalize begin/end ldots in mathInput | tag spec case | `mathInput.list: an ellipsis at either end is an item` | In a list input, `...` or `\ldots` at either end, with or without a comma, is an item. |  |
| 7395 | mathInput eliminates multicharacter symbols | tag spec case | `mathInput.reading-settings: words split unless splitSymbols is false` | A word with a digit (`xu9j`) is one symbol, and with `splitSymbols="false"` every word is; written back to the maths bound. |  |
| 7471 | mathInput prefills 1 | tag spec case | `mathInput.prefill: prefill is read with the input's settings, as text unless format is latex` | Each way of prefilling a union: a reference to a math, text, LaTeX with `format`, `prefillLatex`. |  |
| 7559 | mathInput prefills 2 | tag spec case | `mathInput.prefill: a prefill reference keeps its math's reading; text is read with the input's`, `mathInput.reading-settings: words split unless splitSymbols is false` | A prefill from a math keeps its splitting; one written as text is read with the input's `splitSymbols`, and so is an entry. |  |
| 7765 | mathInput prefills 3 | tag spec case | `mathInput.prefill: a prefill reference keeps its math's reading; text is read with the input's` | The same for `functionSymbols`. |  |
| 8170 | prefillFromLatex | tag spec case | `mathInput.prefill: prefillLatex is shown as written and read as an entry` | A `prefillLatex` is shown as written; one that can't be read (`\hat`, `\bad`) is a blank. |  |
| 8379 | convert and/or into logicals | tag spec case | `mathInput.entry: and and or written apart are logical operators` | `and` and `or` written apart are the logical operators, and letters inside a word. |  |
| 8464 | union from U | open: unstated, checkable now | `mathInput.union-from-u: a U standing apart is a union with unionFromU` | `unionFromU` following a boolean input: whether an input's reading settings may follow a reference is unstated (a math's are literal, #3482). The rest is the case's. |  |
| 8558 | mathInput can merge coordinates | principle case | `INTERACTION-1.2: a coordinate changed through a point lands on its entry of the tuple it is written from` | A coordinate changed through a point lands on its entry of the input's tuple. |  |
| 8607 | mathInput can merge coordinates, immediateValue | principle case | `INTERACTION-1.2: a coordinate changed through a point lands on its entry of the tuple it is written from` | The same, through the input's `immediateValue`. |  |
| 8656 | change prefill | tag spec case | `mathInput.prefill: a prefill that changes changes the value until the reader enters one` | A prefill bound to another input changes the value until the reader enters one. |  |
| 8779 | mathInput with number child | open: pending a decision | #3202, `mathInput.bound-number: bound to a number, an entry is evaluated`, `mathInput.bound-number: a number written as the content is what the input is bound to` | A number as the content: an entry is evaluated (`\pi`, `2/3`); `x` makes the number `NaN`, which a number refusing it would not (#3202). | internal |
| 9066 | mathInput with number child, do not hide NaN | open: pending a decision | #3202, `mathInput.hide-nan: NaN shows an empty box unless hideNaN is false` | The same as the test at line 8779, with `hideNaN="false"`. | internal |
| 9360 | mathInput with number child, value on NaN | open: pending a decision | #3202, `mathInput.bound-number: bound to a number, an entry is evaluated` | The same, with `valueOnNaN="0"`: `x` entered is 0. | internal |
| 9654 | mathInput with number child, force positive integer | open: pending a decision | #3202, `mathInput.bound-number: bound to a number, an entry is evaluated` | Content `<clampNumber>` of an `<integer>`: `\pi` is 3, `2/3` is 1; `x` makes it `NaN` (#3202). |  |
| 9923 | copy raw renderer value, handle incomplete math | tag spec case | `mathInput.entry: a part left empty is a blank in its place, with no diagnostic` | A part left empty (`a^{ }`, `a^{bc+}`, `a^{bc+d}-`) is a blank in its place, and the box keeps what was typed. |  |
| 10098 | copy raw renderer value, handle invalid math | open: pending a decision | #3604 | An entry that can't be read (`a@`) makes the value a blank, while the box keeps it. |  |
| 10223 | parse scientific notation | tag spec case | `mathInput.reading-settings: E is a letter unless parseScientificNotation` | `E` is a letter unless `parseScientificNotation`, in a prefill and in an entry. |  |
| 10307 | remove strings applied to prefillLatex | tag spec case | `mathInput.remove-strings: removeStrings applies to a prefillLatex, which is shown as written` | `removeStrings` applies to a `prefillLatex`, which the box shows as written. |  |
| 10343 | remove strings applied to prefillLatex, in an answer and after echo | tag spec case | `mathInput.changed: a prefill earns credit as entered, and entering it again isn't a change` | A `prefillLatex` with its strings removed earns credit untouched, and entering it again isn't a change. |  |
| 10389 | remove strings removes unescaped $ and % from typed latex | tag spec case | `mathInput.remove-strings: removeStrings takes text out before the entry is read` | `$` and `%` are taken out whether written as is or escaped. |  |
| 10430 | remove strings | tag spec case | `mathInput.remove-strings: removeStrings takes text out before the entry is read` | Strings of one or more characters taken out; without them `$` and `%` are units, and a comma left in is a list a plain input refuses. |  |
| 10577 | mathInput updates not messed up with invalid child logic containing a composite | open: another spec | `<ol>` | A math input in an `<ol>` whose other children aren't list items still takes an entry: what an `<ol>` does with other children is its own. |  |
| 10610 | valueChanged | tag spec case | `mathInput.changed: valueChanged and immediateValueChanged follow the reader` | `valueChanged` and `immediateValueChanged` follow what the reader does, not what an input is bound to; an entry written through a binding changes both inputs. |  |
| 10983 | math input with label | open: another spec | `<label>` | A label's text, with a math in it typeset: what a label holds is its own. |  |
| 11001 | bound to fixed math | principle case | `INTERACTION-1.1: a binding to a fixed value is a warning, and typing snaps back` | Bound to a fixed math, by content and by `bindValueTo`: an entry, even an empty one, snaps back. |  |
| 11492 | mathInputs specifying point | principle case | `INTERACTION-1.2: a point written from inputs moves them when dragged, and they move it` | A point written from two inputs follows an entry, and a drag writes the inputs. | INTERACTION-1.2 |
| 11608 | mathInput specifying point -- non-invertible x | principle case | `INTERACTION-2.2: a drag of a point written from inputs moves only the coordinates that run backward` | A coordinate `$x^2` doesn't run backward: a drag moves only the other. | INTERACTION-1.3, INTERACTION-2.2 |
| 11700 | mathInput specifying point -- product | principle case | `INTERACTION-2.2: a drag of a point written from inputs moves only the coordinates that run backward` | A coordinate `$a$b`, a product of two inputs, doesn't run backward. |  |
| 11784 | a fixed point follows the mathInputs it reads, but a drag does not change them | principle case | `INTERACTION-1.5: a fixed value still follows what defines it`, `INTERACTION-1.5: a fixed point can't be dragged` | A fixed point follows the inputs it reads, and isn't dragged. |  |
| 11840 | mathInput specifying point -- product, make invertible | principle case | `INTERACTION-1.3: a fixed value counts as a constant` | A product with one factor fixed runs backward through the other. |  |
| 11924 | vector and matrix components | open: pending a decision | #3604, `mathInput.entry: an entry is read as LaTeX` | The value's properties (`numDimensions`, `x`, `vector`, `matrix`, `list`; math.entries) as entries change; `p,q` entered in a plain input is a blank (#3604). It reads `x1` to `x4`, which aren't properties. | internal |
| 12384 | accessibility diagnostics if no short description or label | open: needs a format feature | `accessibility diagnostics` | A math input with no short description or label is an accessibility diagnostic, which a case leaves out. |  |
| 12419 | with description | JavaScript internals |  | It reads only `childIndicesToRender` and `activeChildren`. | internal |
| 12449 | remove repeated superscripts and subscripts | tag spec case | `mathInput.prefill: prefillLatex is shown as written and read as an entry` | A `prefillLatex` of `x^{^{2}}` is shown as written and read as `x^2`. |  |
| 12500 | focused state variable | open: needs a format feature | `a step that focuses an input` | `focused` reports a focus and a blur. |  |
| 12550 | invalid additionalFunctionNames entries emit a warning positioned on that attribute | tag spec case | `mathInput.function-names: an entry that isn't a function name is a warning at its attribute` | An entry of `additionalFunctionNames` that isn't a name is a warning at the attribute, naming it. | internal |
| 12592 | invalid resetFunctionNames entries emit a warning positioned on that attribute | tag spec case | `mathInput.function-names: an entry that isn't a function name is a warning at its attribute` | The same for `resetFunctionNames`. |  |
| 12610 | only `resetFunctionNames` warns when both it and `additionalFunctionNames` carry invalid entries — `additional` is inactive | tag spec case | `mathInput.function-names: an entry that isn't a function name is a warning at its attribute` | With `resetFunctionNames`, `additionalFunctionNames` is unused and gives no warning. |  |
| 12630 | emits no warning diagnostic when all authored function names are valid | tag spec case | `mathInput.function-names: an entry that isn't a function name is a warning at its attribute` | Valid names give no warning. |  |
| 12638 | a copy of a mathInput at a fixed location takes typing with no refused write | principle case | `INHERITANCE-1.2: an input with fixLocation, and an extend of it, still take what is typed` | An input with `fixLocation`, through an extend, still takes an entry. |  |
