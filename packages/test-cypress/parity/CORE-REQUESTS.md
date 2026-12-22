# Cells-core requests from the viewer streams

This is the canonical list of what the prototype viewer needs from the cells core: one
row per gap, ranked by what students would see. It travels on `claude/cells-exit`, and
stream L (the parity harness) keeps it current. The detail of each row is in its
#4042 comment.

**For the core side:** fill in **status** and **core ack** in a commit on this file:
"received", "fixing", "fixed in &lt;sha&gt;" or "won't, because …". Stream L marks a
row fixed when a lock or course rerun shows it gone, and adds rows as they're posted.

**How it is ranked.** Exit criterion 4 (state round-trip) comes first. Then rows are
ordered by the number of the maintainer's 64 course documents that show the gap, then
by the public sample, then by prototype known failures.

**Counts**, as of the 14:35 build (d8f3ff25a):

- **course:** documents of the 64 where the cells core refuses that construct, or
  where, with error boxes masked, the renderers the gap feeds still differ. No course
  content appears here; every repro is written fresh.
- **sample:** documents of the 176 in the 14:35 public sample (60 per source) showing
  it.
- **known:** prototype known failures that wait on it, where a stream counted them.
- "—" means not counted yet, not zero.

| rank | gap | minimal repro | impact (course / sample / known) | criterion | #4042 | issue | status | core ack |
|---|---|---|---|---|---|---|---|---|
| 1 | A matrix input's credit is lost through a save and a reload: `"[[1, 2]]"` reloads as the list `"[1, 2]"` | `<matrixInput name="m" numRows="1" numColumns="2"/><answer>$m = <matrix><row><cell>1</cell><cell>2</cell></row></matrix></answer>`; type 1, 2, submit, save, reload | — / — / 1 (A's round-trip `it.fails`) | 4 | [7950717344](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7950717344) | #2996 | | |
| 2 | A section with nothing to score has creditAchievedForProgress 1, so its heading is drawn green, not gray. **User-decided: follow the JS core (0, gray)** | `<section collapsible><title>T</title><p>Text</p></section>` (or `boxed`); a plain section has no heading color | 33 / — / — | — | [7958948215](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7958948215), [7950974647](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7950974647) | #3960 | | |
| 3 | A bare reference to a component with no default prop can't supply a value: a repeat inside a list or sum, an author-named component, a chart axis label | `<numberList><repeat for="1 2 3" valueName="v">$v</repeat></numberList>` | 13 / 1 / — | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 5 | — | | |
| 4 | `<label>` refuses `forObject`, `anchor`, `hide`, `positionFromAnchor`; a graph label has no anchor or draggable, so it isn't drawn; no `hide` prop for `<updateValue target="$label1.hide">` | `<graph><point name="A">(1,2)</point><label anchor="$A" positionFromAnchor="right">A</label></graph>` | 9 / 3 / 1 | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 4, [7950565426](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7950565426), [7956568962](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7956568962) | #3348 | | |
| 5 | `<image>` refuses its attribution attributes (`authorName`, `authorUrl`, `imageName`, `originalUrl`, `licenseCodes`, `licenseVersion`): declared as echo props but missing from `attributes {}`. Y2's 53dbdab7 covers the view side; `licenseNames` ("Custom License") is still absent, and `licenseCodes` takes one code | `<image source="./x.png" imageName="A" authorName="B" authorUrl="https://example.com/b" licenseCodes="CC-BY-SA GFDL"/>` | 8 / 3 / — | — | [7958660927](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7958660927), [7954561077](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7954561077) | #2920 | | |
| 6 | An input in a `<cell>` that also holds whitespace is refused | `<tabular><row><cell>`↵`<mathInput/>`↵`</cell></row></tabular>` | 8 / — / — | — | [7943315585](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7943315585) | — | | |
| 7 | `width` on `<slider>` is refused | `<slider width="300px"/>` | 8 / — / — | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 11 | — | | |
| 8 | An index form in a reference is refused | `<sequence name="s" from="1" to="5"/><number name="i">1</number><number name="j">1</number><p>$s[$i+$j]</p>` | 7 / — / — | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 12 | — | | |
| 9 | A prop read on a group or collection (`.x`, `.cells`, `.mean`, `.list`, …) | `<group name="Ps"><point>(1,2)</point><point>(3,4)</point></group><p>$Ps.x</p>` | 6 / — / — | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 9 | — | | |
| 10 | No prop `styleDescription` / `fillStyleDescription` | `<graph><point name="P">(1,2)</point></graph><p>$P.styleDescription</p>` | 6 / — / — | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 13 | — | | |
| 11 | A math that doesn't parse in the cells core: chained inequalities, `%` in a `<when>` | `<number name="a">2</number><boolean>-1 <= $a <= 4</boolean>` | 6 / — / — | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 6 | — | | |
| 12 | `<point>` arguments given more cells than it takes | not yet isolated | 6 / — / — | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 16 | — | | |
| 13 | A `<sequence>` inside a copied container can't be copied | not yet isolated | 5 / — / — | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 15 | — | | |
| 14 | `<conditionalContent>` inside math | `<boolean name="b">true</boolean><math><conditionalContent><case condition="$b">x</case><else>y</else></conditionalContent></math>` | 5 / — / — | — | [7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063) row 14 | — | | |
| 15 | `hide` refused on `<row>`, `<tabular>`, `<number>`, `<image>`, `<choice>`, `<ref>`, and as an expression | `<tabular><repeat for="1 2 3" valueName="v"><row hide="$v=2"><cell>$v</cell></row></repeat></tabular>` | 3 / 3 / — | — | [7952110745](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7952110745) | — | | |
| 16 | Inline values the core computes differently: an empty input's stand-in text, `$total[4]` a number not a math, `h(x)` shown as `h x`, a product not simplified as JS does, a list's missing values | `tally` at `principles/types.md:551`; the others not yet isolated | — / 21 number, 15 text, 11 math / — | — | [7948228708](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7948228708), [7950039536](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7950039536) | #3960 | | |
| 17 | `styleNumber` (and `layer`) written as a reference or expression is read only as written | `<graph><number name="k">3</number><regularPolygon numSides="5" styleNumber="$k" filled/></graph>` | — / — / — | — | [7947895413](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947895413), [7956568962](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7956568962) | #2921 | | |
| 18 | Matching's `responseOrder` isn't `rendered`, so a student's match does nothing in a rendering document; no `setMatchWith`; no `itemFeedback` | a `<matching>` with two premises; `setMatch {1,1}` gives matchState `[0,0]` | — / — / — | 4 | [7946791727](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7946791727), [7945146641](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7945146641) | #3349 | | |
| 19 | `<ref>`'s `linkText` isn't `rendered`: a ref with no text draws an empty link, and a `createButton` ref an empty button | `<section name="s"><title>x</title><p>x</p></section><p><ref to="$s"/></p>` | — / — / — | — | [7951414757](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7951414757) | #3350 | | |
| 20 | matrixInput's `<label>`, `<shortDescription>` and `<description>` are dropped at build time, and its `labelPosition` never reaches a rendering document | `<matrixInput name="m" labelPosition="end"><label>L</label></matrixInput>` | — / — / 3 | — | [7950947360](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7950947360), [7958305614](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7958305614) | #2996 | | |
| 21 | `<legend>` refuses `boxed`, `position`, `displayClosedSwatches`, and `<label forObject>` inside it | `<graph><point>(1,2)</point><legend boxed position="upperleft"><label>A</label></legend></graph>` | — / 2 / 19 | — | [7956568962](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7956568962) | #2921 | | |
| 22 | `maskLabel` on graphical objects and `<label>`; `anchor` on a stand-alone graph `<label>`; `alwaysVisible` on `<bezierControls>` | `<graph><point maskLabel>(1,2)<label>A</label></point></graph>` | — / 1 / 5 | — | [7956568962](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7956568962) | #2921 | | |
| 23 | A choiceInput's `choiceTexts` arrives as its first item only: "yes" where JS draws "yes, no" | `<choiceInput name="ci"><choice>yes</choice><choice>no</choice></choiceInput><p>$ci.choiceTexts</p>` | — / 1 / — | — | [7954642949](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7954642949), [7946692496](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7946692496) | #3960 | | |
| 24 | `<image source="$ti">`: `source` can't be written with a reference | `<textInput name="ti" prefill="a.png"/><image source="$ti"/>` | — / 3 / — | — | [7954642949](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7954642949) | #2920 | | |
| 25 | An answer fed by a repeat over a collect inside `<setup>` isn't drawn at all | not yet isolated (`docs/guides/advanced-mathematical-questions.mdx:112`) | — / 1 / — | — | [7954642949](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7954642949) | #2991 | | |
| 26 | A slider of items ignores them: a 0–10 number slider with value 0 | `<slider name="s"><number>1</number><number>2</number></slider><p>$s</p>` | — / — / 2 | — | [7954561077](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7954561077) | #3348 | | |
| 27 | A rectangle's `vertices` reads as one number | `<rectangle name="rect" vertices="(-3,-4) (5,6)"/><p>$rect.vertices</p>` | — / 1 / — | — | [7955583223](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7955583223) | #3345 | | |
| 28 | `extend` of an input's own label child is refused as "too deep" | `<textInput name="A"><label>a</label></textInput><label name="labelA" extend="$A.label"/>` | — / 1 / 1 | — | [7956584808](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7956584808) | #3344 | | |
| 29 | A function curve is sampled at 200 even points over [xmin, xmax], where DoenetViewer drew JSXGraph's adaptive functiongraph over a 10% wider range | `<graph><function>1/x</function></graph>` | — / — / — | — | [7948335298](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7948335298) | #3345 | | |
| 30 | A circle's radius field in the graph controls does nothing (`circle.radius` not interactive) | `<graph><circle center="(0,0)" radius="2"/></graph>`; set the radius in the controls | — / — / — | — | [7950551214](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7950551214) | #3345 | | |
| 31 | `<spreadsheet>` can't be edited (no actions; a cell's `text` isn't writable) | `<spreadsheet><cell>1</cell></spreadsheet>`; type into the cell | — / — / — | — | [7947866672](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947866672) | #2923 | | |
| 32 | Two prototype load failures in the core: the worker's `returnDast` throws | `<conditionalContent name="c"><case condition="true"><group name="x"><list>1 2</list></group></case></conditionalContent><list extend="$c.x"/>` | — / — / — | 5 | [7952547201](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7952547201) | — | | |
| 33 | A `<math>` that extends itself trips a `debug_assert` | `<p><math name="m" extend="$m"/></p>` | — / — / — | 5 | [7941025751](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7941025751) | — | | |
| 34 | Diagnostics: no accessibility diagnostic for an answer input without a label; an extra warning on `<math>x+</math>` (intended?) | `<answer>x</answer>`; `<math>x+</math>` | — / — / — | — | [7953310626](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7953310626) | — | | |
| 35 | A point placed at a line's intercept gets `cells-request-reaches-its-source-twice` warnings: dragging it is refused ("a request on '<point>.x' is refused: the value it would write, 'line1.x1', reaches it along…"). It keeps `docs/reference/line.mdx:445` (expectation at :461) red in docs-examples on 3751783a, and isn't recorded anywhere | the docs example `docs/reference/line.mdx:445` (its points carry `styleNumber="2"` and `"3"`), via `npx vitest run src/test/docsExamples/reference2.test.ts -t 'line.mdx:445'` in doenetml-worker-javascript; a shorter form such as `<graph><line name="line1" through="(0,2) (2,0)"/><point>($line1.xIntercept,0)</point><point>(0,$line1.yIntercept)</point></graph>` is unchecked | — / — / 1 (docs example) | — | (sent by S to this list) | #2999 | | |
| 36 | mathInput has no `showPreview` attribute or prop (JS: default false, inherited from a parent's written boolean; `answer.rs` has only `showPreview: echo("false")`) | `<mathInput name="mi" showPreview/>` → true; `<answer showPreview><mathInput/></answer>` → true on the input | — / — / 10 (mathInputUiTag 9, a11yBasicTests 1) | — | [7940827118](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7940827118) | #2928 | | |
| 37 | mathInput computes no `errorMessageRawRenderer` (why the typed LaTeX doesn't parse, or null; JS `MathInput.js:1232`) | `<mathInput name="mi"/>`; type `x+` → a message; type `x+1` → null | — / — / (part of the 10 above) | — | (from H via Z2, for this list) | #2928 | | |
| 38 | mathInput computes no resulting `functionNames` list (defaults plus `additionalFunctionNames`, minus `removedFunctionNames`, or reset); the core reads those only to warn (`function_names()`, math_input.rs:327) | `<mathInput name="mi" additionalFunctionNames="g" removedFunctionNames="f"/>`; type `g(x)` | — / — / 2 (mathInputUiTag) | — | (from H via Z2, for this list) | #2996 | | |
| 39 | While a mathInput is typed into (before Enter), a copy of its `immediateValue` doesn't follow: the keystroke reaches the core (its own `immediateValueLatex` follows, and an answer's button returns to Check Work), but the copy's dependency isn't updated | `<p><mathInput name="n"/></p><p name="iv"><math extend="$n.immediateValue"/></p><p name="iv2">$n.immediateValue</p>`; type "1": DoenetViewer shows 1 and 1, the prototype ＿ and ＿; after Enter, both 1 | — / — / — | — | (from H, for this list) | #3348 | | |
| 40 | A copy of a `<text>` named in `triggerWhenObjectsClicked` is sent `clickTarget: false` (a copy of a number gets true) | `<setup><text name="t">copied</text></setup><span>$t</span><updateValue triggerWhenObjectsClicked="$t"/>` | — / — / 1 (clickTargetTag "number, label, image, and a reference to a text") | — | (from W, for this list) | #3960 | | |
| 41 | `justSubmitted` doesn't clear when an answer's response comes from external mathInputs whose immediate value changes (typing without Enter) | `<mathInput name="a"/><mathInput name="b"/><answer><award><when>$a+$b=2</when></award><considerAsResponses>$a $b</considerAsResponses></answer>`; submit, then type in a without Enter | — / — / 3 (answer.cy.js: two answer blanks, external inputs, immediate value) | — | (from W, for this list) | #2991 | | |
| 42 | choiceInput has no `focused` prop, and `selectedValues` prints "" where JS prints "＿" and the other way round | `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p>$ci.focused</p><p>$ci.selectedValues</p>` | — / — / 5 (choiceinput) | — | (from W, for this list) | #3960 | | |

## Fixed

Gone from the course set or the lock on the 14:35 build:

- `inline` on `<answer>`
- `xmlns` on `<document>`
- `forAnswer` on `<choiceInput>`
- `minWidth` on `<mathInput>`

Together these were the top rows of
[7947769063](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-7947769063).
Their course refusals are 0, and the answer, choice and choiceInput rows fell from
36, 32 and 33 documents to 8, 0 and 0.
