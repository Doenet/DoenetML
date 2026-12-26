# @doenet/doenetml

## 0.8.0

### Minor Changes

- 904279a: Replace the JavaScript `math-expressions` library with the Rust core compiled to WASM.

    Everything DoenetML does with mathematics — parsing what a student types, deciding whether an
    answer is equivalent to the expected one, simplifying, differentiating, rendering a `<math>` — now
    runs through the Rust engine reached by its `math-expressions-js-compat` drop-in, rather than
    through the legacy JavaScript library. The API is unchanged, so authored documents need no edits,
    but the engine is a different implementation and some results differ:

    - **Text rendering of containers is no longer padded.** A point that read `( 0, 0 )` now reads
      `(0, 0)`; the same for intervals, vectors and matrices. LaTeX is unchanged except that a
      compound `\frac` operand no longer carries interior spaces (`\frac{\partial f}{\partial x}`
      rather than `\frac{ \partial f }{ \partial x }`), which renders identically.
    - **Simplification is stronger.** Identities the old engine could not reach, such as
      `exp(ln x) → x`, `cos(pi/3) → 1/2` and `log_2(2^3) → 3`, now fold. Because equality testing
      evaluates exact constants, expressions the old engine called different can now compare equal,
      which can change whether a student's answer is marked correct.
    - **Inverse trigonometric notation parses correctly.** `sin^(-1)(1)` is read as the inverse
      function; the old engine read it as `(1/sin)(1)`.
    - **A value that is not a number now reads as `NaN` rather than as zero.** An expression with no
      numeric value — a free variable, a blank, a matrix — reports `NaN` from every path, uniformly,
      and `NaN` propagates through arithmetic and falsifies every comparison. Where a numeric state
      variable used to take it — `<numberList>` over a
      symbolic child, `<clampNumber>` of a free variable, a `<curve>` whose `parMin` does not evaluate,
      a `<line>` through an undefined point, a `<rectangle>` or `<regularPolygon>` on symbolic
      vertices, a `<circle>` with a symbolic radius, a `<curve>` whose `<bezierControls>` are symbolic,
      a `<function>` with a symbolic domain endpoint, a `<polygon>` or `<polyline>` with a symbolic
      vertex, a `<vector>` with a symbolic head or tail, a `<ray>` with a symbolic endpoint, an
      `<angle>` through a symbolic point, a `<math>` or `<cell>` whose content is not a number — the
      result is `NaN`, so an undefined point is
      not drawn at the origin, a
      rectangle on symbolic corners does not report a width of exactly zero, a polygon on symbolic
      corners does not report a centroid pulled towards the origin, and an unclampable value
      does not report as the lower bound. `±Infinity` is still a value and still clamps. A shape in a
      `<stickyGroup>` with such a vertex can still be dragged: the constraint machinery reduces the
      vertex to `NaN` rather than dropping the whole drag.
    - **Odd roots of negative numbers now grade consistently, in every spelling.** `\sqrt[3]{-2}`,
      `-\sqrt[3]{2}`, `(-2)^{1/3}` and the decimal `-1.2599…` are all read as the same number — the
      real cube root of −2. The old engine's grading was non-transitive here: it accepted
      `(-2)^{1/3}` for `\sqrt[3]{-2}` but rejected `-\sqrt[3]{2}` and the decimal for `\sqrt[3]{-2}`,
      because its simplifier read a cube root on the real branch while its numeric evaluator read it
      as the principal complex value. Everything the old engine accepted is still accepted, and the
      spellings it wrongly rejected now earn credit. Even roots are unchanged (`\sqrt{-4}` is still
      the imaginary `2i`), as is a fractional power whose denominator is even — `(-8)^{0.3333}` is
      `3333/10000`, not a cube root. A related plotting change: `<function>cbrt(x)</function>` and
      `<function>nthroot(x,3)</function>` now draw for negative inputs instead of stopping at the
      origin. Writing the same function as `x^(1/3)` still leaves that gap — the evaluator behind
      plotting takes the principal complex branch for a fractional power, as it did before, so a
      `<function>` and an `<answer>` can disagree about `x^(1/3)` at a negative input.
    - **A `<function>` no longer reports an extremum beside a pole, and its extrema are exact where
      the engine can be exact.** Where a function's derivative is a rational function, the engine now
      gives every one of its roots exactly, so the reported locations no longer carry the round-off
      left by refining a bracket — and, because that list is _complete_, a place where the derivative
      flips sign without being on it can be recognized as a pole and left alone. That removes a
      long-standing spurious extremum: `(x+8)(x-8)/((x-2)(x+4)(x-5)^2)` reported a minimum at
      `4.999999948`, beside its double pole at `x = 5` (issue #940), and now reports only its four
      real extrema. Moving the pole off the sampling grid — `(x-5.1)^2` — used to bring the spurious
      minimum back; it no longer does, and neither does putting a genuine extremum and a pole in the
      same sampling cell (`(x-5)^2/(x-5.1)^2` reported a maximum of 3e10 beside its pole and now
      reports only the minimum at `5`). Functions whose derivative is not rational (anything with a
      `sin`, a `log`, an absolute value) are unchanged, and still search numerically.
    - **`<round>` rounds exact fractions.** `<round numDecimals="3">1/3</round>` answers `0.333`; it
      had stopped rounding anything the engine holds exactly. The trade-off is that a decimal literal
      with more than about seventeen significant digits now goes through a double on the way in, so its
      last digits can move.
    - **`<line>`'s coefficients follow the equation as written.** `coeffVar1`, `coeffVar2` and `coeff0`
      are now the coefficients of _left-hand side minus right-hand side_ for every spelling; they
      previously came out negated for whichever spellings the simplifier did not reorder. A line's
      direction is also canonicalized, so `5x-2y=3` and `2y-5x=-3` now point the same way and
      `<angle betweenLines>` draws the same ray for both.
    - **A `<video>` that changes source resets its playback state.** `time` and `segmentsWatched`
      describe one particular video, so a new source starts from zero instead of inheriting the old
      video's position and having the player seek into the middle of a video nobody has watched.

    **If you install `@doenet/doenetml` rather than building this repository, you now need one more
    package.** The engine used to be bundled invisibly inside the library; it is now a peer dependency,
    so that an application embedding several `@doenet/*` libraries resolves one copy of it rather than
    one per library:

    ```
    npm install math-expressions@^3.0.0-alpha.1
    ```

    That is the whole of it — no code, and no initialization step. `@doenet/doenetml` brings the engine
    up itself and waits for it before rendering, and your bundler emits the WASM binary as an ordinary
    asset beside your other chunks (Vite and webpack 5 both recognize the pattern the engine's loader
    uses). The one thing to know is that the binary is fetched rather than inlined on this path, so a
    host that cannot make a same-origin request for it — a `srcdoc` or blob-URL document, for instance
    — should use `@doenet/standalone` instead, which carries everything in one file.

    In `@doenet/standalone`, and in anything built from this repository, the engine's WASM is inlined
    into the bundle rather than fetched, so no extra network request is made, but the bundle carries
    it: the engine is 2.38 MiB uncompressed and 777 kB gzipped, against roughly 1 MiB (about 290 kB
    gzipped) for the JavaScript library it replaces.

    Building DoenetML from source needs no toolchain it did not need before. The engine arrives
    prebuilt in the `math-expressions` package, so nothing here compiles it: `npm run build` still
    reaches `wasm-pack` for `packages/doenetml-worker-rust`, DoenetML's own core, exactly as it always
    has, and `wasm-pack` brings its own wasm target and bindgen. The bytes the bundle inlines are
    therefore the ones the lockfile pins, so a local build and a CI build now carry an identical
    engine — they did not while it was compiled here from source.

### Patch Changes

- 4031f93: The buttons of `<updateValue>`, `<callAction>` and `<triggerSet>` outside a graph no longer make the line of text they sit in taller. They lost the 12px margin above and below them and are now no taller than an inline check-work button, so a line holding one is about as tall as a plain line of text, rather than more than twice as tall. Their keyboard focus ring is now drawn just outside the button rather than inside it.
- 275665c: An action reaches what its `target` stands for, an input that isn't focused never shows an edit that wasn't entered, and a one-entry `<textList>` holding a space is kept by a `copyWithState`.

    - **An `<updateValue>` or `<animateFromSequence>` whose `target` is a wrapper of one component changes that component.** `target="$g"` of a `<group>` holding one input, `target="$r[1]"` of an iteration holding one `<number>`, and `target="$s"` of a `<select>` picking one option holding one math change it, and so does `$g.value`. Before, they changed nothing, with `doenet-w0044` ("…on a `<group>`"). A wrapper of several components is still only a container, and a bare `<repeat>` target is still `doenet-w0195` (LISTS-2.4).
    - **A name after a repeat or a select reaches every item's component.** `target="$r.mi"` changes `mi` in every iteration, as does `$r.mi.value`, and `$r.value` changes the component of each iteration holding one (LISTS-2.3). Before, they changed nothing, with `doenet-w0044`.
    - **An input that isn't focused never shows an edit that wasn't entered** (SAVING-2.4). Dragging a point in a graph may not take focus from an input, and a condition can read `$mi.immediateValue` as the reader types, so the edit wasn't always entered. Now an input enters its edit when it is made or shown again, unless it is the input the reader is editing:
        - a `<mathInput copyWithState="$mi"/>` that a drag or typing shows, made while `mi` has an edit not entered, shows the edit entered, not value `1` with `4` typed over it;
        - an input in a case a drag hides while the reader edits it enters the edit when shown again;
        - an `extend` of an input, in a case a drag hides while the reader edits it, enters the edit in the input it extends, which stays shown;
        - a reload enters the edit of every input, not only of the last one edited.

        An input made again with an edit that its value has since replaced (through `bindValueTo`) still shows its value.

    - **A `copyWithState` of a `<module>` keeps the carried choices through a one-entry `<textList>` whose entry holds a space**, as `<text>a b</text>`: the nested choice's attribute is held at what the source chose with, with `doenet-w0186`, as for a `<mathList>`. Before, the module attribute written on the copy applied as written.

    Items 1, 2, 4 and 5 of #2598.

- 5c3f15a: Children added with `addChildren` no longer make a reader's saved state grow by a full copy of the added components on every click.

    Each `addChildren` saved the components it added in full, so a `<callAction>` that adds a few components to a graph made the saved state grow by kilobytes on every click, with no bound. A student who clicked often enough could push the saved state past what a host stores, after which it could no longer be restored.

    Now each distinct set of added components is saved once, and each click adds only a small index to the saved state. Values captured when the children were added, such as those of a `copyWithState`, are still restored as they were. Deleting children with `deleteChildren` also drops the saved components no remaining group uses.

    Saved state written by an earlier version still restores. Saved state written by this version is not read correctly by an earlier one: the added children are missing there, and further `addChildren` clicks add nothing.

    Closes #2760.

- cb48b2e: A `<spreadsheet>` and a `<tabular>` take the `addChildren` and `deleteChildren` actions, so a `<callAction>` can add rows or cells to them.
- cfe9682: `aggregateScores="false"` on a container with `sectionWideCheckWork`, which aggregates its answers' scores regardless, is now a warning at the attribute, `doenet-w0272`, in both cores (#4373).
- 85cdeeb: An action that moves a component placed at an `anchor` but gives only some coordinates (only `y`, say) now moves it there and keeps its other coordinates, where it used to leave it in place.
- 8c8c0a1: Typing on an Android phone's own keyboard, such as Gboard or Samsung Keyboard, now reaches a math input. Chrome on Android reports each key of an on-screen keyboard as an unidentified key and says what it typed in a separate input event, and the math input ignored every unidentified key, so letters, digits, symbols and backspace typed on the phone's keyboard did nothing. Samsung Keyboard composes letters as a word, and the math input now shows each composed letter as it is typed and follows the keyboard's backspace within it. A word the keyboard inserts whole, such as a tapped suggestion, is typed too. The keyboard's Enter submits the answer as typed, and a key typed over a selection replaces it. In Firefox for Android, a swiped word is still ignored.
- 9a59808: The input of a copied `<answer>` is labeled by that answer. When an `<answer>` whose `<label>` labels its input (one the answer adds, or its one written input with no label of its own) is copied, extended, or used in a `<module>` copy, the input takes the copy's label: a `<label>` written in the copy now labels the input, where before the input showed the source's label, or none when the source's label was hidden with `hide`. The label is shown with its markup (`<em>`, math) rather than as plain text.
- 936a059: Editor: the help for `<answer>` links to its reference page, `reference/answer`, now that the `<answer>` reference is one page again instead of five.
- c1f245c: Cells core: a reference to an answer in a copy of a section (`$sec2.s1.submittedResponse`) no longer stops the document from loading; it is typed as the answer it was copied from (#3705).
- 2c1785c: An `<answer>`'s responses are typed from the DoenetML when the document loads.

    - **Each response has its input's type, or its component's tag** (an empty text for a component with no value, such as a `<line>`, as it is recorded), decided before anything is entered, and entries may differ: with a `<mathInput>` and a `<textInput>`, `<point extend="$ans.currentResponses[2]"/>` (or `$ans.currentResponse2`) is `doenet-e0065` as soon as the document loads, also in a case not shown yet, where before it was checked only once shown; and `<math extend="$g"/>` of a `<group>` holding `$ans.currentResponses[1]` is that math, where it was `doenet-e0067`. An answer whose responses share one type is that type: `<point extend="$ans"/>` of `<answer type="text">` is `doenet-e0065` at load.
    - **A response a `<conditionalContent>` holds** follows the every-branch rule: a response that is a `<math>` in one case and a `<text>` in another is an error at load, `doenet-e0082`, shown in place of the `<conditionalContent>`. Before, the response changed type with the case shown. When every case holds responses of the same types in the same order, each is typed by its place; when the cases hold different numbers of responses, or there is no `<else>` (then no case may be shown, holding none), the answer's responses are typed only when they all share one type.
    - **`submittedResponses` has the types the DoenetML gives,** and no type is saved with them.
    - **An `extend` of an `<answer>` can't change what it grades:** it shares its source's responses and credit, so an input, an `<award>`, a `<considerAsResponses>` or text written inside it is `doenet-e0084`, and a grading attribute on it (`weight`, `type`, `matchPartial`, `symbolicEquality`, …) is `doenet-e0083`, at load. A `<label>` and appearance attributes (`showCorrectness`, `hide`, …) are allowed. Before, an extend given an input shared its submitted responses with its source. To make an answer that grades differently, use `copy`.

- bec101e: An `<answer>`'s responses are a record, reached by name. **Breaking:** positional responses are retired.

    - **A field is the path from the answer to the response's source**, written after `currentResponses` or `submittedResponses`: `$a.submittedResponses.mi` for `<mathInput name="mi"/>` (or a `$mi` in an award). The path is resolved from the answer as a reference written there would be, so where two inputs share a name the path that reaches one is written (`$a.submittedResponses.sec1.m`), and an input a `<repeat>` makes, when it is one of the answer's responses (through `<considerAsResponses>`), is reached through its iteration (`$a.submittedResponses.r[2].mi`). A field naming nothing, more than one component, a component that isn't one of the answer's responses, or an entry of a response holding one value (`.ci[2]` of a `<choiceInput>` selecting one), or with an index that is no position (`.ci[0]`, `.ci[1.5]`), is the new error `doenet-e0101` at load. An answer made with `extend` or `copy` has the same fields, each reading its own response (`$a2.submittedResponses.mi`).
    - **A component with several values is one response holding a list:** a `<choiceInput selectMultiple>` (`$a.submittedResponses.ci` is the list, `.ci[2]` its second item), a `<mathInput list>`, now a `<list type="math">` rather than a math holding a list, also through `<considerAsResponses>$mi</considerAsResponses>`, and a list marked a response. `numResponses` counts them once.
    - **No index right after the record:** `$a.currentResponses[2]` is an error at load (`doenet-w0188`, now an error there). Name the input and write its name instead.
    - **`submittedResponse` and `currentResponse` (singular) name the one response** of an answer that has one; with several, the singular is the new error `doenet-e0102` at load, suggesting the record and a name. The positional `submittedResponse2`, `currentResponse1`, … are retired with the same error.
    - `<list extend="$a.submittedResponses"/>` gives a list of responses that share one type.
    - **The `submitted` event** keeps its ordered list of responses and adds `responseSources`, the path of each response's source from the answer (`mi`, `sec1.m`, `r[2].mi`), or `null` for one with no name or no source (a property such as `$P.x` read in an award). The editor's responses tab shows it.
    - **A host reading the `submitted` event sees a new shape for a component with several values:** it is one entry of `response` holding the list of its values, with the list type in `componentTypes` and its values joined by commas in `responseText`. A `<choiceInput selectMultiple>` with `p` and `q` selected was `response: ["p", "q"]`, `componentTypes: ["text", "text"]`, and is now `[["p", "q"]]`, `["textList"]`, `responseText: ["p, q"]`; a `<mathInput list>` was one math holding a list (`[["list", "x", "y"]]`, `["math"]`) and is now `[["x", "y"]]`, `["mathList"]`. Single-valued responses are unchanged.
    - A state saved before this change loads: a saved response that a component with several values now gives as a list is read as a list.

    Closes #2721.

- cfe9682: An `<answer>`'s `<shortDescription>` and `<description>` are warned of as its `<label>` is (`doenet-w0209`, in both cores): with several inputs they are used for none, and an input with one of its own keeps its own (#4249). In the cells core the answer's short description and description also name and describe its one written input.
- 5b2c07f: An `<answer>`'s type comes from its input (ANSWERS-1.3), so `type` is needed only when nothing else decides it.

    - **The input written inside the answer decides its type.** `<answer><textInput/>hello there</answer>` now reads "hello there" as a text, and `<answer><booleanInput/>true</answer>` reads `true` as a boolean, so entering the correct response earns credit. Before, plain text in an award was a math unless `type` was written, whatever the input, and these earned no credit, silently.
    - **With no input inside, the awards' typed content decides it, references included.** `<answer>$t</answer>`, with `t` a `<text>`, adds a `<textInput>` (it added a `<mathInput>`), and in `<answer><award><text>hello</text></award><award credit="0.5">hi</award></answer>` the second award's "hi" is a text too. Plain text is a math only when nothing decides the type.
    - **A `type` in another case or with spaces around it is applied as the type it names:** `type="Text"` and `type="text "` are text answers. (A `type` is a tag name matched exactly, TYPES-2.5; the `w0197` for another case comes separately.) Before, it was warned of as an invalid type and the answer read its content as a math. A `type` that names no type is still warned of, and an input written inside still decides.
    - **A `type` that disagrees with the input written inside is an error at load,** a new `doenet-e0092`, at the attribute. The input's type is used. A `type` that agrees is allowed, and `type="videoWatched"` is unchanged.
    - **New warnings at load** for an award's content that can never earn credit:
        - content of another type than the input it is compared with (`<textInput/>` beside `<math>2</math>`), `doenet-w0205`. Only an award's one component is warned of: content of more than one child is wrapped in the answer's type (`<award><text>x</text>y</award>` is a math in a math answer);
        - an award with content and no `<when>` in an answer with more than one input, which is compared with none of them, `doenet-w0206`;
        - an award with content and no `<when>` in an answer whose input is written outside it with `forAnswer`, which is compared with an input the answer adds, `doenet-w0207`.

        An award whose content is one `<when>` (also a `<when>` written directly in the answer, which its sugar wraps in an award, or one inside a composite such as a `<group>`) compares in the `<when>`, so it is not warned of. A reference to a `<when>` (`$w`) is its value, a boolean compared with the input: `<answer>$w</answer>` adds a `<booleanInput>`.

- 4a731cf: Answers, inputs and actions: composites hold awards and matrix rows, one `submitLabel`, an answer's label on its input, and new warnings where something did nothing silently.

    - **An `<award>` inside a composite is the answer's award** (PLACEMENT-1.1, #1874). `<answer><group><award>…</award></group></answer>`, and the same with a `<select>`'s option, a `<repeat>` or a `<conditionalContent>`, used to wrap the composite in a second award, so the authored award never graded (credit 0, with a misleading `doenet-w0107`). Each now grades, one award per award written (two from a `<repeat>` of two), and reads its plain text as the answer's type. A `<setup>` beside an award is no longer wrapped in an award of its own.
    - **A `<matrix>`'s rows and columns can come from a composite** (#1873): rows from a `<repeat>`, a `<group>`, a case or an option are the matrix's rows. Before, the matrix was an empty 1×1 with misleading `doenet-w0107`s. A `<math>` beside such rows is ignored, with `doenet-w0194`, as beside rows written out.
    - **One `submitLabel`** (#349). Its default is "Check Work" when correctness is shown and "Submit Response" when it isn't, and an authored `submitLabel` is used in both cases. `submitLabelNoCorrectness` is retired: it is read as `submitLabel`, with a deprecation warning (`doenet-w0108`), or dropped (`doenet-w0109`) where `submitLabel` is also written. `$a.submitLabelNoCorrectness` no longer exists. This applies to `<answer>` and to the section-wide check-work button.
    - **An `<answer>`'s `<label>` labels its one input when the input is written directly in it** and has no label of its own (ANSWERS-1.7, #1674), as it labels an input the answer adds. Before, the label was shown nowhere and the input's accessible name was generic. Where it can't (more than one input, or an input with a label of its own), a new warning, `doenet-w0209`.
    - **`<orbitalDiagramInput>` and `<subsetOfRealsInput>` take a `<label>`** and `labelIsName` (INHERITANCE-1.9, #1279), shown above the widget, which it names. Before, a `<label>` was an invalid child.
    - **A bare `$choice` in a `<choiceInput>`** (`<choiceInput>$c1 $c2</choiceInput>`) is whether the choice was submitted, so it adds no choice (REFERENCES-1.3, ANSWERS-2.2). It now gives a new warning, `doenet-w0210`, that says so and suggests `<choice copy="$c1"/>`, in place of a `doenet-w0107` about invalid `<boolean>` children (#2097). A `<choiceInput>` no longer selects an index past its choices.
    - **Two references that name nothing are not each other's responses** (VALUES-1.2, #1853): `<award referencesAreResponses="$nope1"><when>$nope2 = 1</when></award>` records no response, also for indices (`$mis[$nope1]` and `$mis[$nope2]`).
    - **A `<callAction>` whose `target` names a property** (`$p.x`, `$p.styleDescription[1]`) names no component and does nothing. It now gives a new warning at load, `doenet-w0211` (#1565), where the property follows a component that is written out and isn't a composite (after a composite, or a component made by `copy` or `extend`, a name may name what it makes or has from its source).
    - **From #2657**, after the answer's type was decided from its input (ANSWERS-1.3):
        - an answer's `type` is trimmed, so `type=" videoWatched "` is a video answer (ANSWERS-1.3);
        - content that is both of another type than the input and a boolean–number mix (`<number>$b</number>` in a `<booleanInput>` answer) gets only `doenet-w0205`, whose advice resolves both (ANSWERS-1.3);
        - `doenet-w0205` for a reference names its value: "`$ti` gives a `text`" (ANSWERS-1.3);
        - `doenet-w0078` (a `type` that names no type) is at the `type` attribute in every answer, a choice answer included (ANSWERS-1.3);
        - an `<award copy>` whose source is outside the answer reads its plain text as the answer's type: `<award name="aw">hello</award><answer><textInput/><award copy="$aw"/></answer>` earns credit for "hello" (it earned 0);
        - an `<answer copy>` with awards of its own uses its source's input, and reads its awards' text as that input's type (it added a second input and earned 0);
        - `doenet-w0205` is given for content of another type inside a composite (`<textInput/><group><math>x</math></group>`);
        - `doenet-w0206` and `doenet-w0207` are no longer given for a reference with an index to a composite holding a `<when>` (`<award>$r[1]</award>`), and are given for a copy of a composite that holds no `<when>`, and for a `<when>` inside a `<p>` in a `<group>`;
        - `doenet-w0207` no longer names an input the answer doesn't add, and `doenet-w0205` is not given then; `doenet-e0092` quotes the `type` as written;
        - what is reported of an answer's own content (`doenet-w0203`) is located at the content (from its first to its last component, or text between the components written around it), not at the whole answer, where that can be told.

- c6083f6: Changes that reach a long list of computed values respond faster, such as dragging a point that sets the start of a simulation drawn as a polyline through hundreds of points or shown in a large table. When one entry of a list stopped being current, core rebuilt and checked every entry of the list to tally how many were still current; it now keeps a running count. What documents compute and display is unchanged.
- 049ca0b: Fix missing entries in a `<bestFitLine>`'s `data` and a `<function>`'s `domain`:

    - A `<bestFitLine>` with a single data point now has both of its coordinates in `data`; the second was missing.
    - A `<function>` given more inputs than its function child (with `numInputs` or `variables`) now gives each extra input the unrestricted domain `(-∞, ∞)` instead of an undefined one, shown as `＿`. A `<derivative>` with more `variables` than its function now keeps the function's domain: for `<function domain="(0,1)">x^2</function>`, the derivative with `variables="x y"` is now undefined at `(5,3)` rather than `10`.
    - A `<function>` whose child is a `<piecewiseFunction>` with symbolic piece bounds now has domain `(-∞, ∞)` instead of `＿`. Placing such a function in a `<graph>` or a `<curve>` no longer stops the document from loading.

    Closes #2266.

- f71a983: An error in one attribute or child no longer takes the rest of a tag, or a whole graph, with it, and the checks of sizes and modes run on copies too.

    - An attribute a tag doesn't have is an error at the attribute, and the tag is made as if it weren't written: `<math foo="1">x</math>` shows `x`, as a `copy` or `extend` already did. The same holds for a `<list>` with an attribute its type doesn't take, and a `<module>`'s undeclared attribute is now marked at the attribute rather than at the `<module>` tag.
    - An unknown tag, or any child in error, inside a `<graph>` or a `<point>` is left out of what it draws: the rest of the graph is drawn, the error is shown below the graph, and a point whose constraint is in error keeps its value with no such constraint. Before, the whole graph was replaced by the error. An error from a `<group>`, `<repeat>` or `<conditionalContent>` in a graph is shown below the graph too, rather than before it. A point outside a graph, or a hidden graph, reports what it left out in the document's diagnostics only.
    - A tag that no parent uses, written at the top of the document (an `<award>`, a `<legend>`), is marked at the tag. An `<award>` in a `<repeat>` used as `<award copy="$r[1].aw"/>` is no longer warned of.
    - On a tag written with `copy`, `copyWithState` or `extend`, a size it can't read (`width="wide"`, `-20px`) is warned of and read as if not written, so the tag keeps the size of what it is made from, and a size past 100% is warned of and read as 100%. An attribute its mode doesn't read (`<chart copy="$c" type="pie" yMin="0"/>`) is warned of, with the mode written on the copy, else the one written on what it copies.
    - A size in scientific notation (`1e2px`) is read as 100 pixels, as in CSS, and a `<math>` holding a percentage referenced as a size (`width="$m"` with `m` being `50%`) is read as that percentage.
    - `from`, `to` and `step` on a `<slider type="text">` are warned of: a text slider takes its values from its children.

- 435bc65: Editor: autocomplete now offers names declared in the cases of a `<conditionalContent>` or the options of a `<select>` that picks one, from outside the container, when every branch declares the name with the same tag. These names became visible from outside in an earlier change, but autocomplete still left them out.

    - Typing `$` outside such a container offers `$x` when every `<case>` and the `<else>` (or every `<option>`) declares `x` with one tag, and its detail and help describe that tag. A name only some branches declare, or that branches declare with different tags, is still left out, since it doesn't resolve.
    - `$cc.` and `$s.` (for a `<select>` that picks one) list only the names every branch shares, and `$s[2].` does the same for a `<select>` of any number of picks. A name only some branches declared used to be offered there too.
    - `$x.` for such a name offers what every branch's `x` shares.
    - `$sec.` for a component holding such a container (a `<section>`, say) offers the name too, as `$sec.x` resolves to the active branch's `x`.
    - A `<select>` that picks more than one keeps its option names private, as before.

    Closes #2455.

- ff31d11: Editor: autocomplete follow-ups, and a hint for a reference joined to the text beside it in a list.

    - `$rep[1].` now offers a name declared in every branch of a `<conditionalContent>` or one-pick `<select>` inside the repeat, as `$cc.` and `$sec.` do, since `$rep[1].x` resolves to the active branch's `x`. A name declared both in the branches and beside the container, or twice elsewhere in the repeat, is no longer offered there, nor is a name inside a nested repeat (`$outer[1].m` needs `$outer[1].inner[2].m`), as each names nothing.
    - `$v[1].head.` for a plain `<vector name="v">` no longer offers `x`, `y` and `z`: an index on a component that takes none names nothing (`doenet-w0180`), and so does the rest of the path. The same holds for any property after such an index, and for one after a repeat reached without an index (`$rep.v.head.`). A name in a list, `<shuffle>` or `<sort>` reached without an index still offers them (`$vl.v.head.`), as the runtime resolves it.
    - In a list separated by spaces (`<mathList>`, `<textList>` and the other list tags), the editor shows a hint (`doenet-i0059`) on an entry where a reference is written with no space beside text or another reference, such as `2$a`, saying that it is one entry. `2 $a` is two entries and gets no hint, nor does a list separated by commas or a reference joined inside brackets.

    The rule for lists is now also stated on the Essential Concepts page.

    Closes #2479 and #2168.

- c1f245c: Cells core: an `<award>` or a `<choice>` made with `extend` or `copyWithState` is an error at it, with its box drawn just before the answer or choice input holding it, which works without it; a choice input no longer becomes an error box for such a choice (#3705).
- c6eac2d: An `<award>` or a `<choice>` can only be copied (ANSWERS-2.2). **This is a breaking change for authors:** `<award extend="$aw"/>`, `<award copyWithState="$aw"/>`, `<choice extend="$c"/>` and `<choice copyWithState="$c"/>` are now an error at load (`doenet-e0078`), shown in place of the award or choice, wherever it is, and the message suggests `<award copy="$aw"/>`. An award's `awarded` and a choice's `submitted` record the last submission of the answer or choice input holding it, so an extend, which shares that record, and a `copyWithState`, which starts from another one, mean nothing. Before, an extend behaved as a copy. Rewrite each to `copy`, which writes the award or choice again here: a tolerance ladder in one answer, an award or a choice defined in a `<setup>` and reused, or a choice reused with another `credit`.

    Unchanged: a bare `$aw` (the award's value), `<answer extend>`, an award inside an extend of the answer or section holding it, and an award or choice outside an answer or choice input, which gets no warning.

    An `<answer>` holding `<award copy="$aw"/>` now adds the input the award written out gets. Before, an answer couldn't see what a copy held, so one holding a copied award and no input of its own added a `<mathInput>`: a second, stray input beside the one its condition reads, or a math input where the award compares text. A copied award in an answer with no input of its own now records the references it reads as responses, as the written-out award does, and the source award's `referencesAreResponses` counts as if written on the copy.

- d42615a: An answer whose award credits add up to 1, such as six awards of `credit="1/6"`, now counts as correct when all of them are earned. Floating-point round-off used to leave the total just short of 1, so the check-work button showed an orange "100% Correct" instead of a green "Correct", and the submission counted as incorrect.
- c5eaefa: A curve's bezier control vectors that were dragged into place now keep their positions after a reload. Previously, a control vector the document did not give a value for, such as the second vector of `<controlVectors direction="both">(-1,5)</controlVectors>` or a symmetric control vector with none given, went back to its default when the saved state was loaded, as did a control's direction changed from the curve.
- 52f42c0: A blank (`＿`) is one value, "no usable value", and logic over it is true or false again: a `<boolean>` is never blank. This reverses the earlier change that made logic with a missing operand a blank. New: `<isBlank>` and `isblank()`, and a `valueOnBlank` attribute on `<math>`, `<number>`, `<integer>` and `<text>`.

    - **Breaking: a comparison with a blank operand is `false`, and each negated relation is the negation of its relation:** `$x = 1`, `$x < 2`, `$x >= 2` and `$x ∈ A` are `false` while `$x` is blank (an input left empty, a response not yet submitted, a reference that names nothing, or a value computed from one), and `$x != 1` is `true`, as `not ($x = 1)` is, since a blank equals nothing; so are `$x ∉ A`, `$x ⊄ A` and `A ⊅ $x`. Before, a comparison with a reference that names nothing was a blank.
    - **Breaking: a blank operand of `not`, `and` and `or` is not true:** `not ＿` is `true`, `＿ and true` is `false`, `＿ or true` is `true`, in a `<boolean>`, a `<when>`, a `hide` or `condition`, `<and>`/`<or>`/`<not>`, a `credit`, and a `<number convertBoolean>`. Before, each was a blank. So `hide="not $selected"` with `$selected` comparing a response not yet given now hides, and `not ($x = 1)` is `true`.
    - **A `<boolean>` always shows `true` or `false`,** also when it is made from a reference that names nothing (`<boolean extend="$l[5]"/>` is `false`). Logic holding a boolean–number mix has a blank in place of the mix, as before, and so is `false` for a comparison (`<boolean>$b = 1</boolean>`) and `true` for `not ($b = 1)`, in an attribute as in a tag (`hide="not ($b = 1)"` hides). The same for a literal number where true or false is wanted: `<boolean>not 1</boolean>` is `true` and `<boolean>1 or true</boolean>` `true` (before, both were a blank). `<isNumber>`, `<isInteger>`, `<isBetween>`, `<matchesPattern>` and `<hasSameFactoring>` with a blank operand are `false`.
    - **Breaking: an answer with nothing entered earns no credit unless `matchBlanks`;** otherwise an award credits exactly when its condition is `true`, the value the same condition shows in a `<boolean>`. Nothing entered is every one of the answer's responses blank: empty inputs, empty texts included, or a response not yet submitted. So `<when>$mi != 1</when>` doesn't credit an empty response (before, it did), nor does `<when>$ti != hello</when>` an empty text input, nor `<award><text></text></award>` (before, both did); awards of `credit="0"` still give their feedback. With two inputs, one empty, the award follows its condition: `<when>$a = 1 or $b = 1</when>` credits `a` = 1. A math or text holding a blank part (`x + ＿`, `(1, ＿)`, `x ＿ y`) is something entered and is compared by its value, in which the blank equals nothing, so it is credited by a condition true of it (`$mi != 1`) and by no `=`; `$t = $t` is `false` and `$t != hello` `true` for the text `x ＿ y` (before, `$t = $t` was `true`). Partial credit (`matchPartial`) is unchanged. A number or math computed from a blank still shows `＿`.
    - **New: `<isBlank>` and `isblank()`.** `<isBlank>$x</isBlank>` is `true` when `$x` is blank as a whole and `false` otherwise, never blank itself; `isblank($x)` asks the same inside a `<boolean>` or a condition. A math or text holding a blank among other things (`x + ＿` from a student who typed `x +`, `<text>x $nothing y</text>`) is not blank. An empty text is blank to `<isBlank>` and `valueOnBlank`, while in a comparison it is the empty string, which equals itself (`$ti = <text/>` is `true` while the text input `ti` is empty).
    - **New: `valueOnBlank`** on `<math>`, `<number>`, `<integer>` and `<text>`: while the tag would be blank as a whole, it is this value instead, an ordinary value that is shown and compared (`<number valueOnBlank="0">$ans</number>` is `0` until the answer is submitted). A math or text holding a blank part keeps it. An input bound to the tag still writes through to what it is computed from. On a `<number>`, `valueOnNaN` still covers any `NaN`, a blank included; with both, a blank takes `valueOnBlank` and a `NaN` from a computation (`0/0`) takes `valueOnNaN`.
    - **An answer's `submittedResponse` is blank before the first submission,** as `$ans` and the fields of `$ans.submittedResponses` are. Before, it named nothing.

- 64763a0: Large documents load a little faster. While a document is built, core checks that what each part waits on never loops back on itself; that check now keeps an ordering it updates as it goes instead of searching again each time. What documents compute and display is unchanged.
- fda1f9a: Large documents load about 5 to 8% faster, and dragging in them responds a little faster. While a document is built, core keeps a record of what each part of it is still waiting on; that record is now kept in maps, and the source position a value carries for warnings is copied once instead of on every read. What documents compute and display is unchanged.
- 30239c0: Viewer: clicking the space between a boolean input's label and its checkbox now toggles the checkbox.

    The space between them used to be margin on both sides, so a click there landed on neither and did nothing. The label now carries that space as padding, so its clickable area runs right up to the checkbox. The visible spacing is unchanged. An end label that follows a check-work button or description keeps its old spacing.

- ae9fbc5: Viewer: keep an input's eagerly shown value on screen until core answers the action that set it.

    Inputs put the reader's change on screen right away and let core confirm it afterwards. Clicking a boolean input sends core two actions, though — `focusChanged` first, then the change itself — and core answers the first while the second is still in flight. That answer carries the value from before the click, so the renderer took the reader's check mark back off and then put it on again once core caught up: a visible flash, and a long one in a document where the change sets off an expensive recompute.

    An update that arrives for a component while one of that component's own actions is still in flight now leaves the base state variable alone, since core built it before it had processed the action. Core's answer to the action itself is still taken as it always was, so a value the document refuses — a `bindValueTo` that can't be updated, say — still snaps back.

- 127ed24: Viewer: a boolean input's label now lines up with the text in neighboring table cells.

    The checkbox had a 4px bottom margin that hung below the line of text. A table cell centers its content vertically, so a cell holding a boolean input sat 2px higher than a cell holding plain text. The margin is gone, so a line or table row holding a boolean input is now 4px shorter, unless something taller on it, such as an answer's check-work button, sets its height. Boolean inputs on consecutive lines, such as one per list item, now have their checkboxes touching instead of 4px apart.

- edaab33: A `<boolean>` whose content holds a boolean–number mix, or compares something that names nothing, is now a blank, not `false`, so an answer no longer credits the response "false" for it. `<number convertBoolean>` counts every boolean in its content, more mixes are found when the document loads, and a boolean can't be made from a label.

    - **Logic holding a mix is a blank** (`＿`): `<boolean>$b = 1</boolean>`, `<boolean>$n + 0</boolean>`, and logic built on them, such as `not ($b = 1)` or a `<when>` condition. Before, each was `false` (and `not ($b = 1)` `true`), so `<answer><booleanInput/><award>$b = 1</award></answer>` gave full credit for the response "false". A reference to such a `<boolean>` is a blank too.
    - **A comparison with a missing operand is a blank** too: `<boolean>$nothing = 1</boolean>`, `$nothing != 1`, `not ($nothing = 1)` and a comparison of two missing values are `＿`, where before they were `false` (or `true`, for `!=` and `not`). So an answer whose condition compares something that names nothing, or a value that has none yet (a `<choiceInput>`'s `selectedIndex` before a choice), no longer gives credit, for the response "false" either. An input left blank is not missing: `$mi != x` is still true while `mi` is empty, in a `<number convertBoolean>` and a `credit` too.
    - **A missing boolean is `false` wherever it is read as a condition**, through one rule for every tag whose value is a boolean: a `hide`, a `<case>`'s `condition` or an `<award>` reading `$nothing != 1` acts as `false` (before, `hide="$nothing != 1"` hid and the `<case>` was chosen), and so does one that refers to a missing boolean: `hide="not $b"`, `hide="$b != true"` and `condition="not $bl[5]"` (an entry past the end of a list) no longer hide or choose while `b` or the entry is missing. `<isNumber>`, `<isInteger>`, `<isBetween>`, `<matchesPattern>` and `<hasSameFactoring>` with a missing operand are now missing (`＿`) as the other boolean tags are, where before they were `false`, so `not` of one is missing too.
    - **In a `<number convertBoolean>`, and so in `credit`, a boolean compared with a number compares 1 or 0**: `<number convertBoolean>$b = 1</number>` and `credit="$b = 1"` are 1 when `b` is true (before, a blank), and `$n = true` compares `n` with 1. Each now gets a warning, `doenet-w0208`, suggesting a plainer form that means the same (`$b` for `$b = 1`, `not $b` for `$b = 0`, `$n != 1` for `$n != true`). Logic compared with a number there (`($n > 1) = 1`) gets it too.
    - **`<number convertBoolean>` counts every boolean in its content** as 1 or 0: `<number convertBoolean>$b + 1</number>` is `2` when `b` is true (before, `NaN`), and `<number convertBoolean>($n > 1) + $b</number>` adds a comparison and a boolean. Content that is all literal counts its booleans too: `<number convertBoolean>(1 < 2) + 1</number>` is `2` (before, `0`). Anything else is read as a `<number>` reads it: `<number convertBoolean>2x</number>` is `NaN` (before, `0`). A missing operand makes it a blank: `<number convertBoolean>$nothing</number>` was `1`. An `<award>`'s or a `<choice>`'s `credit` is such a number, so `credit="$nothing"` (a reference to nothing) now gives no credit; before, it gave full credit.
    - **More mixes are warned of at load** (`doenet-w0203`), each a blank: a number compared with `true` or `false` (`<boolean>$n = true</boolean>`, with its own message), a boolean in arithmetic inside a comparison (`<boolean>$b + 1 = 2</boolean>`), a mix inside logic that is compared (`$bi = not ($b = 1)`), and a boolean beside other values in a `<group>` inside a `<math>` (before, the boolean was dropped with `doenet-w0107`).
    - **A tag written where a mix is keeps its own value**: in `<math><boolean name="q">true</boolean> + 1</math>`, the math is `＿ + 1` as before, but `$q` elsewhere is now `true` rather than a blank.
    - **`<boolean extend="$l"/>` of a `<label>` is an error** (`doenet-e0065`), as for any other pair of unrelated types: a boolean is made only from a text, and a label is not one. Before, it was `false` with no message. A label can still be made a `<text>`.

- 59de50c: Leftovers of the boolean and cycle work. A `<group extend="$g">` with children of its own, in an option of a `<select>` or the template of a `<repeat>`, loads, holding `g`'s content and then its own, where it stopped with a false circular dependency. `$q` in the label of a point that `<p name="q">` (or a `<graph>`, a `<caption>`) holds, also through a `<group>` or a `<conditionalContent>` between them, is a circular dependency (`e0005`) found when the document loads, also in a case not shown, where before it was found only when shown. So is such a copy made through a `<group>` holding `$q`, a `copy` of a tag holding it (`<text copy="$t"/>`) or a tag extending one, a `<collect>` of what holds it (also through a copy or another `<collect>` in what it collects from), or an index into a `<repeat>` or `<collect>` holding it, or into an extend of one (`$r[1]`), which ran away, overflowed the stack or threw when the document ran. A reference to a `<sort>`, a `<shuffle>` or a `<collect>` where a value is read (in a label) reads each point it makes as its value, so `$s` in the label of a point that `s` sorts an extend of is no false circular dependency; nor is a `<sort>` of values made a list, a `<sort>` or `<shuffle>` in error, or an `extend` of a `<module>` (or of an extend of one) that sets a module attribute, which make no copy. What reads the value of a tag reads no label in it and nothing a `<text>` drops: `$t` of `<text name="t">$q</text>` is no false circular dependency in the label of a point that `q` holds or extends, or in a `<text>` written in `q`. An index after a `<select>` some of whose options hold nothing and others something is an info, not a warning, in the variants picking an empty one. The advice of `w0191` and `e0095` through a group made from a reference (`$g`, `<group extend="$g"/>`) now works: name the group in each option (`<group name="h" extend="$g"/>`) and write `$s.h.P`. `w0203` calls a math a math, and a warning quotes an operator as written (`!=`, `not`, `<=`), not as `≠`, `¬`, `≤`.

    **Breaking:** an index after a pick that may be empty reports an info, not a warning, in those variants.

- 1359053: A boolean is never read as a number, nor a number as a boolean, unless the author asks: `<number convertBoolean>` is the one place a boolean counts as 1 or 0, and a comparison such as `$n != 0` is how a number decides a boolean. Each other mix is a blank in its place, with a warning when the document loads, wherever it is written (on an `extend` or a `copy` too: `<p extend="$p" hide="$n"/>`, `<boolean extend="$c">$n</boolean>`), and a type change between them is an error. Ordering a text against a number is warned of too.

    - **A boolean where a number or a math is wanted** is a blank, with the warning `doenet-w0203`, which suggests `<number convertBoolean>$b</number>` (written outside the attribute and named, for a boolean in one): a boolean in a `<math>` (`<math>$b + 1</math>` is `＿ + 1`), in a `<number>` or `<integer>` without `convertBoolean` (`<number>$b</number>` is a blank), in a `<mathList>` or `<numberList>`, in `<sum>` and the other math operators, `<isNumber>`, `<count>`, a `<function>`, an `<interval>`, a `<matrix>` row, a `<point>` or `<vector>`, and in a math attribute (`<point x="$b">`, `<sequence from="$b">`). Before, a boolean in a `<math>` or an operator was dropped with `doenet-w0107` ("Invalid children"), and `<number>$b</number>` was `NaN`. A list of booleans, an entry of one, and a repeat's value that is a boolean are read the same way. Where a text is wanted (`<text>$b</text>`, a `<p>`), a boolean is still the word `true` or `false`.
    - **A number or a math where a boolean is wanted** is a blank, with `doenet-w0203`, which suggests a comparison: `<boolean>$n</boolean>`, `<boolean>2</boolean>`, an operand of `and`, `or` or `not` (`<boolean>$b and $n</boolean>`), a boolean attribute (`hide="$n"`, `hide="1"`, a `<case>`'s `condition`), a number in a `<booleanList>`, and a number in `<and>` or `<or>`. Before, a nonzero number was silently `true`, and a number in a `<booleanList>`, `<and>` or `<or>` was dropped with `doenet-w0107`. Write `true` or `false` for a literal, and a comparison (`$n > 0`, `$n != 0`) to test a number.
    - **A boolean compared with a number** (`<boolean>$b = 1</boolean>`) is a blank, with `doenet-w0203`. `$b = true` compares booleans, as before.
    - **`<mathInput bindValueTo="$b">`** of a boolean, and **`<booleanInput bindValueTo="$n">`** of a number, are bound to a blank, with `doenet-w0203`, which suggests the input of the other type. Before, a `<booleanInput>` bound to a number showed a nonzero number as checked, and unchecking it changed nothing.
    - **A type change between them is an error** (`doenet-e0065`): `<math extend="$b"/>`, `<number copy="$b"/>` and `<math extend="$bi"/>` of a `<booleanInput>`, with the same suggestion of `<number convertBoolean>`, and `<boolean extend="$n"/>` of a number or a math, which suggests a comparison. Before, they were allowed. A boolean and a text still convert both ways.
    - **A boolean in a random choice's parameter** (`<selectFromSequence to="$b+2">`) can't be analysed, `doenet-e0074`, as any parameter that isn't a number is. Through a `<number convertBoolean>` it is read as before.
    - **`credit` on an `<award>` or `<choice>` still takes a boolean**: `credit="$b"`, `credit="$n > 2"`, `credit="$b and not $c"` and `credit="true"` give full credit when true and none when false, with no warning, since `credit` is read as a `<number convertBoolean>`.
    - **Ordering a text against a number** with `<`, `>`, `<=` or `>=` (`$t > 2`) is never true, and now warns when the document loads (`doenet-w0204`). Nothing is converted, and `=` is unchanged. For a section's `sectionNumber`, a text such as `2.1`, the warning suggests the section's `ownNumber`, its position as a number.
    - The editor's schema check flags a `<boolean>` or `<booleanList>` written inside a `<math>` or another container that takes maths, as it did before.

- e3aba9a: A name the branches of a `<conditionalContent>` or `<select>` type differently, and several smaller cases, now follow the rules for references and types.

    - A scalar tag of a name the branches type differently, such as `<math extend="$cc.x"/>` where `x` is a `<math>` in one case and a `<text>` in another, is the error `doenet-e0094`, as the bare reference `$cc.x` and a list tag are. It was `doenet-e0066` (or `doenet-e0065` for a `<boolean>` or a `<point>`), with a different message.
    - A `<number name="x">` in one branch and a `<math name="x">` in another are one type, the widest present (a math), as for the items of collections. `$cc.x` is no longer an error there. The same holds for what a `<conditionalContent>` or `<select>` shows: `<math extend="$cc"/>` of a number in one case and a math in another is a math. A number beside a text is still `doenet-e0094`. The editor's autocomplete offers such a name.
    - A `<row>` written in a `<setup>` or a `<tabular>` and referenced in a `<matrix>` gets a warning that says it is a tabular's row and how to write a matrix row in a setup. It used to say "Invalid children for `<matrix>`".
    - `<mathList>$x $x</mathList>` given (3, 7) in one update keeps 3, the first write, as a `<math>` and a point do. The same holds for number and text lists.
    - `$$f($r[1].x)` of a list in a repeat's template gives the list's items as the arguments, as `<evaluate input="$r[1].x">` does. `$$f($r[1])` of an iteration holding several components is a blank with the warning `doenet-w0203`, as for a `<group>` of several.
    - An `<evaluate>` or `$$f(...)` whose argument is the error `doenet-e0093` or `doenet-e0094` no longer also gets the warning `doenet-w0106` ("Invalid format for attribute function"), which had no position for `$$f(...)`.
    - `<choiceInput extend="$s[1]" shuffleOrder/>` of a `<select>` that picks several is the error `doenet-e0059` when the document loads, as for an iteration of a repeat, even where the extend is not yet shown.
    - A `<repeat>` with a written `type` gives `$v` that type for every check at load, even when the load can't read the `for`.
    - `<function symbolic="false">$$f(x)</function>` of a vector-valued `f`, and `<evaluate forceNumeric>` of such a function, give each output. They gave `(NaN, NaN)`.
    - `{<sort/>, 7}` written in a math is `{7}`, as `{$s, 7}` of an empty sort is. It was `{＿, 7}`.

    Closes #2781.

- ad1a769: Fixes for documents that hung, stopped, or showed a stale blank:

    - **A cycle through a `<caption>` no longer hangs the document.** `<figure><caption name="ca"><span>$b</span></caption><graph><point name="a"><label>$ca</label></point><point name="b" extend="$a"/></graph></figure>` never finished loading: `b` copies `a`'s label, which shows the caption, which shows `b`. It is now `doenet-e0005` at `$b` and at `$ca` when the document loads, and the rest renders. The same holds for the other tags whose content is what is written in them, which hung the same way: `<figure>`, `<table>`, `<tabular>`, `<row>`, `<column>`, `<cell>`, `<cellBlock>`, `<spreadsheet>`, `<chart>`, `<sideBySide>`, `<sbsGroup>`, `<stack>`, `<page>`, `<cascade>`, `<hint>`, `<feedback>`, `<solution>`, `<givenAnswer>`, `<description>`, `<asList>` and `<ref>`. A reference to one of them written inside it (`<hint name="h"><p>$h</p></hint>`) is `doenet-e0005` when the document loads, as before, though in a `<solution>` or a `<givenAnswer>` it was not reported. A `<graph>` is now one of these tags too: `<graph name="g"><text>$g</text></graph>` was already `doenet-e0005` at `$g`, and its message now names the `<graph>`.
    - **A point written with `extend` in a paragraph whose label shows what reads its value now loads.** With `<answer><award name="q"><when>$b=1</when></award></answer>` and `<point name="a"><label>$q</label></point>`, a `<p><point name="b" extend="$a"/></p>` was `doenet-e0005`, though `$b` in the `<when>` reads `b`'s value, not its label. It loads, as it did in a `<graph>`, and so does the same point in any of the tags above. Where `a`'s label shows the tag holding `b` (`<p name="q"><point name="b" extend="$a"/></p>` with `<label>$q</label>`), `b` holds itself: that is `doenet-e0005` at `b` and at `$q` when the document loads, in a `<p>` as before and now in the tags above too, with `extend`, `copy` or `copyWithState`. With `copy` in a `<cell>` or a `<hint>`, the document hung.
    - **A group and a component in it that are each fixed by their own `fixed`** (`<group name="g" fixed="$g.fixed"><number name="n" fixed="$n.fixed">`) are each `doenet-e0005`. Before, only the group's was reported, and the number was gone from the document. A component fixed by whether something it holds is fixed (`<p fixed="$n.fixed">` around `n`) is `doenet-e0005` too, and so is the same construction with `fixLocation`. Reading a component's value, or the `fixed` of what holds it, is not a cycle.
    - **A point made with `copy` (or `copyWithState`) of a point whose label shows the copy now loads.** In `<point name="a"><label>$b</label></point><point name="b" copy="$a"/>`, both labels show `b`'s coordinates, as they do with `extend`. It was `doenet-e0005`.
    - **An index into an extend of a repeat's iteration follows a change of case.** With `<math name="e2" extend="$r[1]"/>`, where the iteration shows `$cc.x` of a `<conditionalContent>`, `$e2[2]` was `＿` after the case changed back, though `$e2` was right.
    - **A select option written as `<group extend="$g"/>`, `<group copy="$g"/>` or a bare `$g` is read through the group it names.** When `g` holds several components and another option holds one, an index after the select (`$s[1][2]`) is `doenet-w0191` when the document loads, in every variant, as for a `<group>` written in the option. Before, only the variants picking that option were warned, once the document ran. A select with one option, `<option>$g</option>`, whose group holds several, gets `doenet-w0191` at load in place of `doenet-w0188` when the document ran. A group extended there holding one component passes the index to it, as before.

    Part of #2654.

- 10ab575: Add `<cardSort>`, an open card sort: the reader sorts a shuffled pool of `<card>`s into piles of their own making, and is graded against the piles the author wrote.

    ```xml
    <cardSort>
      <label>Put together the expressions that are equal</label>
      <pile><card><m>2(x+3)</m></card><card><m>2x+6</m></card></pile>
      <pile><card><m>(x+1)^2</m></card><card><m>x^2+2x+1</m></card></pile>
      <card><m>x^2+1</m></card>
    </cardSort>
    ```

    A `<pile>` groups the cards that belong together; a `<card>` outside any pile belongs alone. Credit is the share of cards that would not have to move, and is all-or-nothing unless `matchPartial` is set. Cards are shuffled per variant (`shuffleOrder`), and `showNumPiles` tells the reader how many piles to make. `<cardSort>` is the open counterpart of the closed sort `<matching>`; a PreTeXt or Runestone "cardsort" with labeled buckets corresponds to `<matching>`.

    New on both `<cardSort>` and `<matching>`: `showItemFeedback` marks the items that need another look after Check Work, without saying where they go. Any move clears the marks.

- a9be373: `<cascade>` now only reveals its children step by step; it is no longer a section.

    A cascade keeps everything about the reveal: `numCompleted`, `hideFutureSections`, `revealAll`, `boxAll`, `<cascadeMessage>`, nested cascades, the step colors (`completedColor`, `inProgressColor`, `notStartedColor` and their dark-mode variants, and `completedColorRequiresCredit`), and numbering the problems inside it as items of a `<problems>`.

    What it no longer has is everything that made it a section. It has no title, number or heading, and it no longer changes the heading level of the sections inside it, so a section in a cascade is drawn at the same level as the sections beside it. It has no box and cannot be collapsed. It has no score of its own — no `weight`, `sectionWideCheckWork` or check-work button, and no `creditAchieved` — and a section around it is now scored on the steps inside it directly. A cascade nested directly in another cascade no longer counts as a single step toward the score of a section around them; each of its own steps counts instead, which changes the weights. It no longer seeds variants, so random values inside a cascade may differ from before. Section attributes written on a cascade, such as `level`, `includeAutoName`, `includeAutoNumber`, `noAutoTitle`, `renameTo`, `boxed`, `collapsible`, `startOpen`, `weight` and `asList`, are now ignored with a warning, and `<styleDefinition>`, `<stylePalette>` and `<feedbackDefinition>` children are gone from it too.

    To keep any of those, wrap the cascade in a `<section>` (or another division) and give the section the title, `boxed`, `collapsible`, scoring attributes or `<variantControl>`. A `<title>` written directly in a `<cascade>` is no longer shown, and a warning suggests moving it to an enclosing `<section>`.

    List items are now numbered in one sequence through a cascade. In `<problems><cascade><problem/><problem/></cascade><problem/></problems>` the problems are 1, 2, 3 rather than 1, 2, 2, and the same holds for `<exercises>`, for the `<part>`s and `<task>`s of a problem, for any section with `asList`, and for cascades nested in cascades. Items after a `<repeatForSequence>` whose length changes while the document runs are also renumbered to follow it. An `<ol>` inside a cascade in a list item, such as a problem in a `<problems>`, now takes the same marker style as one directly in the list item.

- c8a4396: A `<cascade>` no longer changes how a document is scored.

    **Breaking:** a cascade used to turn on `aggregateScores` for each of its steps, so that it could tell when a step was complete. That also made each step count as one part of the score, weighed by its `weight`, so wrapping answers in a cascade changed the score: a step with two answers counted the same as a step with one. Now each step only keeps track of its own progress, the credit of the answers inside it, which is all the cascade needs. Its answers are scored individually, exactly as they would be without the cascade.

    - A document whose cascade's steps hold different numbers of answers gets a different score. To keep each step as one part of the score, add `aggregateScores` to the steps, or use `<problem>`s.
    - Each answer in such a step is now its own item of the document, as it would be without the cascade, so a host sees more items (`componentCreditAchieved`, and the item number a submission reports) than before.
    - A step's own `creditAchieved` is now 0 unless the step aggregates, as for any section that does not aggregate. Its heading bar still shows its progress, `completedColorRequiresCredit` still holds it back until a hand-graded answer is graded, and the cascade reveals the next step exactly as before.
    - A `weight` on a step that does not aggregate is now ignored, with the warning `doenet-w0254`, and `$step.weight` reads 0.

- 08c128b: Names are matched exactly in a few more places (NAMES-1.1), and some cases that were silent or had an uncoded error now have a diagnostic:

    - **An attribute written twice in the same case** (`<math simplify="full" simplify="none">`) uses the first and ignores the others, each with the new warning `doenet-w0201` at the repeated attribute. Before, the last one was used, silently.
    - **A value that names a tag or a property is a name**, matched exactly. `<collect componentType="Point">` and `<sort sortByProp="X">` (of points) are applied as `point` and `x` for now, with `doenet-w0197`, the warning an attribute in another case gets, saying it will be an error in a later release. Before, `componentType` was matched without case, silently, and `sortByProp="X"` left the items unsorted, silently. A `componentType` that comes from a reference (`componentType="$t"`, with `t` the text `Point`) is matched exactly too, with no fallback: it collects nothing, with `doenet-w0073` suggesting the spelling, where before it collected the points, silently. Keywords in values (`simplify="FULL"`, `hide="True"`) stay case-insensitive.
    - **An attribute a `<collect>` passes on, in another case** (`<collect componentType="math" DisplayDigits="2">`, `Hide`) is applied for now, as the spelling of the tag `componentType` names, with `doenet-w0197`, as on any other tag. Before, it was ignored, silently.
    - **`sortByProp` on bare text** (`<sort sortByProp="x">3 1 2</sort>`) that names no property of the pieces is `doenet-w0198` at load, as it is for items written as tags.
    - **An attribute read as text, written with a reference** (`<sort sortByProp="$t">`, `<sort type="$t">`) is the new error `doenet-e0090` at the attribute, saying to write its value as text, also on a tag written with `extend` or `copy` of a component (`<sort extend="$s" sortByProp="$t"/>`). Before, it was an uncoded error at the component, and with `extend` or `copy` the whole document failed to load.
    - **The editor** matches tag names exactly, as the document does: `<MATH>` gets "Element `<MATH>` is not a recognized Doenet element. Did you mean `<math>`?" (`doenet-w0112`), where before it was checked as `<math>`, with no warning. An attribute in another case (`<graph XMIN="-5"/>`), or a module's declared attribute in another case, gets `doenet-w0197` in the editor, as in the document, where before it was accepted silently.

    Part of #2627 (items 9–13).

- dac485c: More names are matched exactly, as written (NAMES-1.1), and a few more messages suggest the name written in another case:

    - A `<module>`'s own attributes, declared in its `<moduleAttributes>`, are matched exactly. `<module copy="$mod" A="5"/>` for a declared `a` sets `a`, as before, but now with the warning `doenet-w0197` that other attributes in another case get, saying it will be an error in a later release; before, it was silent. With both `a` and `A` declared, each attribute sets the one of its own name, where before `A="5"` set both.
    - The element of an external reference (`copy="doenet:…"`) and the external content merged into it follow the same rule: `Copy="doenet:…"`, `Name` or `Simplify` written in another case is given its spelling, with `doenet-w0197`. An external `Name` is the external document's `name`, where before it could become the `name` of the element it was merged into. An attribute written on the element takes precedence over the external one, also when one of them is in another case, where before the two clashed, and the one in another case was an attribute the component doesn't have (`doenet-e0004`).
    - A property that names an array entry in another case suggests the entry by index: `$P.X1` suggests `$P.xs[1]`, `$poly.Vertex2` suggests `$poly.vertices[2]` (`doenet-w0104`), where before there was no suggestion.
    - `<updateValue>` and `<animateFromSequence>` with a `target` whose property is in another case (`target="$n.Value"`) suggest it (`value`) in their warning (`doenet-w0044`).
    - A `<sort>` or `<sortIndices>` whose `sortByProp` names no property of the items it sorts is a warning when the document loads (`doenet-w0198`). Before, the items were left unsorted, silently. They still are. (One naming a property in another case, `sortByProp="X"`, is applied with `doenet-w0197`: see the changeset for an attribute written twice and names written as values.)

- 26c66cd: A `<chart>` whose axis is labeled in small fractions gets the same labels whatever JavaScript engine runs it. The spacing between labels was computed from a power of ten that some engine versions round differently, so a bar chart of `0.0001` and `0.0002` was labeled every `0.00005` up to `0.00025` on one (Node 24) and every `0.0001` up to `0.0003` on another (Node 22). One side effect, on Node 24 and engines that round as it does: an axis spanning between about `5e23` and `5e24` can now be labeled one step coarser, as it already was on Node 22, so `yMin="0" yMax="2.5e24"` is labeled every `1e24` rather than every `5e23`. A few spans near `1e210` can likewise get a step one rung coarser, on every engine.
- cfe9682: Cells core: a `<chart>`'s `<title>`, short description or label is no longer one of its values, and its `<series>` children are sent as series, each with its values, label and style, as the current core's. Values written beside series are not drawn, with the current core's warning.
- c1f245c: Cells core: `<choice disabled>` is supported. The choice is drawn disabled, choosing it changes nothing, and `$c.disabled` is true. A choice that doesn't hold exactly one math has a blank `math`, which a reference shows as a blank rather than NaN.
- 2ee99ce: Every random selection that can appear can be made as written, and this is checked when the document loads (CHOICES-2.5 to CHOICES-2.7). **This is a breaking change for authors:** a document whose selection fails in some variants now has an error in every variant.

    - **A selection that some values keep from being made is an error at load, in every variant** (`doenet-e0073`), naming the value: `<selectFromSequence to="$a" numToSelect="3"/>` with `a` chosen from 1 to 10 reports "when `$a` = 1, it has 1 value to select 3 from". Before, the variants where `a` was 1 or 2 selected nothing, with an info, and the others worked. This covers `<select>`, `<selectFromSequence>` and `<selectPrimeNumbers>`: too few values, options or primes, `coprime` values with no coprime combination, every combination excluded, and `numToSelect` not matching the options a variant name has.
    - **It is checked over every value the parameters can take, never by trying variants**, so it doesn't depend on how variants are seeded. Values that depend on each other are taken together: `from="$a" to="$a+2" numToSelect="3"` is fine whatever `a` is. A repeat's `indexName` ranges over every iteration that can exist, with no end when the count comes from an input: `to="$i"` is fine, and `to="$i" numToSelect="3"` is an error, as are `from="$i" to="1000000"` (iteration 1000001 has no value) and a `<select numToSelect="$i">` of three options. Two entries of a selection made without replacement (`$a[1]`, `$a[2]`) are different values, an entry a selection may not select (`$a[2]` when `a` may select one value, or `$a[$k]` with `k` past what `a` selects) is nothing, as when the document runs, and an `exclude` of a selection leaves out only values it can have. A `type="math"` sequence with a `length` has that many values whatever they are, also when they come from another math selection's values or from an index with no end, and one whose parameters are numbers in every variant is counted as a number sequence is (`from="$i" to="$i+3"` under an index with no end). With a `step` that may be 0, an `exclude` may leave out every value, also a step the sequence derives from `from`, `to` and `length` (0 when `to` is `from`). How many values a sequence has, and what they are, is found as the sequence derives them: a letters sequence with a `to` and a `length` but no `from` has fewer values than `length` when counting back from `to` would go before `a`, a number sequence with a `to` but no `from` counts back from `to` (`to="3" length="5"` has values from -1, and `to="2.6"` has 1.6 and 2.6, which aren't whole numbers), and a letters selection that counts back before `a` (`from="b" step="-1" length="3"`) can select `` ` ``, which isn't letters to another letters sequence reading it. A sequence with all four of `from`, `to`, `step` and `length`, which can't be made, is an error at load (it can't be shown to select) when a parameter reads the variant or an iteration, where before the document failed to load; with parameters that read neither, the document still fails to load, as before. A parameter that may be no number (`$b` when `b` may be `x`, an entry that may be nothing), or a letters sequence's `from` or `to` that may be no letters (`$b` when `b` may be the text `%`), is an error also where how many values there are doesn't depend on it, such as the `from` or `step` of a number or letters sequence with a `length` (or with neither a `length` nor a `to`, when it has 10 values), or the `numToSelect` of a selection with replacement, as is a `numToSelect` that may be `1/0`; in a `type="math"` sequence with a `length`, a symbol in `from` or `step` makes values like any other. Where the check can't decide (an `exclude` that may or may not be one of the values, such as a symbol in a `type="math"` sequence), the error says that it can't be shown, rather than naming a value.
    - **A parameter must be in a form the check can analyse** (CHOICES-2.6), or it is an error at load (`doenet-e0074`) naming what isn't: a literal; a reference to one value another random selection selects (`$a`, `$a[2]`), a repeat's index or value, or a module attribute; a `<number>`, `<integer>` or `<math>` whose content is in these forms and that has no attribute changing its value; and these combined with `+`, `-`, `*`, `/`, `min`, `max`, `abs`, `floor`, `ceil` and `round`. A boolean parameter (`withReplacement`, `coprime`) is a constant, or one reference alone to another selection's value. So `to="$$f($a)"`, `numToSelect="$m"` with `<number name="m">$a^2</number>`, `withReplacement="$x > 0"` with `x` another selection, `<number valueOnNaN="3">$w</number>`, `<math simplify>$a+2</math>` and a `<boolean>` inside a `<number>` are each an error, and so is a reference the check can't read, even when it is the same in every variant, such as `to="$p.x"` of a fixed point. A parameter, or a `<number>`'s whole content, that reads nothing from the variant or an iteration is its value in any form (`3!`, `<number>pi</number>`, `<number>$n^2</number>` with `n` written as `3`); in arithmetic with a reference, so is a part that references nothing (`$a + 2^3`, `x + $i` in a `type="math"` sequence), but not `$a + $n^2`.
    - **The check and the selection compute a parameter with one function.** A selection whose parameters read the variant or an iteration, and one another selection reads a value of, holds each parameter compiled: arithmetic over the references it reads, which it computes when the document runs with the function the check proved it with. So the two can't read a parameter differently. What changes when the document runs: where the attribute's components computed a parameter differently from that arithmetic, the selection now has the arithmetic's value. A letters sequence's `to="$a "` is the letter `$a` holds (the space is no part of it, where before the text `c ` wasn't letters and the sequence had no values), and a constant in such a parameter is computed once when the document loads. A `type="math"` sequence's compiled `from`, `to`, `step` and `exclude` are computed as maths, from the math each constant is written as and the math each reference holds, so its values show as before: `from="$a/3" step="1/3"` selects `5/3`, and `from="pi" to="$a+5"` selects `π + 3`; the check reads their numeric values. Whether a selection can be made with the values it has is likewise one test, which the selection makes before it draws and the check makes for each value its parameters can take.
    - **A sequence's count that floating point leaves just below a whole number is that whole number, and its values never go past `to`** (`<sequence>`, `<selectFromSequence>`, `<repeatForSequence>`, `<animateFromSequence>`, of numbers and maths): `from="1000" to="1000.3" step="0.1"` computes `(to - from) / step + 1` as 3.99999999999954, and had 3 values; it now has 4. A count is rounded up only when it is short of a whole number by no more than the floating-point error of `from` and `to`: 8 units in the last place of the larger of them, over the step (`8 · Number.EPSILON · max(|from|, |to|) / |step|`), and less than half a step. With `from`, `to` and `step` all whole numbers there is no such error, and counts are as before (`from="1" to="1000000000" step="1000000"` has 1000 values); a `to` off the step's grid keeps its count (`from="0" to="0.9999999999"` has 1 value, `from="1000" to="1000.25" step="0.1"` has 3). When a count is rounded up, including by the `1e-14` of the count it was rounded by before, the last value is `to` itself rather than a value a little past it (`from="0" to="0.3" step="0.1"` ends at 0.3, not 0.30000000000000004), and a sequence counted back from a `to` (no `from`) doesn't begin before 1; except that a sequence whose `from` and step are whole numbers keeps whole-number values (`from="1" to="(0.1+0.7)*10"` is 1 to 8, as before). The check finds the values the selection has, so these are the values it checks.
    - **A selection that can't be made as written is always an error, never a selection of nothing with an info.** Since #2468, a failure was reported as an info, the selection missing, when a parameter read something that can change; with this change a selection's parameters are either decided by the DoenetML or proven at load over every value, and never change, so its failure is an error, in `<select>`, `<selectFromSequence>`, `<selectPrimeNumbers>` and `<selectRandomNumbers>`. (One reported only after the document loads, which the load-time check should have found, is shown to a reader as a warning with a blank.) Selections that used to select nothing, with at most an info, are now errors at load:
        - a `numToSelect` that isn't a number: `<select numToSelect="x">`, `numToSelect=""`, `numToSelect="$k+"` with `k` a `<number>`, `numToSelect="-1/0"` (`doenet-e0075`, "`numToSelect` isn't a number"), as the check already reported such a `numToSelect` read from the variant (`doenet-e0073`). A `numToSelect` of `0`, or below, asks for nothing, and still selects nothing with no error;
        - a `<selectFromSequence>` counted by its `length` whose `from` or `step` isn't a number (or letters), which selected `null` (`doenet-e0075`);
        - a `<selectRandomNumbers>` that can't select: a `numToSelect`, `from`, `to` or `step` that isn't a number (`doenet-e0075`); a `type="discreteUniform"` range with no value, as `from` past `to`, a `step` that goes away from `to`, or every value excluded (`doenet-e0036`, which selected nothing silently); and a distribution whose parameters can't be drawn from, as a negative `standardDeviation` (`doenet-w0126` to `doenet-w0132`, `doenet-w0165`, `doenet-w0166`, now at error level; they stay warnings, or infos, for `<sampleRandomNumbers>`, and when `numToSelect` is 0). A `type="discreteUniform"` range that was counted without end, freezing the document, in `<selectRandomNumbers>` and `<sampleRandomNumbers>`, has no values: a `step` of `0` with a `to`, and, with no `to`, stepping past an excluded value with a `step` of `0`, a `from` or `step` that isn't a finite number, or a `step` too small to change a large `from` (`from="3" step="0" exclude="3"`, `step="x" exclude="1 x"`, `from="1e17" exclude="1e17"`). With no `to` and a `from` not excluded, a `step` of `0` still gives that value;
        - a failure the check leaves to the selection, excluding over 70% of the combinations (`doenet-e0044`, `doenet-e0051`) with a range from another selection, and a `<selectRandomNumbers>` reading another selection, is now an error in the variants where it happens, where before it was an info.
    - **A `<select>` with an option copied by an index that reads a value, beside an option that names the variants it is for, is an error at load** (`doenet-e0073`): `<option copy="$g[$k]"/>` with `k` another selection can be a different option in each variant, so whether each variant name has an option (`selectForVariants`) can't be shown. Before, the variants without one had a missing selection with an info.
    - **A selection that reads a selection extending another in error is that error**, reported once, not an error of its own.
    - **A reference in a parameter that names nothing is a blank, as the attribute written empty, and the selection's failure is an error again** (it was reported as an info since #2468): `<selectFromSequence from="1" to="$nothing"/>`, where nothing is named `nothing`, reports "Cannot select 1 values from a sequence of length 0." (`doenet-e0036`) as an error, as `to=""` does, besides the warning about the reference; so do `$nothing+1`, `$nothing.x` and a `<number>` holding `$nothing`, in any parameter of `<selectFromSequence>`, `<selectPrimeNumbers>` or `<select>`. A selection that still selects with the blank (`numToSelect="0"`, `exclude="$nothing"`) is unchanged; `numToSelect="$nothing"` isn't a number, an error (`doenet-e0075`). Beside a value from the variant, the blank is checked in each value: `from="$a" to="$nothing"` is an error at load (`doenet-e0073`, "when `$a` = 1, `to` isn't a number"), as `from="$a" to=""` is. In `withReplacement`, `$nothing` is false, as the document reads it (`withReplacement=""` is true).
    - **Text that doesn't parse, or loses a reference in parsing, is a blank in each value the reference reads**: `to="$a+"` (which math parsing reads as one symbol, losing `$a`), `$a-`, `($a` and `$a)`, also inside a `<number>` or `<math>` a parameter reads, are checked as `to="$a*"` is, an error at load (`doenet-e0073`, "when `$a` = 1, `to` isn't a number"). Before, `$a+` loaded with no error and failed in every variant with only an info, and `($a` was reported as not analysable (`doenet-e0074`).
    - **The selection in error is replaced by the error**, so it selects nothing and adds no variants. A copy or extend of it, and a selection that reads it, are the same error, reported once.
    - **Unchanged:** a selection whose parameters, in these forms, read nothing from the variant or an iteration (literals, or `<number name="n">4</number>`) reports its own error as before. An option's `selectWeight` can't keep a selection from being made, so it isn't checked. A `<selectRandomNumbers>`'s parameters aren't checked at load: one that reads another selection and can't be drawn from in some variants is an error in those variants. A `<selectRandomNumbers type="discreteUniform">` another selection reads has the values it draws from, `from + i · step` (`from="0" to="1" step="0.1"` can select 1, so `numToSelect="floor($a*10)"` from 9 values is an error). The rule that a selection excluding over 70% of its combinations fails (`doenet-e0044`, `doenet-e0051`) is unchanged, and isn't checked at load.

    Part of #2508 (part 3).

- c1f245c: Cells core: an input whose change can only reach values that are fixed, such as a `<choiceInput bindValueTo="$t">` bound to a `fixed` text, now warns at its binding that a choice snaps back.
- c1f245c: Cells core: a `<choiceInput>` has `choiceMaths`, each choice's math in the order shown, a blank for a choice with none (#2995).
- c1f245c: Cells core: an extend of a choice input with no choices of its own (`<choiceInput extend="$ci"/>`, or one that writes only `inline="false"` or a `placeHolder`) draws its source's choices and shares its choice, so choosing in either chooses in both; its own `inline` is kept (#3692).
- c1f245c: Cells core: in a `<choiceInput selectMultiple>`, every `<choice preSelect>` starts chosen; in a shuffled or sorted choice input, the first `preSelect` choice shown starts chosen; and a `preselectChoice` given by a computed value (`preselectChoice="$n"` of a math input, or `"$n+1"`) starts from that value instead of being refused.
- c1f245c: Cells core: a `<choiceInput selectMultiple bindValueTo>` bound to a text is no longer refused. The choices named by the text's comma-separated items are chosen, in the order shown. Choosing writes the chosen choices' texts back, joined by `, `.
- 7f1a486: Cells core: a text written to a `<choiceInput>`'s value chooses the choice it names, and one naming no choice is refused, as the current core does. With `selectMultiple`, an entry of `selectedValues` or `selectedIndices` written replaces the choice it held, and typing into a text input whose value is missing (such an entry past those chosen) enters what is typed.
- c1f245c: Cells core: a `<choice>` holding a `<lorem>` has its words as its text, so a `<choiceInput>`'s `selectedValue` is the chosen words, not empty. A `<lorem>` gets a `text` property: its words or sentences separated by spaces, as it shows.
- 9f5d31c: Cells core: the text of a `<choice>` holding a `<conditionalContent>` is its content with the text of the case it shows, and follows it; before, it was blank (#3745).
- 4565a52: A random choice no longer stops a document from loading, a select never chooses again once it has chosen, and whether a choice is an error no longer depends on the variant (DIAGNOSTICS-1.1).

    - **A select never chooses again.** What decides a selection, such as `numToSelect`, `withReplacement` and the range of a `<selectFromSequence>` or `<selectPrimeNumbers>`, is fixed when the selection is made: a later change to it, as from an input in `numToSelect="$mi"`, is ignored. When a reference in one of these attributes, or in an option's `selectWeight`, decides it, or an option is a copy, the selection, with the `numToSelect` it was made with, is now saved, so a reload keeps it too. Before, a reload chose again with the new value.
    - **A requested variant's choices are taken as given**, even when they are not what the select would choose now, as when a variant was saved before the document changed, such as a `numToSelect` raised from 2 to 4. Its `numToSelect` is then how many choices the variant gave. They are taken before anything a value decides about a fresh selection, so a count that has since changed, even to 0, or a count a value makes too large, doesn't touch them, and a variant that selected nothing (`[]`) still selects nothing. Only a failure the DoenetML decides, an error in every variant, is reported in their place. A `<select>` and a `<selectRandomNumbers>` threw, so the document failed to load. A `<selectFromSequence>` or `<selectPrimeNumbers>` showed an error and selected nothing (`doenet-e0037`–`e0040`, `doenet-e0048`–`e0050`, which are no longer reported).
    - **A `<select>` whose options are written with `copy` loads and picks among them**, as among written ones (B39). It failed to load when every option was a copy, and when only some were, the variant never picked a copied one. An `<option copy>` is counted as one option when the document's variants are counted. A bare reference among the options (`$o`), which can stand for any number of them, can't be counted, and says so with the new info `doenet-i0056`.
    - **A selection that a value decides can't be made is missing, with an info, not an error.** `<selectFromSequence from="1" to="$a" numToSelect="3"/>`, with `a` from another random choice, gave an error in the variants where `a` was below 3 and none in the others. It now selects nothing in those variants and reports `doenet-e0036` as an info. The same holds for `<select numToSelect="$n">` with too few options (`doenet-e0035`), or with a different number of options for a variant name than it selects (`doenet-e0032`), where the select shows a blank, `＿`; for `<selectPrimeNumbers>` (`doenet-e0047`, `doenet-e0051`), and for the `coprime`, `exclude` and `excludeCombinations` failures of `<selectFromSequence>` (`doenet-e0041`–`e0046`). When every attribute deciding it is written without a reference, and every option of a `<select>` is written in it (an `<option copy>` with no index from a value counts), it is still an error, in every variant. The two "extremely unlikely fluke" failures (`doenet-e0052`, `doenet-e0053`) depend only on the variant, so they are always infos. So does a `coprime` selection whose two hundred random draws find no coprime numbers among values that are not all sharing a factor: it now reports the new info `doenet-i0057`. `doenet-e0045` is kept for values that all share a factor, which no draw can get past. An error for a variant name with no option, or an option for a name the document doesn't have (`doenet-e0033`, `doenet-e0034`), is no longer hidden in the variants where a `numToSelect` from a value also mismatches. When an option comes from a copy with an index from another random choice, these are infos, as the variant decides them.
    - **A selection that couldn't be made no longer breaks the document when it is given back**: when the document is reloaded with the variant it saved, or the select is copied with `copy`. A `<selectFromSequence>` or `<selectPrimeNumbers>` whose failure is found after its range is counted (such as `coprime` or `exclude`) threw, so the document failed to load.

    Closes #2389 and #2448.

- 47cdc97: What a random selection chooses from now comes only from what the author wrote, and a choice no longer fails by chance.

    **Breaking:** a random selection whose parameter reads anything a reader can change is now an error when the document loads, in every variant, and the selection is shown as that error (`doenet-e0070`). Before, a select read it once, when it chose, so what it drew from depended on what the reader had entered by then. This applies to `<select>`, `<selectFromSequence>`, `<selectPrimeNumbers>` and `<selectRandomNumbers>`, and to an `<option>`'s `selectWeight`. "Can change" means an input, an answer, a slider, a sampler (`<sampleRandomNumbers>`, `<samplePrimeNumbers>`, `<sampleMultivariateRandomNumber>`, which can be resampled), or something a reader drags or writes to (a `<number>` a point in a `<graph>` reads, or one an input's `bindValueTo` names), or anything that reads one of these. The samplers themselves are unchanged: they may read inputs, and draw again when what they read changes. For example, `<select numToSelect="$n">` with `n` a `<mathInput>` is now an error. The error is placed at the parameter (`numToSelect="$n"`), names the reference and what it reaches, and is reported at load wherever the choice is: in a case not shown, an option not picked, or an iteration not made yet. A choice that extends or copies one in error (`<selectFromSequence extend="$s"/>`) shows the same error. What is written inside a choice in error, such as the content of a `<select>`'s options, is not made, so a reference to it finds nothing. A choice in error no longer counts toward the document's variants, so in a document that has one, the other random choices may select different values for the same variant number than before, and the number of variants may change.

    A parameter may still read literals, content that can't change, another random selection, a repeat's `indexName` (even when an input decides how many iterations there are), and a repeat's `valueName` when what the repeat iterates over may be read.

    A `<selectFromSequence>` or `<selectPrimeNumbers>` whose random draws find no valid selection (with `coprime` or `excludeCombinations`, or, extremely rarely, a `<selectFromSequence>` with neither) now draws among the valid ones exactly, so it always makes a selection when one exists. Values with no common factor but no coprime combination (`6 10 15` with `coprime`, two at a time) are now an error (`doenet-e0045`) in every variant, where before they were an info and selected nothing. The info `doenet-i0057` and the "extremely unlikely fluke" errors `doenet-e0052` and `doenet-e0053` are retired. A variant whose draws used to fail now makes a selection; a variant whose draws succeeded selects the same values as before.

    Part of #2508.

- 79cecea: A circle on a graph is now redrawn when the graph's limits change, so its off-graph indicator appears, disappears or moves to the new edge to match the new limits. Before, when the limits were changed other than by panning or zooming (for example, from a math input), a circle could keep the indicator it had for the old limits, such as an indicator pinned at the old edge after the limits grew to include the circle.

    Also, on a graph with exactly one flipped axis, a circle that has gone off the top or bottom of the graph but still reaches into it no longer shows an off-graph indicator.

- 4219229: Large documents load a little faster. The check for circular dependencies among computed values now skips the many dependencies that cannot form a loop, such as one on a value that depends on nothing else. What documents compute and display is unchanged.
- abe089c: A circular dependency that a reader's action creates in a document that loaded fine, such as a `<conditionalContent>` switching on content that refers to itself, is now reported in place of the document. The document used to keep running until it ran out of memory and stopped responding.
- 18a6483: A single click in a graph on overlapping objects that are listed in the same `triggerWhenObjectsClicked` (a label on top of a rectangle, say) now runs the action once, where it used to run it once for each object. The same holds for `triggerWhenObjectsFocused`. Separate actions on overlapping objects still each run.
- 4d2d5ce: `triggerWhenObjectsClicked` now works for a `<text>`, `<number>`, `<label>`, or `<image>` outside a graph. The clicked object is shown with a dotted underline (a dotted outline for an image), and readers can also reach it with the Tab key and activate it with Enter or Space.
- c1f245c: Cells core: a `<codeEditor>` whose content the parser cannot read (`<p>mismatched</div>`) is drawn with that content as its text, as the JavaScript core draws it, and no longer becomes error boxes. Its content is another document's source, so its parse errors are not reported.
- 4ec1c16: `$c.maxNumber` of a `<collect>` with no `maxNumber` (no limit) is now missing, shown as `＿`, where it showed `NaN`. A `<number extend="$c.maxNumber"/>` is a missing number, and `$c.maxNumber = 3` is false.

    Closes #2416.

- 81d4578: A `<collect>` of numbers, maths, texts, booleans, intervals, points or vectors, and a `<sort>` or `<shuffle>` whose values are all numbers, all maths, all texts, all booleans, all points or all vectors, now keep their values in one component, drawn as before, instead of making a copy of each value. A value written as text, as in `<sort>3 1 2</sort>`, makes no component at all. Such documents create fewer components, and a change that reorders a `<sort>`, such as typing into an input it sorts, is faster. Each value is still shown as its source shows it (its display settings, style, label, `renderMode`, whether it can be dragged, and hidden when its source is), a property of one such as `$c[2].anchor` is its source's, and a value written to one, as through `<mathInput bindValueTo="$s[1]"/>` or by dragging a collected or sorted point or vector, goes to its source. A `<sort>` orders points and vectors by a coordinate as before (`sortByComponent`, and `sortVectorsBy`), and a `<shuffle>` gives the same order for each variant as before. A `<sort>` mixing numbers and maths, or a `<sort>` or `<shuffle>` of components of a type built on one of these, such as `<interval>` or `<integer>`, makes copies as before. Some uses differ. A list among the components a `<collect>` gathers counts as its values, one by one, for `maxNumber` and for an index such as `$c[3]`; it counted as one item. `<collect extend="$c"/>` now shows the collected values; it showed nothing. These components now have the properties `numComponents` and `numValues`, the number of values. A `<collect componentType="math">` (or `number`, `text`) that gathers an `<interval>`, `<integer>` or other component built on that type holds it as a value of the type collected, so a `<collect componentType="interval">` of it finds nothing. A reference to one collected or sorted math shown with `renderMode="display"`, such as `$c[1]`, is shown inline. What is typed into `<mathInput bindValueTo="$s[$k]"/>` with `$k` past the last value is not kept, as for a `<numberList>`. Collected or sorted points, or vectors, share one number of dimensions, as in a `<pointList>`: among points in the plane, a point on a line is given a second coordinate of 0, and a coordinate past the dimensions of all of them, such as `$c.y` of points on a line, is blank for each point; it read nothing. A collected or sorted point or vector read by itself, such as `$c[1]` or `<vector extend="$c[1]"/>`, does not take its source's label, `fixed` or `draggable`, and a tail written to such a vector, as through `<mathInput bindValueTo="$c[1].tail"/>`, keeps its displacement, as for an entry of a `<pointList>` or `<vectorList>`. An `<updateValue>` whose target is a whole list, such as `target="$nl"`, or `target="$pl.x"` or `target="$pl.xs[2]"` of a `<pointList>`, writes each entry; it changed nothing.
- 20e1dfc: The items of a `<sort>` or `<shuffle>` are read one way by every check made when a document loads. A `<list>` holding a `<sort>` written as text (`<sort name="so">3 1 2</sort>`) now takes the type of its items, so `<list>$so <text>hi</text></list>` is an error for mixing numbers and a text (`doenet-e0076`), as `<sort>$so <text>hi</text></sort>` already was. Likewise `<list>$so</list>` is a list of numbers (it was a list of maths), and a `<sort>` of letters (`b a c`) beside a `<math>` in a `<list>` is the mixing error (it was a list of maths). An index into a `<sort>`, `<shuffle>`, `<select>` or `<collect>` (`$so[2]`) is one of its items: `<list>$so[2] $so[3]</list>` is a list of numbers with no warning that its type can't be read, and `<sort>$so[2] <text>hi</text></sort>` is the mixing error too. A `<repeat>` whose `for` holds such an index (`for="$sh[2] $sh[1]"`) gives its value the items' type, so a `<boolean>` of a `<shuffle>` shows as `true` or `false` in a `<list>` instead of a blank. Such an index beside an item of another type in `for` (`for="$sh[2] $t"`), or of a type other than the repeat's `type`, is now the error the whole `$sh` there already was (`doenet-e0081`). An index into items that are numbers and maths is a math, so `$sh[2]` of `<shuffle><number>1</number><math>x</math></shuffle>` no longer shows `x` as `NaN` in a `<list>`.
- b8fb65e: A tag made with `extend`, `copy` or `copyWithState` from something it can't be is now an error when the document loads, where several such tags loaded silently:

    - **A `<group>` made from a collection, or from one component that isn't a composite, is an error** (`doenet-e0065`). A collection is a `<repeat>`, `<repeatForSequence>`, a list (`<mathList>`, `<pointList>`, …), `<sequence>`, `<collect>`, `<sort>`, `<shuffle>`, or a `<select>` or other chooser that picks several: before, a group made from a repeat or a select of several showed nothing, with no message, and one made from a list, a `<sequence>`, a `<collect>`, a `<sort>` or a `<shuffle>` showed its items as the group's. One component that isn't a composite is a value, an input or an object (`<math>`, `<number>`, `<text>`, `<mathInput>`, `<answer>`, `<point>`, …) or a container (`<p>`, `<section>`, `<graph>`, `<problem>`, …): before, `<group extend="$m"/>` of a `<math>` showed the math, and one made from a `<choiceInput>` or an `<answer>` showed nothing, with an internal message about a state variable. The message names the forms that work: `<group>$r</group>` or `<group>$m</group>`, a group holding it, and `<repeat extend="$r"/>` or `<math extend="$m"/>`, the same component again, written with the attribute the author used. This holds also for a component named inside a section, a group, a case, an option or an iteration (`$sec.m`, `$outer[1].r`), for the value of a `<repeat>` whose `for` gives it one type (`$v`, `$r[1].v`), and for a property or an entry of a list, as what it gives: `<group extend="$m.value"/>`, `$P.x` and `$ml[1]` as one component (they showed the value), `$P.xs` and `$poly.vertices` as a list (they showed nothing). A `<group>` made from a group (or a `<module>`), an iteration (`$r[1]`), a pick, a `<conditionalContent>` or a one-pick `<select>` is unchanged, as is one made from another composite or from a property whose type the DoenetML does not decide.
    - **A `<repeat>`, `<select>`, `<collect>`, `<sort>` or other tag that makes its content itself, made from anything but the same tag, is `doenet-e0071`** however the source is written: `<repeat extend="$n"/>` of a `<number>` and `<repeat extend="$r[1]"/>` of an iteration were `doenet-e0065`, which named the source's type as though another type might work. It is now reported when the document loads also in a case that isn't true yet.
    - **`<sampleRandomNumbers extend="$s"/>` of a `<selectRandomNumbers>` is `doenet-e0071`**, as the reverse already was, in place of a misleading "invalid children" warning. So is `<sequence extend="$s"/>` of a `<selectFromSequence>`.
    - **An index into a `<conditionalContent>` is type-checked when the document loads**: `<point extend="$cc[1]"/>` of cases holding a text, and `<boolean extend="$cc[1]"/>` of cases holding a math, are `doenet-e0065`, as without the index. Before, they were `(0, 0)` with an "invalid children" warning, and a boolean with no message.
    - **A scalar tag made from an iteration, a group, a case or an option holding a list whose entries are written out (`1 2 3`) is decided by those entries**, as `<math extend="$ml"/>` already was: more than one, counting what is beside the list, is `doenet-e0064`. `<math extend="$r[1]"/>` of `<repeat name="r" for="1">$ml</repeat>` showed a blank with no message, and `<text extend="$r[1]"/>` of one holding `<mathList>1 2</mathList>` the entries run together (`1, 2`). The message gives an index that names one entry, such as `$r[1][1]`. A list of one entry is that entry, so a `<number>` made from an iteration holding `<booleanList>true</booleanList>` is `doenet-e0065`, as from a `<boolean>`; it was `NaN`.

- cd19ac6: A column of a `<tabular>` or a `<spreadsheet>` is written with one tag, `<column>`, in both. The separate `<col>` tag is gone; it was never in a release.

    A `<column>` lands at the column its `colNum` names, or one past the previous `<column>`, the same rule in both. So `<column colNum="3" hAlign="end" />` right-aligns the third column of a `<tabular>` without placeholders for the first two, and when two `<column>`s land at the same column, their settings merge, the later one winning where both set the same attribute.

    In a `<tabular>`, which is built row by row, a `<column>` sets only the width, alignment and borders of its column: any `<cell>` inside it is ignored, with a warning. In a `<spreadsheet>`, a `<column>` may hold cells as before, and only its `width` applies; `hAlign`, `topBorder` and `endBorder` are accepted there and have no effect. Every `<column>` of a spreadsheet now makes its column exist, even with no width and no cells, as an empty `<column />` placeholder does in a `<tabular>`.

- c1f245c: Cells core: an input's commit that changes nothing (the blur after an Enter, or the same value entered again) no longer fires `triggerWith` on what waits on the input.
- 1ab984d: Components that stopped the document no longer do, and a diagnostic a composite decides as its content changes goes away with its cause.

    - `<constrainToAngles>` and `<attractToAngles>` work again: a point moves to the nearest of the angles (with an optional `center`), or, for `<attractToAngles>`, only within its `threshold`. Before, any use of either stopped the document from loading.
    - `<collaborateGroups>`, `<collaborateGroupSetup>`, `<randomizedTextList>` and the inputs' `collaborateGroups` attribute are removed. None of them did anything, and each stopped the document. Now an unknown tag (`doenet-e0002`) or attribute (`doenet-e0004`), and the rest of the document loads.
    - A `<sum>`, `<product>`, `<mean>` or other operator of `<number>`s, one of them complex (`<number>2+3i</number>`), computes as it does for the same `<math>`s, rather than showing `[object Object]` or `NaN`, or stopping the document.
    - An `<intersection>` of more than two items (`doenet-w0055`) is reported only while it has them: an info when an item comes and goes with a value (in a case shown by an input, or from a repeat whose length is from an input), and a warning when they are written.

- 2a07964: A paragraph's `text` now follows a conditional content inside it when the content switches from a case with a string between its components to one without. For example, it switches from `<text>dog</text> mouse <text>cat</text>` to an else holding two texts. A reference such as `$p.text` used to keep showing the case's text.
- b0e5dff: Compound attribute and property names are camelCase (NAMES-2.2). The names some components declared in all lowercase are renamed, so they follow the convention of `xMin` and `numItems`:

    - `<regularPolygon>`: `circumradius` and `inradius` are `circumRadius` and `inRadius`;
    - `<line>`, `<bestFitLine>`, `<equilibriumLine>`: the properties `xintercept`, `yintercept`, `coeffvar1` and `coeffvar2` are `xIntercept`, `yIntercept`, `coeffVar1` and `coeffVar2`;
    - `<odeSystem>`: the properties `righthandside`, `righthandsides` and `righthandside1`, `righthandside2`, … are `rightHandSide`, `rightHandSides` and `rightHandSide1`, `rightHandSide2`, …;
    - `<pegboard>`, `<attractToGrid>`, `<constrainToGrid>`, `<slopeField>`, `<vectorField>`: `xoffset` and `yoffset` are `xOffset` and `yOffset`; `<attractToGrid>`, `<constrainToGrid>`: `zoffset` is `zOffset`; and `<attractToGrid>`'s `xthreshold`, `ythreshold` and `zthreshold` are `xThreshold`, `yThreshold` and `zThreshold`;
    - `<tabular>`, `<row>`, `<column>`, `<cell>`: `halign` is `hAlign`; `<tabular>`, `<row>`, `<sideBySide>`, `<sbsGroup>`: `valign` is `vAlign`; `<sideBySide>`, `<sbsGroup>`: `valigns` is `vAligns`, with entries `vAlign1`, `vAlign2`, …;
    - `<function>` and the function operators: `xscale` and `yscale` are `xScale` and `yScale`, as they already were on a `<graph>`.

    Before names became case-sensitive (NAMES-1.1), the camelCase spellings already worked, and the documentation taught several of them (`$line1.yIntercept`, `hAlign`, `circumRadius`); the documentation uses them again.

    - **An attribute** written the old way (`<cell halign="center">`) differs from the new name only in case, so for this release it is still applied, with a warning (`doenet-w0197`) that it will be an error in a later release.
    - **A property** written the old way (`$line1.yintercept`) names nothing, shown as a blank, with `doenet-w0104` suggesting the new spelling (`$line1.yIntercept`). So does an array entry written the old way, with the index form suggested (`$sbs.valign2` → `$sbs.vAligns[2]`).

    A new compound name is camelCase.

- a73ed71: What a reader enters in a case of a `<conditionalContent>` with more than one case (an `<else>` counts) is now kept when another case becomes active and comes back, and through a reload. It used to go back to its starting value; a `<conditionalContent>` with a single case already kept it. A copy of a `<conditionalContent>`, or of something named in one of its cases, that is made from a different case after a reload no longer takes what was saved of the other case's components, which could put a number into a `<textInput>`.
- cfe9682: Cells core: a copy of an answer, and an answer in an extend or a copy of a section, records the value its award's `referencesAreResponses` names at its own submit: its `submittedResponse` is no longer blank (#3705).
- cfe9682: Cells core: a copy of an `<award>` whose `<when>` holds a plain `<math>` (`<math>$n</math> = 3`, `<math extend="$mi" simplify/>`) is no longer refused: the math is read as its content under the copy, so the copy grades its own answer's submission. An answer in an extend of a section that reads its input only through such an attribute records it at its own submit (#3705).
- 65d776c: Copies and extends of composites: what is written on them applies, or is reported.

    - **`condition` written on a `copy` of a `<conditionalContent>`** written with no `<case>` is the condition of its content, so `<conditionalContent copy="$c" condition="true"/>` shows `$c`'s content, where it showed nothing. On a copy of a `<conditionalContent>` with `<case>` or `<else>` children, it is ignored with warning `doenet-w0079`, as it is on the tag written whole.
    - **`valueName` and `indexName` written on a `copy` of a `<repeat>` or `<repeatForSequence>`** name that copy's values and indices, both in what it copies and in children written in it: `<repeatForSequence copy="$r" valueName="u"><number>2$u</number></repeatForSequence>` doubles each value, where it showed `NaN` or the first value each time.
    - **`replacement` written on a `copy` of a `<substitute>`** is of the substitute's `type`, so a math copy loads and a text copy shows `z+1`, where the math one failed to load and the text one showed `NaN+1`.
    - **A child written on a `copy` or `extend` that the component would not use** gives a warning: on an extend, `doenet-w0169`, and on a copy, the new `doenet-w0190`. This covers a `<math>` beside a `<matrix>`'s rows or its own `<math>`, a `<curve>`'s functions beside its `through` points and its `<bezierControls>` without them, and the value of an input written on its extend. A `<function>`'s formula, a `<matchesPattern>`'s expression and an `<orbitalDiagram>`'s diagram written on a copy apply, as the last one written; on an extend they are ignored. `<point copy="$pl[1]">(7,8)</point>` is at (7,8), where it kept the list entry's coordinates.
    - **A `<sequence>` written with `extend` or `copy` of something other than a sequence** no longer stops the document from loading. It is the new error `doenet-e0071` when it is made from a property (`$s.value`), from an entry of a list (`$s[1]`), from an iteration holding more than a sequence, or from anything else that is not one sequence, as are `<sampleRandomNumbers>`, `<selectPrimeNumbers>`, `<samplePrimeNumbers>`, `<sampleMultivariateRandomNumber>` and `<sortIndices>`, each of which makes its values from its attributes. A `<conditionalContent>` or `<select>` holding one sequence in each case or option can still be extended as a sequence, and is missing (`＿`) while it holds none, where that stopped the document from loading. Through an index that names nothing, it is missing (`＿`).
    - **`<point extend="$ci"/>` of a `<choiceInput>`** is decided again as the selection changes: missing, with `doenet-i0053`, while the selected choice is not a tuple, and the point again when it is, as for a `<mathInput>`.
    - **An attribute written empty that needs a value** (`<repeat for="">`) is the coded error `doenet-e0072`, which says to write a value. A component in error beside one math in a `<group>` is missing, so `<point extend="$g"/>` is made from the math, where it was `(0, 0)`.

    Closes #2217. Closes #2211. Closes #2216. Closes #2486. Closes #2501. Closes #2488.

- b1c9cbb: A random child added to a copy, such as the `<selectFromSequence>` in `<p copy="$a"><selectFromSequence/></p>`, now keeps its value when a component holding the copy, such as a `<section>`, `<group>` or `<div>`, is copied with `copy`, including when the copy is inside a `<repeat>` or `<repeatForSequence>` there. It used to choose a new value in the container's copy, while the values copied from the copy's source were kept. For the same reason, a `<pretzel copy>` with added problems inside a copied container now keeps its problem order and the random choices in the added problems.

    The added child also keeps its value when a page is loaded again with the variant it generated. Before, it could take the value of the next random component on the page, and a `<pretzel copy>` with added problems could change its problem order.

    The variant a page generates now includes the variants of children added to copies. A variant saved for such a page before this change can give its added children different values when loaded again. On a page that copies a container holding such a copy, the same variant index can now give the added child and the random components after it in the container different values than before.

    Closes #2345 and #2350.

- 7ddb6c2: `copy` writes its source's DoenetML again, and the new `copyWithState` duplicates its source with its state (COPIES-1.1). This is a backward-incompatible change to what `copy` makes.

    - **`<T copy="$x"/>` starts fresh**, as if `x`'s DoenetML were written there: it carries none of the reader's changes and none of `x`'s random choices. `<mathInput copy="$mi"/>` starts at `mi`'s prefill, and `<point copy="$P"/>` where `P` was written, whatever the reader did to them. A random component in it, such as a `<select>`, `<selectFromSequence>`, `<shuffle>` or a `<choiceInput shuffleOrder>`, makes its own choices, so two copies of one source differ; they are fixed for a given variant and kept through a reload. A copy of a choosing tag chooses again: `<select copy="$x" numToSelect="4"/>` makes four new picks. Each `<module copy="$m"/>` draws its own values, and a `<repeat copy="$r"/>` makes its iterations as written, with their own choices. A copy of an `extend` or of a `copyWithState` also starts as the source was written. A `copy` keeps no snapshot of its source; its components save their own state, as written content's do. It still keeps what it was made from through a reload, such as the case of a `<conditionalContent>` it copies part of, and a copy of a property or a list entry holds the value it had when made, also through a reload.
    - **`<T copyWithState="$x"/>` is what `copy` was**: it starts with `x`'s current state and random choices, however deeply nested, and keeps that snapshot through a reload. Appearance attributes, `disabled` and `fixed`, and other attributes written on it still apply and take precedence over the carried state.
    - **On a `copyWithState`, an attribute that decides what a choosing tag chooses is an error** (`doenet-e0068`), whatever its value, as `numToSelect`, `withReplacement`, a range, `exclude`, a sampler's `numSamples` or distribution, a `<choiceInput>`'s `shuffleOrder` or a `<pretzel>`'s `mode`. So is adding options (`doenet-e0069`): an `<option>` to a `<select>`, a child or text to a `<shuffle>`, a problem to a `<pretzel>`, or a `<choice>` to a `<choiceInput>` that shuffles its choices. Each says to use `copy`. Other children, such as a `<label>` or `<shortDescription>` added to a `<choiceInput>`, are allowed.
    - **A `copyWithState` of a `<module>` whose written module attribute reaches a nested choice** (`<module copyWithState="$m" k="4"/>` where `k` sets a nested `numToSelect`, directly or through another component in the module) keeps the carried choices, with a warning that says to use `copy` (`doenet-w0186`). The module attribute itself takes the written value, and a `copy` of that `copyWithState` chooses again from the module attributes written on it.
    - **A `copyWithState` of a URI** (`copyWithState="doenet:…"`) behaves as `copy`, with a warning that says to write `copy` (`doenet-w0185`), as a loaded document has no state to carry.
    - The language server knows `copyWithState`, including for the attributes of a `<module copyWithState>`.

    Closes #2459.

- 192bf3b: `link`, `createComponentOfType`, `numComponents`, `uri`, `createComponentIdx`, `createComponentName` and `copyInChildren` are no longer treated specially when written on a component with `copy` or `extend`. They were settings of the internal copy DoenetML makes for `copy` and `extend`, and an author's attribute of the same name was taken for one of them. Whether a component is linked to what it names is said by `extend` or `copy` alone. Each is now an attribute like any other name the component does not have. For example, `<point extend="$P" link="false"/>`, a v0.6 idiom, is now linked like any other `extend`, where it used to make an unlinked copy; write `copy="$P"` for that. `<module copy="$m" link="x"/>` now passes `link` on to a module attribute named `link`, where it used to be taken by the copy, and `LINK="false"` on a copy no longer reports `Cannot repeat attribute link.`

    - An attribute whose name starts with `_` is now an error, `Invalid attribute "_x". Attribute names cannot start with an underscore.`, and is removed, as a component or `name` starting with `_` already is. Such names are kept for the settings DoenetML sets itself.
    - `<group>` and `<module>` no longer take `createComponentOfType` or `numComponents`. On a `<group>`, each is now an invalid attribute. On a `<module>`, each can now name a module attribute.
    - `removeEmptyArrayEntries` on an extend of a list now applies in any letter case. Written as `RemoveEmptyArrayEntries`, it used to be reported as an attribute the list does not take.

    A `<moduleAttributes>` child named like a camel-cased attribute of `<module>` itself, such as `asList`, now gets the same warning as one named `hide` or `rendered`: the name is already taken, and the child keeps its own value. Before, setting that attribute on the module or on a copy of it stopped the document with `A module attribute that isn't an existing attribute must be unresolved!`. One named `isResponse` or `isPotentialResponse` was instead taken as a module attribute when set; it now gets the warning too, as the rule for a module's own attribute names says. The editor no longer offers a module attribute named `isPotentialResponse`, `modifyIndirectly` or `permid` on a copy of the module either, as the runtime ignores it.

    Closes #2326. Closes #2330.

- 81142bf: References in a copy's attributes now resolve as they would outside the copy.

    Previously, `$h` in `<section copy="$S" hide="$h" name="S2" />` found the `h` inside the copied section, not the `h` where the copy is written. To reach a component inside the copy, reference it through the copy's name, as in `hide="$S2.h"`.

- 736b9d1: A `variable` or `derivVariable` written on a copy now replaces the source's `variables` or `derivVariables`, as it already did on an extend: `<function copy="$f" variable="t"/>` of a function of x and y is a function of t. Likewise, a `displayDecimals` or `displayDigits` written on a copy of a prop or a list entry (`<math copy="$P.x" displayDecimals="1"/>`) now replaces the other as given by the source, as on an extend.

    A `<module>` copy that writes `displayDigits` or `displayDecimals` no longer discards the other as written on its source: on a module they are two independent attributes.

- d498aea: What a copy given children makes, how an angle reads a text, and the values and messages left over from the rules on which value a tag may be made from. These are breaking changes for documents that relied on the old behavior:

    - **Children written on a `copy` of a value or an object are its content, in place of the source's.** `<number copy="$n">5</number>` of `2` is `5` (it was `25`), `<math copy="$m">y</math>` is `y`, `<text copy="$t">there</text>` is `there`, `<mathList copy="$ml">3</mathList>` is the list `3`, a `<matrix copy="$M">` given rows or a `<math>` has those (its rows were appended, and a `<math>` beside them ignored with a warning; a `<math>` written beside rows on the copy is warned of once, as on a matrix written without `copy`), a `<piecewiseFunction copy>` given a piece has only that piece, and `<point copy="$P">(3,4)</point>` is at (3,4) also when `P` was written `<point><math>(1,2)</math></point>`, where it stayed at (1,2) with a warning. The copy keeps its source's attributes. A `<label>`, `<shortDescription>` or `<description>` written on it replaces only the source's, and one not written comes from the source. A constraint written on it (`<point copy="$P"><constrainToGrid/></point>`) is added beside the source's and keeps the source's coordinates, and a child the copy ignores with a warning (a `<bezierControls>` on a copy of a curve with no `through` points) leaves the source's content. Children written on a copy of a container (a `<p>`, a section, a `<graph>`, a `<group>`) are still added after the source's, and an `<answer>`'s, a `<choiceInput>`'s or a `<triggerSet>`'s too.
    - **An `<angle>` reads a text as a math.** `<angle extend="$t"/>` of a text `x` is `x` radians, and `hello` makes what `<math extend="$t"/>` makes; it was missing, as a text was read as a number. It is missing with an info (`doenet-i0053`) only while that math is a tuple, a list, a set or an interval.
    - **A `<number>` holding a text that isn't a number is missing, with an info** (`doenet-i0053`, "This `<number>` reads the text “hello”, which isn't a number"), as `<number extend="$t"/>` is; `<number>$t</number>` was a silent `NaN`. An unlinked `<number copy="$t"/>` of a text whose content is live (`<text>$ti</text>`) now follows it, as `<number>$ti</number>` does; one made while the text wasn't a number stayed missing for good.
    - **What stands in as a value is judged through a composite.** `<number>$cc</number>` of a `<conditionalContent>`, `<group>` or `<select>` showing a `<line>`, or `<number>$r[1]</number>` of a repeat of lines, is a blank with a warning naming `$cc.slope` (`doenet-w0203`), as `<number>$line</number>` is; it was a silent `NaN`. A `<boolean>` of a `<label>` shown that way is a blank suggesting a comparison; it was a silent `false`. A `<boolean>` holding an `<ion>` or an `<m>` says it is read as a math or a text, and suggests no comparison; it said it was a text.
    - **Writing back.** A `<mathInput>` holding `$a` of `<angle extend="$m"/>` edits `m`, and one holding an angle given `radians` or `degrees` edits what is written there (it changed nothing); an angle measured from points or lines is still not changed, and an input bound to `<number extend="$ti"/>` of a `<textInput>` or a `<text>` writes the number to it; typing something that isn't a number (`x`) leaves the text as it was, and the input snaps back.
    - **Messages.** A list's `extend` given children is reported once (`doenet-e0057`), not also with a warning for each child, and the list it suggests keeps the children entries of their own (`<mathList>$ml $b</mathList>`; `$ml$b` would be one entry). A `<label>` on a `<matrixInput>`'s extend no longer warns that it is ignored (it is applied). An extend of a `<slider>`, `<codeEditor>`, `<subsetOfRealsInput>` or `<orbitalDiagramInput>` given children suggests `copy`, as an input's does. One of `<isNumber>`, `<isInteger>`, `<isBetween>`, `<matchesPattern>` or `<hasSameFactoring>` suggests no form ("An `extend` of `$a` is the same `<isNumber>`, so it takes no children"). Children holding a backtick are quoted as `…`, and `<boolean extend="$b">= false</boolean>` suggests `<boolean>$b = false</boolean>`, not `$b and = false`. `<booleanInput extend="$P"/>` of a point is the plain `doenet-e0065`, with no input suggested; it suggested `<booleanInput>$P</booleanInput>`, which gives a blank.

    Closes #2677.

- 4ec1c16: Coordinates written as a child of a point `copy` or `extend` now set its coordinates, as `xs` does. Before, `<point copy="$P">(3,4)</point>` and `<point extend="$P">(3,4)</point>` were at `P`'s coordinates, and the `(3,4)` was ignored, with an "invalid children" warning; now each is at (3,4), as `<point copy="$P" xs="3 4"/>` is, at load and after `P` is dragged. More generally, the children written on a `copy` or `extend` now get the sugar of the tag's type before they are added, as the children of a tag written on its own do. So `<vector copy="$v">(3,4)</vector>` is (3,4) and `<sum copy="$s">3</sum>` adds 3 to the sum, where each child was ignored in the same way, and the child of an input copy binds its value, as `bindValueTo` does: `<mathInput copy="$mi">$x+1</mathInput>` is bound to `$x+1`, where `main` bound it to `$x` alone. A child the copy does not read once it is sugared, as `x^3` in `<function copy="$f">x^3</function>`, which becomes the function's `<math>`, is now ignored as that `<math>` written out is, with no warning.

    Closes #2395.

- b2c5065: Copies and extends: a matrix's math, a substitute's type and child, a function's formula written as a reference, and what is shown when what a copy is made from changes.

    - **A `<matrix>` uses one `<math>` child, the last one written.** `<matrix><math>$A</math><math>$B</math></matrix>` is `B`, with the new warning `doenet-w0194`, where it was a 1×1 matrix holding the product `A B`. A `<math>` beside `<row>` or `<column>` children is ignored with the same warning, where it was ignored silently. So a `<math>` written on a `copy` of a matrix replaces its source's: `<matrix copy="$M"><math>$A - $B</math></matrix>` is `A − B`, where it was ignored with `doenet-w0190`, and so does plain text or a reference written on it (`<matrix copy="$M">$B</matrix>`). On an `extend` it is still ignored, with `doenet-w0169`. Plain text in a matrix (`<matrix>1 2</matrix>`) is one `<math>`, as before.
    - **`type` written on a `copy` of a `<substitute>`** reads the source's content, `match` and `replacement` as that type: `<substitute copy="$t" type="math"/>` of a text substitute, and the reverse, load and substitute, where they stopped the document from loading. A value written to a `<substitute>` with no `match` (as by `<mathInput bindValueTo="$s"/>`) is written to its content, where it was lost.
    - **A child written on a `copy` of a `<substitute>`** replaces its source's: `<substitute copy="$s">x+2</substitute>` substitutes into `x+2`, where it kept the source's content silently.
    - **A `<function>` whose formula is a reference** (`<function name="f">$m</function>`) has it recognized as its formula: a formula written on its copy replaces it, and one written on its extend is ignored with `doenet-w0169`, where the copy kept the source's formula and the extend ignored it with no warning. A reference written on a copy (`<function copy="$g">$m3</function>`) replaces the source's formula too. A reference written on a copy of another tag is matched the same way, as what it names: `<curve copy="$c">$f</curve>` of a curve with `through` points ignores the function `$f` with `doenet-w0190`, where it was unused with no warning.
    - **A `<repeat>`, `<select>`, `<collect>`, `<sort>` or other tag that makes its content itself, written with `extend` or `copy` of a property** (`<repeat extend="$s.value"/>`) or of an entry (`$l[2]`), is the error `doenet-e0071`, which says to write the reference bare. Of a property holding several values, such as `$s.value`, it showed nothing, with no error; of one holding one value, or of an entry, it was the error `doenet-e0065`.
    - **A component in error beside others in a `<group>`** is left out of a tag made from the group also when it appears later: `<point extend="$g"/>` of a group holding a math and a `<conditionalContent>` that comes to show a `<repeat for="">` stays the math's point, where it became `(0, 0)`.
    - **`<point extend="$ci"/>` of a `<choiceInput>`** is missing (`＿`), with the new info `doenet-i0061`, while no choice is selected or more than one is, where it was `(0, 0)` or the first selected. So is a `<point>` made from an `<answer>`'s `currentResponses` or `submittedResponses` while it holds none or several, or from a `<tally>`'s `categories` while it holds none, where it was `(0, 0)`; from a tally's `categories` holding several it is the error `doenet-e0065` when the document loads, as with one, where it was `(0, 0)`. A `<point copy>` of these is decided when it is made, as one copied from a `<mathInput>` is: made while nothing is selected, it stays missing, where it became the first selection's value. With a text among a choiceInput's choices it is the error `doenet-e0065` when the document loads, also while nothing is selected.

    Part of #2546.

- ef87be6: A copy's references keep their referents. A reference inside content made by
  `copy=` keeps meaning what it meant in the source instead of being looked up
  again by name where the copy lands. A reference to a component outside the
  copied content keeps that component, so a component of the same name near the
  copy no longer captures it or makes it ambiguous. This also applies to an
  attribute pasted by a copy of a copy, and to the attributes a copy of a property
  or of a list entry takes from its source, such as the `fixed`, `fixLocation` or
  `displayDigits` that `copy="$l[2]"` takes from the list, or the `simplify` that
  `copy="$m.value"` takes from the math. A reference to a component inside the
  copied content points at the copy's counterpart, including one written through
  the copied component's own name (`$P.h` inside `<p name="P">`, `$l.h` inside a
  list `l`). In a copy of repeat content, a reference such as `$i` now shows its
  iteration's value instead of nothing.
- a53fbb9: A copy of an `extend` keeps the referents of the extend's source. A reference
  in the copy to a component outside what was extended now points at the
  component the original points at, instead of at a component of the same name
  next to the `extend`. This holds along any chain of copies and extends, and
  also for the content of a `<repeat>`, `<conditionalContent>` or `<select>`
  that is extended (with no change to its content) or that sits inside what was
  extended. A copy of part of an `extend`, such as `<p copy="$gB.p"/>` where
  `gB` extends a `<group>`, keeps a referent elsewhere in the `extend` too,
  instead of finding a component of the same name next to the `extend` or next
  to the copy. In a copy of an `extend` of a `<group>`, a reference to another
  component inside the group, such as `$g.x` inside `<group name="g">`, now
  points at the copy's own `x` instead of the original's.

    A reference to a module attribute through an `extend` of a `<module>`, such
    as `$me.a` where `<module name="me" extend="$m"/>` and `m` declares `a` in its
    `<moduleAttributes>`, now finds that attribute instead of showing nothing (or
    `NaN`). A copy of content inside such an `extend` keeps it too.

- 9c6388a: A `copy` of an `extend` of a point or vector whose coordinates are written with references, such as `<point copy="$Q"/>` where `<point name="Q" extend="$P"/>` and `<point name="P">($a, 0)</point>`, now behaves as the DoenetML of `P` pasted in its place: it follows `$a`, and dragging it changes `a`. It used to hold the coordinates `P` had when it was copied. A `copy` of an `extend` of a vector or a ray, of an entry of a `<sort>` of vectors, or of a `<repeat>` of vectors or rays, no longer fails to load.
- 72758dd: A `copy` of one point or vector of a `<pointList>`, `<vectorList>`, `<collect>`, `<sort>` or `<shuffle>`, such as `<point copy="$pl[1]"/>`, now starts at that entry's coordinates (and a vector at its tail) instead of at the origin. It also has the label of the point or vector it comes from, and a vector keeps its `headDraggable` and `tailDraggable`. As with any `copy`, it then moves independently of the list.
- f241a72: A `copy` or `extend` of a `<collect>` of values inside an `extend` now shows what the
  `<collect>` collects, instead of nothing with the warning "No source found for
  collect". For example, with `<group name="gB" extend="$A.g"/>` where `A.g`
  holds `<collect name="x" componentType="text" from="$h"/>`,
  `<collect copy="$B.gB.x"/>` and `<collect extend="$B.gB.x"/>` now show the
  same as `$B.gB.x`. Attributes set on such a copy, such as `maxNumber`, apply
  to what it collects. Likewise, a `copy` or `extend` of a `<shuffle>` of
  values inside an `extend` now shows the values in the order that `<shuffle>`
  shows them, instead of shuffling them again.
- 7c2bb1f: A copy of a component that holds a reference to itself, such as `<section name="S2" copy="$S"/>` for a section `S` containing `$S`, or `<point copy="$P"/>` for a point `P` whose label contains `$P`, no longer stops the document from loading with "Seem to have an infinite loop while calculating replacement changes". The document now loads as it does without the copy: the copy shows what the original shows, and the rest of the document renders. A reference that is circular, like `$S` in `S`, is reported as a circular dependency. In a label, where the reference stands for the point's value, the copy's label shows the copy's coordinates.

    Closes #2405.

- 959861a: A `copy` now shows the same thing after a reload as before it, in two cases where it used to be made again from the document as it was at the reload:

    - **A copy written as a different tag**, such as `<point copy="$m"/>` of a math. If the copy was made while the math's value was a tuple, it still shows the point after a reload, even if the value isn't a tuple anymore. If the copy showed nothing, it still shows nothing.
    - **A copy of a `<conditionalContent>`**, such as `<group copy="$cc"/>`. It is made again from the case it was made from, with the reader's edits, even when another case is active at the reload. If no case was active when it was made, it still shows nothing.

    The same holds for a copy that is removed and made again without a reload, such as one inside a `<conditionalContent>` whose case is left and then shown again.

    Saves made before this change don't hold this information, so a copy restored from one of them is made as before.

    Closes #2441.

- 82270fd: The rest of what a copy given children makes, and some values and messages left over from the rules on which value a tag may be made from:

    - **A list copy given entries adds them after its source's.** Lists hold a set of like things, as a container does: `<mathList copy="$ml">3 4</mathList>` of `<mathList name="ml">1 2</mathList>` is `1, 2, 3, 4` (it was `3, 4`), and so for `<list>` and every typed list. A `<matrix>`'s `<row>` or `<column>` and a curve's `<controlVectors>` are not collections, so their copies given children still replace the source's (`<row copy="$r">5</row>` is the row `5`). The source's entries are copied as they were, unlinked, and a name among them names the copy's entry (`$L2.h` of an entry `h` of `L`; it was a blank). A child the list doesn't take, such as a `<circle>` or a `<label>` in a `<mathList>`, is left out with a warning, as in the list written alone, and the source's entries stay.
    - **A list's `extend` may be given entries.** `<mathList extend="$l">3 4</mathList>` of `<mathList name="l">1 2</mathList>` is `1, 2, 3, 4`: `l`'s entries, shared (an edit of one reaches `l`), then its own, as `<mathList>$l 3 4</mathList>` is; it was an error (`doenet-e0057`). Its `numItems` is its own (4), a name among `l`'s entries reaches `l`'s, and a write to it as a whole keeps its count. A `<label>` or `<shortDescription>` on it is read as in that list too (left out with a warning in a `<mathList>`, an entry in a `<textList>`), no longer an error. This holds for a list made from any collection: `<list extend="$s">3</list>` of a `<sequence>`, `<sort>`, `<shuffle>`, `<collect>` or `<repeat>`, or of `$P.xs`, is its items then `3`. The extend of a `<sequence>`, `<sort>`, `<shuffle>` or `<collect>` itself given children is still an error, which now suggests `<list>$s 3</list>`.
    - **A tag whose children are a set of like things it holds adds children on a copy, as a container does.** `<considerAsResponses copy="$c">` and `<annotations copy>` given children keep their source's and add the written ones after them; they held only the written ones. `<answer>`, `<choiceInput>`, `<triggerSet>` and `<constraintUnion>` copies add children as before.
    - **A child a copy doesn't take replaces nothing.** `<number copy="$n"><point/></number>` of `2` is `2`, with a warning that the `<point>` is an invalid child (it was `NaN`, with no warning). So is a `<label>` written on a copy of a tag that takes no label (`<text copy="$t"><label>L</label></text>` of `hi` is `hi`; it was `hiL`).
    - **A composite written in a value tag is judged as what it shows.** `<number><conditionalContent>…<line/>…</conditionalContent></number>` is a blank with a warning naming the line's slope (`doenet-w0203`), as `<number>$cc</number>` is; it was a silent `NaN`.
    - **Writing back.** Typing something that isn't a number (`x`) into an input bound to an entry of a `<numberList>` made from a text input leaves the text input as it was, and the input snaps back; it wrote `NaN` to it.
    - **Angles.** An angle made from a text holding LaTeX without `isLatex` (`\frac{\pi}{2}`) is still the blank `<math extend="$t"/>` makes, now with an info saying the text can't be read as math (`doenet-i0053`). An angle's `degrees` after an edit through `radians` to a multiple of π is exact (`60`, not `60.00000000000001`).

    Closes #2707.

- 2a96231: A document or aggregating section with nothing scored (no answers, or every answer `weight="0"`) now has a `creditAchievedIfSubmit` of 1 rather than `NaN`, matching `creditAchieved`. The `NaN` no longer spreads to the containers around it, and a section-wide check work over only weight-0 answers records a credit of 1 in its `submitted` event. `gradeState` in `@doenet/doenetml-headless` reports these documents with a credit rather than `NaN`.
- cfe9682: An `<award>`'s `credit` written as text that is no number (`credit="abc"`) is now a warning at the attribute, `doenet-w0271`, in both cores, and the award gives no credit. The cells core no longer refuses such an answer (#3734).
- b9df465: Graph a function taken from a `<curve>`'s `fs` without crashing the document.

    A function from a curve, such as `$c.f1`, `$c.fs` or `<function extend="$c.f1" />`, took down the whole document when it was in a `<graph>`, and reading its `minima` or `maxima` threw. The same happened with `<equilibriumCurve>`. Its `domain` is now the curve's parameter interval, as for any other function of one input, so it graphs and reading its `minima` or `maxima` no longer throws.

    Closes #2075.

- a19c477: A circular dependency found while a document loads no longer stops the document (DIAGNOSTICS-2.5). The checks made when a document loads find most cycles from the DoenetML, but some shapes they don't predict stopped the whole document with "Circular dependency involving these components".

    - **The document now loads with the cycle as an error.** When a circular dependency stops the document as it loads, one component the author wrote on the cycle is blamed: a reference to the number of a section on the cycle (`$s.sectionNumber`, `$s.title`) if there is one, also one written in an attribute the cycle runs through (`hide="$s.sectionNumber=1"`, not a `displayDigits` beside the `hide` that makes the cycle), else the first reference or composite in the order written, else the first component written. The document is built again with it as a circular-dependency error (`doenet-e0005`) where it is written, and the rest renders. When the component blamed is no reference, a reference written in it to a component on the cycle is the error instead, preferring one written inside another component on the cycle, so `<point name="P">($P.x+1, 2)</point>` is an error at `$P.x`, also in a `<repeatForSequence>` that shows `$P.y` before it. A reference in an attribute that is the error leaves the component it is written in unshown, as a cycle the load-time checks find in an attribute does. A reload gives the same error.
    - **Shapes this covers** include, before a section `s`: a path whose value reads its number (`$r[1].x` of a `<point>($s.sectionNumber,1)</point>`, `$cc.q.x`, `$sel[1].q.x`), `$cc.hidden` with `hide="$s.sectionNumber=1"`, `$r.numIterations` of a repeat holding a `<conditionalContent>` that reads the number, `$g` of a `<group>` holding a section and such a `<conditionalContent>`, `$cc.q` reached through an inner `<conditionalContent>` that reads the number (in each of these, the error is at the reference to the number), and a `<collect>` of sections that ran away; and anywhere: a composite in a section that reads the section's own `$s.title`, `$cc.q.title` of a section in a branch, a `<collect>` inside the `<group>` it collects from, and properties and coordinates that read themselves (`<number name="n">$n.hide</number>`, `<line name="l" through="(0,0) ($l.slope+1,3)"/>`).
    - **Still stops the document:** a document with two such cycles (the document is built again once), and a cycle that appears only after an interaction.

- 35120de: Fewer false circular-dependency errors around a section's number, and more documents with cycles load (DIAGNOSTICS-2.5).

    - **A section's number and a `condition`.** A reference to a section's number (`$s.sectionNumber`, `$s.ownNumber`, `$s.title`) inside a composite before the section is a circular-dependency error (`doenet-e0005`) found when the document loads only when it can change how many sections the composite makes, such as a `<repeatForSequence>`'s `from`, `to` or `length`, a `<repeat>`'s `for`, a `<select>`'s `numToSelect`. One in a `condition` of a `<conditionalContent>` or a `<case>`, or a `selectWeight`, can only switch which case is shown, so it is no longer reported when the document loads. If the document settles, it loads with no error: `<group><conditionalContent condition="$s.sectionNumber = 2"><section/></conditionalContent></group>` before `s` was an error, and now loads with `s` numbered 1. If it never settles, the loop is reported at the `<conditionalContent>`, or at the reference to the number as before.
    - **More than one cycle.** A document with two or more independent circular dependencies that the checks made when it loads don't find no longer stops: each is a `doenet-e0005` where it is written, and the rest renders. A document with more than five such cycles still stops.
    - **In a chain of copies,** the error is at the copy that writes the attribute the cycle runs through. With `<number extend="$k" name="n"/>` and `<number extend="$n" name="m" hide="$m.hidden"/>`, the document stopped, and is now an error at `m` only.
    - **Within one attribute,** a reference to a section's number that the cycle doesn't run through is no longer blamed. In `<number name="n" hide="$s.hidden and $s.sectionNumber=1">` with `<section name="s" hide="$n.hidden"/>`, the cycle runs through `$s.hidden`, and the error was at `$s.sectionNumber`; it is now at `$n.hidden`.
    - **A reference to a section's number in an index** (`hide="$l[$s.sectionNumber] > 1"` on a `<conditionalContent>` read by `$cc.hidden` before `s`) stopped the document even though it was the one blamed; it is now a `doenet-e0005` there, and the rest renders.

- d656d04: More reference cycles are reported when the document loads, as a circular-dependency error (`doenet-e0005`) at each reference on the cycle, while the rest of the document renders. They are found in every case of a `<conditionalContent>` and every option of a `<select>`, whether shown or not, so the same errors are there before and after a reader changes the case, and in every variant. Before, each of these stopped the document, when it loaded or when the case holding it was shown, or was reported only once it was reached:

    - a property made from what is written in the tag: `<number name="n">$n.value</number>`, `<text name="t">$t.value</text>`, `<p name="q">$q.text</p>`;
    - an input's starting value: `<mathInput name="mi" prefill="$mi.value"/>`, and its `bindValueTo`, a `<choiceInput>`'s `preselectChoice` and a `<slider>`'s `initialValue`;
    - an attribute of a `<sequence>`, a `<selectFromSequence>`, a `<select>`, a `<repeat>`, a `<conditionalContent>` or a sampler that reads what it makes: `<sequence name="a" from="1" length="$a[1]"/>`, `<selectFromSequence name="a" from="1" to="10" exclude="$a[1]"/>`, a `<case>`'s `condition`, an `<option>`'s `selectWeight`;
    - an index read by the component it picks from: `<number name="i">$l[$i]</number>`, and an index into a `<mathList>` or a `<numberList>` in it (`<mathList name="l">1 $l[1]</mathList>`);
    - a name every case of a `<conditionalContent>` or every option of a one-pick `<select>` declares. In a `<select>`, the variant that picked the option on the cycle used to fail to load. Such a name written inside one of the cases or options names what that case or option declares, as it is there only while that one is shown, so the cases reading each other's names (`<math name="x">$cc.y</math>` in one case, `<math name="y">$cc.x</math>` in another) are not a cycle;
    - a tag whose content is its children, such as a `<p>`, a `<section>`, a `<div>` or a `<li>`, holding a reference to itself (`<p name="q">a $q</p>`), now in a case not shown too;
    - a tag written with `copy` or `copyWithState` of what it is in (`<group name="g"><math copy="$g"/></group>`), as the `extend` form already was.

    A `<section>` whose `<title>` holds a reference to the section (`<title>T $S</title>`) now shows its default title ("Section 1"), as a title holding any error found at load does, where it used to show the title without the reference.

    A `<math>`, a `<text>` or a `<boolean>` holding an index that reads it (`<math name="i">$m[$i]</math>`) used to load, where shown, with the error at the reference in the index only, that reference shown blank (a `<boolean>` holding only it, false) and a warning that the index did not work out to a number (`doenet-w0163`). The tag is now that error, with the error at both references, and no warning.

    An index into a math written with `extend`, in it (`<math name="m2" extend="$m">$m2[1]</math>`), is now that error, where the document used to fail to load with an internal error.

    Not every property and attribute is covered. A cycle through one that is not (`<math name="m" simplify="$m=1">`), through a function (`$$f($n)`), through an index into a `<repeat>` in its own template, through a reference in a point's or an input's `<label>`, or through both a `<mathInput>`'s `prefill`, `prefillLatex` or `bindValueTo` (a `<matrixInput>`'s `prefill` or `bindValueTo`, a `<choiceInput>`'s `preselectChoice`) and an index into a `<mathList>` or a `<numberList>`, is still reported, or stops the document, when it is reached. An input starting from an index into a list that holds it (`<mathList name="l">1 $mi</mathList><mathInput name="mi" prefill="$l[1]"/>`) is valid, and stays so.

    The v0.6-to-v0.7 converter leaves the `<copy>` tags of a document holding a reference cycle found at load as they are (`copy/could-not-load-document`), so it now does so for these cycles too, including one in a case not shown (`<p name="q">a $q</p>`), whose `<copy>` tags it used to convert. The rest of such a document is converted, as before.

    Closes #2473.

- 7548d02: Every collection has a `numItems` property: the number of items an index selects among. That is the entries of a list (`<mathList>`, `<pointList>`, …), a `<sequence>`, the random selectors and samplers that pick several, the list operators (`<cumulativeSum>`, …), `<functionIterates>`, the components a `<collect>` collects, what a `<sort>` or `<shuffle>` reorders, the iterations of a `<repeat>` or `<repeatForSequence>`, and the picks of a `<select>` that picks several. (A `<conditionalContent>`, and a chooser that picks one, is not a collection and has no `numItems`.) It is the collection's own, so it wins over a property of the same name of its items, written in any case (`$s.numitems`); an item that is itself a collection is reached by index (`$r[2].numItems`). The lists you write keep `numComponents`, and `numPoints`, `numVectors`, `numIntervals` and `numValues` where they had them.

    A `<collect>`, `<sort>` or `<shuffle>` of values gives the same properties whichever way it is built. A count or setting it took from the list it is built on now names nothing, with the usual warning, as it does after a `<collect>` of paragraphs: `$c.numPoints` and `$c.numComponents` of a collect of points, `$s.numValues`, `$s.maxNumber` and `$s.unordered` of a sort. Use `numItems`. Any other property after it is still that property of each item (`$c.x` is each point's x).

    A collection's settings are its own: `$s.fixed`, `$r.fixed`, `$cc.disabled` and `$pl.fixed` read the select, repeat, conditional content or list itself, not each item, where they used to give each item's. Reach an item's by index (`$pl[2].fixed`).

    **Behavior change: `<functionIterates>` shows its iterates.** It is a collection: it shows its iterates separated by commas, where it showed nothing, an index selects an iterate (`$fi[2]`), a property after it is that property of each iterate, and `numItems` counts the iterates. Add `hide` to a `<functionIterates>` that should not be seen. The properties `iterates`, `finalIterate` and `allIteratesWithInitial` are as before; `numIterates` is still an attribute, but not a property (read the count with `numItems`), and `$fi.numDimensions` is now each iterate's (`2, 2`, was `2`).

    **Behavior change: an index after a `<solveEquations>` names nothing.** It is one thing, not a list. `$s[1]` was the first solution; it is now a blank with a warning suggesting `$s.solutions[1]`, which is the first solution.

    A `<ray>` whose endpoint, a point it goes through, or its direction is missing (`through="$nothing"`, `endpoint="$pl[3]"` while `pl` has two points) is missing and not drawn, and is made again once the point is there. So is a `<circle>` or `<regularPolygon>` with a missing `center`, a `<rectangle>` with a missing `center`, and a `<parabola>` with a missing `vertex`. A `<regularPolygon>` or `<rectangle>` with a missing center stopped the document before.

    **Behavior change: a `<sort>` or `<shuffle>` takes items of one type.** A list among its children still gives its entries as items, so several lists are sorted together, and a `<number>` and a `<math>` are one type for sorting. Items of more than one type, such as a `<number>` and a `<text>`, a `<point>` and a `<vector>`, or a `<math>` and a `<group>` of several components, are now an error when the document loads, shown in place of the items: give each type a `<sort>` or `<shuffle>` of its own. They used to be sorted together as text. A `<sortIndices>` takes items of one type in the same way, and a `<group>` of several components in it, or the items of a `<repeat>` holding several, is an error as in a `<sort>`, where their components were sorted one by one; it becomes the error in place of the indices. An index into a `<sort>` or `<shuffle>` in error, and the `numItems` of a `<sort>`, `<shuffle>` or `<sortIndices>` in error, is a blank and reports nothing more.

    **Behavior change: a `<shuffle>` moves a `<group>` of several components as one item.** A shuffle of three groups of two keeps each pair together, where it used to shuffle all six components; the items of a `<repeat>`, `<select>` or `<conditionalContent>` holding several components are moved whole the same way. Documents that shuffle groups get different variants. A `<sort>` of a group of several is an error, since it has nothing to compare: sort a `<collect>` of its components instead, which the error names with the type of its components (`<collect componentType="math" from="$g"/>` for a group of maths, `number` for a group of a `<number>` and an `<integer>`). A group of one component is sorted or shuffled as that component.

    A `<sort>` keeps a blank and puts it last: a reference that names nothing (`<sort>$nothing 3 1</sort>` is `1, 3, ＿`, where it dropped it), an index past the end of a list, a blank entry of a list, a tag of something missing, and a number with no value (`NaN`), which used to leave the list unsorted. Text beside the components of a `<sort>` or `<shuffle>` is read as their type where it reads as it (`<sort><number>$x</number> 3 1</sort>` sorts all three), where it was left out with a warning. Beside points or vectors only text with coordinates reads as one, and beside booleans only `true` and `false`, so `<sort><vector>(1,2)</vector> 3</sort>` is an error of two types. Beside components with no value to compare, such as `<p>`s, it is read as text, so `<shuffle><p>a</p> b</shuffle>` is an error of two types, where the text was left out with a warning.

    A name after a `<repeat>`, a `<repeatForSequence>` or a `<select>` that picks several reaches that component in every item: `$r.P` is the `P` of every iteration and `$r.P.x` their x's, where they named nothing, and `$s.P.x` is each pick's `P`'s x, where it was ambiguous. Every `<option>` must declare the name, with one type, as for a select that picks one. A name declared in each case of a `<conditionalContent>` in the template is the one in the case each item shows, and follows it when the case shown switches. With an index, `$r[2].P` is still the one of the second iteration. The warnings for a property after a repeat or a select whose items hold several components now suggest `$r.P.x`, and say that each item holds that many components.

    A property after a `<repeat>` whose template holds several components is reported when the document loads, also while the repeat has no iterations. An item of a repeat that lacks the property, through its `for` (`for="$A $t $B"` of a point, a text and a point) or a `<conditionalContent>` in its template, gives a blank there with a warning (`$r.x` is `1, ＿, 2`, where the text was dropped silently). An `<option>` holding only a reference counts as what it names. After a `<group>` holding only `$r`, or only a `<group>` or a reference to a group holding only `$r`, a property or a name is the one after `r`, with commas (`$g.x` was `12`), and `$g.numItems` is `$r.numItems`.

    **Behavior change: a tag made from a property after a collection of several is an error.** `<point extend="$s.x"/>` of a select of two picks, `<math extend="$r.x"/>` and `<math extend="$pl.x"/>` of a `<pointList>` of two points are the same error as `<point extend="$s"/>`, where they gave `(0, 0)` or a blank silently. Write `<math>$r.x</math>` to read them all as one value, or use one item's (`$r[1].x`).

    `$r[1].x` once a repeat has no iterations gives the same information live as after a reload.

    **Behavior change: a collection's attributes are not properties.** A property after a collection is that property of each item, so an attribute of the collection no longer shadows the items' properties: `$c.maxNumber` of a `<collect>`, `$s.sortVectorsBy` of a `<sort>`, `$sel.numToSelect` and `$sel.withReplacement` of a `<select>`, `$fi.numIterates` of a `<functionIterates>`, `$ss.side` of a `<searchSorted>`, `$ml.splitSymbols` and `$ml.functionSymbols` of a `<mathList>` and the like are now each item's, a blank with a warning where the items don't have it. Read the count with `numItems`. A collection's own properties are `numItems` and the settings every component has (`hide`, `fixed`, `disabled`, …). Kept, as documented properties: a list's `maxNumber`, `unordered` and `mergeMathLists`, a `<tally>`'s `categories`, and the distribution a sampler draws from (`$x.mean`, `$x.variance`, …).

    A repeat's `valueName` and `indexName` after the repeat are each iteration's: `$r.v` is every value (it showed nothing). A name after a `<collect>` is the component of that name in each component collected (`$c.P`, where it was ambiguous), when it holds that name more than once, also when the components collected are themselves each named `P`.

- d8484c5: Deep property chains work: each step after a property is a property of the value so far. `$Q.x.latex`, `$l.points[1].coords`, `$l.points[1].xs[1]`, `$pg.vertices[3].x.latex`, `$v.head.coords`, `$P.xs[1].text`, `$v.xs[1].text` and, after an entry of a list, `$pl[2].coords.latex` and `$c[2].x.latex` give their values (they were a blank), in text, in a math, in an attribute and written as a tag, follow an index from a value, and a write through one whose last step can be inverted reaches the source. A step that names nothing (`$Q.x.bad`) is the warning a single property gets, naming the reference, in place of an info naming an internal path. A property after a list a property makes (`$l.points.x`) still names nothing.

    **Breaking:** a step that names nothing after a property now gives warning `w0104` in place of info `i0018`, and references that were a blank now give values.

- a155e20: New `<delete>` and `<insert>` paragraph markup, named to match PreTeXt, for showing an edit: `<delete>` text is struck through and `<insert>` text is underlined. Both export to PreTeXt unchanged.
- 15017d8: Diagnostics are reported once, where their cause is written, and none are dropped.

    - **A reference to a component in error shows a blank, `＿`, and reports nothing more.** The error is reported once, at its cause. Before, each `$m`, `<math extend="$m"/>` or `copy="$m"` of an `m` in error reported the same error again at the reference and showed it again. This holds for any error shown in a component's place, such as an invalid attribute (`doenet-e0004`), an extend that would change its content (`doenet-e0056`), or a type change that is an error (`doenet-e0065`). Where a component of a type is needed, as in an attribute (`<point x="$m"/>`) or the function `$$f(2)` evaluates, the blank is of that type, with no other warning. A copy of a component that _holds_ an error, such as a `<p>`, still shows it, without reporting it again.
    - **An attribute a component does not have, written on it with `copy`, `copyWithState` or `extend`, is the new warning `doenet-w0187`**, marked at the attribute, and the component is still shown. Before, it was silently ignored on most components (`<math extend="$m" blink="true"/>`, `<point extend="$P" link="false"/>`), and an error that showed nothing on a list (`<mathList extend="$ml" blink="true"/>`). The same holds when the `copy` or `extend` names nothing (`<math extend="$nothing" blink="true"/>`, which was `doenet-e0004`). Written on a component without `copy` or `extend`, it is still the error `doenet-e0004`.
    - **A diagnostic quotes the whole function reference after an index**: `$$f[2](2)`, where it quoted `$$f[2]`. That covers an index on a `<function>` (`doenet-w0180`) and an index after a `<group>` (`doenet-w0188`), whose suggestion keeps the arguments too (`$$f.x(2)`).
    - **A reference in the arguments of a function reference that names nothing is reported too**: `$$f($a)` with neither `f` nor `a` gives `doenet-w0104` for `$$f($a)` and for `$a`, where only the first was reported.

    Closes #2449. Closes #2332. Closes #2434.

- b80ae37: More reference cycles are reported when the document loads, as a "circular dependency" error at each reference on the cycle, in every case and variant, while the rest of the document renders. Before, each stopped the document, or gave an error only once a reader reached it. Among them: an attribute a math, boolean, list or `<evaluate>` is made from that refers to the component (`<math name="m" simplify="$m=1">`, `$$f($n)` in `n`); an index written as a number into a `<repeat>`, `<select>`, `<conditionalContent>`, `<shuffle>` or `<sort>` in its own content (`$r[1]` in the template of `r`); a point copied as content in its own label (`<label><p>$P</p></label>`); a text or boolean list holding an index into itself as an entry; an answer's current response read in its own award; an input prefilled from the entry of a list that is the input; a case's condition reading a name its `<conditionalContent>` declares; and a `<collect>` of values whose source holds it or an index into it.

    Diagnostic levels follow where a problem comes from more closely. A warning about what the author wrote in a `<conditionalContent>` case, a `<select>` option or a repeat's template (a circle through a point that isn't numerical, a chart value that isn't a number) is now a warning, not an info, and it stays once reported when the case is no longer shown or the iterations are gone. A value a primitive attribute can't take (`<slider type="banana"/>`) is a warning. A style or display attribute of a chart's value (`displayDigits`, `styleNumber`) no longer makes its warning an info. An index past the iterations of a repeat, or after a group of several components, that a value decides (an index from an input, or what the case shown holds) is an info that follows the value, and a reload reports the same. A `<collect>` from a case that is no longer active collects nothing and says so again, each time, as after a reload. A `<selectRandomNumbers>` whose selection is restored on reload reports its diagnostics again.

    A property after a `<select>` or `<conditionalContent>` that some of its options or cases have and others lack (`$cc.x` with a math in one case and a text in the other) gives a warning when the document loads, decided from every option and case, and each one that lacks it gives a blank instead of being skipped (`$s.x` of picks holding a math and a text is `x, ＿`). Each item lacking it, or holding several components, gives its own blank wherever the reference is: in a `<p>` or a `<text>` (`x, ＿`), a `<math>` (`<math>$s.x+1</math>` is `(x, ＿) + 1`), a `<mathList>`, an attribute (`x="$s.x"`) or `bindValueTo`, and a `<number>` made from it is missing. The blanks follow a repeat's count as it changes, and a property after a repeat with no iterations, or a `<conditionalContent>` with no case shown, shows nothing and reports nothing, as after a reload. A tag made from it (`<math extend="$cc.x"/>`) follows the case shown. When some options or cases hold one component and others several, an index or a property after the container (`$s[1][2]`, `$s.x`) gives a warning at load naming those holding several and suggesting a name (`$s.P.x`, or `$s[1].P.x` when the select picks several). An index past the case a `<conditionalContent>` shows (`$cc[2]`) names nothing, rather than reaching into what the case holds; `$cc[1]` while no case is shown is an info that follows the case. An index past a repeat through a group holding a reference to it says how many iterations it made, as on the repeat itself. An index into a single value through `<option>$g</option>` has the same level as through `<option>$m</option>`. An extend of an iteration holding `$cc.x` follows the case shown. The child an index after a group of several would have selected, which the warning suggests naming, no longer counts a `<setup>`.

    **Behavior change: a property after a group of several components names nothing.** A `<group>` holding several components, an iteration of a repeat whose template holds several, a `<select>` pick whose option holds several, and the case a `<conditionalContent>` shows when it holds several, are only containers: a property after one (`$g.x`, `$r[1].x`, `$r.x`, `$s.x`, `$cc.x`) now shows a blank `＿`, with a warning, where it used to read the property from each component and run the results together (`$g.x` of a group of two points was `13`; `$s.x` of options each holding two points was `3, 5, 3, 5`). To fix a document, name the component you mean and reach it by its name: `<point name="P">` and `$g.P.x`, `$r[1].P.x`, `$s.P.x` (`$s[1].P.x` when the select picks several) or `$cc.P.x`. A group holding one component still stands for it (`$g.x` of a group of one point is its x), and a group's own settings are still its own: `$g.hide`, `$g.fixed` and `$g.disabled` of a group of several are the group's (`$g.fixed` used to run each component's together). When every option or case holds several, the warning is given when the document loads; when only some do, the load warning names them, and the blank of the one shown now comes with an info. A reference whose index comes from a repeat whose number of iterations follows an input (`$s[$i]` in `<repeatForSequence to="$mi" indexName="i">`) now reports what it names as an info that goes with the iteration, as a reload does. A reference cycle through a name in a repeat's own template (`$r[1].m` with `m` in a case and the `<else>`) is found whichever branch is written first.

- 40d6f08: A disabled `<updateValue>`, `<callAction>` or `<triggerSet>` no longer acts when it is triggered by `triggerWhen`, `triggerWith`, `triggerWhenObjectsClicked` or `triggerWhenObjectsFocused`; before, `disabled` only greyed out its button. A disabled `<triggerSet>` runs none of its children, and a disabled child inside a `<triggerSet>` is skipped while the others still run.
- c11aec3: The banner that opens and closes a collapsible section, an `<aside>`, a `<hint>` or a `<solution>` is now a real button. Screen readers announce it as a button that is collapsed or expanded (with `aria-expanded`, and `aria-controls` naming the content while it is open), its name is the title alone, and Space opens and closes it as well as Enter. A collapsible section's heading keeps its level, with the button inside it. Nothing looks different, and a click anywhere on the banner still toggles it. The keyboard focus ring now shows only for keyboard focus. Nothing looks different on a page that embeds the viewer and styles its own buttons either. An open solution that cannot be closed now marks its button disabled, and Enter on it does nothing, as a click already did.
- 5bb26c6: Viewer: put a list item's number beside the first row of a displayed equation that leads it.

    A list item whose content opens with a displayed equation of several rows — an `<md>`, an `<mdn>`, or an `<me>` that is nothing but an `array` or `aligned` — showed its number beside the equation's middle row. This held for an `<li>` in an `<ol>` or `<ul>`, and for a `<part>`, a `<task>`, or a `<problem>` or `<exercise>` in a list of them. The number now sits beside the first row, as it sits beside the first line of a paragraph. The equation itself is drawn exactly where it was.

- b28649b: Number `<problems>` and `<exercises>` among the divisions, and stop the containers that show no number from taking one.

    A document numbers its figures and tables in one sequence and its divisions in another. Five components were taking a number out of the figure-and-table sequence: `<problems>` and `<exercises>`, which showed the number they took, and `<cascade>`, `<externalContent>` and `<standinForFutureLayoutTag>`, which had no use for one and left a gap. The first figure inside a `<cascade>` read "Figure 2", and every figure and table after any of the five was one too high.

    `<problems>` and `<exercises>` now number themselves among their sibling divisions, the way `<section>` and `<problem>` already did — a `<problems>` between two `<section>`s is "Problems 2", not a number out of the figure sequence, and the `<section>` after it is now Section 3. They keep `renameTo`, which the divisions they group do not have, and they gain `includeParentNumber`, which those divisions do have.

    The three containers now take no number at all, and pass the enclosing section's enumeration through in place of one. A figure that is the first numbered thing in a document is Figure 1 however many containers enclose it, and a division written inside one with `includeParentNumber` (the default for `<section>`) is prefixed with the number of the section its author sees around the container rather than with a number the container had taken. Sections in a `<cascade>` that wraps the document are numbered 1, 2, … rather than 1.1, 1.2, ….

- 11b14ea: Number the divisions inside a `<div>` or `<cascade>` along with the divisions beside it.

    A division inside a `<div>`, `<cascade>`, `<introduction>`, `<conclusion>` or `<statement>`, or inside the container an external copy arrives in, is numbered in sequence with the divisions around the container, and the divisions after the container continue the count: in `<section><subsection/><div><subsection/></div><subsection/></section>` the subsections are 1.1, 1.2 and 1.3, and top-level sections with one inside a `<cascade>` are 1, 2 and 3. The number in the heading, `sectionNumber`, and the text of a `<ref>` all agree. A counter set with `initializeCounters` applies to the top-level divisions inside these containers too.

    Divisions after a `<repeatForSequence>` or `<conditionalContent>` are renumbered when it changes how many divisions it holds while the document runs.

- 3342db6: Editor: the documentation links in context help and diagnostics now go to this line's docs, `https://docs.doenet.org/0.8/…`, instead of the root of docs.doenet.org.

    The docs site now serves each line of DoenetML at a path of its own (`/0.7/`, `/0.8/`), and its root redirects to the current release, so a link to the root would land on another line's docs once that line changes. A host that sets the `docsURL` prop is unaffected.

- 13ddfdb: Two more kinds of document that failed to load now load (DIAGNOSTICS-2.5).

    - **A `<document>` with an attribute it doesn't have loads.** `<document foo="bar">` and `<document uniqueVariants="false">` failed with an internal error, because the error for an unknown attribute replaces the component it is on, and the document can't be replaced. The attribute is now ignored, with that error (`doenet-e0004`) marked at the attribute, and the rest of the document renders. A repeated attribute on the `<document>` is the same: `doenet-e0003` at the second one, and the first is kept.
    - **A composite before a section can read the section's number.** `<conditionalContent>`, `<select>`, `<repeat>` and other composites written before the section `s` that read `$s.sectionNumber` (or `$s.title`) stopped the document with a circular dependency, because the section's number waited for every composite before it to expand, in case it made more sections.
        - A composite that, by the DoenetML, can't make a section is no longer waited for: one whose cases, options or template hold no section, and whose references can't bring one, a `<collect>` of a tag that is no section (`<collect componentType="p">`), or a reference to a property, such as `$pg.vertices` of a polygon whose vertex reads the number. The document loads, with the section numbered among the sections before it. Nor is one written as a section, such as `<section extend="$r[$s.sectionNumber]"/>`, which makes exactly one and is counted as one.
        - One that may make a section, such as `<repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence>`, is a genuine cycle. It is now found at load: the reference is a circular-dependency error (`doenet-e0005`) where it is written, and the rest of the document renders. So is a `<collect>` before the section that collects from such a composite after it, and a reference before the section into a composite after it that reads the number to expand, or into an iteration of a repeat holding such a composite (`$cc.hidden`, `$r[1]`), as the reference waits for it to expand. A reference to an item whose content only shows the number still loads, whether by index (`$r[1]` of a repeat of `<p>see $s.sectionNumber</p>`) or through a name in the cases of a `<conditionalContent>` or the options of a `<select>` (`$cc.q`, `$sel[1].q`). This also covers a `<part>` in a `<problem>`, a `<problem>` in `<problems>`, the number of a section inside `s`, and composites in a `<div>` before the section.

- 0372d59: Three documents that failed to load, or a core that threw, now work (DIAGNOSTICS-2.5).

    - **A composite after a section can read the section's number.** `<section name="s">…</section><sequence to="$s.sectionNumber"/>` failed with a circular dependency, as did `<selectRandomNumbers>` and `<option selectWeight>` reading `$s.sectionNumber`. A section's number now depends only on what comes before it, so it is known before a composite after it expands. The same holds for a `<part>` in a `<problem>`, a `<problem>` in `<problems>`, and a section in a list item. A copy given a type that can't be counted among the sections, such as `<text extend="$s.sectionNumber"/>` written before `s`, can read that number too. And a document with many sections side by side loads faster: each section is numbered from the one before it, rather than from a count of every section beside it.
    - **A document with millions of unique variants loads in any variant.** A `<select>` of 9 beside a `<selectFromSequence to="100" numToSelect="3"/>` (8,731,800 unique variants) ran out of memory in variant 2, whose unique variant is far into that list. Each variant is now worked out directly, and is the same one as before.
    - **An `<updateValue>` that sends a `<textInput>` something other than text no longer crashes.** `newValue` is read as a math unless `type` says otherwise, and the text input stored the math as its value, so reading its words threw. So did `type="number"` or `type="boolean"`. A `<textInput>` or `<codeEditor>` now stays unchanged when sent anything but text, as a `<text>` written with content does; write `type="text"` to set its text.

- 3f72e5b: Leftovers of the deforming drag and of shapes that keep their shape.

    - **The first write wins across a whole object's points** when they read one value: `<ray endpoint="($x, 1)" through="(2$x, 3)"/>` dragged by (2, 0) gives `x` = 3 (it gave 2), `<vector tail="($x, 1)" displacement="($x, 2)"/>` moves, with `x` = 3 (it stayed), and `<circle center="($x, 1)" through="(2$x, 3)"/>` with its center dragged to (3, 1) gives `x` = 3 (it gave 3/2).
    - **A `<rectangle>` that is `rigid` or has `preserveSimilarity` keeps its shape.** It stays upright, so it never turns: dragging a vertex of a `rigid` one translates it (it resized it), one with `preserveSimilarity` scales about its center (`rotateAround`), no nearer it than `minShrink`, and a drag that its constraints or its values would end otherwise is refused.
    - A `<polyline>` or `<polygon>` of one vertex that is `rigid` or has `preserveSimilarity` is moved by dragging its vertex (it stayed).
    - A drag that changes how many vertices a `rigid` polygon has (a vertex reading the value that decides how many points a repeat makes) no longer throws; it is refused.
    - A whole object whose points read one value through a `<math>` that reads a point (`($P.x, 1) (2$m.x, 3)` with `<math name="m">$P</math>`) deforms as the writes give, as others whose writes disagree do, rather than shifting on by how far a point missed.

- 411bc32: A `<text>`, `<number>`, `<math>`, `<m>`, `<md>` or `<label>` in a graph with `renderer="prefigure"`, without an `anchor` attribute, whose position was changed (for example, by dragging a point bound to its `anchor` in another graph) now stays at that position when the document reloads from saved state. Previously, after a reload, it was drawn at the origin.

    Closes #2190 and #1973.

- 9ca4f54: Points and vectors set by an edit keep their number of dimensions in a few more places, and take a few edits they refused:

    - **A whole-list write to a list of its own pieces may change its entries' dimensions.** `<updateValue target="$pl" newValue="(1,2,3) (4,5,6)"/>` on `<pointList name="pl">(1,2) (3,4)</pointList>` gives two three-dimensional points, as typing into a `<mathInput list>` bound to it does. The same now holds for a `<vectorList>` of its own pieces, whose new entries keep the dimension each is written with (`(7,8,9) (1,1)` is a three- and a two-dimensional vector), rather than all taking the largest. Setting one entry (`$pl[1]`) still keeps its dimension.
    - **Each vector of a `<vectorList>` keeps its own number of dimensions, as each point of a `<pointList>` does.** In `<vectorList name="vl">(1,2) (3,4,5)</vectorList>`, the first vector is shown as `(1, 2)`, not `(1, 2, 0)`, and `$vl[1]`, its `tail` (by default `(0, 0)`), `head` and `displacement`, and `<vector extend="$vl[1]"/>` are two-dimensional. The same holds for `<list type="vector">` and a `<list>` of `<vector>` children, which now behave as the matching lists of points do. In a graph, each vector is drawn as a `<vector>` of its own dimension: a two-dimensional one beside a three-dimensional one is now drawn, and a one-dimensional one is no longer drawn on the x-axis, as a one-dimensional `<vector>` isn't. As for a point, an edit of such a vector, its tail or its head with another number of coordinates is refused, a third coordinate of 0 (`(6,6,0)`) included, where it was taken.
    - **A list whose entries come from elsewhere says why a whole-list write giving one of them another dimension changes nothing.** In `<pointList>$P $Q</pointList>`, each entry is set through its point, which keeps its dimension, so `newValue="(1,2,3) (5,6)"` for two-dimensional `P` and `Q` changes neither; the `<updateValue>` now gives `doenet-w0223` naming the entry, where it gave no message. It is a warning when the DoenetML decides the entry's number of dimensions and the new value's (`$P` written with a literal, though a reader can drag it, or a point with `coords="$P"`), naming that entry, and an info only when every offending entry's, or the new value's, comes from a value that can change (`coords="$mi"` with `mi` a `<mathInput>`).
    - **Arithmetic on coordinates is written as what it evaluates to.** `<updateValue target="$P" newValue="$P+(1,1)"/>` (with no `simplify`), or `2(3,4)` typed into a `<mathInput>` bound to a point, was refused as one coordinate; it now gives `(2, 3)` and `(6, 8)`, as `simplify` does. This holds for a point, a vector, its `head` and `tail`, a polygon's vertices, and an item of a `<pointList>` or `<vectorList>`, set alone or with the whole list (`(1,1)+(2,2), (3,4)` typed into a `<mathInput list>` bound to it).
    - **A `<vector>` whose content or `displacement` is an item of a `<vectorList>`** (`<vector>$vl[1]</vector>`, `<vector displacement="$vl[1]"/>`) judges an edit by the item's own dimension, as `<vector extend="$vl[1]"/>` does: for a two-dimensional item beside a three-dimensional one, `(7,8)` is taken and `(7,8,9)` is refused, with `doenet-w0223` from an `<updateValue>`.
    - **The tail of an item of a `<vectorList>`** (`$vl[1].tail`) given another dimension than the item's is refused, rather than cut to the `<vector>` the item comes from, and one of the item's dimension is taken. An `<updateValue>` giving its `head` another dimension now says why with `doenet-w0223`, where it changed nothing without a message.
    - **An entry of a `<collect componentType="vector">` of a `<vectorList>`** keeps its item's dimension: typing `(1,3)` into `$c[1]` of a two-dimensional item beside a three-dimensional one sets it.
    - **The level of a refused write of another dimension follows where the dimensions come from.** `<updateValue target="$Pc" newValue="(4,5,6)"/>` for `<point name="Pc" coords="$P"/>`, `<point extend="$P"/>`, `<vector displacement="$V"/>`, or `newValue="$Q"` for a point `Q` in a graph, now gives a warning, as for `$P` itself, where it gave an info because a reader can drag `P`; one whose point takes its coordinates from an input (`coords="$mi"`) or whose `newValue` reads an input stays an info.

    Closes #2775.

- b537384: An edit no longer changes the dimension of a point, vector or other graphical object. Typing `(4,5,6)` into a `<mathInput>` bound to a two-dimensional `<point>` or `<vector>` (or `4`, or into one bound to a three-dimensional one `(4,5)`) leaves it as it was, and the input shows its value again, rather than keeping some of the coordinates typed. The same holds for a point that takes its coordinates from elsewhere (`<point coords="$m"/>`, whose `m` is left unchanged), a line's points (`$l.points[1]`), a polygon's vertices (`$poly.vertices[1]`), an item of a `<pointList>` (`$pl[1]`), a vector's `head`, `tail` and `displacement`, a ray's `endpoint`, `through` and `direction`, and a `<matrixInput>` bound to a vector, whose rows can't be added. An `<updateValue>` that would do so changes nothing and gives `doenet-w0223`, naming the dimension (a warning, or an info when its target or new value can change). The forward direction still changes it: `<point coords="$m"/>` follows `m` to three dimensions, a `<math>` takes any value, and a `<matrixInput>` bound to a `<math>` still changes size. Dragging never changes a dimension: dragging `<point z="7">$Q</point>`, for a one-dimensional point or math `Q`, writes to `Q` only its one coordinate and keeps the point's own middle coordinate.

    An item of a `<pointList>` or of a `<collect>` of points keeps its own dimension beside points of another: `<pointList>(1,2) (3,4,5)</pointList>` is `(1, 2), (3, 4, 5)`, not `(1, 2, 0), (3, 4, 5)`. In `<pointList>$P $Q</pointList>`, of a two-dimensional `P` and a three-dimensional `Q`, typing `(7,8)` into the first item, setting it with an `<updateValue>`, or dragging it changes `P`; giving that item three coordinates is refused. A `<vectorList>`'s items still share the largest dimension, but the `<vector>` an item comes from keeps its own: in `<vectorList>$V $W</vectorList>`, of a two-dimensional `V` and a three-dimensional `W`, the first item shows `(1, 2, 0)`, and typing `(7,8)` or `(7,8,0)` into it changes `V` to `(7, 8)`, while `(7,8,3)` is refused rather than losing its last coordinate. An item a `<vectorList>` reads from text keeps its own dimension the same way: in `<vectorList>(1,2) (3,4,5)</vectorList>`, the first item shows `(1, 2, 0)`, typing `(7,8)` or `(7,8,0)` into it sets it to `(7, 8)`, still shown as `(7, 8, 0)` and two-dimensional, and `(7,8,9)` is refused. The same holds through a `<vector>` copying the item (`<vector extend="$vl[1]"/>`), whether the edit is typed into the vector or given by an `<updateValue>`. Typed into that vector's `displacement`, a three-coordinate edit is refused too, but `(7,8)` is also refused there; write `(7,8,0)`.

    This is a breaking change for documents that relied on an edit truncating or extending a point.

    Closes #2734.

- 0d0cc0a: The editor's autocomplete compares a name in every case of a `<conditionalContent>` or option of a `<select>` as the document does: a `<group>` of one component as that component. It now offers `$x` for a `<group name="x">` of one `<math>` in one case and a `<math name="x">` in another, which resolves, and no longer offers it for a `<group>` of one math beside a `<group>` of two, or a one-pick `<select>` of a point beside a `<select numToSelect="2">` of points, which are `doenet-e0094`.
- 1559c56: Editor: after `$cc.x.`, where the branches of a `<conditionalContent>` or a one-pick `<select>` declare `x` as collections of different tags, autocomplete offers only the properties every one of those collections has. Before, it offered the first branch's. Choosers nested in the branches are compared by what they show, as the document does, so a `<selectFromSequence>` in every branch is still offered.
- 3ffc78a: Editor: `DoenetEditor` takes an optional `viewerComponent`, the viewer it renders the document with beside the code, typed by the newly exported `EditorEmbeddedViewerProps`. Leaving it out keeps the editor's own viewer, so nothing changes for current users. It lets the prototype's viewer, running the cells core, run inside the editor.

    Part of #3967.

- 1fc30cb: An empty `<list>` with no `type`, written directly in a list, takes that list's type (LISTS-1.8, #2735).

    - **A list of references can hold an empty list of its own to add to.** In `<list name="l">$a $b <list name="l2"/></list>` with `a` and `b` texts, `l2` is now a list of texts, where it was a list of maths and the whole list `doenet-e0076`. The same in a `<textList>`, `<numberList>`, `<booleanList>`, `<pointList>` or a `<list>` with `type`, and through other empty lists (`<textList><list><list/></list></textList>` is all texts). When every list around it is also empty with no `type`, it is a list of maths, as before; in a list of objects such as `<atom>`s, it is an empty list of those objects, where it was `doenet-e0076` (and, like any empty list, of that type where it is named: beside a `<math>` it is `doenet-e0076`).
    - **Not through a reference, nor in other surroundings.** `<list>$a $e</list>` of `<list name="e"/>` written elsewhere is still `doenet-e0076`, whose message now says that `e` is a list of maths and to write `type` on it. An empty list in a `<sort>`, a `<math>`, a `<tally>` or another tag that reads a list, a list with anything written in it, and a list with `type` written are unchanged.

    Closes #2735.

- adbaec3: A document with an empty `<math>` whose value was set through an input, such as `<math name="m"/><mathInput bindValueTo="$m"/>`, now loads again from its saved state. Previously, reloading after a value was typed into the input stopped the document from loading.

    The same fix covers three related cases:

    - A `<matrix>` given only `numRows` and `numColumns`, whose entries were set through a `<matrixInput>` or `<mathInput>`, also stopped the document from loading after a reload.
    - A `<rectangle>` with no vertices specified, after it was moved, also stopped the document from loading after a reload.
    - A `<cobwebPolyline>` whose vertices were moved lost them after a reload: every vertex past the initial point went back to its default position. If the `<cobwebPolyline>` had no `initialPoint` and its first vertex was moved, the document stopped loading instead.

    Closes #2236.

- 08cc998: A reader no longer sees an error appear while they work (DIAGNOSTICS-1.1). Errors should be decided when the document loads, from the DoenetML alone, but some are still found only when content made later is made, such as an extend that would change what it extends (`doenet-e0056`) in a case that isn't true yet. Such an error, reported after load, is now a warning, and its component shows a blank, `＿`, rather than an error box. Errors reported at load are unchanged, as is an error reported at load and again when the content holding it is made.
- 894d3ea: More errors that follow from what an author wrote are now reported when the document loads, wherever the content is: in a `<case>` that is not true yet, in an iteration of a `<repeat>` not made yet, or in an `<option>` a `<select>` did not pick. They used to appear only once a reader's action made that content, so the author did not see them. When the content is made, it shows the same error, and the error is reported once.

    - An `extend` that would change what it extends (`<sequence extend="$s" to="5"/>`, `doenet-e0056` to `doenet-e0061`). An extend through an index (`<sequence extend="$r[$n]" to="5"/>` of a `<repeat>` whose iterations each hold one `<sequence>`) is reported once, quoting the reference as written, whatever index it is made with.
    - A `<select>` whose `numToSelect` and `withReplacement` are written as literals, with more to select than options (`doenet-e0035`).
    - A scalar tag made from a list whose entries are written, when the list does not hold one entry (`<math extend="$ml"/>` of `<mathList name="ml">1, 2</mathList>`, `doenet-e0064`).
    - A `<module>` made from something that is not a module (`<module extend="$m"/>` of a `<math>`, `doenet-e0065`).

    A list whose `maxNumber` is a value, such as `maxNumber="$n"`, can change how many entries it holds as the reader works, so a scalar tag made from it is now missing (`＿`), with an info, while the list does not hold one entry, rather than an error.

    What is not written as a literal, such as `numToSelect="1+2"`, `withReplacement=""`, a list of `<math>` children or a list made from another list, is still decided when the content is made, as before.

    Closes #2493.

- f4d27d3: Make evaluating a function, such as `$$f(0.3)`, faster when the function is evaluated in many places and changes often, as in an animation. With `symbolic="false"`, evaluating it is about as fast as writing its formula out.

    The function is computed once each time it changes rather than once for every place it is evaluated, and only in the form (symbolic or numerical) it is evaluated in.

- addadf9: Make a function written in terms of another function, such as `<function>$$normalpdf(x, 0, 1)</function>`, faster and as accurate as one whose formula is written out.

    Its minima and maxima come back in milliseconds rather than tens of seconds, and it no longer reports minima it does not have: out in the tails, where its values are tiny, they were computed imprecisely enough to look like dips. When the inner function has no domain, dragging on a graph that uses such a function is as responsive as dragging with the formula written directly.

    When the inner function has a domain, the function still gives no value where its input falls outside that domain.

    A graph drawn with `renderer="prefigure"` now includes such a function when the inner function has no domain; it previously skipped it with a warning.

- b818655: Recorded events now say how many attempts a submission used and has left, and carry a zoned timestamp, so a host that embeds DoenetML can count and cap attempts without editing documents.

    - The `result` of a `"submitted"` event from an `<answer>`, a `<pretzel>`, or a section-wide check work now includes `numSubmissions` (including this submission), `maxNumAttempts` (`null` when unlimited) and `numAttemptsLeft` (after this submission, `null` when unlimited).
    - **Breaking for hosts that parse `timestamp`:** every event's `timestamp` is now an ISO 8601 UTC string such as `2026-11-07T22:21:06.123Z`. It was `"2026-11-07 22:21:06"`, UTC with no zone marker, which a host could not tell from local time.
    - The event `version` is now `0.2.0` (was `0.1.1`), so a host can tell which format it receives.

- 1559c56: A name the cases of a `<conditionalContent>` or the options of a `<select>` that picks one all declare as collections is checked, when the document loads, to hold one type of item in every branch, in every form a reference takes.

    - A collection whose item type can't be read when the document loads (a `<collect>` with no `componentType`, a `<repeat>` over one) is the new warning `doenet-w0224`. It used to be the error `doenet-e0094` beside a collection whose type could be read, and said nothing beside another unreadable one. A collection beside a single component is still `doenet-e0094`. The warning suggests what makes the items readable: `componentType` on the `<collect>`, `type` on a `<repeat>` over one when that type fits its `for`, or otherwise items of a known type. A `<repeat>` whose `for` is already the error `doenet-e0081` gets no second message.
    - A `<repeat>` with a written `type` holds items of that type, even when its `for` can't be read: `<repeat for="$c" type="math">$v</repeat>` beside a `<mathList>` says nothing, and beside a `<textList>` is `doenet-e0094`.
    - A bare reference to a collection (`<group name="x">$ml</group>`) holds that collection's items, where it was compared by the collection's tag. Beside a `<mathList>`, a `<group>` of `$r`, a `<repeat>` of maths, is no longer an error. A bare reference to a wrapper (a `<group>` of one component, a one-pick `<select>`, a `<conditionalContent>`) stands for what the wrapper stands for, as the wrapper written in the branch does: `<group name="x">$g</group>`, where `g` is a `<group>` of `$ml`, beside a `<mathList>` is no longer an error, nor is a `<group>` of `$g` beside a `<math>` when `g` is a `<group>` of one math.
    - A `<sort>` or `<shuffle>` of a property of several values (`<sort>$P.xs</sort>`) holds items of the property's type. Beside a `<mathList>` it was a false `doenet-e0094`.
    - A name inside the items is checked too: `$cc.x[1].y`, where `y` is a `<math>` in one case's items and a `<text>` in another's, is `doenet-e0094`. `$cc.r.P`, after a `<repeat>` in one case and a component in another, is `doenet-e0094` where it was the warning `doenet-w0200`.
    - An iteration of a `<repeat>` that isn't one component makes the repeat a collection of iterations. So beside a `<select numToSelect="2">` of maths it is `doenet-e0094`, and `<math extend="$cc.x[1]"/>` of it is `doenet-e0066`.
    - Choosers nested in the branches are compared by what they show, as other one-shown-things are. **This reverses the earlier rule that compared them by tag.** A one-pick `<select>` of texts beside one of numbers is now `doenet-e0094`, and a `<conditionalContent>` whose cases each show a one-pick `<select>` of maths, beside a one-pick `<select>` of texts, is too. A one-pick `<select>` of a math beside a `<math>` is still no error.
    - A tag made from an item of such a name (`<math extend="$cc.x[1]"/>`, `<text extend="$cc.x[1]"/>`) is `doenet-e0066` when the item types differ, agreeing with the bare reference.
    - An index into a `<select>` with no options (`$s[1]`, `<math extend="$s[1]"/>`) is the new error `doenet-e0103` at load, in place of the info `doenet-i0054` on a tag and the warning `doenet-w0181` bare.
    - A `<select copy="$s" numToSelect="1"/>` is read as the one pick it makes, so `<math extend="$t"/>` of it is a math. Before, it was the error `doenet-e0064` whenever `$s` picks several. Writing `numToSelect="2"` on a copy of a one-pick select now gives that error, where it gave a blank with no message.
    - A `<math extend="$s"/>` of a pick or case holding a `<setup>` and a math is made from the math, as one of such an iteration already was. It was blank.

- 41599fc: An attribute written as an expression over references, such as `hide="not $b"`, a case's `condition="$x > 9"`, a line's `equation="y = $a x + 1"` or a curve's `parMax="2 $a"`, is now held by its component instead of creating a component for the expression. So is a point whose coordinates read a `<max>` or `<min>`. Documents with many such attributes create fewer components. What documents compute and display is unchanged.
- fbac867: An `extend` with nothing written on it but the reference (`<math extend="$m"/>`) is now made the same way as the bare reference `$m`, so the two behave the same wherever they are written; an `extend` that changes the type, adds a name, another attribute or a child, or reads an entry of a list (`$c[1]`), is unchanged.
- 4d04c19: An `extend` is the same component again, sharing its source's content and state, so writing on it something that would change what its source makes is now an error, shown in place of the extend while the rest of the document renders. It was ignored, mostly with a warning. This is a breaking change for documents that relied on it being ignored.

    The error is given for:

    - an attribute that decides the content of a tag whose content is made rather than written: `for`, `valueName` or `indexName` on a `<repeat>`; `from`, `to`, `step` or `length` on a `<repeatForSequence>`; `numToSelect`, `withReplacement`, ranges, `exclude`, distribution parameters and `numSamples` on a `<select>`, `<selectFromSequence>`, `<selectPrimeNumbers>`, `<selectRandomNumbers>` or a `sample…` tag; `condition` on a `<conditionalContent>`; `componentType`, `from` or `maxNumber` on a `<collect>`; the sort keys of a `<sort>` or `<sortIndices>`; the attributes of a `<sequence>`, including `type`; `match`, `replacement` or `type` on a `<substitute>`; `type` on a `<shuffle>`; `splitBy` on a `<split>`; the attributes of a `<lorem>`; and `mode` on a `<pretzel>`;
    - any children written inside the extend of such a tag, such as the template of a repeat, the options of a select, the cases of a `<conditionalContent>`, the children of a `<shuffle>`, `<sort>`, `<sortIndices>`, `<substitute>` or `<intersection>`, and the problems of a `<pretzel>`;
    - a module attribute on an extend of a `<module>`;
    - choices written inside, or `shuffleOrder` on, an extend of a `<choiceInput>`. A choice added this way used to show an empty choice that set the source's selection to nothing;
    - an extend of a `<case>`, `<else>` or `<option>`, which means something only in its `<conditionalContent>` or `<select>`.

    Each message names the tag, what it makes, why an extend can't change it, and what to write instead, which is usually `copy`. A bare extend, such as `$x` or `<repeat extend="$x"/>`, is never an error, nor is a name, or an attribute that only changes how it looks, such as `hide`, `styleNumber` or `displayDigits`. Children added to an extend of a `<group>` or `<module>` are still added after its own. A bare `<conditionalContent extend="$cc"/>` no longer warns that children written inside it are ignored, and a `<shuffle extend>` given children no longer drops them silently.

    Closes #2404.

- a813866: An `extend` of a composite or a list, such as `<sequence extend="$s" to="5"/>` or `<repeat extend="$r">…</repeat>`, shows the same content as the component it extends. The attributes that would change that content, such as `to` on a `<sequence>`, `for` on a `<repeat>` or `numToSelect` on a `<select>`, and children written inside the extend of a `<repeat>`, `<repeatForSequence>` or other composite, were ignored without a word. They are still ignored, and DoenetML now warns about each one. Such an attribute is also no longer set on the extend at all, so `type` on `<sequence extend="$s" type="letters"/>` no longer makes the extend of a sequence of numbers show nothing: it shows the numbers of `s`. `asList`, `hide`, the number display attributes such as `displayDigits`, and children written inside a `<group extend>` apply as before, without a warning.

    `fixLocation="false"` written on an `extend` or `copy` of a point with `fixLocation`, as in `<point copy="$F" fixLocation="false"/>`, now applies, as `fixed="false"` does. The copy can then be dragged. As on a point written directly, a `fixLocation` written on a copy or extend also takes precedence over the `fixLocation` of a component it is inside, such as a `<group fixLocation>`. A drag of an `extend` still moves the point it extends, so that point's own `fixLocation` still refuses it.

- a90ac9b: A named child of a list can now be reached through the name of an `extend` of the list, as it already could through an `extend` of a `<p>`. For `<mathList name="l"><math name="h">x</math> y</mathList>` and `<mathList name="e" extend="$l"/>`, `$e.h` is the extend's copy of `h`, which stays linked to `h` both ways; before, it named nothing. This holds for every authored list (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`, `<intervalList>`, `<tupleList>`, `<pointList>`, `<vectorList>`), for an extend of an extend (`$e2.h`), for a named child that is itself written with `extend` or `copy` (`<math name="h" extend="$m"/>`), and for a reference written before the extend. A list inside an extended component is reached the same way: `$E.l.h` for `<p name="E" extend="$P"/>` of a `<p name="P">` holding `l`, which also named nothing before, and so is a list that itself extends another, inside an extended component or a `<group>`, `<conditionalContent>`, `<select>` or `<module>` or an extend of one (`$E.Q.h` for `<mathList name="Q" extend="$l"/>` in `E`'s source). The name of the list itself is still not a name inside the extend (`$e.l` names nothing).
- c5198de: A `<module extend="$m"/>` of a module with a single child and no `<moduleAttributes>`, such as `<module name="m"><text>hi</text></module>`, now shows that child, as `$m` and `<module copy="$m"/>` do. It used to show nothing and report `Found a duplicate componentIdx`.

    Copying a module whose `<moduleAttributes>` child is named like a setting of the copy itself, such as `link` in `<module copy="$m" link="x"/>`, no longer stops the document with an error.

    Closes #2227.

- cc83fb3: When a viewer's saved work cannot be loaded, the viewer no longer saves over it. Previously, if the host answered `SPLICE.getState` with an error, or returned saved state written by an earlier version of Doenet, the document started fresh and the first automatic save replaced the reader's stored work with that fresh document.

    Now, while such a document is on screen, the viewer sends no `SPLICE.reportScoreAndState` (or `reportScoreAndStateCallback`) reports at all — neither state nor score — including on `SPLICE.flushState` and when the page is hidden. The notice that the saved work could not be loaded tells the reader that nothing they do is being saved, and offers a **Replace saved work with this** button. Pressing it saves the document on screen at once, replacing the stored work, and saving resumes as usual. A later `SPLICE.getState` answer that does restore the saved work also ends the hold. A host error without a string `message`, or one using an LTI platform code such as `unsupported_subject`, still shows no notice and does not start the hold.

    For hosts that tear viewers down: during the hold a `SPLICE.flushState` is still acknowledged (`success: true`), but nothing has been saved, so a viewer unmounted or parked by the standalone coordinator or a windowed `doenetml-iframe` loses the work done since the failure, as the notice warns.

    Closes #2759.

- 1982df9: Documents with many references load faster. While a document is built, core checks for circular dependencies each time a state variable starts depending on another; on large documents those checks took about a seventh of the load time, about half of it spent rebuilding key strings and copying path arrays on every step. The checks now keep their bookkeeping in maps and reuse one path stack, and do the same searches as before, so which cycles are reported, and how, is unchanged.
- 1e61082: A `<shuffle>` no longer loses a copy of an award's feedback, such as `<feedback extend="$award.feedback" />`, when that feedback appears or disappears. A `<sort>` no longer loses a child such as `<math extend="$ans.submittedResponse1" />` on the first submission, or fails when it then reorders. A `copy` of an award's feedback that has nothing to show is now hidden rather than an empty box.
- 8af2d80: A copied `<feedback>` no longer stops the whole document from rendering. This happened to a `<feedback>` inside a `<shuffle>`, such as in shuffled problems that give feedback, and to one copied with `extend`. Such a copy now shows or hides according to its condition, and a copy of an award's feedback stays hidden while the award has none.
- bb7d2c3: Fixes from the follow-up to hiding references and drags that reach one value twice:

    - A drag that writes one value twice, as `<polygon vertices="($x, $x)"/>` does, now keeps the first write for every graphical component (polygon, polyline, triangle, rectangle, regular polygon, line segment, ray, vector, curve, circle and the repeat-made lists), as point, line and a circle's center already did. Several of them used to keep the last, as did coordinates given as one math (`<point coords="($x, $x+1)"/>`). A `<math>($x, $x+1)</math>` changed through an input bound to it keeps the first write too.
    - A write to `fixLocation` through a property or a list entry is refused, as a write to `fixed` already was; through a reference to the component it still goes to the source.
    - A reference to a named copy is hidden as that copy is: with `<select name="s" hide>` and `<group name="g" extend="$s"/>`, `$g` is hidden, as is `<text extend="$e"/>` for an `e` that extends `$s`.
    - `$nl.text` on a list now suggests `<text>$nl</text>`.

- c1f245c: Cells core: a fixed extend of a value (`<math extend="$v" fixed/>`) follows its source again: an input bound to the source sets both, and only a change through the extend is refused. A copy held by a fixed container keeps its texts and maths as such.
- c1f245c: Cells core: a `fixed` extend of an input, such as `<math extend="$b" fixed/>` of a math input `b`, no longer stops `b` from taking what is typed into it; the extend follows `b`.
- 4bb6235: `fixLocation` now keeps only a component's location from changing: where it is drawn in a graph, a point's coordinates, a line's equation. A `<math>` with `fixLocation`, or inside a `<graph fixLocation>`, can now have its value changed, for example through `<mathInput bindValueTo="$m"/>`; only its anchor stays put. The same holds for a `<math>` holding a reference to a text or number with `fixLocation`. A point with `fixLocation` whose coordinate is a `<math>` of its own, as in `<point fixLocation>(<math name="a">1</math>, 2)</point>`, still cannot be dragged, but it moves when `a` is changed, as it does when anything else its coordinates depend on changes.
- cfe9682: A `forAnswer` that names a component other than an `<answer>` is now a warning at the attribute, `doenet-w0270`, in both cores; the input is for no answer, as before (#3686).
- cfe9682: Cells core: a fraction input's and a matrix input's `splitSymbols`, `functionSymbols` and `parseScientificNotation` now reach their boxes and their written prefills, as a math input's do, and a fraction input reads `format`. Written prefills in LaTeX together with one of those three are refused with an error, not read without them. Both inputs have a `text` property, and a fraction input has `immediateValue`.
- f9c861d: Functions and lists: wrong argument counts, lists read as one value, and a few load checks now say what happened.

    - A function given the wrong number of arguments (`$$f((2,3))` or `$$f($P)` for a function of two variables, or an `<evaluate>` whose `input` gives one value) is still a blank, and now says so with the new `doenet-w0249`, suggesting separate arguments (`$$f(2,3)`, `$$f($P.x, $P.y)`) or a list (`$$f($P.xs)`). It is a warning when the DoenetML decides the count (also in a graph, where a drag changes values, not how many, as with `$$g($ci.center)` of a `<circle>`), and an info when a value does (a `<mathInput>`). A function whose `variables` are not variables has only `doenet-w0017`. `$$h()` of a `<function numInputs="0">` is its value (was a blank). An `<updateValue>` refused for giving a point that takes a `<circle>`'s center another dimension is now a warning when the circle is written with literals (was an info).
    - A setting after a list a property makes (`$P.xs.hide`) is `doenet-w0200`, suggesting `$P.hide`. Any other name after such a list that was left to run time (`$P.xs.styleNumber`, `$P.xs.displayDigits`, a miscased `$P.xs.Hide`) is `doenet-w0200` too, as `$P.xs.latex` already was (was the info `doenet-i0018`).
    - A `<function>` whose formula calls a function with a tuple (`$$f2((x, y))`) no longer stops the document from loading.
    - `<point>$l</point>`, `<vector>$l</vector>` and `coords="$l"` of a `<mathList>`, and `<math>$g</math>` of a group holding a list or a `<repeat>`, are `doenet-w0203`.
    - `$$f($g)` of a `<group>` holding one list spreads its items, as `$$f($l)` does.
    - `<interval extend="$f.domain"/>` of a function of two inputs, `<point extend="$t.vertices"/>` of a triangle, and `<point extend="$poly.vertices"/>` of a polygon with no vertices are `doenet-e0064` at load.
    - A `<function numOutputs="1">` (written) of an `<evaluate>` of a vector-valued function gives the first entry, as `<function numOutputs="1">(2x,2)</function>` does.
    - A `<derivative>` whose `variables` (or `variable`) leaves out some of the variables of the function it differentiates (`variable="a"` of a function of `a` and `b`) is still a function of the variables written, and now says so with the new `doenet-w0251`, suggesting `derivVariable="a"` (an info when a value decides it). The reference page now says that `variables` replaces the function's variables.
    - A `<collect>` with no `componentType` collects nothing, and now says so with the new `doenet-w0252`, suggesting a `componentType`. A list, a case or an answer holding what it collects no longer reports a second diagnostic for it (`doenet-w0213`, `doenet-w0224`, `doenet-w0221`).
    - A `<sort extend="$s"/>` in a case is compared by the items of `$s`; a `<repeat for="">` in one case is `doenet-e0072` alone; an attribute a tag doesn't have holding a reference is `doenet-e0004` alone.
    - A `<vector>` has an `xs` property, the displacement's components as a list, as its `xs` attribute gives them (`$v.xs` named nothing before). `$$f($v.xs)` gives a function the components, `<mathList extend="$v.xs"/>` and `$v.xs[2]` read them, and a write to it (an `<updateValue>`, a `<mathInput>`, a drag of a point made from its items) changes the displacement. `doenet-w0249` for `$$f($v)` now suggests `$$f($v.xs)` too, as for a point.

    Closes #2794.

- 7cb8bd8: A `<function>`, `<derivative>`, `<clampFunction>` or `<wrapFunctionPeriodic>` whose `numInputs` is larger than its function child's number of inputs no longer stops the document from loading. The inputs the child doesn't have get default variable names that differ from the child's. For example, `<function numInputs="2">$f</function>` with `<function name="f">x^2</function>` has variables `x` and `y`.

    Closes #2382.

- e55a71b: Report a function reference whose name names nothing the same way as a plain reference. `$$f(2)` with no `f`, or with more than one `f`, now gets the warning `$f` gets ("No referent found for reference" or "Multiple referents found for reference"), quoting the whole function reference, such as `$$f(2)`. It used to get a warning with no code that didn't say which reference failed ("Ref resolution error: No node identified by path"). In a `<math>`, the missing value now shows as `＿`, as it does for `$f`: `<math>$$f(2)+1</math>` shows `＿ + 1` rather than `+1`.

    As for a plain reference with no referent, the parentheses around a name are left out of the quoted reference: `$$(f)(2)` is quoted as `$$f(2)`. A plain reference with more than one referent now leaves them out too: `$(f)` is quoted as `$f`, where it used to be quoted as `$(f)`.

- 10e39e6: Lists of points and vectors take a few more writes, angle brackets group a list entry, and a few messages about dimensions are clearer:

    - **A list of maths or vectors as `newValue` of a `<pointList>` or `<vectorList>` writes its entries.** `<updateValue target="$pl" newValue="$ml"/>` with `<mathList name="ml">(1,1) (2,2)</mathList>` made the points blank; it now gives `(1, 1)` and `(2, 2)`. The same holds for `newValue="$vl"` of a `<pointList>` and `newValue="$ml"` of a `<vectorList>`, and `<pointList>$ml</pointList>` or `<vectorList>$ml</vectorList>` shows the points or vectors rather than blanks.
    - **`<pointList extend="$pl"/>` takes a whole-list write** as `pl` does, rather than refusing it as a list of none.
    - **A bare one-coordinate entry** (`<pointList>(1,2) 2</pointList>`) no longer makes the list's entries count as coming from elsewhere, so `newValue="(1,2)"` is taken, as for `<mathList>`.
    - **`$vl[1].displacement` or `$pl[1].coords` given another dimension** is refused with `doenet-w0223`, where it changed nothing without a message.
    - **Angle brackets group a written list entry, as `( [ {` do**: `<pointList>⟨5,6⟩ (1,2)</pointList>` is two entries, not three.
    - **Dragging a whole line, segment, ray, vector, polygon, polyline, rectangle or circle whose fixed point isn't a number** no longer moves its other points to `NaN`: the move is refused.
    - **Levels and messages.** A list as `newValue` of a point (`newValue="$Qs"`), a blank in a math whatever its entries, is a warning; a copy's own written `tail` of another dimension (`<vector extend="$w" tail="(1,2,3)"/>`) is a warning; `newValue="$P+(1,1,1)"` says the new value adds tuples of different dimensions; and `<vector x="3" head="5"/>` says to give the `head` two coordinates or remove `x`.

    Closes #2809.

- d95789c: A `<group copy>` now shows the random values of its source when they are nested in groups inside other elements. Before, a random choice inside a `<group>` inside another element of the copied group, such as `<group name="g"><div><group><selectFromSequence/></group></div></group>`, could take a new value in `<group copy="$g"/>`.

    A random component added as a child of a `<group copy>`, as in `<group copy="$g"><selectFromSequence/></group>`, now gets a value of its own, which is the same for a given variant, as one added to a `<p copy>` or `<section copy>` does. Before, it could repeat a random value of the copied group.

    The random values in the template of a `<repeat>` or `<repeatForSequence>` are now kept in an unlinked copy of the repeat, as in `<repeat copy="$r"/>`. Before, those in a `<group>` in the template, as in `<repeatForSequence from="1" to="2"><group><selectFromSequence/></group></repeatForSequence>`, could take new values, the same in every iteration, and those in the template of a `<repeat for>` could take different values in the copy.

    The random values in a `<group>` in the template of a repeat are also now kept when a page is loaded again with the variant it generated. Before, they could take new values there, the same in every iteration.

- 9a62d77: A `<group copy>` now shows the same random values as its source inside the option a `<select>` chose, when the `<select>` sits inside another element of the copied group, as in `<group name="g"><div><select>…</select></div></group>` with `<group copy="$g"/>`. Before, the copy chose the same option, but the random values inside it, such as that of a `<selectFromSequence>`, could be different. The same holds for a `<select>` inside the chosen option of another `<select>`, whether in a `<group copy>` or in an unlinked copy of the outer `<select>`, such as `<select copy="$s" link="false"/>`.
- c0dce2d: Content hidden inside a `<sort>` or `<shuffle>` is no longer drawn when the sort or shuffle can't be made into a list. Before, `<sort><group hide><number>1</number></group><math>2</math></sort>` drew `1, 2`, and so did a sort or shuffle holding a `<repeatForSequence hide>`, a `<group hide>` that sets another attribute, or a hidden list among entries of another type. Now the hidden entries are left out there, and also from a `<choice>`'s text and from a reference to the whole sort or shuffle (`$s`) placed elsewhere.

    As with the sorts and shuffles that become lists, such an entry is hidden only by a container of its source, so `$s[1]` placed elsewhere is still shown, `$s[1].hide` is still the source's own `hide`, and `$s[1].hidden` is `true`.

    A sort or shuffle that can't be made into a list and sits inside a `<group hide>` now reads as a list inside one does: a reference to it (`$s`) placed elsewhere draws nothing, where before it drew the entries. `$s[1]` placed elsewhere is still shown.

    Closes #2394.

- 83a2d0b: Content hidden on its own inside a list is no longer drawn. Before, `<textList><textList hide>q</textList> r</textList>` drew `q, r`, and so did a `<group hide>`, a `<collect hide>` or a `<sequence hide>` inside a list, and a `<group hide>` inside a `<sort>` or `<shuffle>`. Now the hidden entries are left out there, and also from a `<choice>`'s text, an `<li>`'s lead, and a reference to the whole list (`$l`) placed elsewhere.

    Such an entry is hidden only by a container of its source, so `$l[1]` placed elsewhere is still shown, `$l[1].hide` is still the source's own `hide`, and `$l[1].hidden` is `true`. A value position such as `<math>$l</math>` still counts every entry.

    Closes #2390.

- e1aa359: A hidden list no longer counts toward the text of a `<choice>` holding it, or as the child a list item (`<li>`) leads with. Before, `<choice><textList hide>q</textList> r</choice>` had the text `q r` although the `q` isn't shown, while the same with a `<group hide>` had ` r`. This also holds for a list inside a hidden `<group>`, for other hidden lists (a `<sequence hide>`, a `<mathList hide>`, a `<pointList hide>`, a `<sampleRandomNumbers hide>`, …), and for `$c` of a `<collect hide>`, which is not shown either. Now the choice's text is the text of a `<p>` holding the same content.

    A bare reference to a hidden list (`$l`) is still shown, so its entries still count. `$l[1].hide` is still the entry's source's own `hide`.

    Closes #2375.

- ea21a38: A hidden `<solution>` or `<givenAnswer>` is left out of printed and PreTeXt output, as other hidden components are. Before, it was printed as an empty block with its "Solution" or "Answer" title.

    Compatibility change: for hosts using `saveRendererState`, newly saved renderer-state snapshots no longer include hidden solutions or given answers, so `forceShowSolution` can no longer reveal them from those snapshots. Previously saved snapshots are unchanged.

- b516ac8: A component's own `hide` carries to every reference to it, and a hidden component keeps its label.

    - **A reference to a hidden group, select, repeat or list is hidden** (INHERITANCE-2.4, #246). A component written with `hide` was hidden wherever it was referenced only when it was a plain component such as a `<math>` or a `<point>`. A bare reference to a hidden `<group>`, `<select>`, `<repeat>`, `<repeatForSequence>`, `<conditionalContent>`, `<sequence>`, sampler, `<sort>`, `<shuffle>`, `<intersection>`, `<substitute>` or list (`<numberList>`, `<pointList>`, `<cumulativeSum>`, …) was shown, and so was `<text extend="$s"/>` of a hidden select. Each is now hidden, as `<group extend="$g"/>` and `$c` of a `<collect hide>` already were. This is a breaking change for content that hid one of these and showed it elsewhere with `$x`: move the definition into a `<setup>`, or write `hide="false"` on the reference. Hiding that comes from a container or a `<setup>` still does not carry, a reference with its own `hide` is hidden or shown as it says, and a reference to one part of a hidden component (`$s[1]`, `$s.t`, `$l[2]`) or to a property of it is shown. A bare reference to an input or an `<answer>` is still shown, since it is the value entered or submitted, a property; `<mathInput extend="$mi"/>` of a hidden input is hidden with it.
    - **A hidden component keeps its label** (#571). `$P.label` of a `<point hide>` with a `<label>` child was blank, and so was the label of `<point extend="$P" hide="false"/>`; both now show the label, as `<point copy="$P" hide="false"/>` did. The same held for the children of a `<label>`: a `<text>` or `<m>` in the label of a hidden point, or in a `<label>` inside a hidden `<p>`, was left out of the label, and `$l.text` of a `<label name="l" hide>` left out all its components. Only a `<label hide>`, or a child of the label with its own `hide`, is left out of an object's label now, and a label's own value keeps every child without a `hide` of its own. A reference in a `<label>` or a `<choice>` (`$t`) is left out of its text when its referent is hidden, as it is not drawn there; a `<choice>`'s text used to include it, and such a reference no longer leads a list item (`<li>$t more</li>`) as if it were drawn.
    - **A reference to a label in the loose text of a `<section>` no longer reports a cycle** (#1463). `Click the $toggle.label button.` written directly in a `<section>` that holds `toggle` gave `doenet-e0005`; it now shows the label.

    Closes #246, #571, #1463.

- 05eef2c: A new `maxNumAttempts` flag lets the hosting page cap how many times each answer can be submitted, without editing the document. Pass it in `flags` (for example `flags={{ maxNumAttempts: 3 }}` on `DoenetViewer`, in the standalone build's config or the iframe wrapper's props), or as `data-doenet-max-num-attempts="3"` on the standalone container.

    - An answer allows the smaller of the flag and the author's `maxNumAttempts`, so an author's stricter limit still holds and a larger flag never raises it.
    - Inside a container with `sectionWideCheckWork`, the flag caps that container's check-work button.
    - `maxNumAttempts` on an answer (and on a section-wide check-work container) now reports the limit that applies, and `numAttemptsLeft` and the "attempts remaining" note count down from it, as do the attempt counts in a `"submitted"` event. A reload keeps the submissions already used.
    - The flag is read when the document starts; changing it on a mounted viewer takes effect at the next start.
    - The default, `null`, means no cap, so documents behave as before unless the host sets the flag.

- 5c8f0e0: An index after a property selects the entries of the property's value, as an index into a `<math>` holding that value does: `$P.coords[1]` of `<point name="P">(3,4)</point>` is `3` (as `$P[1]` and `$P.xs[1]` are), and `$mi.immediateValue[2][1]` of a matrix is its entry in row 2, column 1. The same holds after an entry of a list (`$pl[2].coords[1]`), after a reference to the component, with an index from a value, in an attribute and written as a tag, and a write through one (`<mathInput bindValueTo="$P.coords[1]"/>`) changes that coordinate. It holds too for a property whose type the document decides when it loads, such as `$a.submittedResponse[2]` of an `<answer>` with a `<mathInput>`, and for `$a.currentResponse[2]`. An index after a property whose value is a list selects the list's entry: `$a.submittedResponse[2]` of an answer whose response is a `<choiceInput selectMultiple>` is the second choice selected, and `$img.licenseCodes[1]` an image's first license code. A property whose value has no entries (`$n.value[1]`) still names nothing with warning `w0100`; an index past the entries names nothing, silently.

    **Breaking:** `$P.coords[1]` and `$pl[2].coords[1]` were a blank with warning `w0100`, and now give the coordinate; `$a.submittedResponse[2]` of a list response and `$img.licenseCodes[1]` were the same blank, and now give the entry. `$a.currentResponse[1]` was the whole response and `$a.currentResponse[2]` a blank; they now give the response's entries, as `$a.submittedResponse[1]` does.

    **Breaking:** an index after a property that stands for an array's entry (`x` for the first coordinate, a `<choiceInput>`'s `selectedValue`, an `<odeSystem>`'s `numericalSolution`), or after that entry named directly (`$P.x1[2]`), now selects the entries of that entry's value, as after any property, instead of the array's other entries. `$P.x[2]` of `<point name="P">(3,4)</point>` was `4` and `$P.x[1]` was `3`; both now name nothing with `w0100`. `$ci.selectedValue[2]` of a choice holding `(7,8)` was a blank and is now `8`. `$ode.numericalSolution[2]` was the second solution and now names nothing with `w0100`: write `$ode.numericalSolutions[2]`.

- 891aafe: An index selects the entries of a value, the same way for every component whose value has them: the coordinates of a `<point>`, `<vector>` or `<coords>`, the entries of a `<math>` or `<mathInput>` whose value is a tuple or vector, and the rows of a matrix.

    - **A matrix is indexed by row.** `$A[2]` of a `<matrix>`, a `<matrixInput>`, or a `<math>` or `<mathInput>` whose value is a matrix is its second row, as a 1×n matrix, and `$A[2][1]` is the entry in row 2 and column 1. An index on a `<matrix>` used to be ignored, showing the whole matrix, and one on a `<matrixInput>` showed nothing. A write through the index, such as `<mathInput bindValueTo="$A[1][2]"/>`, changes that entry.
    - **`$m.value[2]` is the same as `$m[2]`**, where it used to show nothing and warn.
    - **A single expression has no entries.** `$m[1]` of `<math>5</math>` now names nothing and warns, where it used to show `5`, and so does an index into any other math whose value is a single expression, such as a `<sum>`, an `<evaluate>` or an `<interval>`. That is the same as `$n[1]` of a `<number>`, `$t[1]` of a `<text>`, and an index into any other component with a value, such as a `<boolean>` or an input, which now give that same warning in place of saying that an index cannot select anything in them. Nor does an entry that is a single expression: `$m[1][1]` of `<math>(8, 9)</math>` names nothing and warns, where it used to show `8`. An index into a `<mathInput>` with nothing entered yet is not warned of. When a value changes shape, an index names an entry or nothing as it changes, silently, like an index past the end.
    - **An index on a `<spreadsheet>`** warns with the reference to write instead: `$ss[1][2]` says to write `$ss.cells[1][2]`.
    - **Indices pass through the entries of a list.** `$r[2][1]` of a `<repeat>` or `<repeatForSequence>` of points is the first coordinate of the second point, as `$pl[2][1]` of a `<pointList>` is; it used to name nothing. `$ml[2][1]` of a `<mathList>` whose second entry is a matrix is its first row (which is not written through the index), and `$ml[2][1]` of one whose second entry is a single expression is a blank, where it used to be that entry, as an index past the end of an entry already was. An index into an entry is warned of as on a component: `$pl[2].coords[1]` names nothing and warns, where it showed the whole coordinates, and `$pl[1].xs[0]` and `$l[1][0]` warn that they name nothing.
    - **A pick or iteration holding only a reference to a list** passes an index on to the list, as one holding the list itself does: `$s[1][2]` of `<select name="s"><option>$l</option></select>` is entry 2 of `l`. An index past the end of the list is silent; past the iterations of a referenced repeat it says how many there are. A pick holding one value, or a reference to one (`<option>$m</option>`), passes an index on to it too: `$s[1][1]` is the first entry of `m`'s value.

- 5965ede: Report an index that names nothing the same way however it is written. An index of 0 or a negative index, such as `$l[0]` or `$l[-1]`, now gets the same warning as `$l[$i]` when `i` is 0: "No referent found for reference", quoting the whole reference. It used to get a warning with no code that quoted only `$l`. The same goes for `$P.xs[0]`, which gave no warning, and for `<math extend="$l[0]"/>`. An index past the end, such as `$l[10]`, still shows nothing without a warning, since a list's length can change.

    An index on a property that is not a list, such as `$n.value[1]` for a `<number>`, now shows nothing. It used to show the number's value while warning that the index could not be used. A `<mathInput bindValueTo="$n.value[1]"/>` is likewise no longer bound to the number. And an `<updateValue>` or `<animateFromSequence>` whose `target` has such an index now changes nothing and warns that its target is invalid. It used to change the whole property. A `target` with an index of 0, such as `$P.xs[0]`, now also gets the "No referent found" warning. An index into a property of an entry of a list is not changed: `$pl[2].coords[1]`, for a `<pointList>`, still reads the whole of `coords`.

    A name that names nothing (`$nothing`) or more than one thing now gets a coded warning that quotes the whole reference, such as `$nothing.x[2]` rather than `$nothing.x`.

    Closes #2407.

- 1b8a891: **Breaking:** an index never selects a child of a container (NAMES-1.3 revised). A `<group>`, a pick, a case or an iteration whose whole content is **one component** stands for that component and passes the index on to it, and the component decides what the index means. Any other group names nothing after an index: the reference is a blank (`＿`) with the warning `doenet-w0188`, which says how many components the group holds and how to name the child instead (`$g.b`, or "give it a name"). Before, an index selected the child. The deprecation warning `doenet-w0179` it gave in unreleased builds is retired.

    - **One component takes the index.** With `<group name="g"><math>(1,2,3)</math></group>`, `$g[2]` is `2`; with `<group name="g">$nl</group>`, `$g[2]` is entry 2 of `nl`; with `<option><point>(7,8)</point></option>`, `$s[1][1]` is `7`; with `<group name="g">$r</group>`, `$g[2]` is iteration 2 of `r`; with `<group name="g">$cc</group>`, `$g[1]` is the case `cc` shows, and so it is for a group holding `$g`. A component with nothing to index gives a warning: `doenet-w0100` for a `<number>` holding one number or for text, `doenet-w0180` for a `<p>`. A further index goes on into what the first one reached: with `<group name="g">$ml</group>` of a `<mathList>` of tuples, `$g[2][1]` is the first entry of the second tuple. A write through the index changes the entry (`<mathInput bindValueTo="$g[2]"/>`). Blank text and a `<setup>` don't count; any other text does, so `<group>Value: $nl</group>` holds two.
    - **Several components name nothing**, in every form a group takes: a `<group>` the author wrote, an extend or a `copy` of one, and one reached through `<collect>` or by name (`$g[2]`, `$a.g[2]`, `$c[1][2]`); what a `<select>` picked (`$s[1][2]`), what a `<conditionalContent>` shows (`$cc[1][2]`), an iteration of a `<repeat>` or `<repeatForSequence>` (`$r[1][2]`), and an extend of an iteration; and an index that is not a literal (`$g[$i]`) or one past the end (`$g[5]`).

    These are unchanged: an index still selects the entries of a list, the iterations of a repeat, the picks of a select and the items of a `<shuffle>`, `<sort>` or `<collect>`. When an iteration or a pick holds only one list or repeat, an index after it still passes to that (`$r[1][2]`), and also when it holds only a reference to one (`<option>$l</option>`). An unnamed component in an iteration keeps the id it had (`r:1:2`).

    Ids change in one case: the iterations of a repeat that is a group's whole content can now take their id from the group (`g:1` rather than `r:1`, and `e:1` rather than `e.r:1` for an extend `e` of that group), since `$g[1]` names them too; this id is also the `rootName` that an answer's `submitted` event reports.

    Also fixed:

    - An index after a group is never passed to several of its items as a property. A group holding two components names nothing after an index, and one holding one passes the index to it, so `$g[2]` of `<group><math>(4,5,6)</math></group>` is `5` by that rule, and of `<group><math>(4,5,6)</math><number>9</number></group>` names nothing. Fixes #2166.
    - An index into a group whose child is a reference not yet expanded (`$g[1]<group name="g">$x</group>`) no longer stops the document from loading; the index passes to what `$x` names. Closes #1942.
    - `$st[2]` of a `<setup>` is a blank, where it showed nothing.
    - The v0.6 to v0.7 converter writes a `<copy componentIndex="1">` into a `<group>` holding one component as the bare reference `$g`, which stands for that component (`$g[1]` would index into it). v0.6 counted `componentIndex` with the composites in the group expanded, but kept a nested group, or a copy of one, as one component, so a group holding one nested group counts as holding one, and a group holding a `<sequence>`, a `<map>` or a copy of a sequence does not. Any other `componentIndex` into a `<group>` is left as it was, with the diagnostic `copy/unresolved-referent`, as `$g[2]` would name nothing or something of another type. A `componentIndex` into a `<select>` or a list is converted as before (`$s[1]`, `$q[2]`).
    - A component named in the arguments of a function reference that names nothing (`$$f(<math name="m">x</math>)` with no `f`) is made, as if written in a `<setup>` at the reference's place (NAMES-1.5): `$m` is `x`, where it was a blank. A name the same as another in the same scope is ambiguous (`doenet-w0105`), as one written in a `<setup>` is. The arguments are still not shown. Closes #2489.

    An index past the dimensions of a value, or into a value with no entries, names nothing with the warning `doenet-w0100` in more places (#2478):

    - an index into an entry of a `<numberList>`, `<textList>` or `<booleanList>`, and into the pick of a `<selectFromSequence>`, `<selectPrimeNumbers>`, `<selectRandomNumbers>` or a sampler (`$nl[2][1]`, `$s[1][1]`), where it named nothing silently, as `$n[1]` of a `<number>` does;
    - an extra index on an entry of an array property named directly (`$line.point1[2][1]`, `$f.maximumLocations[1][1]`), where the extra index was dropped, as `$line.points[1][2][1]` does (a property that stands for an array's first entry still takes an index among the entries, so `$ode.numericalSolution[2]` is the second solution, as before; so does that first entry named directly, so `$P.x1[2]` is `x2`, as before);
    - an extra index on an array property of a list entry (`$pl[2].xs[1][1]`), where it gave `doenet-w0180`.

    A write through any of these is refused. Also, `$pl[2].value[$i]` of a `<pointList>` is the same as `$pl[2].value[1]` when `i` is 1, where it named nothing, and `<group extend="$r[1]"/>` of an iteration that does not exist when the document loads follows the iteration when it appears, as after a reload, where an index after it named nothing.

    Closes #2517. Closes #2478.

- 41cbb0e: An index selects among the items a component makes (the entries of a list, the iterations of a `<repeat>` or `<repeatForSequence>`, the picks of a `<select>`) and no longer among the children of a container. To reach something inside an iteration or a pick, name it: `$r[2].x`, `$s[1].x`.

    **Breaking: nested repeats take one index per level.** When the whole content of an iteration or a pick is one component, such as a repeat or a list, an index after the iteration passes to that component. In `<repeat name="r"><repeat>…</repeat></repeat>`, `$r[1][2]` is now iteration 2 of the inner repeat in iteration 1, where it used to name nothing. What used to be written `$r[1][1][2]` is now `$r[1][2]`, and the old form reads with the new meaning: iteration 1 of the inner repeat, then index 2 into that iteration. Likewise `$s[1][2]` on a `<select>` whose options each hold one list is entry 2 of the list that was picked.

    **Breaking: an index does not select a child by its position.** `$g[2]` on a `<group>`, `$s[1][2]` into a picked option, `$r[2][1]` into an iteration and `$cc[1][2]` into what a `<conditionalContent>` shows name nothing when it holds several components, with the warning `doenet-w0188`, which shows the reference to write instead, naming the child. When it holds one component, the index passes to it, as above.

    The warnings for an index that names nothing now say what the author wrote, rather than naming an internal type: `$s[3]` on a `<select>` that picked two options says the select made only 2 picks, and `$sec[2]` on a `<section>` says that an index cannot select anything in a `<section>`, where it used to say it could not find a property `sec[2]`.

- b57f641: An index is applied the same way everywhere (NAMES-1.3). Some documents now show something different, as listed.

    - **An extend or copy of an iteration indexes as the iteration**: with `<group name="g" extend="$r[1]"/>` of a `<repeat>` whose iterations each hold one `<repeat>`, `$g[2]` is `$r[1][2]`, iteration 2 of the inner repeat, where it named nothing.
    - **An index past a value's dimensions names nothing, with the warning `doenet-w0100`**, where the extra index was dropped: `$P[1][1]` of a `<point>`, `$v[1][1]` of a `<vector>`, `$M[1][2][3]` of a `<matrix>` or `<matrixInput>`, `$P.xs[1][1]`. The same holds for an index past the dimensions of any array property, such as `$poly.vertices[1][2][1]`, `$f.maxima[1][2][1]` or `$ss.cells[1][1][1]`. An index into a property of every entry of a list that isn't an array also names nothing with `doenet-w0100`, as `$P.coords[1]` does. Before, `$l.coords[1]` ignored the index and showed every entry. `$l.value[2]` of a list is now `$l[2]`, entry 2, as `$m.value[2]` is `$m[2]`, where it also showed every entry, and `$pl.value[2].x` of a `<pointList>` is `$pl[2].x`, where it showed `＿`.
    - **An index selects an entry at every level that has one**: `$m[1][2]` of `<math>((1,2),(3,4))</math>` is `2`, where it named nothing, and `$l[1][1][2]` of a `<mathList>` whose first entry is a matrix is the matrix entry. The same holds after `.value`: `$l[1].value[2][1]` is `$l[1][2][1]`, where it named nothing. A write through such an index changes that entry.
    - **An index into a scalar entry of a list of maths names nothing, with `doenet-w0100`**, as `$m[1]` of `<math>5</math>` does: `$l[2][1]` of `<mathList>1 2</mathList>`. An index past the end of an entry names nothing, silently: `$tl[1][3]` of `<tupleList>(1,2) (3,4)</tupleList>`. Both are missing, and a write through them is refused, where it replaced the entry or lengthened it. A write of a row of a matrix entry through an index (`$l[1][2]`) now changes that row, keeping its length, as for a `<matrix>`.
    - **An index never reaches the `<setup>` a `<repeat>` adds to an iteration for its `valueName` and `indexName`**: with `<repeat name="r" valueName="v">$l</repeat>`, `$r[1][4]` past the three entries of `l` names nothing, silently, and `$r[1][4].v` is not the value of `v`. An index after an iteration that holds one component passes to it (`$r[1][2]` of `<repeat><text>$v</text></repeat>` is an index into the text, which names nothing with the warning `doenet-w0100`), and after one that holds several names nothing with the warning `doenet-w0188`, as an index after such a `<group>` does.

    Closes #2438.

- 63b0540: An inline `<choiceInput>` whose choices contain math no longer opens its menu past the bottom of the page or embedding frame. Once the math in the choices is drawn, a menu that no longer fits below the control opens above it, or scrolls within the room below.
- cfe9682: Cells core: an input's `focused` follows the reader's focus, as the current core's does. It is written by the input's `focusChanged` action and is never saved, so a reload starts unfocused. Focusing an input presses nothing that waits on it. An answer's `focused` is true while one of its inputs has the focus, the input it makes included.
- 470974b: Viewer: keys typed quickly into a math input, text input or code editor are no longer lost.

    Core sends the renderer update for an action and then replies to the action, but the two reach the viewer on different message channels, so the reply can be handled first. The reply cleared the value the input had put on screen ahead of core, so the update that followed was taken as news: it carried the value from that earlier key, the input redrew with the later keys missing, and the keys typed afterward built on the shortened value. Typed "9081" could end as "90". It took keys arriving in a burst to see it: a fast typist on a slow device, or assistive technology or automation that sends keys quickly.

    Core's reply now says whether it sent the action a renderer update. When it did, the viewer keeps the value until that update arrives; when it did not, the viewer lets go of the value at once. An update held back while an input's own action was in flight is now shown if that action changes nothing, so an input no longer keeps showing an old value after, for example, pressing Enter with nothing new to commit while another part of the document changed it.

- cfe9682: Cells core: every input has the `label`, `focused` and `shortDescription` properties the current core has. A matrix input, a fraction input, a slider, a Parsons problem, a matching, a card sort, a subset-of-reals input and a series now take a `label`. An input's `focused` is false, since the core follows no focus. An input's `shortDescription` with none written is the empty text. Where the current core gives it another one, it is refused: an extend's or a copy's, or an input written in math with no label. A slider passes `rotateTickLabels` to its renderer. `labelIsName` splits a name into words as the spec says and keeps their case: `myPoint` is labeled `my Point`, `ABCdef` `AB Cdef`, `x2Go` `x2 Go` (#3621).
- cfe9682: Cells core: more input properties, as the current core has them.

    - A fraction input's and a matrix input's `unionFromU` makes their boxes read a `U` that stands on its own as a union, as a math input's does.
    - A fraction input's `prefillNumerator` and `prefillDenominator` can be read: each box's prefill as written.
    - A choice input's `valueToRecordOnSubmit` is its `selectedIndices`.
    - An index on a list input named as a field of its answer's record, as in `$a.submittedResponses.mi[2]`, is that entry of the response. It used to be an error (doenet-e0101).

- c1f245c: Cells core: an inline `<choiceInput>` written inside an `<m>` adds its selected choices to the expression, or a blank while none is selected, as the JavaScript core does, not the texts of all its choices. A math input's `rawRendererValue` is its `prefillLatex` as written until a value is entered or typed, as its box shows it.
- b4aea4f: An attribute that can do nothing is an error, one that does nothing as written is a warning, and a tag placed where nothing uses it is reported.

    - An attribute a tag doesn't have is the error `doenet-e0004` on a `copy`, `copyWithState` or `extend` too, as written plainly; it was the warning `doenet-w0187`, now retired. It is marked at the attribute, and the copy is still made. On a `<module>`, plainly, copied or extended, an attribute its `<moduleAttributes>` don't declare is `e0004` too (it was `doenet-w0168` on an extend, and nothing otherwise).
    - An attribute the tag has that its mode doesn't read is a warning at the attribute, saying which modes read it (`doenet-w0217`): a sampler's `mean` with `type="uniform"`, `from` and `to` with `type="gaussian"`, a `<chart>`'s `bins` on a chart that isn't a histogram, `markers` on one that isn't a line chart, …
    - `<proof>` no longer has `includeAutoNumber` and `includeAutoNumberIfNoTitle`, which did nothing on it: written, either is `e0004`.
    - A `<row>` or `<column>` outside a `<matrix>` no longer takes `functionSymbols`, `referencesAreFunctionSymbols`, `splitSymbols` or `parseScientificNotation`, which it ignored: written, each is `e0004`. In a `<matrix>` they work as before.
    - A size (`width`, `height`) written as something it can't read is warned of at the attribute: a unit it doesn't know (`300 furlongs`, which was read as pixels), a value that doesn't begin with a number (`wide`, which gave no size at all) and a negative size are ignored, with `doenet-w0218`, and the default size is used; a percentage past 100% is read as 100%, with `doenet-w0220`; and `em`, read as a multiple of 100% rather than of the font size, gets `doenet-w0219`. A unit is read in any case: `1 In` is an inch (it was read as 1 pixel). A size from a reference (`width="$w px"`, `width="$t"` with a `<text>`) is read by the same rules, as its value changes too, with no warning: one past 100% is 100%, and one it can't read gives the default size (a negative size was used as is, and `$w furlongs` gave no size, with an error). A `<text>` referenced as a size is read as the size it says (`5px`).
    - A tag that only some parents use, placed where it is taken only as any content (a `<series>` in a `<section>`, also through a `<group>` or a `<repeat>`; an `<award>` or a `<legend>` outside an answer or a graph), is an invalid child (`doenet-w0107`), as it was already in a `<p>`. One referenced elsewhere is a definition and isn't reported: `<award name="aw">` at the top level used as `<award copy="$aw"/>` in an answer, or a `<group name="g">` of `<when>`s used as `<award>$g</award>`.
    - **Breaking:** the `<constraints>` wrapper is removed. Write a point's constraints directly in it (`<point><constrainToGrid/></point>`). `<constraints>` is now an unknown tag (`doenet-e0002`): the point holding it is shown as that error (in a `<graph>`, the graph is), and the rest of the document loads.
    - The overspecified-vector and -ray warnings (`doenet-w0007`, `doenet-w0005`) name the ignored attribute and what decides the value instead.

- 1f2215b: Viewer: on iPhone and iPad, dragging on a document scrolls the page again. Some documents used to snap back to where they were whenever the reader let go, so the reader couldn't scroll them.
- f06bfa0: Math input: students can enter a "given" or "such that" bar, as in `P(A|B)` or `{x|x>0}`, without LaTeX.

    - Typing `|` still starts an absolute value. But if the student then types the closing `)`, `]` or `}` of the bracket around it, before any second `|`, the bar becomes a single `\mid` bar. Before, `P(A|B)` came out as `P(A|(B)|)`. Absolute values such as `|x|` and `f(|x-1|)` are unchanged.
    - If the student meant an absolute value and forgot its closing bar, typing the missing `|` later in the same bracket turns the given bar back into an absolute value: `f(|x)` becomes `f(∣x)`, and typing `|` after `x` gives `f(|x|)`. The virtual keyboard's `|a|` key never does this; it always starts a new absolute value.
    - The `|` key on the virtual keyboard's `$%∞` palette now inserts that bar. It used to show the words "vertical bar". Typing `\vert` now displays a bar too.

- 848bc77: Editor and VS Code extension: the language server's names and diagnostics come from the cells core, through the core API (`@doenet/doenetml-core/analyze`), so the editor reports what the core will report when the document runs.
- f2e9b34: A legend positioned at the right of a graph stays against the graph's right edge when the graph's limits change or the graph is resized. It used to run past the right edge or stop short of it. A boxed legend's box also stays sized to its labels in those cases, wherever the legend is positioned; a label used to spill out of the box or leave it too wide.
- 463c5a4: An `<answer>` whose award is a list of maths adds a `<mathInput list>` for the reader to enter it, and compares the entries one by one, as before: in order, or as multisets with `unorderedCompare` or `unordered`, with partial credit per entry with `matchPartial`. A list is decided from what is written, whatever its count: a `<list>`, `<mathList>` or `<numberList>`, a `<sequence>`, a `<collect>`, a chooser of several, a `<select>` whose every option is a list, a reference to one (`<answer>$l</answer>`, `$P.xs`, a `<group>` holding a list or a `<collect>`, a `<math copy>` of a math with a comma), or text with a comma outside brackets (`<answer>1, 2</answer>`, `<award>2, -5</award>`, `x=1, y=2`), which the award reads as a `<mathList>`. This restores the credit such answers gave before `<mathInput>` took one value. An answer with a plain `<mathInput>` written in it whose award is a list of maths warns, `doenet-w0221`, suggesting `<mathInput list>`. The reader's list is recorded as one response, as before.
- ed50f16: Lists: a missing entry is a blank entry, and a reference to one entry of a list follows that entry.

    - **A missing entry is a blank entry (VALUES-2.3).** In a list (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`, `<pointList>`, `<vectorList>`), a reference that names nothing is an entry shown as `＿`, where the list skipped it: `<mathList>$l[5] 2</mathList>` past the end of `l` is `＿, 2`, not `2`, and so is `<mathList>$nothing 2</mathList>`. A `<number>$nothing</number>` among a list's children is a blank entry too, where it was `NaN`. A list tag of an index that names nothing, such as `<numberList extend="$l[$i]"/>` past the end of `l`, holds one blank entry, where it was empty, unless it is written with `removeEmptyArrayEntries`. A reference to a blank entry, and a tag of one (`<number extend="$a[1]"/>`), is missing, so it shows `＿` and never equals anything; a `copy` of one made while it is blank (`<number copy="$a[1]"/>`) is missing for good, as a `copy` of a missing component is, and one made before it was blank keeps the value it was made with, after a reload too. A property the list computes from each entry's value, such as a point's coordinates, `x` and `y`, or a math's `numDimensions`, is blank for a blank entry: `$pl.y` of a `<pointList>` whose second point is blank is `6, ＿`. A blank entry takes no write, and is made from its reference again once that names something. A blank point or vector is missing, not `<point/>`'s `(0, 0)`: it isn't drawn in a graph and can't be dragged. A `<collect>`, `<sort>` or `<shuffle>` of a list keeps that list's blank entries as blank entries.
    - **A shape made from a missing point is missing (VALUES-2.3).** A `<polygon>`, `<polyline>`, `<triangle>`, `<rectangle>`, `<curve>`, `<circle>`, `<parabola>`, `<line>`, `<lineSegment>` or `<angle>` whose `vertices`, `through` or `endpoints` include a missing point (`$pl[3]` past the end of `pl`, a missing `$M`) is missing: it isn't drawn and shows `＿`, where it left out `$pl[3]` and used `(0, 0)` for `$M`. It is drawn again once the point is there. So is a `<function>` made `through` a missing point, and a `<bestFitLine>` whose `data` includes one.
    - **A reference to one entry of a list is fixed as the entry's source is.** `<math extend="$c[1]"/>` of a `<collect>`, `$c[1]` drawn in a graph, and `<math extend="$pl[1].x"/>` of a `<pointList>` are fixed, and fixed in place, when the component the entry comes from is, where only a reference to a whole point was. So is a `copy` of such an entry, taking what is written on that component.
    - **A list `extend` through a path such as `$r[1].ml`** takes all the attributes of the list it names (`hide`, `fixed`, `displayDigits`), where it took only `unordered`, and follows them when the path comes to name another list. A `copy` of it pastes that list.
    - **An item of a `<collect>`** carries the `simplify` of the math it collected to a tag of it (`<math extend="$c[1]"/>`), as it carries `styleNumber` and `renderMode`.
    - **A label written through an entry** (`<textInput bindValueTo="$c[1].label"/>` of a `<collect>` or `<pointList>`) is written to the point the entry comes from.
    - **A point made from an entry of a list** (`<point extend="$l[1]"/>`) follows the entry as it changes to a tuple and back, as one made from a `<math>` does.
    - **A `<repeat>` of a `<point>` with one coordinate** (`<point>(<math>($v, 2)</math>)</point>`) takes that coordinate's value as its coordinates when referenced as a whole (`$r` is `(1, 2), (2, 2)`), where it was `1, 2`.

    Closes #2221, #2239 and #2244. The list part of #2461, and items 1–3 of #2521.

- aef30bf: A `copy` of a `<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`, `<intervalList>`, `<tupleList>`, `<pointList>` or `<vectorList>` is now that list's DoenetML pasted, as a `copy` of any other component is. A reference written in the list stays live in the copy: `<mathList copy="$l"/>` of `<mathList name="l">$mi 2</mathList>` now follows `mi`, where before it held the values `l` had when the copy was made. The children the list names can also be reached through the copy (`$c.h`), whether the reference is written before or after the copy, and through a copy of a copy (`$c2.h` for `<mathList name="c2" copy="$c1"/>`), as for a copy of a `<p>`. The name of the list it copies is not a name inside the copy: `$c.l` names nothing, as it never did for a copy of a `<p>`. The same holds for an `extend` of a list (`$e.l`). So a reference written in the list by the list's own name, such as `$l.h` in `<mathList name="l">`, refers to `l` in the copy too, as `$P.h` does in a copy of a `<p name="P">`; before, it referred to the copy's own `h`.

    A `copy` of an `extend` of a list (`<mathList copy="$e"/>` of `<mathList name="e" extend="$l"/>`) is likewise the DoenetML of `l` pasted, not linked to `l`, and a `copy` of an `extend` of a `<repeat>` pastes the repeat. A `copy` of an `extend` of a property (`<mathList name="ex" extend="$P.xs"/>`) still holds the values it had when the copy was made.

    This changes what such a copy shows once a value it references changes. A copy made after the reader has changed the list still starts from the list's current values, and keeps them through a reload.

    References in the attributes written on a copy of a list, such as `hide="$h"`, resolve where the copy is written, not to a child of the same name inside the copy, as they already did for a copy of any other component.

- 0434010: More of what an index into a list reads, and the properties of a list's entries:

    - **A `<textList>` or `<booleanList>` that also holds a `<sequence>` no longer stops the document.** `<textList name="t">a <text>$t[3]</text> <sequence type="letters" length="$k"/></textList>` loaded while `k` was 0 and stopped with a circular dependency once `k` grew. It is now a circular-dependency error (`doenet-e0005`) where `$t[3]` is written, as the same list of numbers is. In a list that holds a list (a `<sequence>`, another list, a reference to one), an index that names a piece of text, after children that are one entry each, reads only that piece: `<numberList name="l">3 <number>$l[1]+1</number> <sequence length="2"/></numberList>` is `3, 4, 1, 2`, where it was `doenet-e0005`. An index naming a component there still reads every child, so `<numberList name="l"><number>3</number><number>$l[1]+1</number><sequence/></numberList>` is still `doenet-e0005`.
    - **A reference to a property, and an index from a value, are one entry.** `<numberList name="L">$P.x <number>$L[1]+1</number></numberList>` and `<numberList name="L">$o[$i] <number>$L[1]+1</number></numberList>` work; they were `doenet-e0005`, and everything that read the list was blank. An entry after `$o[$i]` is found only once `$i` is known, so `<textList name="l">$o[$n] b</textList>` with `<number name="n">$l[2]</number>` is `doenet-e0005` where `$n` and `$l[2]` are written, where it was at `$o[$n]`.
    - **A row, a column or an entry of a list entry read as a matrix.** `$g[2].matrix[1]` of a `<mathList>` is the entry's first row, as `$w.matrix[1]` of a `<math>` is; `$g[2].matrix[1][2]`, `$g[2].columns[2]` and `$g[2].rows[1]` too. They were blank, with a warning that an index can't select anything in the list. They are read only: an input bound to one doesn't change the entry, as it would change the `<math>` written alone.
    - **A property the entry doesn't have** (`$g[2].xs` of a `<mathList>`) warns that the reference names nothing (`doenet-w0104`), as `$w.xs` of a `<math>` does, not that an index can't select anything in the list.

- 6470708: A point or vector taken on its own from a `<collect>`, `<sort>`, `<shuffle>`, `<pointList>` or `<vectorList>`, such as `<point extend="$c[1]"/>`, is now fixed when it is placed in a fixed graph, so dragging it no longer moves the point or vector it comes from. It also has `fixLocation` when that point or vector has it, so the graph no longer offers a drag that does nothing. A point or vector taken from a `<sort fixed>` or `<shuffle fixed>` is now fixed, and dragging it no longer moves the point it was sorted from. A copy, made with `extend`, of a point or other component fixed by its graph or group is now also shown as fixed; dragging or changing it already did nothing.
- c8e87be: A reference to one list entry written among the children of a list, a `<sort>` or a `<shuffle>` (`<mathList>$ml[1] $ml[2]</mathList>`, `<sort>$ml[1]</sort>`) now makes an entry that is fixed, and fixed in place, when the entry it references is, for every list type, as a `<pointList>` already did. So is a list holding such a list (`<sort>$l2</sort>`, `<mathList extend="$l2"/>`), and an entry that references a property (`$P.x` of a fixed point), an entry of a `<sequence>` or an entry of a fixed list.

    A YouTube video's watched time is no longer lost when the browser polls the player late, as it does in a background tab, or when the video plays faster than normal speed: a change of position is counted as a seek only when it is more than the video could have played in the time since the last poll. A seek the player reports no event for is now recorded, rather than counted as watched or dropped. A video whose player reported a duration of 0 when it became ready now takes the duration it reports later, so its `fractionWatched` is no longer stuck at 0, and a positive duration already known (taken from playback on an earlier visit) is not replaced by a ready report of 0. When the video's source changes, its `duration` is cleared along with its watched time, until the new video reports one.

- 4ec1c16: A property of an entry of a `<sort>` or `<shuffle>` that stays a composite (its entries are of different types), where the entry is itself an entry of a list, is now the list entry's. Before, `$s[1].hide`, `$s[1].hidden`, `$s[1].value` and `$s[1].text` were each `＿` there, with a "No referent found" warning. Now `$s[1].hide` is the entry's own `hide`, `$s[1].hidden` is also `true` while the list holding it is hidden inside the sort, and the other properties are the entry's, as for `$l[1].hide` of the list itself.

    Closes #2480.

- 5bf1974: Two regressions found converting activities written for 0.7:

    - **An entry of a list may read another entry of the same list.** `<numberList name="L"><number>3</number><number>$L[1]+1</number></numberList>` is `3, 4` again; it was a circular-dependency error (`doenet-e0005`), and everything that read the list was blank. An index into a list reads that one entry, and the entries before it whose number of entries can vary, since they decide where it is. So an entry may read an earlier one, or a later one when every entry before it is one entry (a `<number>`, a `<text>`, a `<boolean>` or a piece of text), in a `<mathList>`, `<numberList>`, `<textList>` or `<booleanList>` (`<mathList name="m">1 $m[1]</mathList>` is `1, 1`), and an index past the end of a list whose entries are one each is a blank entry (`<numberList name="n">1 $n[9]</numberList>`). Not so in a list with `mergeMathLists`, nor, in a list with a child that may itself be a list (a `<sequence>`, another list, a `<repeat>`, a reference to a list or to a property with several values such as `$P.xs`), for an entry that is a component: the list reads every child to find it, so an entry of that list that reads it is still `doenet-e0005`. Two entries that read each other are still `doenet-e0005`, and so is a `<math>`, or a reference to a math, that reads an entry after it, since its value may be a list that moves that entry: `<mathList name="l">1 $mi 3</mathList>` with `<mathInput name="mi" prefill="$l[3]"/>` is now `doenet-e0005`, where it loaded before.
    - **A property after an index into a list is the entry's own, as on the entry written alone.** `$g[2].list` of `<mathList name="g"><math>(1,2)</math><math>(3,4)</math></mathList>` is `3, 4`, as `$w.list` of `<math name="w">(3,4)</math>` is; it was the tuple `(3, 4)`. `$g[2].list[2]` is `4`, where it was blank with a warning that blamed the list, and `<numberList>$g[2].list</numberList>` and `numInCategories="$g[1].list"` read the entry's items. Where a tuple was wanted, the entry's `list` no longer gives one: `<point coords="$g[2].list"/>` was the point `(3, 4)` and is now what `<point coords="$w.list"/>` is (use `coords="$g[2]"`).

- b1f8676: A point or vector taken from a `<collect>`, `<sort>`, `<shuffle>`, `<pointList>` or `<vectorList>` on its own, such as `$c[1]` in a graph or `<point extend="$c[1]"/>`, now has the label of the point or vector it comes from, is fixed when that one is fixed, and cannot be dragged when that one cannot (including a vector's `headDraggable` and `tailDraggable`). Its own label or attributes, when given, are used instead.
- b175f02: A list's `styleNumber` now fills in the style of each entry whose source sets none, and no longer overrides a style the source sets. This holds for every kind of list, for the entry as it is drawn, as `$l[1]`, and as a component made from it (`<point extend="$l[1]"/>`):

    - `<collect styleNumber="2">` keeps the style of a collected component written with its own `styleNumber`. Before, it drew every collected component in style 2. A collected component that has a style only from where it sits (a `<graph styleNumber="4">`) still takes the collect's.
    - A `<collect>`, `<sort>` or `<shuffle>` that takes its style from where it sits (`<p styleNumber="2">`) draws each entry whose source sets a style in that source's style.
    - An authored list (`<mathList>`, `<numberList>`, `<pointList>`, …) draws an entry written with its own `styleNumber` in that style, and in the list's style otherwise. Before, a `<mathList>`, `<numberList>` or `<textList>` drew every entry in the list's style. `$l[1]` and `<point extend="$pl[1]"/>` now take the entry's style, where before they took neither the entry's nor the list's. The same goes for the entries of a list sorted or shuffled by a `<sort styleNumber="2">` or `<shuffle styleNumber="2">`, which take the entry's style, else the sort's or shuffle's, where before they took the style of where they sat.
    - When neither the list nor the entry's source sets a style, a component made from the entry takes the style of where it is, as it does for a `<mathList>` or `<pointList>`. Before, an extend of an entry of a `<collect>`, `<sort>` or `<shuffle>` took style 1.

    `styleNumber` written on an `extend` of an `<intersection>` now applies to the intersection points, as it does on a `copy` and on an `extend` of a `<group>`.

    Closes #2219. Closes #2374.

- 039f178: A reference to one entry of a list, such as `$pl[2]` of a `<pointList>`, works as a target: in `triggerWhenObjectsClicked` and `triggerWhenObjectsFocused`, in a legend's `<label forObject>`, as a PreFigure `<annotation ref>`, as the `to` of a `<ref>` and as the `target` of a `<callAction>`. An index that changes, as in `$pl[$i]`, follows its value. An entry of a `<mathList>`, `<numberList>`, `<textList>` or `<intervalList>` in a graph can be clicked and focused, firing what names the entry or the list. A reference to the whole list, such as `triggerWhenObjectsClicked="$pl"`, fires on a click of any of its entries, including one from an authored `<point>`; an action that names both the list and one of its entries fires once per click.
- dceca95: An `extend` or `copy` of a list (`<mathList extend="$ml"/>`, `<mathList copy="$ml"/>`) now takes the list's attributes it does not set itself, as an `extend` or `copy` of any other component does: a hidden list's extend or copy is hidden, and it has the list's display settings and style. The list's `maxNumber` now also limits entries written inside it, and the list's `splitSymbols`, `functionSymbols` and `parseScientificNotation` apply to text written inside it. An extend is fixed when the list is or where it sits is. A copy behaves as if the list's DoenetML were pasted there: it has the list's attributes, `fixed` included, as its own, an attribute the list gives by a reference, `unordered="$u"` included, keeps following it, and a later change to the list's own attributes does not reach the copy. An `extend` as a list of something that is not a list, such as `<mathList extend="$P"/>` of a point, likewise takes that component's attributes of the same names, such as `hide`.
- bc8ae8a: Every list now treats an entry whose source is written with `hide` the same way. Before, a `<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`, `<intervalList>` or `<tupleList>` showed such an entry anyway. A `<pointList>` or `<vectorList>` hid it in its graph, but showed it wherever the list or the entry was referenced. Now, as `<sort>`, `<shuffle>` and `<collect>` already did:

    - the hidden entry is not shown, and so is not in the text of what holds the list;
    - `$l[1].hide` is the entry's source's own `hide`, and `$l[1].hidden` is true when that is, or when the list is hidden;
    - a reference to the entry (`$l[1]`), or to the whole list (`$l`), keeps the entry hidden;
    - the entry still counts for indices, so `$l[2]` is still the second entry, and wherever the list is used as a value: `<math>$l</math>` includes it.

    This also holds for an entry inside a `<sort>` or `<group>` written in a list.

    `$l.hide` of a `<collect>`, `<sort>` or `<shuffle>` is now the list's own `hide`, not each entry's. The `hide` of a `<collect>` no longer becomes the `hide` of each entry: `<collect hide>` hides the collect, but `$c[1]` placed elsewhere is shown, as `$l[1]` of any hidden list is. A `<collect>` written with `hide="false"` no longer shows the entries whose sources are hidden, as a `<sort hide="false">` never did: a list's `hide` acts on its entries as a container's does. To show such entries, write a reference that sets `hide` itself, such as `<repeat for="$c" valueName="t"><text extend="$t" hide="false"/></repeat>`.

    An unlinked copy of one entry (`<math copy="$l[1]"/>`) is hidden if the entry was hidden when the copy was made, and keeps that through a save and reload, even if the reader has since hidden or shown the entry's source. Before, a copy of a `<collect>` entry made while its source was shown came back hidden after the reader hid the source and reloaded.

    Closes #2265.

- 52eff90: A list in brackets in a math, written or referenced, gives the same value in every spelling of the brackets, and a few values and messages left over from it:

    - **A written `{}` is the empty set**, as `{$l}` of an empty list is. `<math>{}</math>`, `\{\}` and `\left\{ \right\}` in LaTeX, and `{}` typed into a math input were a set holding a blank, so `<boolean>$s = {}</boolean>` was false for `<math name="s">{$l}</math>` of an empty list, and an answer awarding `$s` gave no credit for a typed `{}`.
    - **Brackets written with `\left` and `\right` hold a list's items.** `\left\{$l\right\}` of `1 2` is `{1, 2}` (it was `{(1, 2)}`, a set holding a tuple), `\left[$l\right]` is `[1, 2]`, and `\left(7, $l\right)` is `(7, 1, 2)`.
    - **Angle brackets around a list follow the round brackets' rules**, written `⟨ ⟩`, `\langle \rangle` or `\left\langle \right\rangle`: `⟨$l⟩` of `3 1 3` is the vector `⟨3, 1, 3⟩`, of `5` is `5`, and of no items a blank with the info `doenet-i0064`; `⟨$l, 7⟩` is `⟨3, 1, 3, 7⟩`, `⟨5, 7⟩` and `7`. `<point>⟨$l, 7⟩</point>` and `<vector>⟨$l, 7⟩</vector>` take the items as coordinates, as `($l, 7)` does. The info now says there is no empty tuple, array or vector.
    - **Brackets that only group an empty list give no info.** `(($l), 7)` and `([$l], 7)` of an empty `l` are `7`, as they were, without `doenet-i0064` saying the inner brackets are a blank.
    - **An interval written with more than two endpoints is a blank with a warning** (`doenet-w0225`), as `[1, 2, 7)` is, and so `[$l, 7)` of a list of two; it was a blank with no message.
    - **Text typed into a math through a bound input stays when a list in the math changes its number of items.** Typing `(1, 2, y)` over `<math>(<sequence length="$n"/>, x)</math>` and then changing `n` to `3` gives `(1, 2, 3, y)`; it went back to `x`.

    Closes #2722.

- 56d7d37: A list in brackets in a `<math>` is its items written there, also when it has one item or none. `<math>($l)</math>` is a tuple of the list's items, `[$l]` an array and `{$l}` a set, and `($l, 7)` and `{$l, 7}` add `7` after them, for a `<list>`, a typed list (`<mathList>`, `<numberList>`, …), a `<sequence>`, a `<collect>`, and a property of several values (`$P.xs`), referenced in the math or written in the brackets (`<math>{<sequence length="$n"/>}</math>`). `{$l}` is what the set written out is: for `<list name="l">3 1 3</list>`, what `<math>{3, 1, 3}</math>` is. Brackets around one value only group it: `(5)`, `[5]`, `($l)` and `[$l]` of a list of one item `5`, and `($l, $e)` with `e` empty, are all `5`, while `{$l}` is `{5}`. A list with no items gives none (breaking): `{$l}` is the empty set `{}` (it was `{＿}`), `($l, 7)` is `7` (it was `(＿, 7)`) and `{$l, 7}` is `{7}`, also where another component reads its children as a math (`<number>($l, 7)</number>` is `7`, it was `NaN`). There is no empty tuple or array, so `($l)` and `[$l]` of an empty list are still a blank, now with an info at the reference (or at the list written there) saying the list has no items (`doenet-i0064`), which goes away once the list has items. An input bound to such a math types over the value it shows: `<math>($l, x)</math>` of an empty `l` shows `x`, and typing `y` there makes it `y`, as typing over `(＿, x)` did before. A point's or vector's coordinates written in brackets take a list's items as coordinates too (breaking): `<point>($l, 7)</point>` is the point `(1, 2, 7)`, with 3 dimensions, for `l` of `1 2` (it had 2 coordinates, the first holding `1, 2`), and what `<point>(7)</point>` is for an empty `l` (it was `(＿, 7)`), also for a list written there (`<point>(<sequence length="$n"/>, 7)</point>`); moving such a point moves the list's items when they can be changed. Brackets holding only empty lists (`<point>($l)</point>`, `<vector>($l, $e)</vector>`) give a blank point, with the same info. Inside a `<repeat>`, `<group>`, `<conditionalContent>`, `<select>` or a copy, a `<math>` reads an empty list as it does anywhere else: `<repeat><math>$e + 1</math></repeat>` of an empty `e` is `＿ + 1` (it was `+1`), and `<number>$e + 1</number>` there is `NaN` (it was `1`).
- c6e6136: A list of texts with an entry holding a comma, which shows as more entries than it has (`<text>red, green</text>` and `blue` show `red, green, blue`), gives an info naming the entry (`doenet-i0065`), which follows the entry's text as it changes. A function given a list of what aren't values (`$$f($cl)` of a list of `<circle>`s, `<p>`s, or `<group>`s of several, or `<evaluate input="$cl">`) gives a blank with `doenet-w0203`, which suggests an item's property (`$cl[1].radius`), or, for an item of several components, a name given to one (`$l[1].P`), where it was a silent blank or `doenet-w0106` (a list holding a `<group>` of several maths gave the group's maths as the arguments); a list of objects that stand in as maths (`<atom>`s, `<point>`s) still gives their maths, and a list of booleans keeps its `doenet-w0203` saying they are true or false, not numbers. A `<conditionalContent>` or one-pick `<select>` given to a function stands for what it shows, as in an `<evaluate>`'s `input`: a list shown gives its items as the arguments, one value is one argument, and nothing shown gives none (`$$f($cc)` was a blank when a list was shown); when what is shown isn't the arguments the function takes, the whole call is a blank, as an `<evaluate>` is (`$$f($cc, 1)` was `＿ + 1`). Messages name a `<list>` as written: a circular dependency through one (`doenet-e0005`) names `<list>`, not `<mathList>`, and `<atom extend="$l"/>` of a `<list>`, `<sort>` or `<shuffle>` of several atoms suggests `$l[1]` (`doenet-e0064`), unless an item is a `<group>` of several, which `$l[1]` picks whole, or an item can't make the tag (`<text extend="$l"/>` of `<p>`s, or of a `<p>` and a `<div>`). The editor reports a `<list>`'s `type` naming no type of list as the error `doenet-e0099`, as the document does, not the warning `doenet-w0116`.
- ba129da: The list operators `<sortIndices>`, `<tally>`, `<binCounts>`, `<indexOf>`, `<searchSorted>`, `<cumulativeSum>`, `<cumulativeProduct>`, `<cumulativeMin>`, `<cumulativeMax>` and `<differences>` now keep their results in one component, drawn as before, in a paragraph or a graph, instead of making one `<math>` or `<number>` component per result, and a reference to the whole result, such as `$which`, is one component as well. Documents that compute with these operators, such as dot plots, load faster and use less memory, and dragging a point of a dot plot is faster. Wherever the results are used, they read as before: in a `<p>`, a `<math>`, a `<text>`, a `<sum>`, a `<numberList>`, a `<mathList>`, a `<point>`, another list operator, a `<sort>`, a `<repeat for>` or a `<collect>`, through an index such as `$which[2]` or `$pop[$which]`, as their number changes, and with `asList` and the display settings. The display settings (`displayDigits`, `displayDecimals`, `displaySmallAsZero`, `padZeros`, `avoidScientificNotation`) are now attributes of each operator with their types, `<sortIndices>` takes them as well, and each operator has the properties `hidden`, `disabled`, `fixed`, `fixLocation` and the display settings. A property of one result, such as `$cum[2].text`, `$cum[$i].displayDigits` or `$cum[2].numDimensions`, or of every result, such as `$cum.text` or `$cum.fixed` (one value per result), reads as it did. A copy of the whole result, such as `<cumulativeSum copy="$cum"/>`, now shows the operator's display settings, and follows them when they are given as references, as a copy of one result does; it used to show the results unrounded. Four uses differ. A `<collect>` with `maxNumber` counts an operator's results as one item, so `maxNumber="2"` no longer stops partway through them. An index past the items of a `<group>` that holds an operator, such as `$g[4]` of a group holding a three-result `<cumulativeSum>` and a `<math>`, now reads that operator's result at the index, as it already did for a `<point>` in a group, where it used to read nothing. Writing to a result through a reference, such as `<mathInput bindValueTo="$cum[2]"/>`, is refused even when the operator has `fixed="false"`, since the results are computed. A `<collect componentType="cumulativeSum">` now collects a reference to an operator, such as the `$cum` in `<p>$cum</p>`, as it collects the operator itself.
- fc921cb: A property that holds several values, an empty collection in brackets, a group made from one item of a collection, and a tuple given to a function now behave as the collection rules say.

    - A property that holds several values, such as `$P.xs` or `$poly.vertices`, is a list. `$P.xs.numItems` counts its items. A property after it that a list doesn't have, such as `$P.xs.text` or `$poly.vertices.x`, is the warning `doenet-w0200`, which suggests what works: `<text>$P.xs</text>`, or an index, `$poly.vertices[1].x`. `$P.xs[2].numItems`, a property that one math doesn't have, is the warning `doenet-w0104`. `<math extend="$P.xs"/>` of two or more items is the error `doenet-e0064`, as for any list. Its count includes a coordinate that `y` or `z` adds, and a point's `coords`, which replace `xs`, decide it when written out as a tuple: `xs="1 2" coords="(1,2,3)"` holds 3.
    - `doenet-e0064` for a tag of one value made from a list, a `<collect>`, a `<sequence>`, a `<repeat>`, a `<sort>` or a `<select>` that picks several now suggests `<list extend="$l"/>` to keep them all. It used to suggest `<math>$l</math>`, which is a list in a math, the warning `doenet-w0203`.
    - An empty `<sort>`, `<shuffle>` or `<repeat>` in brackets in a math contributes no items, as an empty `<collect>` does. `{$s, 7}` is `{7}`, and `($s)` is the info `doenet-i0064`. The composite used to be a blank there: `{＿, 7}`.
    - `<group extend="$s[2]"/>` of a `<collect>`, `<sort>` or `<shuffle>` is the error `doenet-e0065`, since an index picks one component. An index into a `<repeat>` or a `<select>` can still pick several and makes a group.
    - A function whose formula evaluates a vector-valued function at its own variable, such as `<function name="g">$$f(x)</function>` for `f(x) = (2x, 2)`, has that vector's entries as its outputs: `$$g(3)` is `(6, 2)`. It was `((6, 2), ＿)`.
    - **Breaking:** a tuple given to a function is one argument. `$$f((1,2))`, `$$f($P)` and `<evaluate function="$f" input="(1,2)"/>` give `f` the point. They used to spread its coordinates across the variables of `f`. A function of two variables given one tuple is missing its second argument and is a blank, also as `$$f($v)` in a `<repeat for="(1,2) (3,4)" valueName="v">`. To give each coordinate, write them as separate arguments (`$$f(1, 2)`), or give a list (`$$f($P.xs)`, or a `<mathInput list>`).

- 6414226: The `target` of an `<indexOf>` or `<searchSorted>` that names a whole list, such as `target="$indices"`, is now read by the operator instead of creating a component for each entry of the list. Documents that search lists this way create fewer components. What documents compute and display is unchanged.
- e5ccaa8: A `<list>` with a `type` reads an entry of another type as if it were wrapped in the type's tag (LISTS-2.8). For example, `<list type="point">$mi (3,4)</list>` takes the tuple the math input holds, as `<point>$mi</point>` does. Only a `type` written on the list converts: with none, the type is decided from the items, and a mix is an error.

    - **Entries of another type now convert:** a value, a point, a vector or an interval in `<list type>`, or a tag built on one (a `<matrix>` among texts), is no longer an error (`doenet-e0076`). It is what the type's tag makes of it: a math input or a text among points is a point, a point among vectors is the vector to it, and a boolean among maths, or a math or a point among booleans, is a blank with a warning. An entry in a `<group>` in the list converts as one written in the list does.
    - **An object the type's tag reads converts too:** a `<label>` or an `<atom>` among texts is its text (an atom's name), and an `<angle>`, a `<line>` (its equation) or an `<m>` among maths is its math, as `<text>$L</text>` and `<math>$k</math>` read them. Among booleans, a `<label>`, an `<atom>`, a `<line>` or an `<m>` is a blank with a warning, as in a `<boolean>`.
    - **What the typed list takes, `<list type>` takes:** a `<group>` of entries, a `<matrix>` among maths, and a list-valued property after an index (`$g[1].list`).
    - **An input in a group in a list of values is an error, `doenet-e0100`,** as in a typed list.
    - **An entry the type's tag can't read is still `doenet-e0076`:** a `<line>` in a list of numbers, or an `<m>` in a list of numbers. An `<atom>`, an `<m>` or a `<line>` in a list of points, vectors or intervals is also `doenet-e0076` for now (#3263).
    - **An extend takes its type from its source:** `<list extend="$ml">` of a list with `type` written converts its added children under that type; of a list whose type is decided from its items, an added child of another type is `doenet-e0076`, as in `<list>$ml <point/></list>`.
    - **`type` on a `<list>`'s extend is an error** (`doenet-e0056`, at the attribute), whatever its value: an extend holds its source's entries as the source reads them. Write `type` on the source, or use `copy`. For an `<intersection>`, the `doenet-e0064` message now suggests `<list type="point">$i</list>`.
    - **A point or a vector in a `<boolean>` is a blank with a warning** (`doenet-w0203`, VALUES-1.4), where it was `false` with none.

- 859cbc9: A `<list>` with no `type` warns that an item's type can't be read (`doenet-w0213`) only where the document can't tell when it loads. No warning for a list reading its own entry (`<list name="l">3 $l[1]</list>`) or two lists reading each other's: such a list takes its type from its other items, or, with only text and such entries, from the lists it reads (with `<list name="a"><text>x</text> $b[1]</list>`, `<list name="b">$a[1] y</list>` is a text list too). No warning beside the diagnostic of a reference to a property or an index that names nothing: `<list>$x.nothere 2</list>` gives only `doenet-w0104`, as `<mathList>` does. A name the cases of a `<conditionalContent>` (or options of a `<select>`) declare as different tags (`<list>$cc.x</list>`, or `<list extend="$cc.x"/>`) gives only `doenet-e0094`, where the list gave `doenet-e0076` in its place, also when one of them is an empty list (`<textList name="x"/>`). A reference to a `<slider>` or `<choiceInput>` in a list (`$s`, `$ci`, or `$s2` of `<slider name="s2" extend="$s"/>`) is read with its value type, with no warning: a `<choiceInput>` of text choices makes a list of texts (`red`, which was read as the math `r e d`), and a number `<slider>` a list of numbers (`<list>$s <text>q</text></list>` is now `doenet-e0076`, "a `<number>` and a `<text>`", where it was a list of texts). An input written as a tag is shown where it is written, and is never read as its value: an input must be written where it is shown, so written inside a tag that doesn't show its children, at any depth, it is now an error (`doenet-e0100`), in place of the input, and the tag holding it is that error as the document runs (where the input is in a `<group>`, `<module>`, an iteration or an option there, that wrapper holds the error and the tag reads the rest, as for any error in a `<group>`: `<math><group><mathInput/> + 4</group></math>` is `+4`). That is a `<list>`, a typed list, a `<sort>`, `<shuffle>` or `<collect>`; a list operator (`<sortIndices>`, `<tally>`, `<argMin>`, `<argMax>`, `<indexOf>`, `<searchSorted>`, `<binCounts>`); a value or an operator (`<math>`, `<number>`, `<text>`, `<boolean>`, `<sum>`, `<when>`, `<function>`, `<evaluate>`, …); a graphical object (`<point>`, …); a `<row>` or `<column>` of a `<matrix>`; an `<award>` or `<considerAsResponses>`; and also a `<label>`, `<title>` or `<shortDescription>`, which name something in a few words, a `<ref>`, whose children are the text of its link, clicked as a whole, and a `<choice>` of an `inline` `<choiceInput>` or `<answer>`, shown as text in its menu (a `<choiceInput>` shown as a list of choices shows an input in a choice, and may hold one). It is the error whatever is between: a `<group>`, an iteration, an option or a case, whatever else it holds, a `<module>` or a `<p>` (`<tally><p><mathInput/></p></tally>`). A `<list>`, `<sort>` or `<shuffle>` of content shows its items, so there a group holding an input and other content is shown, inputs and all (`<shuffle><group><mathInput/> text</group> <group><mathInput/> more</group></shuffle>` shuffles the parts); only an input written as an item, or alone in a `<group>`, an iteration, an option or a case, is the error. An input made with `extend` is an input too. Each of these is the error: `<list><slider/> 3</list>`, `<sort><mathInput/> 1</sort>`, `<math>1 + <mathInput/></math>`, `<tally><group><mathInput/> <math>4</math></group></tally>`, `<matrix><row><mathInput/> 2</row></matrix>`, `<label>Name <mathInput/></label>`. Write the input outside with a name and put the reference where its value is wanted (`<list>$s 3</list>`, `<math>1 + $m</math>`). A tag that shows its children may still hold an input: a `<p>`, `<div>`, section, `<li>`, `<span>`, `<m>`, `<answer>`, `<feedback>`, `<graph>`, `<caption>`, `<description>`, a table `<cell>`, `<solution>`, a `<group>`, a repeat, and also a `<setup>`, where a named input is defined for its references. Before, such an input was read as its value, or dropped: `<math>1 + <math><mathInput prefill="7"/></math></math>` was `1 + 7`, `<sum>` and `<number>` of one showed its value, `<point><mathInput/></point>` a point, `<boolean><booleanInput/></boolean>` its value, `<sortIndices><mathInput prefill="7"/> 3 1</sortIndices>` was `3, 2, 1`, `<binCounts>`, `<argMin>`, `<indexOf>`, `<searchSorted>` and `<tally>` counted or compared its value, also in a `<group>` or `<module>` with other content (`<math><group><mathInput prefill="7"/> + 4</group></math>` was `7 + 4`), `<matrix><row><mathInput prefill="7"/> 2</row>…` was `[[7, 2], …]`, a `<label>`, `<title>`, `<shortDescription>` or `<ref>` holding one showed the input, and a choice of an inline `<choiceInput>` had the input's value as its text, and a written `<mathInput>`, `<booleanInput>` or `<matrixInput>` was shown in a list and sorted or shuffled by its value in a `<sort>` or `<shuffle>`; in a `<text>`, `<evaluate>` or `<collect>` it was dropped with "Invalid children" (`doenet-w0107`), in a `<boolean>` or `<when>` a `<mathInput>` was a blank with `doenet-w0203`, a written `<slider>`, `<choiceInput>` or `<textInput>` in a list was dropped with `doenet-w0107`, and a `<choiceInput>` in a `<considerAsResponses>` stopped the document. A `<repeat>` over a list made an error this way, or by any other error in it (a `<math>` with commas, `doenet-e0098`, or an unknown tag, also inside a `<math>` there), or over a `<tally>`, `<sortIndices>` or `<indexOf>` holding an error, no longer stops the document: it shows the error as a blank. A reference to a list, `<sort>` or list operator holding an error of any kind is a blank that reports nothing more (`$k` of `<list name="k"><bogus/> 3</list>`): beside other items it gives no `doenet-e0076`, `doenet-e0081`, `doenet-w0203` or `doenet-w0213`, and a list holding it takes its type from its other items (`<list>$k <text>a</text></list>` is a list of texts, `＿, a`, where it was `doenet-e0076`). A `<sort>` or `<shuffle>` mixing a reference to a `<slider>`, or to a `<mathInput>`, `<textInput>` or `<booleanInput>` made with `extend` or `copy`, with another type names it by its value's type too ("a `<text>` and a `<number>`", where it said "a `<slider>`"). Every list has a type, also when empty: `<list/>` with no `type` and no items is a list of maths, and an empty list, adding no items, still takes part in the type of a list, `<sort>`, `<shuffle>`, `<tally>` or `<repeat>` `for` holding it with its type (`<list>$e <text>hi</text></list>` of an empty `<list name="e"/>` is `doenet-e0076`, as before). **This is a breaking change for authors:** a `<choiceInput>`'s `inline` is now read when the document loads, since whether it is a dropdown or a list of choices is part of what it is (it decides whether a choice may hold an input), so a reference there (`<choiceInput inline="$b">`) is an error (`doenet-e0090`); write `inline`, `inline="true"` or `inline="false"`. So is an `<answer>`'s `inline`, which decides whether its choices, or its `<choiceInput>`, are a dropdown (`<answer inline="$b">` is `doenet-e0090`; it could be switched as the document ran). An input in a `<choice>` of a `<choiceInput>` shown as a list of choices (radio buttons, or checkboxes with `selectMultiple`) is still allowed; in a choice of an inline one it is `doenet-e0100`: inline by its own `inline`, else, when made with `copy` or `extend`, by the `inline` written on its source (`<choiceInput copy="$c">` of an inline `$c`, which allowed an input in a choice it added), else by an `<answer inline>` holding it; an `<answer inline>`'s own choices too. A `<mathInput>` or `<matrixInput>` reads its children as its value, not shown, so an input written in one, at any depth, is `doenet-e0100` too (`<mathInput><mathInput prefill="5"/></mathInput>` had the value 5); its `<label>`, `<description>` and `<shortDescription>` are its own, and a `<callAction>`'s children are what its action adds, both as before. A `copy` (or `copyWithState`) is its source's DoenetML pasted in place, so a copy of something holding an input pastes a new input there: in a tag that doesn't show its children it is `doenet-e0100`, at the copy (`<text><group copy="$g"/></text>`, `<sum><repeat copy="$r"/></sum>`, `<math><p copy="$p"/></math>`; in a `<list>`, `<sort>` or `<shuffle>`, a copy of an input alone in a wrapper), where it was read as that new input's value (its prefill, not following the source); put a reference to the input, `$mi`, or to the group, `$g`, in its place. In a tag that shows its children such a copy shows its own new input, as before: a `copy` from the written prefill, a `copyWithState` from the source's state when it is made, neither tied to the source. A reference to a group, iteration or case holding one input alone (`$g`, `<group extend="$g"/>`, `$r`, `$r[1]`, `$cc`) in a `<text>` now reads the input's value, as `$mi` does (`<text>$g</text>` is `7`, where it was blank with `doenet-w0107`), and so in any tag that reads its children for an input it took no value from before: a `<slider>` or `<textInput>` in a `<number>` or `<math>`, a `<slider>` or `<booleanInput>` in a `<text>`; and in an attribute, where it was a blank with `doenet-w0106` "Invalid format for attribute" (`<point x="$g"/>` or `<circle radius="$g"/>` of a group holding a `<slider>`, a `to` or a `condition`), so an `<award>`'s `<when>$g = 3</when>` of a group holding a `<slider>` now gives credit, as `$s` does. A tag that shows its children (`<p>$g</p>`) still shows the input, linked.
- 6a30861: A `<list>`'s `type` names a value type, the tag of an object, or `content` (LISTS-2.8). The value types are `math`, `number`, `text` and `boolean`; integers, numbers and maths are one type, so a `<number>` or `<integer>` in a math list, or a `<math>` in a number list (holding its numerical value), is no error, as before. The tag of any object is a type, such as `point`, `line`, `polygon` or `atom`: the list takes that tag and the tags built on it, by the tag written, so `type="polygon"` takes a `<triangle>` and a `<rectangle>`, and `type="triangle"` refuses a `<rectangle>` and a three-vertex `<polygon>` (`doenet-e0076`). The items of a list with such a `type` are of that type wherever they are read, so a reference to a `<list type="polygon">` holding a `<triangle>`, or such a list written inside, in a list with `type="triangle"` is `doenet-e0076`, and a `<sort sortByProp>` of them checks the property against that type (`sortByProp="width"` of a `type="polygon"` list is `doenet-w0198`). `type="content"` takes paragraphs, sections and other content. A list with such a `type` and nothing in it is of that type where it is an item, so `$e` of an empty `<list name="e" type="atom"/>` beside a `<p>` is `doenet-e0076`; an empty `type="content"` list in a `<sort>` holds nothing to compare. `type="integer"` is `doenet-e0099` suggesting `type="number"`, and a content tag (`type="p"`, `type="section"`) is `doenet-e0099` suggesting `type="content"`; another tag that is no type (`type="group"`, an input, a `<repeat>`) is `doenet-e0099` as before. **Changed:** `type="line"` and other object tags were `doenet-e0099` and ignored; they now type the list, so an item of another type is `doenet-e0076`. `type="Atom"` and `type="Content"` are applied with `doenet-w0197`. A `type` that names no type no longer also gives `doenet-e0004` on a list of objects or content. The editor checks a list's `type` the same way, offers `content` among its values, and gives the same suggestions.
- 0b94966: A math is one value, and several values are a `<list>`. Breaking: a list in a `<math>` outside brackets is now a type mismatch, a blank with the warning `doenet-w0203`, for every number of items, one or none included: `<math>$l + 1</math>` is `＿ + 1` and a bare `<math>$l</math>` is `＿` (they were `(3, 4) + 1` and `3, 4`), and so is a list written in the math (`<math><sequence length="1"/> + 1</math>`, also with `asList="false"`, which multiplied the items). The same list is a `<sequence>`, `<collect>`, `<sort>`, `<shuffle>`, `<repeat>`, chooser of several, or a property holding several values (`$P.xs`). In brackets a list is still its items, also inside an operation (`($l) + 1`), and `$$f($l)` gives them to a function; whatever its `asList`, they are separate entries there (`(<sequence asList="false"/>)` is a tuple, not the product of the items), and so are angle brackets (`⟨$l⟩`, `\langle $l \rangle`); `<sum>` and `<product>` of a list, and an index (`$l[1] + 1`), are unchanged. New: `<mathInput list>` takes a list, items separated by commas; its value is a list of maths, so `$mi[2]` is an item and `$mi.numItems` counts them, and it binds to a list (`<mathInput list>$l</mathInput>`): any number of items when the list's items are its own (`<list>3 4</list>`, or none), kept through a reload, and the same number, written to each, when they come from elsewhere (`<list>$a $b</list>`, `$P.xs`); another number, or any entry to a `<sequence>`, `<collect>` or `fixed` list, is not taken and the input shows the list again. A list that is only another list (`<list>$ml</list>`, an `extend`, `<mathList>$mi</mathList>`, a list written in it) passes the entry to that list, which takes it by its own rule. So does a list that is only a `<conditionalContent>`, a one-pick `<select>` or a `<group>` showing one list (`<list>$cc</list>`): the entry goes to the list shown now; when what is shown is not one list, the number of items is fixed. `list` is literal (a reference there is `doenet-e0090`). Breaking: angles written as text in `<constrainToAngles>` or `<attractToAngles>` are a list, split as any list written as text is (LISTS-1.6): by commas if there is one outside brackets, otherwise by spaces. So `pi/4 3pi/4` and `$a $b` are two angles (`$a $b` was their product), and a single angle is written without spaces (`3pi/4`, `45deg`) or as an `<angle>` or `<math>` child: `3 pi / 4` is now the angles 3, π and 4, and `45 deg` the angle 45 (radians). A list among them gives its items as angles (`$l, pi/4`, `$a $b $l`). An angle with no numerical value is dropped with the warning `doenet-w0222`, which names it (the `/` of `3 pi / 4`, the `deg` of `45 deg`, a reference to a math `t`) and, for text, suggests writing one angle without spaces, separating angles with commas, or using an `<angle>` or `<math>` child. A plain `<mathInput>` takes one value: what the reader enters with a comma outside brackets (`1, 2`) is refused as invalid input, with an info (`doenet-i0066`) suggesting `list`, and one bound to a list is bound to a blank, with `doenet-w0203` suggesting `list`. An `<answer>` whose award holds a `<mathList>` or `<numberList>` adds a `<mathInput list>`. Breaking: any other answer whose award is a list adds a plain input, which refuses the list. This covers a math with a comma (`<award>2, -5</award>`), a reference to a list (`<answer>$l</answer>`), and a `<sequence>`. Such an answer no longer gives credit for `2, -5`; write the award as a `<mathList>`. A `<textInput>` keeps commas as text.
- df13719: Documents load faster and use less memory when their attributes are written out as plain values, such as `hide`, `displayDigits="3"`, `simplify` or `xMin="-4"`. Each such attribute used to be built as a small component of its own; it is now kept as the value the author wrote. What documents compute and display is unchanged, including a reader's changes to such an attribute (a toggled `hide`, a rescaled graph), which are still saved and restored.
- 143797d: `<sampleRandomNumbers>` and `<selectRandomNumbers>` can draw from a log-normal distribution.

    `type="logNormal"` raises `e` to the power of a normal variable, so every value is positive and the distribution is skewed to the right — the shape that fits quantities such as incomes, particle sizes, or times to finish a task, none of which the existing `gaussian` type describes.

    Its parameters are the center and spread of the normal distribution being exponentiated rather than of the values themselves, so they are named apart from the gaussian's: `logMean` (default 0) and either `logStandardDeviation` (default 1) or `logVariance`, exactly as `standardDeviation` and `variance` pair up for the `gaussian` type. Reusing `mean` would have meant `mean="0"` producing values averaging about 1.65, and the reported `mean` disagreeing with the attribute of the same name.

    The reported `mean`, `variance` and `standardDeviation` are those of the values, computed from the parameters: a `logStandardDeviation` large enough reports `Infinity` for moments genuinely beyond what a number can hold, and a value past about `e^709` comes back as `Infinity` for the same reason, while one below about `e^-745` rounds to 0 — the only way a value can fail to be strictly positive. Parameters that describe no distribution — an infinite center, or a negative or infinite spread — give `NaN` values and `NaN` moments together, with a warning naming what to change, which is what the gaussian and the discrete distributions already do.

    The reference pages for both components also gained the grouping the schema drives. Neither highlighted anything, so every section rendered closed and a reader met a wall of headings; `type` and the count are now highlighted, and the fifteen distribution parameters are sorted into a group per distribution — uniform and discrete-uniform, gaussian and Poisson, log-normal, hypergeometric and binomial — with the reported `mean`, `variance` and `standardDeviation` highlighted and grouped as moments. The five number-display attributes had been losing their `number-display` group where this component redeclares them, and now keep it.

- b2f7a28: Add `<matching>`, a matching problem: the reader matches each `<premise>` to one or more `<response>`s.

    ```xml
    <matching>
      <label>Match each event with its year</label>
      <match><premise>Louisiana Purchase</premise><response>1803</response></match>
      <match><response>1776</response></match>
      <premise>The Moon landing</premise>
    </matching>
    ```

    A `<match>` groups premises with the response they match (one-to-one or many-to-one). A premise's `matches` attribute names its correct responses directly, and with `allowMultipleMatches` a premise can have several (many-to-many). A response nobody matches is a distractor, and so is a premise with no match. Premises and responses are shuffled per variant (`shuffleOrder`, on by default). The page knows them only by displayed position, and unnamed ones get random ids, so the pairs cannot be read from the page's markup.

    The reader drags a premise onto a response, or, with no dragging at all, picks a response in the list on the premise card and presses its **Match** button (with `allowMultipleMatches`, ticks checkboxes instead); the list alone changes nothing, so arrow keys never move an item by accident, and **Check Work** waits, saying so, while a choice is not applied. In one-match mode a matched premise is used up: it leaves the premises column and appears under its response, where a **Move** list and button move it and another button removes it. **Reset** clears everything, focus follows each change, and every change is announced to a screen reader.

    Each premise earns an equal share of the credit by default; `matchPartial="false"` makes it all-or-nothing. A submission with nothing matched earns no credit; once anything is matched, a distractor premise left unmatched earns its share. An item made inside a `<match>` by a `<repeat>`, `<group>`, `<conditionalContent>` or a reference belongs to that match. A submission records each premise's responses as their indices in the order written (so it can be graded again), with their text alongside. A `<matching>` with no `<label>` or `<shortDescription>` is reported as an accessibility violation. `@doenet/doenetml-headless` lists a `<matching>` among a document's answers and grades it as a whole, like a `<pretzel>`.

    A PreTeXt or Runestone "cardsort" with labeled buckets corresponds to a `<matching>`: the buckets are responses and the cards premises.

- 7f1a486: Cells core: a choice input whose every choice holds one math (a `<math>`, a `<number>`, math notation) has math values: its value is the chosen choice's math, a point can be made from it, and a math written to it chooses the choice it equals, one equal to none refused.
- a53d669: A math is one value, so a comma outside brackets in any math the author writes is now an error at load, `doenet-e0098`, as it already was for a `<math>` written in a list. This covers a `<math>` anywhere (`<math>1, 2</math>`, also in an award or a `<when>`), a math attribute (`prefill="1, 2"` on a `<mathInput>`, `x="1, 2"`, `assumptions="x > 0, y > 0"`, `newValue="1, 2"` for a math target), the content of a tag that makes a math of it (`<mathInput>1, 2</mathInput>`, and `<function>x^2, x^3</function>`, which was a function with two outputs: write `<function>(x^2, x^3)</function>`), the content of a `<number>` or `<integer>` (`<number>1, 2</number>`, which was NaN), the content of a `<point>`, `<vector>` or `<interval>` (`<point>1, 2</point>`), and an attribute holding coordinates or a point (`coords="1, 2"`, `head="1, 2"`, `center="1, 2"`, also on a tag made with `extend` or `copy`), which made a point of one coordinate. The message suggests a `<list>` (`<list>1, 2</list>`), or the fix that fits where the math is: `<mathInput list>` for an input, the assumptions written joined with `and` for `assumptions`, brackets for one value or an object (`<point>(1, 2)</point>`), and for a number a `<list>` in its place (`<list type="number">1, 2</list>`), or, for what may be a thousands separator (`<number>1,000</number>`), the number without the comma. Commas inside brackets are unaffected: tuples, intervals, sets, function arguments, `\{…\}` and `\left(…\right)`; so is LaTeX's thin space `\,`. `newValue` for a `<mathInput list>` keeps its commas, as what is typed into it, also through a `<group>`, `<conditionalContent>` or `<select>` showing one, and for a list target whose entries are its own it is a list (`newValue="1, 2"` gives two entries); for `$P.xs`, one tuple, write `newValue="(1, 2)"`. A `<math>` in a `<p>`, section or list is shown as the error; elsewhere (an award, a graph, a `<setup>`) it is a blank, so the rest of its tag still works. A `<math>` is one value, so an award holding such a `<math>` (or `$m`, or `<math copy="$m"/>`, of one) no longer makes its answer a list answer: the answer gets a plain `<mathInput>`, and no credit until a `<list>` is written; an award's text with a comma (`<award>1, 2</award>`) is still a list. A `<mathInput list>`'s own content (beside its `<label>`) and `prefill` keep their commas, and `<m>`, `<me>`, `<md>` and texts are unaffected. A `<mathInput list>` bound to a `<math>` that holds one value (`bindValueTo="$m"`, or `<mathInput list>$m</mathInput>`) no longer writes several items into it: the input snaps back. Bound to another `<mathInput list>`, it still takes any number of items.
- 9ee3d0f: Math input: bars pair the way they look, so students never depend on which bars the input has secretly paired.

    - Deleting one bar of an absolute value leaves the other as a single bar. Before, a student who left `P(A|B` unfinished got `P(A|B|)` and could not delete the extra bar: it turned faint but stayed an absolute value.
    - A typed `|` with something between it and a single bar, on either side, pairs with it into an absolute value. Before, this worked only for a single bar the input itself had made from a typed `|` (and not after a page reload), and only when that bar was to the left.
    - The `|` key on the virtual keyboard now types `|`, exactly like the physical key, instead of inserting a single given bar.

- cfe9682: Cells core: a plain `<mathInput>` bound to a list, by its content (`<mathInput>$l</mathInput>`) or by `bindValueTo`, no longer refuses the document. As LISTS-1.7 says, it is bound to a blank, an input of its own, with a warning at the list that suggests `<mathInput list>` (doenet-w0203).
- cfe9682: Cells core: after an entry, a math input's box shows a number its display settings round shown rounded (and, with `displaySmallAsZero`, a small number as 0), as the current core's box does. An entry they don't round is still shown as it was typed.
- c1f245c: Cells core: while an edit is typed into a math input and not yet entered, its box shows the edit, as the JavaScript core does, not the value. Where the LaTeX typed comes with the edit, the box shows it exactly as typed.
- c1f245c: Cells core: `$mi.rawRendererValue` of a `<mathInput>` is the LaTeX its box holds: what was typed while it is typed and once entered (LaTeX that doesn't parse included, and after a reload), else the value's LaTeX. It was always blank.
- 7f1a486: Cells core: a `<mathInput>` that writes no `displaySmallAsZero` shows a small number, not zero, in its box, its text and a reference to it, as the current core's. A math or function holding one takes only the display settings it writes, not its defaults.
- c1f245c: Cells core: a `<mathInput>` saves the LaTeX typed into it with its state, so after a reload its field shows what the student typed (`\frac{x2x^{2}}{3}`) rather than the value's own LaTeX, as the JavaScript core restores it. Once the value changes another way, the field shows the value's LaTeX.
- c1f245c: Cells core: a `<mathInput>` bound to a `<math>` that holds other maths or references (`<math>x + <math>y</math></math>`, `<math>x + $n</math>`) now writes an entered value through to them, as the JavaScript core does: entering `x+2` sets the inner math to `2`. A value of another shape, or a part that is no number for a `<number>`, is refused and the input snaps back.
- 560f294: Viewer: show a `<mathInput>`'s empty slots in dark mode.

    When a `<mathInput>` is prefilled with a template that has empty slots — an empty fraction, say, or an empty exponent — each slot is drawn as a shaded box showing the reader where to type. The box was a fixed translucent black, which disappeared against the dark canvas. It is now tinted with the text color, so it shows in both themes. In light mode it looks almost as it did before, only slightly darker.

- 993ee60: `<mathInput>` now applies `removeStrings` to the initial value from `prefillLatex`, so `prefillLatex="\$10,000" removeStrings="$ ,"` displays `$10,000` with value `10000`.
- e35e134: The math input's editor, MathQuill, and its fonts now come from the internal `@doenet/ui-components` package, so that the prototype viewer can share them. Nothing changes for a reader or a host.
- ee6d870: More missing values are shown as a blank, `＿`, and never equal anything (VALUES-2.3).

    - **A `<number>`, `<integer>`, `<boolean>`, `<function>` or shape whose content is only a missing reference is missing**, where it held the value of the empty tag: `<number>$nothing</number>` and `<number>$l[$i]</number>` past the end of `l` show `＿`, not `NaN`, `<boolean>$nothing</boolean>` shows `＿`, not `false`, and `<function>$nothing</function>` shows `＿`, not `0`. A `<circle>`, `<polygon>`, `<curve>` or other shape whose content is only a missing reference isn't drawn in a graph. A reference to one of these is missing too, so `$n = $n` is false, and so is a tag of it or of a property of it (`<number extend="$n"/>`, `<math extend="$n"/>`, `<number extend="$n.value"/>`). It is made from its content again once the reference names something, and the tags follow it; a `copy` made while it is missing stays missing. Where the blank is part of an expression it takes part, as before: `<number>$nothing + 1</number>` is still `NaN`, and `<boolean>$nothing = 1</boolean>` is false. Operators such as `<and>` and `<sum>` still take a missing operand as a blank.
    - **A tag of a property entry with no value is missing while it has none**, where it held `NaN`, `""` or, for a `<math>`, a blank drawn as a math: `<number extend="$P.z"/>` of a point in the plane, `<number extend="$f.minimumValue1"/>` of a function with no minimum, `<text extend="$ci.selectedValue"/>` before a choice, and `<math extend="$ans.submittedResponse"/>` before a submission show `＿` and never equal anything. Once the entry has a value, the tag shows it. A tag of an array (`$f.minima`) still holds its entries, possibly none.
    - **In a `<text>`, a reference to one thing that makes nothing is a blank, as it is in a `<p>` and a `<math>`**: `<text>$c.maxNumber</text>` of a `<collect>` with no limit, `<text>$r[3]</text>` of a repeat with two iterations, `<text>$f.minimumValue1</text>`, and `<text>$g.maths</text>` of a group none of whose members has a `maths` property show `＿`, and `<text>x $c.maxNumber y</text>` is `x ＿ y`, where they showed nothing. In a `<math>` and a comparison such a reference is missing, so it never equals anything. A property that none of a collection's members has is a blank in a `<p>` too, with its warning: `$g.maths` of that group, `$pl.bad` of a `<pointList>`, and `$cc.notThere` of a `<conditionalContent>` show `＿`, where they showed nothing.

    Closes #2487, and the part of #2461 for components that aren't lists.

- 21e88d9: A missing value is shown as a blank, `＿`, and a tag whose source is missing is itself missing (REFERENCES-1.1). This is a backward-incompatible change to what documents show for missing values.

    - **A reference to one thing that names nothing shows `＿`**, where it showed nothing: `$l[$i]` and `$s[$k]` out of range, an iteration a `<repeat>` doesn't have, a property the referent doesn't have (`$n.nonexistent`, with its warning), a typo (`$nothing`, with its warning), `$ans.submittedResponse` before a submission, `$ci.selectedValue` before a choice, and a name in a `<conditionalContent>` case that isn't active. A reference to a collection as a whole (`$r` or `$r.y` of a `<repeat>`, `$g` of a `<group>`, a list) still shows its members, possibly none. A blank is announced as "blank" to a screen reader, and is not drawn in a graph.
    - **A tag whose source is missing is missing, whatever it adds**: `<math extend="$nothing">+1</math>`, `<text extend="$nothing">hi</text>`, `<p extend="$r[$i]">note</p>` while the index names nothing, and `<point extend="$m"/>` while `m` isn't a tuple show `＿`, without their children, and a `<mathInput extend="$nothing"/>` shows no input box. A missing point in a graph isn't drawn. A missing tag is not `<T/>`: a reference to it, or to a property of it (`$m.value`), is missing too, and it never equals anything. `hide` still hides it. It is made again from its source, with its children, once the source is there.
    - **The tag reports what the bare reference reports, at the same level.** A reference in `extend` or `copy` that names nothing or is ambiguous (`doenet-w0104`, `doenet-w0105`), names a property the type doesn't have (`doenet-w0104`), has a literal index past the picks (`doenet-w0181`), or names something a branch lacks (`doenet-w0183`) is a warning, with the tag missing, where it was an error shown in the tag's place. A `<conditionalContent>` with no `<else>`, or a case or option holding nothing, is no longer an error on a scalar tag made from it (the `noElse` reason of `doenet-e0064` is gone): the tag is missing while it holds nothing, with the new info `doenet-i0055` while no case of a `<conditionalContent>` with no `<else>` is true. The infos for an index that names nothing (`doenet-i0054`) and a value that doesn't convert (`doenet-i0053`) now say the tag is missing. Types that don't fit stay errors, and so does a bare reference to a name the branches declare with different types (`doenet-w0184`), as the tag is.
    - **A tag whose index names nothing has no info besides a warning that says why**: `<number extend="$n[1]"/>` of a number gives the warning that the index cannot be applied (`doenet-w0100`), no longer also the info `doenet-i0054`, as the bare `$n[1]` does.
    - **An operator takes a missing operand as a blank**, as `<math>` does, where it left it out: `<sum>$l[$i] 3</sum>` and `<sum>$nothing 3</sum>` are `＿ + 3` while the entry is missing, not `3`. A boolean operator takes it as not true.
    - **A `<text>` reads a missing value as a blank**: `<text>x $tl[$i] y</text>` is `x ＿ y` while the entry is missing, and `<text>$nothing</text>` is `＿`, where they read it as nothing. So does a `<label>`, of a point or an input too: `<label>A <number extend="$nothing"/> B</label>` is `A ＿ B`, not `A NaN B`.
    - **An error that follows from what the author wrote is reported when the document loads**, wherever it is, not first when a reader's action makes the content holding it (DIAGNOSTICS-1.1): a tag in a case that isn't true yet, or in an iteration of a repeat not made yet, that can't be made from what it names (`<p extend="$m"/>` of a `<math name="m">` in such a case, `<p extend="$r[1].m"/>`, `<p extend="$v"/>` of a repeat's value), that names a group of two, or that names the `<conditionalContent>` holding it, and an unknown tag in such content.

    Closes #2456.

- d70593c: Three more places show a blank `＿` where they showed `NaN` or a partial point (VALUES-2.3, VALUES-1.2).

    - **A `<number>` in a `<repeat>` or `<repeatForSequence>` computed from an entry past the end of a list**, or from a `<number>` or `<math>` outside it that is missing, is `＿`, not `NaN`: `<repeatForSequence from="1" to="3" indexName="i"><number>$l[$i] + 1</number></repeatForSequence>` with `<numberList name="l">10 20</numberList>` shows `11, 21, ＿`, and a reference to the third iteration (`$r[3]`) is missing, never equal to anything. It shows the same whether or not the repeat holds its iterations as a list.
    - **A tag of a property that holds no value is missing whenever it has none**, also when it had a value when the tag was made: with `<image name="im" aspectRatio="2">` and an input bound to `$im.aspectRatio` that is then cleared, `<math extend="$im.aspectRatio"/>`, `<text>$im.aspectRatio</text>`, a `<number>` computed from it and the bound input show `＿`, where they showed `NaN`, and the `<math>` and the `<number>` are drawn as a blank. They hold the value again once the property has one. A `copy` made while the property had a value keeps it, as before.
    - **A `<point>` or `<vector>` whose content is only a reference that names nothing**, such as `<point>$nothing</point>` or `<point>$pl[$i]</point>` while `i` is past the end of the `<pointList name="pl">`, **or a blank entry of a `<pointList>`** (`<point>$pl[2]</point>` of `<pointList name="pl">(1,2) $nothing</pointList>`), is missing: shown as `＿`, not drawn in a graph, and never equal to anything, where it was a point with a blank coordinate, such as `(＿, 0)`, that was drawn. It is a point again once the reference names a point. A `copy` of it made while it is missing stays missing, also after a reload, as a `copy` of a missing `<number>` does; before, such a copy became a point once the reference named one.

    Closes #2544.

- b56b256: More points, vectors and numbers that hold a reference that names nothing are missing (`＿`), as their content is (VALUES-2.3, VALUES-2.6, VALUES-1.2).

    - **A `<point>` or `<vector>` holding a reference to a list entry past the end or blank, or to a missing point**, such as `<point>$ml[3]</point>` of a two-entry `<mathList name="ml">`, `<point>$mb[2]</point>` of `<mathList name="mb">1 $nothing</mathList>`, or `<point>$Q</point>` of `<point name="Q">$nothing</point>`, is missing: shown as `＿`, not drawn in a graph, and never equal to anything. Before, it was drawn as a point with blank coordinates. So is a point holding such a reference beside other content, such as the `through` point of `<ray through="(1,2) $nothing"/>`, which makes the ray missing. A blank in one coordinate still takes part in it: `<point>($nothing, 2)</point>` and `<point coords="($nothing, 2)"/>` are `(＿, 2)`.
    - **A point is missing only when a coordinate it uses is missing.** Its value takes each coordinate from `x`, `y` or `z` first, then from `coords`, then from its content, so `<point x="3" y="4">$nothing</point>` is the point `(3, 4)`; before, it was missing. `<point x="3">$nothing</point>` is still missing, since its `y` comes from the content.
    - **A written `coords` or `displacement` now comes before the content, whatever form the content takes.** `<point coords="(3,4)">$Q</point>` and `<vector displacement="(3,4)">$Q</vector>` are `(3, 4)`, as `<point coords="(3,4)">(5,6)</point>` already was; before, the content `$Q` was used. So is `<vector displacement="(3,4)"><point>(5,6)</point></vector>`, which was `(5, 6)`.
    - **Content the attributes override entirely gives the new warning `doenet-w0202`** at load, where it was ignored silently: `<point x="3" y="4">(5,6)</point>`, `<point coords="(3,4)">(5,6)</point>` and `<vector displacement="(3,4)">(5,6)</vector>`. There is no warning where the content gives a coordinate that is used (`<point x="3" y="4">(5,6,7)</point>` is `(3, 4, 7)`), or where how many coordinates it gives isn't known at load (`<point x="3" y="4">$Q</point>`), or where the content is only an error, which reports itself (an unclosed `<point coords="(4,5)"`).
    - **A `<vector>` whose `head` or `tail` names nothing is missing** while it uses it: `<vector tail="$pl[$i]" head="(5,5)"/>` past the end of `pl` shows `＿` and isn't drawn, where it was drawn, and `<vector head="$pl[$i]"/>` showed `＿ - 0`. A `head` that the `tail` and `displacement` override is not used, and doesn't make it missing.
    - **A shape whose center is a property of a missing shape is missing**: `<circle center="$c.center"/>` of `<circle name="c">$nothing</circle>`.
    - **A missing `<ray>` or `<vector>` no longer reports `doenet-w0006` or `doenet-w0008`** (dimensions that don't match), since a missing point has no dimensions.
    - **In a `<repeat>` or `<repeatForSequence>`, a `<number>` computed from a reference that names nothing is missing**, as outside one: `<number>$i + $nothing</number>` shows `＿`, where it showed `NaN`, and `<math>$i + $nothing</math>` shows `1 + ＿`, where it showed `math0+`. So is a `<point>`, `<vector>` or shape holding `$nothing` (`<point>$nothing</point>`, `<circle center="$nothing"/>`), which was drawn with blank coordinates in a repeat. A `<math>` or a point's coordinate holding only `$nothing` still takes a value typed into a bound `<mathInput>` or dragged in, as outside a repeat. A `<boolean>` holding `$nothing` in a repeat is missing, as outside one: `<boolean>$nothing or true</boolean>` is missing, and `<boolean>$nothing</boolean>` no longer takes a value from a bound `<booleanInput>`. Other tags made from a math, text or boolean follow outside a repeat too: `<not>$nothing</not>` is missing, `<abs>$nothing + 1</abs>` is `|＿ + 1|` (it was `1`), and `<latex>$nothing</latex>` is `""` (it was `＿`). **A function evaluated numerically at an entry past the end of a list is `＿`**, where it was `NaN`, whether or not the repeat holds its iterations as a list: `<evaluate function="$f" input="$l[$i]" forceNumeric/>`, or `$$f($l[$i])` of `f` with `symbolic="false"`.

    Closes #2596.

- 0075492: References in a `<module>`'s attributes now resolve where the module is written, not inside the module.

    Previously, `<module copy="$graphModule" xmin="$xmin" />` found the module's own `xmin` instead of the `xmin` next to it. The result was a circular-dependency error. A reference to any other name the module defines was captured the same way, and got the module's value in place of the author's.

- 88bab30: **Behavior change: a name or a property after a collection is the collection's own, never each item's.** A collection is a list (`<mathList>`, `<pointList>`, …), a `<sequence>`, a `<collect>`, a `<sort>`, a `<shuffle>`, a `<sortIndices>`, a `<repeat>`, a `<repeatForSequence>`, a list operator (`<cumulativeSum>`, …), a `<functionIterates>`, and a `<select>` or other random chooser or sampler whose `numToSelect` (or `numSamples`) is written as anything but `1`. After one, a name or a property is its own: `numItems`, the settings every component has (`hide`, `fixed`, `disabled`, …), and the properties the tag declares, such as a list's `maxNumber`. A list's `text`, `latex` and `value` were its entries' read together, not properties of its own, so they name nothing too: write `$ml` for the list, `<text>$ml</text>` for its text, and `$ml[2].text` for an entry's. Anything else now names nothing, with a warning when the document loads that suggests an index: `$pl.x` of a `<pointList>` (was each point's x) → `$pl[1].x`, `$r.P` of a `<repeat>` (was every iteration's `P`) → `$r[1].P`, `$r.P.x` → `$r[1].P.x`, `$s.P.x` of a `<select numToSelect="2">` → `$s[1].P.x`, `$c.P` of a `<collect>` → `$c[1].P` (also `$c.A` for a name it holds once, such as a collected `A`), and a repeat's `$r.v` → `$r[1].v`. A name or property written in another case than an item has it is suggested in the item's case: `$r.X` of a repeat of points → `$r[1].x`, `$pl.X1` → `$pl[1].xs[1]`. A tag made from one (`<point extend="$pl.x"/>`) is missing, with the same warning, where it was an error. This reverts the per-item names and properties of the release that added `numItems`: with them, `$r.fixed` was the repeat's own but `$r.x` each item's, so an author couldn't tell from `$r.something` which it meant.

    Which a tag is comes from the tag as written, never from how many items it holds: a `<mathList>` of one entry is still a list (`$ml.x` names nothing), and `numToSelect="$n"` is a collection even while `n` is 1. A name written inside a list, a `<sort>` or a `<shuffle>`, or inside the list an `extend` or `copy` copies, is still that component (`$pl.P` of a `<point name="P">` written in it). A `<group>` holding only a collection, or only a reference to one, stands for it: `$g.x` of `<group name="g">$r</group>` names nothing, as `$r.x` does, and `$g.numItems` is `$r.numItems`.

    The same holds for a collection reached through a case or option that declares it, also in a `<conditionalContent>` or one-pick `<select>` inside the case (`$cc.r.P` of a `<repeat name="r">` in a case of `cc` → `$cc.r[1].P`), through an index into an outer repeat or a select that picks several (`$o[1].t.T` → `$o[1].t[1].T`, `$s[1].t.T` → `$s[1].t[1].T`), or that every case or option holds as its one component (`$cc.x` of a case holding a `<pointList>` → `$cc[1][1].x`). A name that is a collection in some cases only (a `<repeat>` in one case and a `<group>` in another, or a `<select>` that picks several in one and one in another) also names nothing after it, unless the cases already disagree on what the whole reference names, which gets the warning for that as before.

    A `<conditionalContent>`, and a `<select>` or other chooser that picks one, are not collections for this: each stands for what it shows, so `$cc.x`, `$s.P` and `$s.P.x` work as before, when every case or option declares the name with one type.

    An action's `target` follows the same rule: `<updateValue target="$r.mi"/>` and `<animateFromSequence target="$r.x"/>` name nothing, with the warning, where they changed every iteration's; write `target="$r[1].mi"`. So does `target="$pl.x"` of a `<pointList>`, where it set every entry's x.

- 548a962: A name or property after a collection (LISTS-2.3) is now checked in a few more cases, and a few references that were silent or reported too much now behave as the rest do:

    - **Two indices into an item that holds a `<conditionalContent>` or `<select>` holding a list** (`$o3[1][1].x`) name nothing, with `doenet-w0200` suggesting `$o3[1][1][1].x`. Before, they read every entry's `x`, silently.
    - **A name from a `<repeat>` or a `<select>` of several inside a `<sort>`, a `<shuffle>` or a list** (`$so.P`, `$pl.P`) names nothing, with `doenet-w0200`. Before, it gave `doenet-w0105` "Multiple referents" after a sort or shuffle holding a repeat, nothing after a list, and the picked component after a shuffle holding a select of several. When the name is one of the collection's items itself (`$so.P`, `$pl.P`, or `$c.A` of a point `A` a `<collect componentType="point">` collects), the warning says so and suggests the index alone (`$so[1]`, `$pl[1]`, `$c[1]`). Before, it suggested `$c[1].A`, which names nothing too.
    - **Nothing more is reported of a reference into a component in error**: an index into a component in error (`$s[1]` of a `<select>` in error, `$f[1]` of an unknown tag `<foo name="f"/>`, `$P[1]` of a `<point name="P" extend="$t"/>` made from a `<text>`) no longer gives `doenet-w0180` naming an internal `<_error>`, `$r[1].hidden` of a `<repeat>` in a cycle no longer gives `doenet-w0104`, and `$o[1].x` of a `<repeat>` in a cycle no longer gives `doenet-w0200` beside the cycle's `doenet-e0005`.
    - **A `<group>` holding only a list stands for it** for a name written in the list too: `$g.P` of `<group name="g">$pl</group>`, with `<point name="P">` written in `pl`, is that point, as `$pl.P` is. This also works when the group holds a `<pointList extend="$pl"/>`, and in each iteration of a `<repeat>` holding the group and the list. Before, it was a blank with no message, or `doenet-w0200` with a suggestion that named nothing.
    - **`doenet-w0191`** now speaks of "a pick of `s`" or "the case shown by `cc`", not "what each pick holds".

    Part of #2638 (items 1–6). Item 7, a `<group extend>` of a `<repeat>` showing nothing, is left to #2649.

- c3e17a6: Tag, attribute and property names are case-sensitive (NAMES-1.1), as names given with `name` always were. **This is a breaking change for authors.** A name written in another case is an unknown name, and its message suggests the name it differs from only in case:

    - A tag written with `copy`, `extend` or `copyWithState` is matched exactly, as the tag written alone already was. `<MATH extend="$m"/>`, `<Label copy="$l"/>` and `<Award copy="$aw"/>` are now an error (`doenet-e0002`, "Did you mean `<math>`?"), shown in place of the tag, where before they were accepted. Inside an `<answer>`, `<Award copy="$aw"/>` is no longer wrapped in a second award, nor `<Label copy="$l"/>` read as award content. A tag that is no component type at all, written with `extend` or `copy`, is the same error, where it was a warning (`doenet-w0065`).
    - A property is matched exactly: `$P.X` of a point names nothing, shown as a blank, with `doenet-w0104` suggesting `$P.x`. This includes a collection's own properties (`$r.numitems`, `$g.Fixed`), which before were read in any case, or not, depending on how the collection was built, and a property named in `sortByProp`.
    - An attribute written in another case (`<graph xmin="-5">`, `<math SIMPLIFY="full">`) is, **for this release, still applied**, under the component's spelling, with a warning (`doenet-w0197`) that it will be an error in a later release. The documentation had used `xmin`, `xmax`, `ymin` and `ymax` on every graph that sets its extents, so this gives authors a release to correct them; its examples now use `xMin`, `xMax`, `yMin` and `yMax`. This holds for every attribute, `name`, `extend` and `copy` included, on every tag, so `Name="t"` (before, "Cannot repeat attribute name", and `$t` named nothing) and `<repeat ValueName="v">` (before, no `$v`) now work, with the warning.
    - An attribute written twice, in two cases (`xMin="1" xmin="2"`), is an unknown attribute the second time (`doenet-e0004`, suggesting `xMin`), where it was "Cannot repeat attribute" (`doenet-e0003`).

    A keyword in an attribute's value stays case-insensitive: `simplify="FULL"`, `hide="True"` and `<boolean>TRUE</boolean>` work as before.

    Closes #2605.

- af2c4a2: A name inside a `<conditionalContent>` or a one-pick `<select>` is visible outside it, as a `<group>`'s is, and resolves only if every branch declares it with the same type.

    - **A plain `$x` from outside finds the `x` in the active case** of a `<conditionalContent>`, as `$cc.x` does, and in the picked option of a `<select>` whose `numToSelect` is written as `1` or left out (`01` picks one, but keeps its names private). It used to name nothing, with a warning. Two cases declaring `x` don't make it ambiguous; an `x` beside the `<conditionalContent>` does. With no `<else>`, an `x` in every case is enough, and `$x` names nothing while no case is active.
    - **A `<select>` that picks several keeps its names private**: a name in one pick is reached with an index (`$s[2].x`), under the same every-option, same-type rule, as is `$s[1].x` on a `<select>` that picks one.
    - **A name some branch lacks, or that two branches declare with different types, names nothing**, with a new warning at the reference that says which branch lacks it (`doenet-w0183`) or which types differ (`doenet-w0184`). `$cc.x` used to show the active case's `x`, whatever its type, or, while the active case had no `x`, what that case held. A name after it is held to the same rule: `$h.x`, of a `<group name="h">` in every case, needs every branch's `h` to declare `x`, with one type. So does a name after an index into a `<select>` in every case (`$h[1].x`), in each `h`'s options. A `<select copy="$s">` with options of its own is held to the rule with those options too. A property after such a name (`$x.value`) is held to it too: the branches' `x` must have one type, whether or not a component elsewhere is named `value`, bare or on a tag. A name after a tag made from a container (`$m.value` of `<math name="m" extend="$s"/>`) is the tag's own, not a name in the container's branches.
    - **On a tag** (`<math extend="$cc.x"/>`), a missing name is an error, as is a name that can be absent because there is no `<else>`; different types stay the error they were (`doenet-e0066`) on a tag that makes one component or a list; a `<group extend="$x"/>` (or `copy`), which would hold a different type with each case, is the `doenet-w0184` message as an error, where it showed whatever the active case held, as is any other composite tag (`<sort extend="$x"/>`, `<shuffle extend="$x"/>`), which was `doenet-e0065`; and a property after names of different types (`<text extend="$x.value"/>`) is the `doenet-w0184` message as an error. A type that already is the tag counts as it, as before: an `<integer>` `x` in one case and a `<number>` `x` in another is fine for `<number extend="$x"/>`, and now for `<number extend="$x.value"/>` too, as the value of either is a number. Such a tag now also follows the case: it showed `NaN` once a case's `<integer>` replaced another's `<number>`. `<math extend="$s[2].x"/>`, past what a one-pick `<select>` picks, is now the error `doenet-w0181`, where it made a blank math, whatever its options declare; so is `<math extend="$h[2].x"/>` of a one-pick `<select name="h">` in every case, and an index past what each of several selectors picks though they pick different numbers.
    - **A property the referent doesn't have** (`$n.nonexistent`, `$s[1].nonexistent` of what a `<select>` picks, `$x.nonexistent` of a name in the branches, `$$f.x(2)`) is now a warning (`doenet-w0104`), where it was silent. A property it has, with no value now (`$P.z` of a point in two dimensions), stays silent.

    Closes #2450.

- 3f84059: `<sampleRandomNumbers>` and `<selectRandomNumbers>` can draw from a mixture of normal distributions.

    `type="normalMixture"` draws each value from one of several normal distributions, choosing a component at random and taking the value from that component alone. It describes a population made of distinct groups, and it is the only type here that can produce a bimodal sample — a single `gaussian` cannot.

    The components are given as lists: `means` (which has no default, and whose length is how many components there are), `standardDeviations` or `variances`, and `weights`. Weights are relative and need not add up to 1. A list holding a single value applies to every component, which is how the defaults — a spread of 1, and equal weights — are written, so `standardDeviations="2"` beside three means gives all three a spread of 2.

    The reported `mean` is the weighted average of the component means; the reported `variance` adds to the weighted average of the component variances the spread of the components' own centers about that mean, which is positive unless every component carrying weight shares one center. Both are computed in a form that holds its accuracy for components far from the origin, where the textbook `E[X²] - E[X]²` loses the answer to cancellation. Parameters that describe no distribution — a list of the wrong length, a negative spread or weight, weights that are all zero or that do not add up to a finite total — give `NaN` values and `NaN` moments together, with a warning naming what to change, as the other distributions already do.

- 0e008da: A part of a document that has nothing to weigh no longer gives the reader credit they did not earn.

    A container that aggregates scores (a `<problem>`, a section with `aggregateScores`, or any step of a `<cascade>`, which makes each step score itself) has full credit of its own when it holds no answers, or only answers with `weight="0"`, since nothing in it can be lost. That full credit used to count, at the container's own `weight`, in the credit of the section or document around it. A `<cascade>` made this common: every step of prose, every list, and even the `<cascadeMessage>` started the document off at full marks for that step, so a document could open with a quarter or more of its credit already achieved.

    Now such a container behaves exactly as though it had `weight="0"` itself: it carries no weight in the container around it. One with no answers at all is not a scored part, so it is not counted among the document's items either, and neither is one with no answers that has `weight="0"` written on it; one whose answers all have `weight="0"` stays a scored part with weight 0. Its own `creditAchieved` is unchanged, so a `<cascade>` still moves past it as soon as it is shown.

    The section-wide check-work button follows the same rule. Zero-weight answers beside a weighted answer count for nothing toward the button, and that no longer changes when they are wrapped in a `<problem>` or other section: such a problem beside a correct weighted answer used to hold the button at partial credit even though the score was full, and now the button agrees with the score.

    **This changes the credit of existing documents** that hold such a part: a document with one answer and an empty `<problem>` now starts at 0 rather than 0.5.

- 9fe833a: A value computed from a missing input is missing, `null` is never shown, and an angle with no measure is blank (VALUES-2.3).

    - **A number or a boolean computed from a missing input is missing**, shown as `＿` and never equal to anything, where a number was `NaN` and a boolean took the missing operand as not true. A math still holds the blank: `<math>$nothing + 1</math>` is `＿ + 1`.
        - `<number>$nothing + 1</number>` and `<number>$l[5] + 1</number>` past the end of `l` are `＿`, not `NaN`. A `NaN` from inputs that are all there (`<number>x</number>`, `<number>0/0</number>`) stays `NaN`, and `valueOnNaN` still applies.
        - An operator over numbers with a missing number among them is `＿`: `<sum>`, `<mean>`, `<product>`, `<min>`, `<max>` and the others of `<numberList>1 $nothing 3</numberList>`, and `<sum>$l[5] 3</sum>` of a `<numberList>`, where they were `NaN` or `＿ + 3`. Over maths, the blank takes part as before (`<sum>` of a `<mathList>` with a blank entry is `1 + ＿ + 3`), and `<count>` still counts a missing operand.
        - An operator whose `NaN` comes from a blank or missing input is `＿`: `<median><math>＿</math></median>`, `<clampNumber>$nothing</clampNumber>`, `<wrapNumberPeriodic>$nothing</wrapNumberPeriodic>`.
        - A function evaluated numerically at a blank is `＿`, whether by `<evaluate>`, `$$f($nothing)` or an input not yet submitted (`input="$ans.submittedResponse"`), where it was `1 + ＿`. It is evaluated numerically when the function has `symbolic="false"`, or the `<evaluate>` has `forceNumeric`. Evaluated symbolically (the default for a formula, or with `forceSymbolic`), the result is a math, so it still holds the blank (`1 + ＿`). A function that is missing (one `through` a missing point) evaluates to `＿`, where it gave a number.
        - `not`, `and` and `or` with a missing operand are missing, whatever the other operand: `<boolean>not $nothing</boolean>`, `<boolean>$nothing or true</boolean>`, `<and>$nothing true</and>` and `<or>$nothing true</or>` are `＿`, not `true` or `false`, and so are `<not>`, `<xor>`, `<iff>` and `<implies>` with a missing operand. An award whose `<when>` is one gives no credit. A comparison is unchanged: `<boolean>$nothing = 1</boolean>` is `false`, as a blank never equals anything. So is a test such as `<isNumber>$nothing</isNumber>`.
    - **A property that holds `null` has no value, so a reference to it is missing** (`＿`), where it was empty text, `NaN`, or, recorded by an answer, an empty text: an `<award>`'s `feedbackText` with none, a `<summaryStatistics>`'s `mean` of no values, a chart's `yMin` and `yMax` when it was not drawn, an unnumbered equation's `equationTag`, an `<image>`'s `aspectRatio` with none. This was the rule only for `maxNumber` of a `<collect>`. A tag that extends such a property (`<number extend="$im.aspectRatio"/>`), or an input bound to it (`<mathInput bindValueTo="$im.aspectRatio"/>`), holds its value once it has one, and typing in the input still sets it.
    - **A blank entry of a list is a blank in what is read of it**: `$nl.text` of `<numberList name="nl">1 $nothing 3</numberList>` is `1, ＿, 3`, not `1, NaN, 3`, a `<booleanList>`'s is `＿`, not `false`, and the `matrixSize` of a blank entry of a `<mathList>` is `＿`, not `1, 1`. A list of a property of every entry, such as `$pl.y` of a `<pointList>`, marks its blank entries, and a `<math>` child of a list whose content is only a missing reference (`<mathList><math>$l[$i]</math> 3</mathList>`) is a blank entry.
    - **A `<math>` reads a missing child holding `NaN` as a blank**: `<math><number>$nothing</number></math>` and `<math><math extend="$n"/></math>` of a missing `n` are `＿`, not `NaN`.
    - **An `<angle>` whose measure nothing gives or determines is blank**, not a right angle: a bare `<angle/>`, an angle `through` one or two points, and one `betweenLines` of one line, each with no `radians` or `degrees`, have `radians` and `degrees` of `＿` and draw nothing. Add `radians="pi/2"` where a right angle was meant. An angle `betweenLines` of one line whose `radians` has no value (`radians="$nothing"`) is blank too, where it stopped the document from loading.
    - `width` and `height` of a `<subsetOfRealsInput>` are `800px` and `300px`, where they read `undefined%`.
    - A reference to a few properties that are a list or text shown as a number, such as `$P.scales` of a point, no longer stops the document from loading.
    - Typing in an input read by a component that can be missing for a while (`<number>$x</number>`) no longer has its parent re-check what it draws on each keystroke; it does so only when whether the component is missing changes.

    Closes #2324, #2516 and #2460. Item 5 of #2525, and the part of item 4 about a list.

- 7f1a486: Cells core: a `<number>` whose content reads a text that math reads as no number (`hello`, `xy`) is `NaN`, as the current core's, where it was blank. A text math reads as blank, and a `<number extend>` of a text, are still missing.
- b99e69e: Graphs with many labels, maths, numbers or texts placed by an `anchor` written as numbers, such as `anchor="(2,3)"`, load faster and use far less memory. Such an anchor used to be built as a point holding a list of two maths; it is now kept as the coordinates the author wrote. Dragging the anchored item, and saving and restoring where it was dragged, work as before.
- c1f245c: Cells core: a math copying a numeric math input that holds no number (`<mathInput><number/></mathInput>`) shows NaN, as the JavaScript core does. An empty input's copy and an empty table cell's math still show a blank.
- 59861b5: Keep typing and dragging responsive on long documents by updating content that is out of view only when there is time to spare.

    After a keystroke, or after you move a point, a slider or anything else you drag, what is on screen, and just beyond its edges, updates right away. Content further up or down the page that depends on the change updates moments later, a little at a time, as fast as the page can draw it, and gives way to the next keystroke or click. Math you can see is redrawn first; math elsewhere on the page is redrawn while the page is otherwise idle, nearest first, and gives way as soon as you type or click again. Scrolling to content brings it up to date first.

    On a document with 600 maths computed from one input, the math beside the input now shows each keystroke in about a third of a second; before, it could take several seconds, and a second keystroke typed soon after took far longer.

    Answer checking and saved work are unaffected: they always use the current values, whatever is on screen.

- f330a1c: Fixes for documents that hung or broke, and for diagnostics that depended on the variant or on what a reader did:

    - **A point's label that shows another point which is an extend of it no longer hangs the document.** `<point name="a"><label>$b</label></point><point name="b" extend="$a"/>` froze the page while it loaded. Where a value is read (a `<label>`, a `<text>`, an `<m>`, through a `<group>`), a reference to a point now reads the point's coordinates, as it does in a `<math>`, so both labels show `a`'s coordinates and follow them. Anywhere else, `<text>$P</text>` now shows the coordinates, where it was blank with the warning `doenet-w0107`; in a `<label>`, a hidden point stays hidden, as it did. The same holds when two points are each other's label. In drawn content in the label (`<label><p>$b</p></label>`), `$b` is still the whole point, label and all, so that is the error `doenet-e0005`, as before. A `<line>`, a `<vector>` or a `<circle>` has no coordinates to read, so the same construction with one of them, which also hung, is now `doenet-e0005` at the reference, with the rest of the document rendered. So is the point made with `copy="$a"` instead of `extend`, which stopped the document with an uncoded error.
    - **An index past the end, and back, no longer leaves a group in error.** With `<group name="s">$ls[$i]</group>` shown by `$s`, `$s` became `doenet-e0005` once `i` passed the end of `ls`, and stayed blank when `i` came back. It is now blank only while `i` is past the end.
    - **A `$` written as `&#36;` or `&dollar;` in an attribute read as text** (`staticName="a&#36;1"`, `permid`) is a `$`, as is a `$` written out that starts no reference (`staticName="a$1"`, `"x$"`). Before, each was the error `doenet-e0090`. A reference there (`staticName="a$t"`) is still `doenet-e0090`.
    - **A `$` written as `&#36;` or `&dollar;` before `(` or before `$`** (`<p>&#36;(x)</p>`, `<p>&#36;$f</p>`) is formatted back as text, not as a reference. Before, formatting the document changed its meaning.
    - **A group and a component in it that are each hidden by their own `hidden`** (`<group name="g" hide="$g.hidden"><number name="n" hide="$n.hidden">`) are each `doenet-e0005`. Before, only the number's was reported. A component hidden by whether something it holds is hidden (`<group hide="$n.hidden">` around `n`) is `doenet-e0005` at load too.
    - **An index after a `<select>` or `<conditionalContent>` whose options or cases all hold several components** (`$s[1][2]`) is the warning `doenet-w0191` when the document loads, as a property after one already was. Before, it was `doenet-w0188` only once the document ran. An option or case holding a `<group>` of several components counts as holding several, so a `<select>` whose options differ in that way gets `doenet-w0191` in every variant, where before only the variants picking the group were warned. Where only some options or cases hold several, the `doenet-w0188` for the one picked or shown now is an info. When the component the index would select has the same name in every option or case, `doenet-w0191` suggests that name (`$s[1].q` for `$s[1][1]`), as `doenet-w0188` did.

    The references page has a new section on writing a literal `$` before a name.

    Part of #2643.

- 445d907: A `<list>` tag for every list, and each math in a list is one entry. These are breaking changes for documents that relied on the old behavior:

    - **`<list>` is the one tag for a list.** Its entry type is decided when the document loads: from `type` (`math`, `number`, `text`, `boolean`, `point`, `vector` or `interval`; another letter case, as `type="Text"`, is applied with a warning), else from the components in it (`<list>$P $Q</list>` of points is a list of points, with text beside them read as points), else math for text alone (`<list>1, 2, 3</list>`). A `<list>` with no `type` holding an item whose type can't be read when the document loads is a list of maths too, with a warning suggesting `type` for values (`doenet-w0213`): it names a reference (a name in a `<repeat>` inside another, `$r[1].inner[1].a`), at the reference, or at the `<list>` for `<list extend="$r[1].inner[1].a"/>`; or it names the items of a component the load can't read (a `<collect>` with no `componentType`), at that component. A `<list>` made with `extend` or `copy` takes the type of what it is made from: `<list extend="$P.xs"/>` is a list of maths and `<list extend="$poly.vertices"/>` a list of points. It then behaves as the typed list of that type (`<mathList>`, `<pointList>`, …): its index, `unordered`, `maxNumber`, writing back, the math parsing attributes (`splitSymbols`, `functionSymbols`, …) of a math list, the number display attributes, and dragging an entry of a list of points or vectors. The typed tags still work.
    - **Errors at load for a `<list>`:** items of more than one type (a `<point>` and a `<text>`, or a `<math>` in a `<list type="text">`) are `doenet-e0076`; an attribute its type doesn't take (`displayDigits` on a list of texts, `splitSymbols` on a list of numbers) is `doenet-e0004`. A `<list>` counts its entries only with `numItems`: `$l.numComponents`, `$l.numValues` and `$l.numPoints` are errors suggesting `$l.numItems`, as is a property it doesn't have (`$l.xs` of a list of maths); the typed tags keep `numComponents` and `numValues`. A `type` naming no type of list is an error (`doenet-e0099`) and is ignored, the type being decided from the items; an `<li>` written directly in a `<list>` is left out with a warning suggesting `<ul>` or `<ol>` (`doenet-w0212`).
    - **A `<list>` of other components** (objects such as `<atom>`s or `<line>`s, or content such as `<p>`s and `<group>`s of several components kept whole) is a collection of them: an index picks an item (`$l[2]`), and a `<list>` of items picked so (`<list>$l[2] $l[1]</list>`) is a collection of them too, as is one of items picked from a `<select>`, `<sort>`, `<shuffle>` or `<collect>` of them (`$so[2]`) or from an iteration of a `<repeat>` (`$r[2]`, `$r[2].a`), `numItems` counts them, a property or a name after it is its own (`$l.atomicNumber` is an error suggesting `$l[1].atomicNumber`), a `<list>` in it is flattened into its items, and a `<sort>` or `<shuffle>` of it sorts or shuffles its items. Items of more than one kind (an `<atom>` beside a `<math>`, a `<p>` beside a `<math>`, a `<line>` beside a `<circle>`, or text other than commas beside objects) are `doenet-e0076`, and an attribute of a typed list on it (`displayDigits`) is `doenet-e0004`.
    - **How a `<list>` shows its items:** with commas between them, except content (`<p>`s, groups of several), which it shows one item after another. Every `<list>` takes `asList` to choose otherwise: `asList="false"` shows a list of values with no separator, as a `<group>` does.
    - **Two hints, as infos,** for a `<list>` with no `type` written as text alone, which is a list of maths: one whose pieces are words that math reads as products of letters (`<list>red, green, blue</list>`) suggests `type="text"` (`doenet-i0062`), and one of tuples in a `<graph>`, which draws nothing, suggests `type="point"` (`doenet-i0063`). Where a list is written never changes its type.
    - **`<tupleList>` is a math list,** whose text is split into tuples as a math list's is, and an `<orbitalDiagram>` reads its text as a math list.
    - **Messages name `<list>`.** A message about a property of several values (`$P.xs`) names `<list extend="$P.xs"/>`, and one about a `<repeat>` made from a reference through a `<conditionalContent>` (`<repeat extend="$cc.r"/>`, `doenet-e0071`) suggests `<list extend="$cc.r"/>`. Such a `<list>` takes the type of what the cases hold, a list of points for points, a collection for `<p>`s or atoms, and follows the case shown; while no case is shown it holds a blank. Children written in an extend of a `<list>` (`doenet-e0057`) are reported naming `<list>`.
    - **Each math in a list is one entry, never merged into several (breaking).** A math is one value; several values are a list. Before, a math child whose value was a list (`1, 2, 3`) gave one entry per item when it was the only child of a `<mathList>` or `<numberList>` (`<mathList>$m</mathList>`), or when `mergeMathLists` was written. Now it is always one entry, and `mergeMathLists` is removed. A `<math>` written with a comma outside brackets as a child of a list (`<list><math>1, 2</math></list>`, or in a `<mathList>` or `<numberList>`) is an error at load (`doenet-e0098`) suggesting the items be written in the list itself (`<list>1, 2</list>`), whose text is split at its commas. Only that is an error: a math holding `2, 3` is still allowed when it is written outside a list, brought into a list by a reference (`<list>1 $m 4</list>`, where `$m` is one entry), written in an answer's award (how an answer with several values is written for now), typed into a `<mathInput>`, or computed by an operator. Commas inside brackets are one value: a tuple (`(1, 2)`), an interval or a set is one entry. A math whose value is a list only when the document runs (a `<mathInput>` given `1,2`, a `<math>` outside the list holding `1, 2`) is one entry: to take the items of what a reader types, write `<mathList>$mi.list</mathList>` (or `offsets="$mi.list"`). Likewise a function evaluated at one math holding a list (`$$f($m)` for `<math name="m">2, 5</math>`) gets one input. A point or vector written around one reference to a list (`<point>($a)</point>` for a list `a` of two numbers) still takes the list's items as its coordinates.
    - **An entry is placed by the counts of the children before it, not their values,** so an entry can read an earlier entry of its own list beside a `<sequence>` or another list: `<list name="l"><sequence length="2"/><math>3</math><math simplify>$l[3]+1</math></list>` is `1, 2, 3, 4`; with `<mathList>` it was `doenet-e0005`. The check for circular dependencies at load reads the counts the DoenetML decides: a list written in a list, a `<sequence>` whose `length` (or `from`, `to` and `step`) is written as a number, a `<repeat>` over a written or known list, and a reference to a list whose count is known. So an entry can read an entry such a child gives: `<list name="l">1 <list>5 6</list> <math simplify>$l[3]+10</math></list>` is `1, 5, 6, 16`; with `<mathList>` it was `doenet-e0005`. Where a count is a value (`<sequence length="$n"/>`), an entry after it is left to the run time. Real cycles are still `doenet-e0005`: two entries reading each other, or a `<sequence length="$l[1]"/>` in the list `l`. As a math or an input is one entry whatever its value, an input in a list may start from another entry of that list.
    - **An entry of a `<pointList>` or `<vectorList>` reads only its own child,** so a `<point>` in a `<pointList>` holding a `<math>` that reads `$pl[1].x` works; it was `doenet-e0005`.
    - **A list given to a function gives its items as the arguments.** `$$f($l)`, for a `<list>` or a typed list `l`, evaluates `f` at the list's items, as `<evaluate function="$f" input="$l"/>` does: for `<list name="l">2 5</list>`, `$$f($l)` is `$$f(2, 5)`. So does a `<sequence>`, `<collect>`, `<sort>`, `<shuffle>`, `<repeat>` or a `<select>` of several, and a property holding several values: `$$f($P.xs)` is `$$f(2, 5)` for a point `(2, 5)`, and `$$h($P.xs, 1)` is `$$h(2, 5, 1)`. An entry (`$$f($l[1])`), a property of one value (`$$f($P.x)`), a math and a `<group>` are one argument. A function of one variable given a list of two has no value, as when given two arguments.
    - **A tag made from a list of `<math>` components is checked at load.** As each `<math>` in a list is one entry, `<math extend="$l"/>` of `<mathList name="l"><math>1</math><math>2</math></mathList>` is `doenet-e0064` when the document loads, also where it sits in a case not shown yet.

- 0e32214: Every list written as text now separates its entries by one rule: commas if the text has a comma outside brackets, spaces otherwise. `<mathList>x + 1, y</mathList>` is the two entries `x + 1` and `y`, while `<mathList>x y z</mathList>` is still three. The rule covers value lists (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`, `<pointList>`, `<vectorList>`, `<intervalList>`, `<tupleList>`), the options of a `<select>`, `<repeat for>`, list attributes such as `vertices`, `variables` and `exclude`, the text of math, boolean and list operators (`<sum>`, `<and>`, `<sort>`, `<tally>`, …), `<sideBySide widths>`, `<graph grid>` and `<angle betweenLines>`.

    Parentheses, square brackets and braces keep what is inside them in one entry, and any closing bracket closes any opening one, so `<intervalList>(1, 2], [3, 4)</intervalList>` is two half-open intervals. If a list's brackets don't balance, they are ignored for that list, and a new diagnostic (`doenet-i0058`) explains how the list was read: an info for a list of texts, where an unbalanced bracket is valid text, and a warning for any other list. With commas, every comma separates two entries, so a trailing comma or two commas in a row give an empty entry (`＿` in a math list). A comma in the value of a reference never makes a list use commas, and a reference in a math or boolean operator is still an operand of its own.

    This changes what some documents mean. Text that used both spaces and commas was split at the spaces before, which gave entries such as `(a, ＿)` and `NaN` that an author would not expect, and now it is split at the commas: `<textList>a, b</textList>` was `a,` and `b` and is now `a` and `b`; `<numberList>1, 2</numberList>` was `NaN, 2` and is now `1, 2`; `<pointList>(1, 2), (3, 4)</pointList>` is now the points `(1, 2)` and `(3, 4)`, and `<repeat for="1, 2, 3">` repeats for `1`, `2` and `3`. Text written with spaces alone means what it did, except where its brackets now decide: square brackets and braces keep their contents together as parentheses did (`<textList>{a b} c</textList>` is two entries), so do brackets in the text of a math or boolean operator (`<sum>(1 2) 3</sum>`), and brackets that don't balance are ignored, with a warning (`<mathList>(1 2</mathList>` is two entries); a bracketed group in a `<tupleList>`, `<intervalList>`, `<extrema>` or `excludeCombinations` must be separated from the next by a space or comma (`(1,2)(3,4)` is no longer two). The `removeStrings` of a `<mathInput>` is the one exception: it is separated by spaces alone, since a comma is often one of the strings to remove.

    Closes #2492.

- c4cc490: A copy as another type keeps its source's `fixed`, the every-branch rule compares collections of one tag by their items, and its messages name what the author wrote. **This is a breaking change for authors** in one way: a reference to a name that is a collection of one item type in one case of a `<conditionalContent>` (or option of a one-pick `<select>`) and of another item type in another, with the same tag, loaded and changed type with the case, and is now an error.

    - **An unlinked copy written as another type takes the `fixed` and `fixLocation` written on its source**, as one of the same type does: `<text copy="$m"/>` of a `<math fixed>`, `<math copy="$n"/>` of a `<number fixed>` and `<text copy="$ml[1]"/>` of a `<mathList fixed>` read `fixed` as `true`. They read `false`.
    - **Collections of different item types are different types in the every-branch rule, whatever their tags**: `$cc.x` with `x` a `<repeat>` of maths in one case and a `<repeat>` of texts in the other (or two `<select>`s picking several) is `doenet-e0094`, as for a `<repeat>` and a `<select>`. It showed what the case shown held. So is a property of one item, `$cc.x[1].value`, while `$cc.x.numItems` works, and a property neither collection has, `$cc.x.value`, gives `doenet-w0200`, as for collections of one item type. With different tags as well (a `<repeat>` of maths and a `<select>` of texts), these two were `doenet-e0094`; `$cc.x.numItems` now gives the number of items and `$cc.x.value` gives `doenet-w0200`, and a property only one of their tags has, `$cc.x.displayDigits`, is `doenet-e0093`. The message now names the item types: "`x` holds `<math>` items in one case of `cc` and `<text>` items in another".
    - **The every-branch messages name the select the reference names**: `$s2[1]`, `$s2.x` and `$s2.y` of `<select name="s2" extend="$s"/>` say "an index after `s2`", "one option of `s2`" and "option 2 of `s2`" (`doenet-e0095`, `doenet-e0094`, `doenet-e0093`); they named `s`. The same holds for a `<conditionalContent>` written with `copy` or `extend` (`$cc2.c` says "case 2 of `cc2`", and `doenet-w0191` for `$cc2.d` says "the case shown by `cc2`").
    - **`doenet-e0093` for a property only some collections' tags have says which tag lacks it**: "case 1 of `cc` has `x` as a `<repeat>`, which has no property `displayDigits`", and no longer suggests giving the case one.
    - **An index after a `<group>` holding only `$s`, `s` a one-pick `<select>` that made no pick,** gives what `$s[1]` gives (`doenet-w0181`, "the `<select>` made no picks"), not `doenet-w0188`.
    - **The editor leaves out `numItems` after `$s2.` of a select written with `copy` or `extend` and no `numToSelect` whose source picks one**, as the document reads it, and **offers `x` after `$cc.` when `x` is a `<repeat>` in one case and a `<select>` in another holding items of one type** (CHOICES-1.5). It still leaves `x` out when the items' type isn't known from what is written.

- 0d0cc0a: A write to a list goes where the document's DoenetML says it goes, as the document runs too. A `<list>` holding only a reference to a `<select>` whose `numToSelect` is a reference or a number written other than as `1` (`<list>$sel</list>`, with `numToSelect="$n"`) has its count fixed, as a `<list>` holding that `<select>` written in it already did: a bound `<mathInput list>` snaps back on another count, where it took any count while the select picked one. A `<list>` holding only a `<group>` of one list and a `<setup>` (`<list><group><mathList>1 2</mathList><setup>…</setup></group></list>`) passes a write to that list, which takes any count, as it does without the `<setup>`; another count snapped back. The same for a `<select>` that picks one, written in the `<list>`, whose option holds one list and a `<setup>`. A name in every case of a `<conditionalContent>` or option of a `<select>` is compared by what it stands for: a `<group>` of one component (not counting blank text, a comment or a `<setup>`) as that component, and a `<conditionalContent>` or a chooser that picks one, whose every case or option holds one component of one tag, as that tag (a `<selectFromSequence>` that picks one, as a number). So `<group name="x"><math>1</math></group>` in one case and `<math name="x">2</math>` in another is no longer `doenet-e0094`, and `$cc.x` shows the math; a group of one math beside a `<text name="x">` still is. The other way, a `<group>` of one math in one case and a `<group>` of two in another, or a one-pick `<select>` of a point beside a `<select numToSelect="2">` of points, is now `doenet-e0094`, as a `<math>` beside a group of two, or a `<point>` beside a select of several, already was; they loaded with no error (`$cc.x[1]` named nothing in either case). One-pick `<select>`s in every case (nested selects) are still compared by their tag, whatever their options hold, also where a case holds them in every case of a `<conditionalContent>` nested in it. `<list extend="$cc.x"/>`, where `x` is such a wrapper of something other than a list of the same items in one case and a list, `<repeat>` or `<sequence>` in another, is the error `<list>$cc.x</list>` already was (`doenet-e0094`), where it loaded with no message; a `<group>` of one `<mathList>` beside a `<mathList>` is neither. A `<math>` (or other tag) made from a `<select>` or `<selectFromSequence>` whose `numToSelect` is written as a number other than `1`, such as `01`, is `doenet-e0064`, as for any chooser of several; it was made from the pick.
- 8518083: A `<conditionalContent>` and a chooser that picks one stand for what they show, in more places. **This is a breaking change for authors** in two ways: a few references that loaded are now errors (a property only some collections' tags have, and the every-branch rule through an iteration or a copy, below), and `$s2[1]` and `$s2.numItems` of a chooser written with `extend`, or `copy` and no `numToSelect`, of one that picks one now mean something else.

    - **A document with a reference through a composite named in a `<section>` in an option of a one-pick `<select>`, itself in a `<section>` in an option of another (`$s2.s1.cc`), loads.** It stopped with "Attempting to set value of stateVariable replacementSourceIdentities … while it is still unresolved!".
    - **A chooser written with `extend`, or with `copy` and no `numToSelect`, of one that picks one picks one too**, as the one it copies does: `$s2[1]` of `<select name="s2" extend="$s"/>` reaches into the pick, and `$s2.numItems` names nothing (`doenet-w0104`). They were the pick and `1`. Of a one-pick `<selectFromSequence>`, `$s2[1]` names nothing, as `$s[1]` does; it was its value. An index after one, and after a copy written with `numToSelect="1"` of a select of several, is now decided when the document loads (`doenet-e0095` when the options hold different types), as after the select it copies.
    - **A tag made from a case or pick that holds a `<conditionalContent>` or a one-pick `<select>` is made from what that shows** (`<math extend="$s"/>` of an option holding a `<conditionalContent>`), and follows it as it changes. It was a blank with no message.
    - **A tag made with `extend` as another type is fixed when its source is**: `<text extend="$m"/>` of a fixed `<math>`, `<vector extend="$P"/>` of a point in a `<graph fixed>`, `<text extend="$a"/>` of a `<selectFromSequence>`, whose value is fixed, and one made from a property or a list entry, as `<text extend="$m.value"/>`, `<text extend="$P.x"/>` and `<text extend="$ml[1]"/>` of a `<mathList fixed>`. Its `fixed` (and `fixLocation`) read `false`, though edits through it were refused.
    - **An index after a `<group>` holding only `$cc`, while no case of `cc` is shown,** gives what `$cc[1]` gives (an info while a case can be shown, `doenet-i0054` for a tag), not `doenet-w0188`.
    - **The editor no longer offers `numItems` after `$s.` of a one-pick select**, or of a `<conditionalContent>`.
    - **The every-branch rule compares collections by the type of their items** (CHOICES-1.5): `$cc.x` with `x` a `<repeat>` of maths in one case and a `<select>` of maths (picking several) in another shows the list, `$cc.x[2]` is a math, and `<mathList extend="$cc.x"/>` works. They were `doenet-e0094`. A property only some of their tags have (`$cc.x.displayDigits` of a `<repeat>` and a `<selectFromSequence>`) is `doenet-e0093`; collections of maths and of texts are still `doenet-e0094`, and `<repeat extend="$cc.x"/>` is still `doenet-e0071`.
    - **The every-branch rule holds through an iteration or a copy**: `$outer[1].cc.r` and `$sec2.cc.r` of a `<section name="sec2" copy="$sec"/>` are `doenet-e0093` when a case (or an option of a one-pick `<select>`) lacks `r` (they were a blank with no message) and `doenet-e0094` (`doenet-e0066` on a tag) when `r` has different types in different cases (they changed type with the case).

- bffba3b: **Breaking:** a `<conditionalContent>`, and a `<select>` or other chooser that picks one, is no longer a collection. Each stands for what it shows, and a reference whose meaning would change with what is shown is an error:

    - **An index after a `<conditionalContent>` or a one-pick chooser reaches into what it shows**, as after a `<group>` of one. With a case holding `<math>(1,2)</math>`, `$cc[2]` is `2` and `$cc[1]` is `1`; before, `$cc[1]` was the case itself and `$cc[2]` named nothing. With a pick of `<point>(3,4)</point>`, `$s[1]` is `3`; before, it was the point. A one-pick chooser is a `<select>`, `<selectFromSequence>`, `<selectRandomNumbers>`, `<selectPrimeNumbers>`, `<sampleRandomNumbers>` or `<samplePrimeNumbers>` whose `numToSelect` (or `numSamples`) is left out or written as `1` (one written with `extend`, or with `copy` and no `numToSelect="1"` of its own, is still a collection); `$s[1]` of a one-pick `<selectFromSequence>` indexes its one number, so it names nothing. Write `$cc` and `$s` for what they show. A chooser that picks several is unchanged.
    - **Neither has a `numItems`** any more: `$cc.numItems`, and `$s.numItems` of a one-pick chooser, name nothing.
    - **Such an index is an error when the document loads** (`doenet-e0095`), in the reference's place, bare or on a tag, unless every case (or option) holds at most one component, all of one type: a case holding several components, or a math in one case and a text in another, is decided whichever case is shown, and in every variant. The same holds for one named in each option or case a reference passes through, however deep, or in each item of a repeat (`$s.cc[1]`, `$outer.s.cc[1]`, `$r[1].cc[1]`): every one of them must qualify. A tag made from an index into components of one type is type-checked when the document loads, as `<boolean extend="$cc[1]"/>` of cases holding a math (`doenet-e0065`).
    - **A name some case or option lacks, such as `$cc.x`, is an error** (`doenet-e0093`), shown in the reference's place, where it was a warning with a blank (`doenet-w0183`), also when another case declares it twice, or the case lacking it is an `<else>` written with `copy`, which went unreported before. A name of different types in two cases stays an error in the reference's place, now under an error's code, `doenet-e0094` (it was `doenet-w0184`, reported at error level); a tag made from it is `doenet-e0066`, as before. The same holds for `$s[2].x` after a select that picks several, and for a name after a `<repeat>`'s value whose items each hold several components.
    - `$cc` while no case is shown, or while the case shown is empty, shows nothing, as before; a tag made from it is missing, and an index into it names nothing.
    - For a list held alone in a case, `doenet-e0064` now suggests `$cc[1]`.
    - A case or option written with `copy` of one it is inside is reported as a circular dependency (`doenet-e0005`); a tag made from its `<select>` or `<conditionalContent>` stopped the document from loading before.
    - No path reaches the case or pick itself by index any more, so a component in one that has no name of its own has no index-based id (`cc:1:2`) or, in `@doenet/doenetml-headless`, no stable key (`s[1][1]`): give it a name. Editor completions and help no longer offer a case's or option's names after an index (`$cc[1].`, `$s[1].` of a one-pick select).

    Closes #2673.

- 20e1dfc: What shows one thing is decided one way by every check made when a document loads. A `<select>` written with `copy` (`<select name="c" copy="$s"/>`) and no `numToSelect` of its own shows one when the select it copies picks one, so a function given `$c` (`$$f($c)`) takes the list it shows as its arguments, as `$$f($s)` already did, where it was a blank. A `<select>` whose `numToSelect` is a reference (`numToSelect="$n"`), or a number written other than as `1` (`numToSelect="01"`), picks a collection, whatever it picks as the document runs: a `<list>` or `<mathList>` holding only it no longer passes a `<mathInput list>`'s write through to the list it picks when it picks one, so another count snaps back. A `<list>` or `<mathList>` with a component written in it that shows nothing now, alone or beside its own text, such as `<mathList><group/><group/></mathList>` or `<mathList>1 2 <group/></mathList>` (or a `<conditionalContent>` showing no case beside `1 2`), has its count fixed as any list holding a written component does: a bound `<mathInput list>` snaps back on another count, where such a list could take any count before.
- e8d68b1: A `<sort>`, `<sortIndices>` or `<shuffle>` decides "one type" by what its items are to an author: a value, an object or content.

    - **A value** (`<math>`, `<number>`, `<text>`, `<boolean>` and the tags built on them) is of its value's type, with integer, number and math one type. **An input stands for what it holds**: a `<sort>` of `<mathInput>`s sorts them by the maths typed in them, and a `<mathInput>` sorts with `<math>`s, where before an input had nothing to compare and the sort showed nothing. A `<slider>` or `<choiceInput>` is sorted by the value it has; its type is not yet decided at load. The same holds in `<indexOf>`, `<argMin>`, `<argMax>`, `<searchSorted>`, `<tally>` and `<binCounts>`, which skipped an input written among their children: `<argMin><number>3</number><mathInput prefill="1"/></argMin>` was 1 and is now 2. (A reference to an input, `$mi`, was already read as its value.)
    - **An object** (`<point>`, `<line>`, `<circle>`, `<atom>`, `<answer>`, `<matrix>`, `<interval>`, …) is of its tag, with the tags built on it, so a `<triangle>` and a `<rectangle>` are one type. A `<line>` and a `<circle>`, or an `<atom>` and a `<p>`, in a `<shuffle>` are now `doenet-e0076`. A `<matrix>` or `<interval>`, though built on `<math>`, is an object: beside a `<math>` it is `doenet-e0076`.
    - **Content** (`<p>`, `<span>`, sections, `<feedback>`, `<graph>`, `<image>`, `<m>`, `<label>`, …) is all one type, and so is a `<group>` (or an iteration, pick or case) of several components, so a `<shuffle>` of paragraphs and groups of paragraphs is valid.
    - **A `<sort>` or `<sortIndices>` of objects other than points and vectors, or of content, needs `sortByProp`.** Without it (or with it written blank, `sortByProp=""`), it is an error at load (`doenet-e0080`) that says to add `sortByProp`. Before, `<sort><p>b</p><p>a</p></sort>` showed nothing, and a sort of `<interval>`s compared them as text.
    - **An `<m>` beside a `<math>`, or a `<label>` beside a `<text>`,** is `doenet-e0076` with a message saying to wrap it: `<math><m>…</m></math>` reads the LaTeX as math, and `<text>$l</text>` reads a label as text.
    - **LaTeX read as math that isn't math** (`<math><m>\text{hi}</m></math>`, or `<math>$mm</math>`) is a blank, as before, now with a warning (`doenet-w0196`), or an info when a value the reader can change gives the LaTeX.

    Each component declares its kind (`static isValue`, `static isContent`; everything else is an object), and a test lists every author tag with its kind.

- ad9897e: Add `<page>`, which marks the content of one printed page.

    On screen a `<page>` is an unformatted container. The sections and problems inside it are numbered along with the ones beside it, and inside a `<problems>` the problems on each page stay items of the list, so `<problems><page><problem/></page><page><problem/></page></problems>` numbers its problems 1 and 2 as before. Exported to PreTeXt and printed, each page starts on a new sheet.

- d14f351: New `<parsons>` component for Parsons problems: students drag (or move with the keyboard) shuffled `<block>`s into a solution column, in order and, optionally, with indentation. `<anyOrder>` groups blocks that may come in any order, and `distractor` blocks must be left out. Grade with `$p.correct`, or give partial credit with `$p.partialCredit`, the longest run of blocks in the right order as a fraction of the blocks needed. `solutionTooShort` and `solutionTooLong` drive length feedback, and authors are warned about problems that cannot be solved.
- 2e38500: The `credit` of an `<award>` or a `<choice>` is now capped to 0 to 1, and `$aw.credit` and `$choice.credit` report the capped value. A credit above 1 counts as 1, and a negative or non-numeric credit as 0.

    - Selecting a `<choice credit="2">` now gives the answer a credit of 1, where it used to give 2.
    - In a `selectMultiple` choice input, a choice with credit above 1 now counts as one of the correct choices.
    - With `colorInputsSeparately`, an input answered by an award with credit above 1 is now colored as fully correct, not partly correct.
    - Submitting a choice with a negative credit now shows that choice's own feedback, where before the previous submission's feedback stayed in place.
    - With `disableWrongChoices`, a submitted choice with non-numeric credit is now disabled like any other wrong choice.
    - An award with no `credit` attribute whose credit is set by `<updateValue>` now grants that credit, where before it granted 0.

- 904279a: Stop a piecewise function whose pieces are bounded by a free variable from taking the document down when it is used as another function's body.

    A `<piecewiseFunction>` whose pieces have symbolic domains — `<function domain="(-infinity, q)">` — has no numeric domain, and reports so as `domain: null`. A `<function>` wrapping it stores that in an array state variable of one interval per input, which turns "no domain" into an array that is present but empty. The piecewise extrema search then read the first interval off that array and threw, and the thrown error out of a state-variable definition took the whole document with it — a blank page rather than a graph.

    The array is now tested entry by entry, the way `find_effective_domain` alongside it already did, and an empty one falls back to the real line.

    This is easiest to hit through a field, whose sugar wraps whatever is written inside it in a `<function>`: `<slopeField>$g</slopeField>` naming such a piecewise function was enough.

- 1fce58f: Evaluating a `<piecewiseFunction>`, as in `$$f(50)` or `<evaluate function="$f" input="50"/>`, now gives its value instead of a blank (or `NaN` inside a `<number>`). A piecewise function now evaluates numerically by default, so the `symbolic="false"` workaround is no longer needed. An explicit `symbolic` attribute is still honored.
- 38b532d: A component dragged in a graph only to place it (one whose only location is its `anchor`, such as a `<number>`, `<math>`, `<m>`, `<text>`, `<label>` or `<image>`) changes its `anchor`, not its value, so a random selection's parameter that reads its value is no longer a false `doenet-e0070` (CHOICES-2.1). A `<number>` placed in a graph, or a number a `<math>` in a graph reads, is no longer an error, nor is anything such a component holds, which is drawn inside it and not dragged itself (a `<boolean>` a `<math>` in a graph reads, the `anchor` of a `<number>` inside a `<text>` in a graph); `$n.anchor` (also of an extend of it, or of what it extends, which shares the anchor unless it writes its own `anchor`), a number written in a text's `anchor` (or in the `anchor` of what it extends or copies), the `anchor` of a math an entry of a `<mathList>` in a graph references (`$a` in `<mathList>$a y</mathList>`), the `anchor` of an entry of a list (`$ml[1].anchor`) when the list, or the component one of its entries comes from, is dragged (and `$ml.anchor`, of every entry), the `anchor` of a component of a repeat or an option that a component in a graph extends (`<number extend="$r[1].n"/>`) or that is in a graph there (`$sl.n.anchor`), and a number a draggable point reads still are. The `anchor` of what a component in a graph extends a property or an entry of (`<math extend="$a.value"/>`) is not: that extend has an `anchor` of its own. This also makes such a component's value, and what it reads, count as decided by the DoenetML for the level of other diagnostics (DIAGNOSTICS-2.2): a `w0031` from a fixed circle through `$m` of a `<math>` in a graph, or a `w0008` from a vector in a fixed graph with `displacement="$m"`, is a warning, not an info. Its `anchor` (`$m.anchor`), which the drag changes, still makes such a diagnostic an info, also in an iteration of a repeat.
- 1854a0e: A point or vector whose coordinates are written with references, such as `<point>($i, 2$i)</point>` or the vertices of `<polygon vertices="($a, 1) (3, $a)"/>`, now usually holds its coordinates itself instead of creating a component for each coordinate and for the list of them. Documents with many such points create fewer components and load faster: a page of 150 such points in a repeat loads about 10% faster. What documents compute and display is unchanged, and a dragged point writes each coordinate where it wrote before.
- 684a8be: Dragging a point or vector in space whose coordinates are written with references and numbers, such as `<point>($a, 2, 3)</point>`, again moves every coordinate. One of its coordinates had stayed where it was.
- 876b9b9: A point on a graph is now redrawn when the graph's limits change, so it shows as a point once the new limits include it and as an off-graph indicator at the new edge once they don't. Before, when the limits were changed other than by panning or zooming (for example, from a math input), a point could keep the drawing it had for the old limits, such as an indicator pinned at the old edge after the limits grew to include it. This could happen whether or not the point's coordinates changed at the same time.
- d723509: Points and vectors read content whose size is known only from its value coordinate by coordinate, and vectors made from a point, or of one dimension, can be dragged.

    - `<point x="3">$ml[$i]</point>` (and the same `<vector>`) is `(3, 5)` while the entry is `(4,5)`, and `3`, of one dimension, while it is `5`. While `x`, `y` and `z` override the content entirely, the point says so, with the message `<point x="3">5</point>` gives: an info when the content can change, and a warning when the DoenetML decides it, as for `<point x="3"><math>5</math></point>`, which had no message before. `<point x="3" z="7">5</point>` is `(3, 0, 7)`, its `y` not from the content, and now says so too.
    - Content in angle brackets, such as `⟨5,6⟩`, warns like `(5,6)` when `x` and `y` override it.
    - An array in square brackets, such as `<point>[5,6]</point>`, isn't coordinates: its coordinate is blank (before, the point was one-dimensional with `[5, 6]` as its coordinate), with a warning suggesting `(5, 6)`, or an info when the content can change. So is an entry of a list of points or vectors written that way, such as `[3,4]` in `<lineSegment endpoints="[3,4] (1,2)"/>`, a `<polygon>`'s `vertices` or a `<pointList>`: before, its first coordinate was `[3, 4]`; now it is blank, and the warning, at the list, says which entry. A point written as an attribute that way, such as `<ray endpoint="[3,4]">` or `<circle center="[3,4]">`, is blank too, with the warning at the attribute.
    - Dragging `<vector z="7">$Q</vector>` of a point `Q` in the plane moves `Q` and keeps the vector's `z`. Before, the vector didn't move. Of a `<math>` of one coordinate, `<vector z="7">$m</vector>` dragged now keeps `m` one coordinate; before, `m` became three coordinates, the last blank.
    - A vector of one dimension (`<vector x="3"/>`, `<vector displacement="3"/>`, `<vector>(7)</vector>`) moves along its axis when dragged by its head or tail. Before, it became `NaN`.
    - The warning for a vector whose pieces have different numbers of coordinates names them and says what to write: "`x` gives this `<vector>` 1 coordinate, and its `head` has 2, so the vector has no value. Write `y` too, so that both have 2." It said "numDimensions mismatch in vector."

- ca9f506: `<pointList>` and `<vectorList>` now keep their points and vectors in one component, each drawn and dragged on its own as before, instead of making one `<point>` or `<vector>` component per item. Points and vectors written as text, such as `<pointList>(1,2) (3,4)</pointList>`, make no component at all. A `<point>` or `<vector>` written among the items, or a reference such as `$P`, is now drawn with its own label and style, and whether it is hidden or draggable, and an authored `<vector>` keeps its own tail. A constraint among the children of a `<pointList>`, such as `<constrainToGrid/>`, now constrains every point in the list. All the items of a list have the same number of coordinates, and an item with fewer now has 0 in the ones it lacks, where it used to be blank. A coordinate past the items' dimensions, such as `$pl.xs[3]` of points in the plane, reads a blank for each item, where it used to read nothing. A drag of an item written as text is saved with the list; a state saved before this change does not restore it.
- a70ff52: Draw functions, curves, and `<regionBetweenCurves>` whose formulas use `pi`, absolute value, or inverse trig functions in a graph with the PreFigure renderer, which includes printed documents. These were left out of the graph, with no warning. Formulas using inverse hyperbolic functions, `arcsec`, `arccsc`, `arccot` (or `asec`, `acsc`, `acot`), `sech`, `csch`, `coth`, or factorial, which were dropped the same way, are drawn too. A formula that still cannot be drawn, such as one using `sign` or an undefined parameter, now gives a warning naming what PreFigure cannot evaluate.
- 9d3ebe4: Draw `<text>`, `<number>`, `<math>`, `<m>`, `<md>`, and `<label>` placed in a graph with the PreFigure renderer, which includes printed documents, along with components built on them such as `<integer>`, `<mdn>`, and `<evaluate>`, and each entry of a `<textList>`, `<numberList>`, or `<mathList>`. These were left out of the graph, with no warning. Each is drawn at its `anchor`, on the side its `positionFromAnchor` names, in its style's text color, and an `<annotation>` can refer to it.
- a5b329b: Draw `<slopeField>` and `<vectorField>` in a graph with the PreFigure renderer, which includes printed documents. They were left out of the graph with a warning that the renderer did not support them. Each is drawn as PreFigure's own slope or vector field, so an `<annotation>` can refer to it, on the lattice the interactive graph draws at its axis limits: `dx`, `dy`, `xOffset`, `yOffset` and `maxMarks` are honored, and lattice points outside the function's `domain` are left out. A vector field's longest arrow is `markLength` pixels long, or every arrow with `normalize`.

    What PreFigure cannot draw is reported as a warning: a slope field's `markLength`, since PreFigure sizes slope marks from the lattice spacing; `normalize` on unequally scaled axes, where the arrows' lengths then vary with their direction; a dashed or dotted `lineStyle`; a function not given by a formula, which is not drawn; and a function such as `sqrt` or `log` that is undefined at a lattice point, or a vector field that divides by a function such as `sin(x)` where it is zero, either of which can keep PreFigure from drawing the field at all.

    In both renderers, a field whose lattice cannot be walked now draws nothing instead of hanging the page: one whose `dx` or `dy` is so small, or whose `xOffset` or `yOffset` is so large, that its lattice points cannot be counted, and one with a very small `dx` or `dy` while no lattice line along the other axis is in view.

- 01f8477: With the PreFigure renderer, which includes printed documents, draw a `<vector>` whose `lineWidth`, set on it or in its style, is fractional or zero. Such a vector, and everything drawn after it in the graph, used to be left out with no warning. Its line width is now rounded to a whole number of pixels, at least 1, and a vector with a line width of 0 draws only its label, as in the interactive graph.
- cfe9682: Cells core: with `removeStrings`, a math input's literal prefill whose LaTeX holds a removed string starts as that LaTeX read as an entry (`prefill="$10" removeStrings="$"` is `10`), and its box shows the prefill as written until it is touched.
- 34393fb: A `<pretzel>` can now be copied with `extend` or `copy`. `<pretzel extend="$p"/>` used to stop the whole document from loading, with `Cannot read properties of undefined (reading 'componentIdx')`. `<pretzel copy="$p"/>`, and a `<section copy="…">` containing a pretzel, showed a pretzel with no problems. Each copy now shows its source's problems in the same order, with the same random choices, and is graded the same way. As with other copies, a copy made with `extend` shares its source's responses, and one made with `copy` has its own.

    A `<pretzel copy>` can also be given problems of its own, or a `mode`, and arranges all of its problems together in that mode, keeping its source's random choices and making new ones for the problems added to it. With added problems, which change the correct answers, or a source order its mode does not allow, it arranges the problems in a new order. A `<pretzel extend>` ignores problems or a `mode` given to it, with a warning: `A <pretzel> that extends another shows the same problems in the same mode, so the problems or mode given to it are ignored. To add problems or change the mode, use copy instead of extend.`

    Closes #2340.

- fb52d5e: A `<pretzel>` now warns about a `<problem copy="…">` or `<problem extend="…">` child: `A <problem> that copies or extends another problem is not supported in a <pretzel> and is ignored. Write the problem out inside the <pretzel>.` Such a child was already left out of the pretzel's problems, but it was still counted when the pretzel worked out its number of variants, as were any random choices, such as a `<selectFromSequence>`, written inside a `<problem extend>`. So, for example, a pretzel with one problem and two problem copies reported 6 variants while arranging a single problem. Neither is counted now, so the number of variants matches the problems the pretzel arranges.

    A document with such a pretzel can therefore have fewer variants than before, and a variant number saved for it may now give a different variant.

    Closes #2334.

- a4477eb: Each variant of a `<pretzel>` whose problems contain random choices, such as a `<selectFromSequence>`, is now a different document. A pretzel's variants combine its problem orders with the random choices in its problems, but only the problem order followed the requested variant: the random choices were picked independently of it, so many variant numbers repeated the same document. For example, a pretzel of two problems with a `<selectFromSequence from="1" to="3"/>` in one statement reported 6 variants, but variants 1–6 gave only 3 distinct documents. They now give all 6.

    The variants now count only the content the pretzel shows: the statement and answer of each problem. Random choices elsewhere in a problem, such as in a `<hint>`, and a problem's `<variantControl>` are ignored, as that content is not shown.

    A document with such a pretzel can therefore have a different number of variants than before, and a variant number saved for it may now give a different variant.

    Closes #2337.

- 9146039: Every property's type is decided from the DoenetML when the document loads, never from a value.

    - **A tag made from a property is checked at load,** like any other reference: `<point extend="$n.value"/>` of a `<number>` is `doenet-e0065` as soon as the document loads, also in a case not shown yet, and `<math extend="$g"/>` of a `<group>` holding `$P.x` is the math it holds, where before it was `doenet-e0067`.
    - **A `<choiceInput>`'s values** are maths when every choice holds one math, and texts otherwise, decided from the choices as written, including those a `<repeat>` makes: `<point extend="$ci"/>` is `doenet-e0065` at load when a text choice is possible, not once a choice appears.
    - **A `<slider>`'s value** is of its `type`, and an `<animateFromSequence type="letters">`'s value is a text (before, its type was `letters`, which is no type).
    - **A `<tally>`'s categories** are numbers only when every value it counts is a number by its tag, or text that reads as numbers; a `<math>` is still counted by its value, but its category is now a text. A tally with no values yet is typed too, so `<point extend="$t.categories[1]"/>` is decided at load.
    - **A `<number>` beside a `<text>` in a `<tally>` or `<markers>` is an error at load** (`doenet-e0076`), as in a `<sort>`. Before, the tally counted them all as text, silently.
    - **A `<slider>` and a `<choiceInput>` are values of their type** in `<sort>`, `<shuffle>`, `<sortIndices>` and a repeat's `for`, so a `<choiceInput>` beside a `<number>` is `doenet-e0076` (or `doenet-e0081`) at load, where a choice `10` used to sort before a `<number>9</number>`.
    - **`$g.grid` of a `<graph>` is no longer a property,** as its type followed its value.
    - **A `<select>` whose `type` isn't `math`, `number`, `text` or `boolean`** reports `doenet-w0145` when it has text to read, as the list operators do, and reads that text as math, as before. A `<select>` of `<option>`s ignores its `type`, and is not reported.

- 7172dce: A slider's `items` is a list, and a reference to a label keeps its markup through a copy of an input or a write.

    - **`$slider.items` is a list**: a `<numberList>`, or a `<textList>` for a `type="text"` slider. It was declared one number, so a reference to it showed `NaN`.
    - **`$P.scales` of a point is no longer a property.** It held the enclosing graph's scales, for constraints, and showed `NaN`. A reference to it now names nothing, with the usual warning; use the graph's `xScale` and `yScale`.
    - **`$ti2.label` of a copy of an input keeps its markup** (`<textInput name="ti2" extend="$ti"/>` with no `<label>` of its own): it is a linked copy of `ti`'s `<label>` child, as `$ti.label` is, where before it was a new label made from the label's text.
    - **A label held in markup can be changed** through its owner's `label` (`<updateValue target="$ti.label">`, a bound input): when the `<label>` holds only an `<em>`, a `<q>` or other inline markup, the new text is written into the markup's content, which keeps the markup. A `<label>` with several children still refuses the write, as a `<text>` with several children does. The same holds wherever such markup is written: a `<text>` holding only `<em>Hi</em>`, bound to a `<textInput>`, now takes the new text into the `<em>`, where before it refused.
    - `$l.value` of a `<label>` is the label's text, with math kept as math, as before; this is now documented and tested.

- aa155a8: A random choice reads its parameters once what they come from is there, whatever order the document is written in, and four smaller fixes.

    - **A sampler whose parameters come from a `<group>` or `<conditionalContent>` written after it draws once.** With `<sampleRandomNumbers name="s" numSamples="$g.n"/>`, `<sampleRandomNumbers copyWithState="$s"/>` and then `<group name="g"><number name="n">2</number></group>` (or `$cc.n`, or an `exclude`, `type`, range or mean from the group), the sampler drew before the group was there and again once it was, so it showed new draws at each reload, and its `copyWithState` drew its own. It now draws once, keeps its draws through a reload, and the copy shows them (CHOICES-1.1, COPIES-1.3, SAVING-2.1).
    - **A selection whose range comes from a `<group>` written later is made from the range in a `copyWithState`.** A `<selectRandomNumbers from="$g.a" to="$g.b">` in a `<section>` that a `copyWithState` copies, before the group, was `doenet-e0075` in every variant (before that, it selected `null`), and a `<selectFromSequence>` there was `doenet-e0036`. It now selects from the range, and the copy shows the same selection (CHOICES-2.7).
    - **A `copyWithState` of a `<module>` keeps the carried choices through a one-entry `<mathList>` whose entry is written with a space**, as `2x`: the nested choice's attribute is held at what the source chose with, with `doenet-w0186`, as for any other list. Before, the module attribute written on the copy applied as written.
    - **An input's edit that its value replaced with the edit itself is not brought back.** With an input bound to `x`, a reader who types `6` over `4` without entering it, then `x` set to `6`, then back to `4` while the input is in a case not shown, saw `6` again when the case was shown, where it now shows `4`.
    - **An `<updateValue>` whose `target` is a `<group>` of several components, or a `<repeat>` or `<repeatForSequence>`, is a warning when the document loads** (`doenet-w0195`), naming the target: neither has one value to change, so the action does nothing. Before, it said so only when it acted (`doenet-w0044`). Name the component to change: `$g.a`, or `$r[1].x` for a component named `x` in the first item.

    Closes #2553. Closes #2554.

- cfe9682: Cells core: a reading setting written with a reference (`splitSymbols="$b"`, `unionFromU`, `functionSymbols`, `parseScientificNotation` or `format`) is an error at the attribute, and the math or the input is made without it, where it had been replaced by an error box.
- 4e609c6: An `extend` or `copy` written as a different tag than what it references is now also checked when what it references is made as the document runs: what a `<conditionalContent>`, `<select>`, `<repeat>` or `<collect>` holds, an iteration, a pick or a case (`$r[1]`, `$s[1]`, `$cc[1]`), a list made by a `<sequence>` or `<selectFromSequence>`, a group holding any of these, and the value of a math in a group or of the one entry of a list, such as `<point extend="$g"/>` of `<group><math>$mi</math></group>` or `<point extend="$s"/>` of `<sort><math>$mi</math></sort>` or `<mathList>$mi</mathList>`. Such content counts as the one component it holds, as before, and a `<conditionalContent>`, `<select>` or `<repeat>`, or a group holding one, whose one component is of a related type is now made the tag written from it, as `$cc[1]` is: `<point extend="$cc"/>` shows `(1, 2)` while the active case holds the math `(1, 2)`, follows the case as it changes, and moving the point changes the math. It used to show a default component of that tag (`(0, 0)`). A case, pick or iteration whose one component is made by a reference in it (`<case>$m</case>`) or by a composite in it still shows the default; for a composite, `$cc[1]` shows it. So does a group holding one component beside a `<repeat>` or `<repeatForSequence>` that has no iterations. When it holds several components, none, or one of an unrelated type, or when the math's value is not a tuple (for a point, vector or coords) or true, false, a relation or a number (for a boolean), it is an info rather than an error, and nothing is shown while it lasts. An `extend` is decided again whenever that content changes, and is shown again once it matches: `<text extend="$cc"/>` shows nothing while the active case holds a point, and the text again once it holds one. A `copy` stays as it was made. These used to be made the written tag regardless, often showing `＿`, `(0, 0)`, `false` or nothing, with no message.

    The messages name what was written: "an iteration of a `<repeat>`", "what a `<select>` picked" and "what a `<conditionalContent>` shows", and they suggest `$x[1]` only where it selects one component. Content holding a list, or a list a document makes for itself (a `<repeatForSequence>` inside a `<repeat>`), is still not checked.

    Closes #2435 and #2423.

- 11cb407: An `extend` or `copy` written as a different tag than what it references, such as `<math extend="$t"/>` of a `<text>`, is now allowed only between related types. Any other pair is an error shown in place of the reference, where it used to give a default component of the written tag, sometimes with an "Invalid children" warning and sometimes silently. This is a breaking change for documents that relied on that.

    The related types are math, number, text and boolean among each other; point, vector and coords among each other; a math from a point, vector or coords, and a point, vector or coords from a math whose value is a tuple; and a math, number, text or boolean from an input, as its value. An angle counts as the math of its measure, and a label as its text. Any other component may also be written as a type it stands in for elsewhere (its adapters), such as an `<ion>` as the `<text>` of its name. A `<group>` may be made from anything. A `<group>` that holds exactly one component counts as that component, and so does a list whose entries are written (`<mathList>`). These are errors for content fixed when the document loads: a group holding components written in it, other such groups, and references to components.

    The errors say what to write instead:

    - a `<p>` or other container that has a text, as a value tag: use `$p.text` (one with no text, such as a `<section>` or a `<graph>`, is any other pair);
    - an input made from a value, such as `<mathInput extend="$m"/>`, which used to act as `bindValueTo`: write `<mathInput bindValueTo="$m"/>` to edit `$m`, or `<mathInput prefill="$m"/>` to start from its value;
    - a group or a list holding several components, or none, as a value tag, such as `<math extend="$g"/>` of a group of two maths: name the one you want, or write `<math>$g</math>` to read them all as one value. For a list, `$ml[1]` is suggested too;
    - any other pair, such as a point as a `<text>`, or a `<collect copy="$cc"/>` of a `<conditionalContent>`, which used to show nothing with the warning "No source found for collect".

    When the value of a math or an input, referenced directly, does not allow the tag (a point, vector or coords from a math whose value is not a tuple, or a boolean from one that is not true, false, a relation or a number), it is an info instead, and nothing is shown while it lasts. An `extend` is shown again when the value matches: `<point extend="$m"/>` of a math `x+1` shows nothing, and shows the point once `m` is `(1, 2)`. A `copy` stays as it was made. A property, such as `<point extend="$P.x"/>`, and the selected value of a `<choiceInput>` are not checked against their value.

    `type` on a copy of a tag that reads the text written in it as its `type` (`<sort>`, `<shuffle>`, `<sortIndices>`, `<tally>`, `<indexOf>`, `<searchSorted>`, `<argMin>` and `<argMax>`), such as `<sort copy="$s" type="text"/>`, now decides how the text written in the source is read, as it does on the source. It was ignored.

    Closes #2414 and #2415.

- 55db31b: A tag you write makes that tag: `<T extend="$x"/>` and `<T copy="$x"/>` now always make exactly one `T`. Whether a `T` can be made from a composite is decided when the document loads, from what is written, rather than as the composite changes. This is a breaking change for documents that relied on the run-time decision.

    - **A composite needs to always hold exactly one component, of one type that can become the tag.** A `<conditionalContent>` needs an `<else>`, and each case and the else one component of the same type. A `<select>` or another selector needs `numToSelect` written as `1` or left out. A `<group>`, `<sort>` or `<shuffle>` needs one component, counting what is written in a copy of one (`<group extend="$g"><math>2</math></group>`), and a `<repeat>`, `<collect>`, `<sequence>` or `<intersection>` is an error as a single tag. In what a part holds, a bare `$y` holds `y`'s tag, a bare string is a text, and a property (`$P.x`) is an error. A case, `<else>` or option written with `copy` counts as the one it copies. A name written in each option of a `<select>` (`$s.go`), including in what an option written with `copy` copies, must meet these rules in each, as must what an index after names selects (`$m2.s[1]`), and components of one name of different types are an error. An index into a `<collect>` (`$c[1]`) holds one component of the `componentType` it collects. A tag written inside an index (`$l[<integer extend="$cc"/>]`) is held to the same rules. Each of these used to be decided as the document ran, with an info and nothing shown while it didn't match. They are now errors, whose messages say what to write instead: add an `<else>`, index it (`$x[1]`), or wrap it (`<math>$cc</math>`). `<point extend="$cc"/>` of a math case and a vector else is now an error; wrap it as `<point>$cc</point>`.
    - **A list tag** (`<mathList extend="$g"/>`) takes any number of components, including none, as long as they are all of one type. Mixed types are an error.
    - **A missing referent on a tag is an error**, shown in its place: a name that names nothing (`<math extend="$nothing"/>`) or more than one thing, a property none of its sources has (`<p extend="$p.badProp"/>`, `<text extend="$g.badProp"/>` of a `<group>`, or a list tag such as `<mathList extend="$n.badProp"/>`), and a literal index past what a selector picks (`<math extend="$s[2]"/>` of a one-pick `<select>`). The tag used to be made empty, with its own children, and a warning. A bare `$nothing` is still a warning.
    - **What still changes at run time doesn't change what the tag makes.** While the value of a math does not convert (`<point extend="$m"/>` while `m` is not a tuple), the tag now has the value of an empty one, such as `(0, 0)`, with its own attributes and children, where it used to show nothing. While an index names nothing because of its value (`<text extend="$r[$i]"/>` past the iterations of `r`), the tag is empty, keeping its own children, with a new info in place of the warning it used to give, and is made from the iteration again once the index names one. A tag that is an error when the document loads (`<math extend="$r[$k]"/>` where each iteration of `r` holds two maths) stays that error, naming the reference as written, whatever its index names. An unlinked copy (`copy=`) made while its index named nothing is made that way again after a reload. Both infos appear and go away with their condition.
    - `<text extend="$cc"/>` of a `<conditionalContent>` whose cases hold bare text no longer fails to load.

    Closes #2445 and #2433.

- e2421e8: An attribute given by one reference of its own type, such as `hide="$b"` for a boolean `b` or `xMin="$n"` for a number `n`, now creates one small component instead of two. What documents compute and display is unchanged, and a value written through such an attribute still lands on what it references.
- a1845a0: A `{…}` written after a reference is now ordinary text (breaking). `$x{z}` is the reference `$x` followed by the text `{z}`, so `<p>$x{link="false"}</p>` shows `7{link="false"}` for `<number name="x">7</number>`. Before, the braces and what was in them disappeared without a word: they were a way to give a reference attributes in DoenetML 0.6, and since 0.7 they did nothing. Where text is read as a value, the braces are now part of it: `<math>$m{simplify}</math>` reads `{simplify}` as a set multiplying `$m`, and `<number>$x{displayDigits="3"}</number>` is `NaN`. To change a referenced value's attributes, write the element form, as in `<number extend="$x" displayDigits="3" />` or `<number copy="$x" />`. A `{…}` inside `$(…)`, as in `$(x{z})`, makes the whole thing text, as any other character a name can't hold does. The warning for an element in brackets that can't be an index (`doenet-w0162`) no longer has a case for a `{…}` before the brackets: in `$x{z}[<number>1</number>]` the brackets don't follow the reference, and the braces and brackets show on the page. The VS Code extension and the documentation's code blocks no longer color a `{…}` after a reference as part of it. DoenetML 0.6 documents still upgrade as before: the upgrade turns `$x{displayDigits="3"}` into `<number displayDigits="3" extend="$x" />`. The reference pages for `<curve>` and `<bestFitLine>` draw their highlighted points with the style numbers they meant to, using `<pointList extend="…" styleNumber="…"/>`.
- 2669d80: A reference that depends on itself through what is written is now reported when the document loads, and the rest of the document renders. `<text name="t">$t</text>`, `<math name="z" extend="$z"/>`, two maths that read each other (`<math name="z1">$z2</math><math name="z2">$z1</math>`), and a math that indexes itself (`<math name="m">(1, $m[2])</math>`) each give a circular-dependency error (`doenet-e0005`) at every reference on the cycle, and are shown as that error. Before, the document failed to load, or, for the math that indexes itself, failed with an internal error.

    The cycle is found over every case of a `<conditionalContent>`, every option of a `<select>` and every repeat template, whether shown or not, so the error is there from the start. A reference or copy elsewhere of a component that holds the cycle (`$x`, `<math extend="$x"/>` or `<p copy="$q"/>` of `<p name="q"><math name="x">$x+1</math></p>`, or `<module extend="$m"/>` of a module holding one) can report the error again, without a code, as for any error a reference copies (#2449): when the document loads, or, for a name declared in a case or option, once that case is shown or that option picked. Two `<conditionalContent>`s whose cases extend each other now give an error at both extends when the document loads, where they used to report one only after the case became true (and, with an `<else>`, an internal error too).

    `<group extend="$cc.x"/>` (or `<group extend="$x"/>`) of a name that every case of a `<conditionalContent>` declares now follows the case, and `<group extend="$r[2]"/>` of an iteration of a `<repeat>` follows the repeat when its number of iterations changes. They used to report a circular dependency where there was none (for the case, at its first change; for the repeat, once the iteration was withheld), and then stay empty.

    A tag extending something in an iteration of a `<repeat>` that is withheld after the document loads (`<math extend="$r[2].m"/>`, `<number extend="$r[2].io[1]"/>`) now gives the same info (`doenet-i0054`) as when the iteration is not there at load. Before, it gave no info, or kept an info about a value it no longer showed.

    A tag whose error was decided at load, such as `<math extend="$g"/>` inside the `<group name="g">` it extends when the group holds two components, or `<math extend="$r"/>` in the template of the `<repeat>` named `r`, no longer also reports a circular dependency (`doenet-e0005`) once it is made.

    The v0.6-to-v0.7 converter still treats a document with a reference cycle as one it cannot load, and leaves its `<copy>` tags as they are, as it did when the cycle stopped the load.

    Closes #2439, #2453 and #2430.

- 772bdb3: A reference the DoenetML proves can never name anything is an error when the document loads, bare or on a tag, also in a case, option or iteration not shown.

    - **Breaking: a name no component has** (`$totl`, usually a typo) is `doenet-e0104`, keeping its "Did you mean" suggestion; so is a literal index below 1 (`$l[0]`). Before, it was the warning `doenet-w0104` with a blank, `＿`.
    - **Breaking: a name more than one component has where the reference is written** is `doenet-e0105`. Before, it was the warning `doenet-w0105` with a blank.
    - **Breaking: a property the tag of its component doesn't have** (`$m.bogus` of a `<math>`, `$P.X` of a `<point>`, which suggests `$P.x`) is `doenet-e0106`. Before, it was the warning `doenet-w0104` with a blank.
    - **Where the error is shown.** Written in a paragraph, a section or the document, the reference (or a tag made with `extend` of it) is shown as the error in its place. A tag holding such a reference that can't show an error among what it holds, such as `<math>$totl + 1</math>`, a list, a `<line>`, or an `<answer>` whose condition holds it, **is still made**, with a blank in the reference's place, as before: `<math>$totl + 1</math>` is `＿ + 1`, and the answer keeps its input and its other awards. The error is reported once and shown right after the outermost such tag (with each iteration of a repeat holding it), in the nearest tag that can show it, or below a `<graph>`; a `<feedback>`, a table cell or an `<answer>` holding a paragraph with such a reference is kept too, with the error after it. The same holds for such a reference in an attribute: `<point styleNumber="$missing">(1,2)</point>` is the point (1,2), with the error after it, `<case condition="$missing">` is never true, `<award credit="$missing">` gives no credit.
    - What may name something as the document runs is unchanged, a blank with a warning or an info: an index past the end of a list or repeat, an index from a value, a property of a `<group>`, of an iteration or of a repeat's value, a step after a property's value or an index, and an index into a group of one holding a reference.

- 64954c6: A reference resolves where it is written, among what is written. Content made by
  a `copy` or `extend` is found only through the name of the copy (`$S2.h`), never
  by a name on its own, even from a child written inside the copy tag. A child
  added inside `<section copy="$S" name="S2">` now resolves `$h` as it would next
  to the copy, instead of finding the copied `h`. An attribute on a `copy`,
  `extend` or `<module copy>` now resolves like any other attribute: it sees the
  children written inside the tag, so `<section copy="$S" hide="$h"><boolean
name="h">true</boolean></section>` is hidden, but still not the copied content.
  An attribute on a module's own definition also sees what is written inside the
  module, ahead of a same-named component outside it. One that names one of the
  module's own attributes, such as `<module xmin="$xmin">` with a
  `<number name="xmin">` in its `<moduleAttributes>`, refers to that attribute.
  Since that would make it depend on itself, it is now reported with an error and
  the module attribute keeps its own value. Before, `xmin="$xmin"` gave a
  "Multiple referents" warning when a same-named component was outside the
  module, and otherwise stopped the document with a circular dependency.
- c5cad00: A reference is now fixed, or has `fixLocation`, the same way whatever its form (`$P`, `$m.value`, `$P.x`, `$l[1]` or `extend`): when it says so itself, or otherwise when its source is or where it sits is, including a `<group>`. A `fixed="false"` on its source or on where it sits no longer unfixes it; `fixed="false"` on the reference itself still does. An unlinked copy (`copy`) behaves as if its source's DoenetML were pasted there: it takes the `fixed` and `fixLocation` written on its source, or on what its source references, as its own, so one given by a reference (`fixed="$b"`) keeps following it, and is otherwise fixed only by where it sits. A copy of a list entry takes them as written on the list or, for a list of points or vectors, on the entry's source, and a copy of a prop such as `$P.x` takes neither. Other attributes a reference takes from its source, such as `hide="$h"`, likewise carry to a copy of the reference. A copy of an `extend` of a `<repeat>` now repeats its template, where before it was empty, and a copy of an `extend` of a `<repeatForSequence>` whose template has a component with an attribute no longer reports a circular dependency.
- f658982: A copy of a component named in a case of a `<conditionalContent>` (`<p copy="$cc.p"/>`, `<mathInput copyWithState="$cc.p.a"/>`, or a name inside a `<group>` in the case) is now made again, after a reload or when the copy is itself in a case that is shown again, from the case it was made from, with what the reader entered in it, though another case, or none, is active then. Before, it was made from the case active then, so a reader who changed the case before reloading, or before the copy was shown again, saw a different paragraph, without their entries. This holds for `copy` and `copyWithState`, and through nested `<conditionalContent>`s.

    `<conditionalContent copy="$cc"/>` (or `copyWithState`) now shows, after a reload, the case its own condition selects, with what the reader entered in each case. Before, once its condition had selected another case than the one it was made with, a reload left it empty.

    A value saved from one component is no longer restored to a component of another type that has the same id. A `copy` or `copyWithState` of a `<collect>` is made again on a reload from what the collect holds then, so a `<textInput>` it now makes could receive what the reader typed into the `<mathInput>` it made before, and the document failed to load. Now the `<textInput>` starts empty and the document loads. This check applies only to state saved from now on.

- 37a407d: The `modifyIndirectly` attribute has been removed. It was already left out of the schema, so the editor never suggested it, but a component still honored it. A component that has it now ignores it and warns: `Attribute modifyIndirectly on <mathInput> is deprecated and ignored. To keep the components that use this value from changing it, add fixed to them. To keep users from changing an input, use disabled.` The `modifyIndirectly` property is gone too, so a reference such as `$P.modifyIndirectly` now behaves like a reference to any property a component does not have.

    `modifyIndirectly="false"` refused the changes that reached a component through the components that use its value, such as dragging a point that reads a `<mathInput>`, while still letting a user type into the input. `fixed` on the components that use the value refuses the same changes. For example, replace

    ```xml
    <mathInput name="x" modifyIndirectly="false" />
    <point>($x, 1)</point>
    ```

    with

    ```xml
    <mathInput name="x" />
    <point fixed>($x, 1)</point>
    ```

    Typing into the input still moves the point, and dragging the point is still refused. When many components use the value, read it through one fixed component instead: `<math name="xFixed" fixed>$x</math>`. This is a breaking change: a document that still sets `modifyIndirectly="false"` now lets those changes through.

    Closes #2336.

- b546e85: Remove the undocumented `<panel>` component. Its responsive column layout was disabled in early 2020 and its renderer was replaced later that year. Since then it has shown its children inline, with no border or columns, despite its `columns` attribute. It was already left out of the schema and documentation. A document that uses `<panel>` now gets the error for an unknown component type; use `<div>` to group content, or `<sideBySide>` to place it in columns.
- 753c2de: Children written inside a `copy=` of a `<repeat>` or `<repeatForSequence>`, such as `<repeatForSequence copy="$r"><text>x</text></repeatForSequence>`, no longer stop the document from loading. They are added to each iteration after the copied template, as children written inside a `copy=` of a `<group>` or `<p>` are added to the copy.

    Closes #2176.

- 261f323: A random component added to the template of an unlinked copy of a `<repeat>` or `<repeatForSequence>`, as in `<repeat copy="$r"><selectFromSequence/></repeat>`, now gets a value of its own in each iteration, which is the same for a given variant and is kept when the page is loaded again, as one added to a `<p copy>` or `<group copy>` does. Before, it drew from the same seed as the source's iteration, so it could repeat a random value of the source: with `<repeat name="r" for="1 2"><selectFromSequence/></repeat>`, the value copied into that iteration.

    For a page with such a copy, the same variant index now gives the added components different values than before.

    Closes #2353.

- 7dc1d72: An unlinked copy of a `<repeat>` whose template holds a nested `<repeat for>`, as in `<repeat copy="$r"/>` for `<repeat name="r" for="1 2"><repeat for="a b"><selectFromSequence/></repeat></repeat>`, now keeps the random values in the nested repeat. So does an unlinked copy of a `<repeatForSequence>` whose template holds a nested `<repeat for>`, and a `<group copy>` of a group holding such a repeat. Before, in each iteration of the copy, the nested repeat's values were shifted by one iteration: its second iteration showed the value of the source's first, and its first iteration showed a new value.

    For a page with such a copy, the same variant index now gives the copy's nested random components different values than before: the source's values.

    Closes #2358.

- cc48978: A `<repeat>`'s `for` holds items of one type, decided when the document loads.

    - **What an item is** follows `<shuffle>`: a list, or a `<repeat>`, `<select>` or `<sort>` whose iterations or picks each hold one component, gives one item per entry; a `<group>` holding one component stands for it; and anything holding several components is **one item**. `for="$g"` of a `<group>` of several now goes once, where it went once per child, and a repeat over another repeat whose template holds several goes once per iteration, so `$d.P` names the `P` of that iteration (`<repeat for="$data" valueName="d">$d.P is labelled $d.L.</repeat>`). Before, it went over the components one by one and `$d.P` was blank.
    - **Items of more than one type are an error at load** (`doenet-e0081`), shown in place of the iterations: a `<math>` and a `<text>`, a `<point>` and a `<line>`, a `<math>` and a group of several. A type is as for `<sort>` and `<shuffle>`: a value's type (integer, number and math are one type), an object's tag, or content. An input counts as what it holds. Before, `for` took any mix.
    - **`type` types the text written in `for`** (math if not written), **and, when written, every item**: `for="2 $t"`, with `t` a `<text>`, is an error unless it says `type="text"`, and `<repeat type="text" for="$n">` of a `<number>` is an error.
    - **The `valueName` is typed** by the items: a tag made from it is checked at load like any other reference, so `<point extend="$v"/>` over texts is `doenet-e0065` at load, and `<sort>$v <text>hi</text></sort>` over maths is `doenet-e0076`.
    - **A name after the `valueName` when the items hold several components** names what every item declares by that name, with one tag. If an item lacks it, it names nothing in every iteration, with `doenet-w0183` at load; two tags are `doenet-w0184`, an error in place of the reference.
    - **A `<group>` that extends another and adds children** (`<group name="h" extend="$g"><text name="R">c</text></group>`) is read at load as holding both, in `for` and in a `<sort>` or `<shuffle>`: `$d` of it shows all of them and `$d.R` names `R`, and a `<sort>` of it, when it holds several, is `doenet-e0077` as for any group of several. Before, it was read as the group it extends.

- 8e05570: Some `<repeatForSequence>` components whose `exclude` refers to another component, such as a `<mathInput>`, no longer stop the document from loading with an error about an infinite loop.

    A letters `<repeatForSequence>` whose `from` changes between lowercase and uppercase now updates its values when they are read from outside it, such as `$r[1].v`.

- 682ff8f: The `indexName` of a `<repeat>` or `<repeatForSequence>`, and the `valueName` of a `<repeatForSequence>`, no longer make a component in every iteration, nor a `<setup>` to hold it, when every use of the name in the template reads its value, such as `$i` in `<number>$i^2</number>`, in `$l[$i]`, in an attribute or in the text of a paragraph. The repeat holds those values or indices once, and each iteration reads its own; such a name the template never uses costs nothing. Documents with many repeat iterations, such as dot plots, create fewer components, and the ones with the most iterations load faster. What the iterations show and compute is unchanged, including as `from`, `step` or the length change, in an iteration a shorter repeat withholds and shows again, and in an answer submitted in an iteration. The `valueName` of a `<repeat>`, a name used another way, such as `<integer extend="$i"/>`, and a name reached from outside the repeat, such as `$r[2].i`, are still a component of each iteration, as before.
- 51ea33e: A `<shuffle>` now keeps the random values of its items when a saved page is loaded again and in a copy of a component holding the shuffle, such as `<section copy>`. Before, a `<repeat>` or `<repeatForSequence>` inside an item, as in `<shuffle><p><repeat for="1 2"><selectFromSequence/></repeat></p><p>x</p></shuffle>`, chose new values when a saved page was loaded again, and a shuffle with more than one item holding random values, as in `<shuffle><p><selectFromSequence/></p><p><selectFromSequence/></p></shuffle>`, gave its items each other's values, moved by the shuffle's order. A `<shuffle>` inside an item of another `<shuffle>` now also keeps its order when the page is loaded again. A `<shuffle>` of values with random entries, as in `<shuffle><number><selectFromSequence from="1" to="3"/></number> <number>9</number></shuffle>`, now also keeps those values when a saved page is loaded again. An unlinked copy of a shuffle, as in `<shuffle copy="$sh"/>`, now gives its items the values of the shuffle's items. The shuffle's order was kept in each case.

    The variant a page generates now records the random values of a shuffle's items as the items are written rather than as they are shown, so a variant saved before this change can still give a shuffle's items new values, or each other's, when loaded again.

- b27371d: A `<repeat>` whose template is one `<math>`, `<number>` or `<point>` now keeps its values in one component in two more cases: when it repeats over a property whose value is a list, such as `for="$it.allIteratesWithInitial"` of a `<functionIterates>`, and when its template reads one coordinate of the value, such as `<point>($i, $x[1])</point>`. A simulation that plots its iterates with such repeats creates far fewer components and loads faster. A value written to such a coordinate lands on that coordinate of the list's entry, as before. A coordinate past the value's dimensions now reads as a blank, as `$m[2]` of a single `<math>` does, instead of being left out, and a value written to it extends the entry, as a write to `$l[2][2]` does. A template that is one value alone, such as `<math>$x</math>` or `<math>$x[1]</math>`, again shows it with the display settings (`displayDigits`, `displayDecimals`, …) of the list it reads, or of the entry it reads when that entry sets its own, as does a reference to the repeat.
- 4b7edc3: A `<repeat>` or `<repeatForSequence>` whose template is, or holds, an `<abs>`, a `<round>` or a function evaluated with `<evaluate>` or `$$f(…)`, such as a Riemann sum's terms `<math>$$p($$ldeltat($i-1+$side))*$deltat</math>` or the points of a function's graph `<point>($v, $$f($v))</point>`, now keeps its values or points in one component, shown and drawn as before, instead of making a copy of its template for each one. This applies when the function is one reference to a function outside the repeat, and what a `<round>` rounds to is written as an integer; otherwise the repeat works as before. A value written to an `<abs>` or a `<round>` goes where it went before, and a function's value is still not written to.
- cfe9682: Cells core: a `<repeat for>` over a `<collect>` of circles, polygons or any other kind whose copy takes its referent's list has one item per component gathered, each with its own points or vertices, where it was refused at load. A copy of the item takes them too, and a write to it reaches its source.
- 9b49697: `<repeat for="$g">` over a `<group>` now gives each iteration the right value when the group mixes written components with references to a list, as in `<group name="g"><math>7</math>$l</group>`, or holds a list, sequence, repeat or group written inside it. The repeat already had the right number of iterations, but the values were out of order or blank. It now shows the items in the order `$g` displays them, and keeps them in step as the group's contents change.

    The same fix covers a `<repeat>` over a `<group>` or `<sort>` whose items contain references, as in `<group name="g"><math>$a</math><math>$b</math></group>`, which showed only the first value and warned that it found no referent. Indexing into a group whose contents are a reference to a group that mixes components with references, or whose items contain references, such as `$h[2]` for `<group name="h">$g</group>`, now also finds the right item.

    Closes #2073.

- 1323ff6: A `<repeat>` or `<repeatForSequence>` whose template is one `<point>`, such as the points of a dot plot, now keeps its points in one component, drawn and dragged point by point as before, instead of making a copy of its template for each point. Documents with such repeats create far fewer components and load faster: a dot plot of 50 points is about a tenth of the components it was. This applies when the point's coordinates read the repeat's value or index, an entry of a list at the index (`$l[$i]`), the value of a `<repeat for="$l">` over one list, or values outside the repeat, and its attributes and constraints are the same for every point; otherwise the repeat works as before. A point dragged writes each coordinate where it wrote before. A trigger, a legend's label, a `<ref>`, a `<callAction>` or a PreFigure annotation that names one point (`$Ps[2].P`) finds it as before, and one that names an iteration (`$Ps[2]`) or the whole repeat (`$Ps`), which used to find nothing, now finds that point or each point, as for a `<pointList>`.
- 1220077: A `<repeat>` or `<repeatForSequence>` whose template is one `<math>` or `<number>`, such as `<repeatForSequence from="1" to="$n" valueName="i"><number>$i^2</number></repeatForSequence>`, now keeps its values in one component, shown as before, instead of making a copy of its template for each value. Such documents create fewer components. This applies when what the template reads is the repeat's value or index, an entry of a list at the index (`$l[$i]`), the value of a `<repeat for="$l">` over one list, or a value outside the repeat; otherwise the repeat works as before. A value written to one of its values, as through `<mathInput bindValueTo="$r[2]"/>`, goes where it went before: to what the template reads, or to that value's own copy of the template's text. One thing differs: `<collect componentType="math">` no longer finds, in such a repeat of `<number>`s, the `<math>` that a `<number>` like `<number>$v+1</number>` makes around its content, so it collects nothing there; `componentType="number"` collects the values as before.
- bb2ce8d: A `<repeatForSequence>` with `fixed="false"`, its own or an ancestor's, again lets a reader change each iteration's `valueName` and `indexName`. For example, dragging a point at `($v, $$f($v))` moves it along the function's graph, as in earlier versions. A value dragged to an iteration's value is kept while the repeat's `from`, `step`, `type` and `exclude` stay the same, as for a `<sequence fixed="false">`. A value dragged to an iteration's index is kept from then on. Both are saved, and both are kept while the iteration is hidden because the repeat has fewer iterations, and shown again with it. The same goes for the `indexName` of a `<repeat>`.

    With `fixed="false"`, a coordinate that reads the value together with another value that can change, such as the first coordinate of `($v + $a, 1)` with a `<number name="a">`, no longer passes a drag to `$a`: both could take it, so neither does, as for an entry of a `<sequence fixed="false">`. The same goes for a value typed into a `<mathInput>` bound to a `<math>$v + $a</math>`.

- 78921ed: When components that make other components, such as a copy, a `<collect>` or a `<conditionalContent>`, keep remaking their content because of a cycle Doenet does not otherwise detect, the document no longer stops loading with "Seem to have an infinite loop while calculating replacement changes". The components involved are reported as a circular dependency at their positions and stop being updated, and the rest of the document loads and keeps responding. If none can be singled out, the error still stops loading (or, once the document has loaded, the change that set off the loop), but it now names the components involved and their lines.

    Closes #2418.

- e0007bd: Large documents load a little faster. Registering the names of content that copies, repeats and conditional content create during a load now takes time in proportion to that content, not to the whole document. What documents compute and display is unchanged.
- 6814328: Keep a dragged object tracking the pointer on documents where moving it changes much of the page.

    While a drag is in progress, every graph on screen redraws with each step: the dragged object, and everything on a visible graph that the move changed, such as a line through a dragged point or a second graph that follows the first. Everything else the move changed, such as readouts, a table of tallied values, or graphs out of view, follows once the drag pauses or ends. Previously each intermediate position redrew everything the move touched before the dragged object itself could appear, so on a document whose components depend on one another the object trailed the pointer by a noticeable fraction of a second.

    Positions on a visible graph are computed on every step, not estimated, so constraints and snapping still apply as you drag. What waits is the redrawing of what is off the visible graphs, and the recomputation that redrawing drives. Everything on screen is complete on release, and what is out of view follows moments later, so nothing is left stale.

    This applies to every dragged object in a graph, to sliders, and to dragging the points of a number line (`<subsetOfRealsInput>`). Typing is deliberately left alone: what an input shows, and the feedback beside it, still keep up with every keystroke.

- 0c6ba64: The labels of inputs, answers, buttons, and sliders now show the markup inside them, such as `<em>`, `<c>`, `<delete>`, and `<insert>`, instead of only their text. A `<label>` on its own in the text shows its markup, too, and printed copies keep the markup in the labels of inputs and answers. Labels drawn in a graph still show only their text and math.
- bdc1dd5: Load large documents faster by no longer recomputing every component's name each time a composite expands.

    Each time a composite such as `<repeat>` or a copied `<module>` expanded, the document recomputed the name of every component and sent the whole list from the Rust core to JavaScript. Loading a document triggers many expansions, so this cost grew with the square of the document's size. On a page with four 50-point dot plots, it took about 5.8 s of the load time. Now only the names that change are sent, and when components are added, only the new components' names are found. On that page, the time spent on names fell to under 0.1 s.

    Closes #2023.

- 585511e: `<sequence>`, `<selectFromSequence>`, `<selectRandomNumbers>`, `<sampleRandomNumbers>`, `<selectPrimeNumbers>`, `<samplePrimeNumbers>` and `<sampleMultivariateRandomNumber>` now keep their values in one component, drawn as before, instead of making one `<number>`, `<math>` or `<text>` component per value, and a reference to all of them, such as `$s`, is one component as well. Documents built on random values and sequences, such as dot plots, create fewer components and use a little less memory. The values read as before wherever they are used: as children, through an index such as `$s[2]` or `$l[$n]`, in an attribute such as `displayDigits="$n"`, as their number changes, and in a `<repeat>`, a `<shuffle>` or an index into a `<group>` that holds a reference to them. A variant draws the same values as before. With `fixed="false"`, a value written to an entry, such as by dragging a point at `$ns[2]`, is kept for that entry and saved, until a sampler draws again or a `<sequence>` computes its values from another `from`, `step` or `exclude`; it is kept when a `<sequence>` only grows, and dropped from an entry it shortens past. `<selectPrimeNumbers>` and `<samplePrimeNumbers>` now take the display settings (`displayDigits`, `displayDecimals`, `displaySmallAsZero`, `padZeros`, `avoidScientificNotation`), as the other components do. Four uses differ. A `<numberList>` or `<mathList>` holding a reference to all of the values, such as `<numberList>$s</numberList>`, shows them with the display settings of the component, as a `<p>` does, where it used to show them with its own defaults. A selection that cannot be made shows its error after the select rather than in its place. A `<text extend="$s">` of a one-value `<selectFromSequence>` is a text holding the selection, which is not itself fixed; a write through it is still refused unless the selection has `fixed="false"`. An input bound past the last value of a `<sequence>`, such as `bindValueTo="$s[2]"` of a one-value sequence, shows nothing, as one bound past the end of a `<numberList>` does.
- 9ad0771: **Breaking:** a reader's saved state is keyed by where a component sits in the document, and state saved by 0.7 is not read.

    Saved state was keyed by each component's index in the build. An index is a position in the build, so it moved whenever anything ahead of it changed — and a reader's values then came back on the wrong components, silently. Adding a paragraph above a graph was enough: a point dragged to (3, −5) reloaded at (−5, 1).

    Every component a reader can put work into now carries an identifier derived from the document instead:

    | what                                                                | key                                                                                         |
    | ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
    | a named component                                                   | `~P`, hung off the nearest _named_ ancestor, so unnamed wrappers between them do not matter |
    | an unnamed component                                                | its position under its parent                                                               |
    | a component built from an attribute                                 | `@x`, `@y` — **by attribute name**                                                          |
    | a composite's replacement                                           | its composite's key, plus which replacement it is                                           |
    | a component Doenet inserts to adapt another to where it was written | the adapted component's key, plus which adapter it is                                       |

    Keying attributes by name is what closes the last of #1944: `x` and `y` can no longer be handed each other's identifiers, whatever order they are visited in. Hanging a named component off its nearest named ancestor is what lets an author edit elsewhere in a document without discarding the work readers have already done in it.

    That last row is worth spelling out, because it is the one a reader can see. A component written where its own type does not fit is shown through one Doenet inserts to adapt it: a `<boolean>` put in a `<graph>` is drawn as a piece of text, and a piece of text in a graph is something the reader can drag. Where they drag it to is their work, and it is saved. Doenet builds that stand-in while the document runs rather than while reading it, so until now it fell back to a build index — and a paragraph added above the graph put the label back where it started. It is now keyed by the component it stands in for.

    Two consequences worth stating plainly:

    - **Reader state saved by 0.7 is not read by 0.8.** The keys no longer denote the same components, and 0.7's keys were not assigned reliably enough to translate. A reader with an attempt in progress at the upgrade sees that document open fresh. Credit already recorded is unaffected — score is reported separately from state.
    - An author _renaming_ a component still discards the state saved under the old name, as does any other edit to the document text, because saved state is already gated on a hash of that text.

    One piece of dead code went with it. When an update named a component that was not in the tree, `EssentialValueWriter` filed the write against that component's index, to be replayed when it appeared. Nothing replayed it — the map it went into is drained by the new identifier, and the two only ever coincided while that identifier was the index. Nor was there anything to replay onto: every index in such a batch is read off a live component, so the situation the code described could not arise. It now reports a broken invariant on the console and moves on, so that if it ever is reached we hear about it instead of writing to a key nothing reads.

    Refs #1944, #1947.

- 9ad0771: Saved reader state now says which format it is in, and state a viewer cannot read is discarded with a notice rather than misapplied.

    The payload a host stores carried no version. Hosts are told to keep it opaque and hand it back unread, so state written by an older version of Doenet arrived looking exactly like current state — and 0.8 changed how that state is keyed, which meant a reader's values would have been applied to components they no longer denote. Silently, and with no way to tell the two apart.

    `data_format_version` now travels _inside_ the payload, alongside `cid`, where it survives that round trip; a field beside it would not. On load, a payload whose version this viewer does not recognise is discarded and the document starts fresh, with a notice beside it saying the work was saved by an earlier version. Credit already recorded is unaffected, since score is reported separately from the state.

    A page can hold more than one answerer for the same request — under the standalone coordinator an in-page warehouse answers while a persistence host answers out of durable storage — and an answer in a format this viewer cannot read restores nothing, so it does not shut out an answerer that still has readable work. The reader is told either way, and a later answerer that does restore clears the notice.

    The same field already guarded locally cached state in IndexedDB and is unchanged there. It is bumped to `0.8.0`, which also clears that cache.

    For hosts: nothing to change. The payload stays opaque and is still stored and returned as-is.

- 9ad0771: A reader's saved state is the work they did, not a copy of the document around it.

    Every essential value an ordinary definition computed was recorded alongside the reader's own writes, and the reader's first interaction anywhere flushed that whole document-wide record into the saved state. So working one exercise on a page persisted state for every other exercise: the function's expression over again, entries whose value was `null`, and the placeholder from each `<choice><math>?</math></choice>` — none of it the reader's, and all of it recomputed identically on a fresh load of the same document under the same variant.

    Measured on one _Active Calculus_ exercise, after a single drag of a constrained point: **1322 bytes across 21 entries becomes 160 bytes across 2** — the two being the point's position, which is the only thing in there the reader chose. With five independent exercises on a page and only the first worked, the saved state is now the same size as it is for one exercise; before, it grew with every exercise present.

    The values are still recorded internally, because a partial write to an array merges into whatever entry is already there and the definition path is what puts that base in place. What changed is what leaves the worker.

    One thing a definition computes is still saved: the draws of `<sampleRandomNumbers>`, `<samplePrimeNumbers>` and `<sampleMultivariateRandomNumber>`. Their `variantDeterminesSeed` is false by default, so they sample from a generator seeded by the clock and no rebuild reproduces them — the saved state is the only place those numbers exist. Dropping them would have changed the numbers under a reader who reloaded, turning the question they were part-way through answering into a different one. `<selectRandomNumbers>`, which draws from the variant's own generator, still costs nothing.

    Also fixed, in the same code: when a composite deleted one of its replacements during the same update that wrote to it — `<sort>` does this on every reorder — merging the update's changes threw on the missing component. Because the throw was caught upstream, it silently took the rest of the update with it: the writes not yet merged, and the save that update would have scheduled. Typing into a `<sort>` reorders it, and the reorder corrects the input to whatever now sits in the position it is bound to — a correction on the far side of the throw, so the reader reloaded to find the box showing a value they were no longer looking at.

    Closes #1940.

- 9ad0771: Saved reader state is keyed by an identifier a rebuild reproduces, so a reload no longer restores values into the wrong components.

    Saved state is keyed by each component's `stateId`, which for most components was simply its position in the build. Two things made that position move between builds of the same document:

    - An element's attributes were walked in the iteration order of a Rust `HashMap`. That order is arbitrary and depended on what the page's worker had already done, so two builds of the same document could walk the same attributes in different orders. The indices minted along that walk went to the components built from the attributes, so `<point x="0" y="1" />` could hand `x` and `y` different identifiers on different builds, and a point the reader had dragged came back with its coordinates swapped — silently, with no error. Attributes are now walked in the order they were written.
    - `<sort>`, `<shuffle>` and `<collect>` were the only composites that did not give their replacements an identifier of their own, so those also fell back to a build position. They now mint one the way every other composite already does.

    Any element with two or more attributes that become components could have its saved values swapped this way. The values could simply appear in the wrong place, as with the point, but a value could also land on a component of a different type, and then the activity failed to load with an error: a dragged `<rectangle filled vertices="...">` in a `<repeat>` could have a vertex coordinate restored onto the list that holds that vertex's coordinates.

    Reader state already saved under the old identifiers is not migrated, and is not reinterpreted either: state saved by 0.7 carries no 0.8 format version, so it is discarded when it is loaded rather than restored onto the wrong components. When the host hands it back, the reader is told so beside the document; a copy cached in the browser is dropped without a notice.

    Closes #1944.

- a8327c7: `<searchSorted>` can search a list that is not sorted.

    `<searchSorted>` answers where a value belongs in a list that is already in
    ascending order, and declines a list that is not. An author whose list is
    unsorted had to sort it first and hand the result over:

    ```doenet
    <sort name="sorted">$values</sort>
    <searchSorted target="$targets">$sorted</searchSorted>
    ```

    Writing `allowUnsorted` on the operator says the same thing in one step:

    ```doenet
    <searchSorted allowUnsorted target="$targets">$values</searchSorted>
    ```

    The answers are the same either way, and `side` still chooses which end of a
    run of equal values is reported. The values themselves stay in the order they
    were written: `allowUnsorted` says where the target belongs, not what the list
    looks like. Without the attribute nothing changes.

    In a document where the values move — points a reader drags, numbers they
    type — the shorter form is also much quicker, because the separate `<sort>`
    produced a component for every value and everything reading it had to follow
    them.

    One difference worth knowing: where the values are compared as numbers, one
    that is not a number at all takes no part in the ordering. Without `allowUnsorted` it
    keeps its place in the list and the answer counts around it; with `allowUnsorted` it is
    left out, since a value with no place in the order has no place to keep.

- 5a23734: A section's `weight` property reports the weight the section actually carries, and a `weight` that is ignored is warned about.

    A section, paragraph, list or other container counts as one part of the score around it, weighed by its `weight`, only when it aggregates its scores (`aggregateScores`, on by default for `<problem>` and the other problem-flavored sections, and for the steps of a `<cascade>`). One that does not is looked through: its answers count individually, so a `weight` written on it has no effect. That used to happen silently, and `$section.weight` still reported the authored value. Now such a `weight` gives a warning (`doenet-w0254`) suggesting `aggregateScores`. When `aggregateScores` is set by a value that can change (an input, for example), it is an info instead, and it goes away whenever the section comes to aggregate.

    The `weight` property now reads the weight carried: the authored `weight` (default 1) when the section aggregates and has something to weigh, and 0 when it does not aggregate, or holds no answers, or only answers with `weight="0"`. It follows the document as it changes, such as answers appearing in a `<conditionalContent>`. Scores are unchanged: they already weighed sections this way.

    **Breaking, though rare:** an answer whose `weight` refers to the weight of a section containing it, such as `<answer weight="$prob.weight">` inside `prob`, is now a circular reference, since that section's weight depends on its answers' weights.

- e763ea9: Sections are numbered among themselves, and titled blocks share a counter of their own within their section (PROPERTIES-2.2, as PreTeXt does).

    Every numbered sectional component used to share one counter, so an `<aside>`, a `<section>`, an `<aside>` and a `<section>` were Aside 1, Section 2, Aside 3 and Section 4. Now:

    - **Sections** — `<section>`, `<subsection>`, `<subsubsection>`, `<paragraphs>` and `<problems>`/`<exercises>` — are numbered among themselves: the example above gives Section 1 and Section 2.
    - **Titled blocks** — `<aside>`, `<definition>`, `<example>`, `<note>`, `<theorem>`, `<objectives>`, `<problem>`, `<exercise>`, `<question>`, `<activity>` — share a second counter within their section: Aside 1 and Aside 2. A block with `includeParentNumber` is numbered among the blocks of its section (Example 2.1, Example 2.2, whatever subsections are between them).

    `sectionNumber`, `ownNumber`, the default titles and the link text of a `<ref>` follow. Numbering through a `<div>`, `<cascade>` or `<page>`, a list's numbering of its items (a `<problem>` in a `<problems>`, a `<part>`), and the unnumbered `<proof>` are unchanged. An `initializeCounters` entry from the hosting page starts the counter of the type it names: `section` the sections', and `problem` (or any block type) the blocks'.

    This is a breaking change for content that numbered sections and blocks together, for example an activity with a `<section>` or an `<aside>` before its first `<problem>`: the numbers shown change.

    Closes #1490.

- cfe9682: Cells core: a `<selectFromSequence>` of several picks with `fixed="false"` (or `fixed` read from elsewhere) loads when its first pick is read: each pick reads the one draw, where the first pick's had read the value written over it and loaded as a cycle. A write to one pick leaves the others as drawn.
- 3788d9c: A `<select>`, `<selectFromSequence>` or `<selectPrimeNumbers>` that selects nothing, because its `numToSelect` is a literal `0` or a negative literal, now adds a single variant instead of switching off unique variants for the whole document. Before, a negative `numToSelect` always did so, and `0` did so when the range was empty (such as `from="5" to="1"`), when the options or range could not be counted (such as an option with `selectWeight`, or a `from` that references another value), when the options used `selectForVariants`, or when `withReplacement` referenced another value. The document then fell back to 100 random variants, so another `<select>` in it no longer went through its options in turn. Such a document can now have a different number of variants, and a given variant index can show different selections than before. A `<select>` whose options use `selectForVariants` still shows its error.
- 4dc1bc9: A `<select>`, `<selectFromSequence>` or `<selectPrimeNumbers>` with `numToSelect="0"` written as a literal value no longer stops the document from loading with "Maximum call stack size exceeded". It now selects nothing, as it already did when `numToSelect` referenced a value of 0, and it adds no variants of its own to the document. A `<select numToSelect="0">` whose options have different numbers of variants already loaded, but it switched off unique variants for the whole document. It no longer does, so such a document can now have a different number of variants, and a given variant index can show different selections than before.
- 6c32285: `<selectRandomNumbers>` freezes `exclude` with the rest of its distribution.

    A selection is drawn once and stays put, and every parameter describing the distribution it was drawn from is held fixed alongside it so that the reported `mean`, `variance` and `standardDeviation` keep describing that distribution. `exclude` was the one parameter still following its reference.

    Because the moments are computed on demand, this showed whenever an `exclude` reference changed before anything had read them: the numbers on the page came from the original exclusion set while the moments described the new one. With `from="1" to="5" exclude="$e"` and `$e` moving from 3 to 5, the numbers on the page contained a 5 that the reported distribution excludes, and omitted a 3 that it includes. Where the change also altered how many values survived, the reported mean belonged to no set of values at all, because the count it divides by was frozen while the exclusions it sums over were not.

    `<sampleRandomNumbers>` is unaffected: it freezes nothing, and its moments and values both follow the reference, which is what that component is for.

- 43061ac: Say that `<selectRandomNumbers>` has no `resample` action instead of throwing when one is asked for.

    `<selectRandomNumbers>` draws its numbers once, so that the same document under the same variant shows the same numbers; resampling is what `<sampleRandomNumbers>` is for. It nonetheless inherited a `resample` action, and `<callAction actionName="resample">` aimed at one threw a `TypeError` into the console — the author saw a button that did nothing and no explanation. The throw also abandoned whatever else that button was still going to do: the rest of a `<triggerSet>`, and anything chained with `triggerWith`, never ran.

    `<callAction>` now reports that the action is unavailable, naming the reference as the author wrote it, and the actions sharing its trigger run as usual.

- 6f7795d: Fewer false errors from the check that a random selection's parameters can't be changed by a reader (`doenet-e0070`, CHOICES-2.1), and no extra warning on a selection in error.

    - **A property is read by what decides it**, not as the whole component. A section's `sectionNumber` is decided by where the section is, so `$sec.sectionNumber` of a `<section>` holding an input is no longer an error; it is one when an input decides its `includeParentNumber`, or how many sections come before it (a `<conditionalContent>` or repeat holding a section, before it among the sections it is numbered with, or before a parent whose number it includes). A graph's properties are decided by its attributes, and its axes (`xMin`, `xMax`, `yMin`, `yMax`, `xScale`, `yScale`, and `aspectRatio` with `identicalAxisScales`) by a reader who pans or zooms, so `$g.xMax` is an error unless the graph, and every graph linked to it by an extend, has `fixAxes` (or is `fixed`); `$g.aspectRatio` of a graph with a draggable point in it is fine. Any other property still reads the whole component: `$sec.creditAchieved` of a section holding an answer stays an error.
    - **A reference to a property of a selection in error** (`$s.value`, `<number extend="$s.value"/>`), or of any other component in error, no longer also warns `doenet-w0104`: the error is reported once, where it is (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5).

- 9d5c7f1: A set answer compares as a set: a single value no longer matches a set of one, and under `symbolicEquality` a set's repeated elements count.

    - **Breaking: a single value never matches a set,** even a set of one element, in an award, a `<when>` or an `=`: `HT` gets no credit for an award `{HT}`, and `{HT}` none for an award `HT`, so `<award credit="0">HT</award>` next to `<award>{HT}</award>` now catches a response without braces. With `matchPartial`, `x` gets no partial credit against `{x, y}` (it got 1/2). Parentheses, square brackets and angle brackets around one value still just group it, so `(x)`, `[x]` and `⟨x⟩` match `x` and not `{x}`. The same holds for the elements `elementof` and `subset` compare: `x elementof {{x}, y}` is now false.
    - **Breaking: under `symbolicEquality`, each element of a set counts as often as it is written,** in the award and in the response: `{HT, TH, TH}` doesn't match `{HT, TH}`. Order still doesn't matter. Without `symbolicEquality`, repeated elements still don't count, as in mathematics.

    Closes #2792.

- 9f64e3e: Documents that reference a property of a component, such as `<math extend="$P.x" displayDigits="2"/>` or `$mi` inside a `<textList>`, use less memory. Such a reference, or one to an entry of a list, used to make a small component for each display setting and other attribute (such as `hide`) it takes from its source; it now reads them from the source directly. What documents compute and display is unchanged.
- 848d4f3: A copy no longer saves its own duplicate of the state belonging to what it copies.

    `<mathInput extend="$mi" />`, and every replacement a composite makes of something it copies, _shadows_ the component it came from. A write into a shadow ends up recorded against its source either way — redirected there outright for a variable the copy shadows, and otherwise recorded on the copy and then walked up to the source — and from there mirrored back down onto every shadow. Both ended up in the saved state, so a copy carried an entry of its own repeating what had already been recorded under the component it copies: a copy of an input the reader types into, of an `<answer>` they submit through, of a `<number>` or `<text>` an `<updateValue>` rewrites, or of a point, vector, line or other graph object they drag that was written without coordinate attributes.

    The copy keeps whatever state really is its own. A few things a copy holds are never mirrored from what it copies — a revealed `<hint>` stays revealed only on the copy the reader opened, and a `<choice>` inside a `<shuffle>` records that it was submitted on the shuffled copy rather than on the choice as written — and those are saved as before. So is everything an unlinked `copy` holds, which is tied to its source in neither direction.

    Not every copy duplicated something, and most documents' payloads do not change at all. A point written as `<point x="1" y="2" />` and dragged records the drag against the `x` and `y` it was written with rather than against the point itself, so a copy of it never had an entry to drop; the same document saves the same bytes as before.

    Nothing a reader can see changes here — the copy is restored from its source's entry, as it already was — but the payload a host stores is smaller where a reader types into, submits through, or drags a copy that duplicated something — the cases named above, not every copy.

    It also removes a defect that has been in the way of `<sort>` and the composites after it. The duplicate entries are restored independently, and nothing makes the order they land in agree with the order a composite hands its replacements out. A composite that rebuilds its replacements on every change hides that, because deleting a replacement drops its entry too; one that _keeps_ them keeps the stale duplicate, and it is applied over the value restored to the source. A reader's answer comes back on a different element of a sorted list from the one they typed it into. That is what #1949 measured and could not fix at the keying layer, and what would have met each of #1947's composites in turn as they were converted.

    Refs #1947, #1949.

- bfea575: A `<shuffle>` made with `extend`, as in `<shuffle extend="$sh"/>`, now holds the order of the shuffle it extends in its `componentOrder` state variable, which is the order it shows. Before, it held an order drawn from a seed of its own, which no variant records, so that order also changed when a saved page was loaded again; most shuffles whose items are all values of one type, such as all `<number>`s or all `<math>`s, held an empty order instead. What the shuffle shows is unchanged.
- 8ced406: Viewer: a `<sideBySide>` that leads a list item now lays out its panels the same way it does elsewhere.

    Graphs in its panels used to keep their natural width instead of shrinking to the panel, so a left graph ran into the right one and the right one ran past the margin. And when the first panel was a `<p>`, the panels were lined up by their baselines, which put the paragraph, and the list number with it, level with the bottom of a graph beside it. The panels now shrink their content to fit and sit at the top of the row, with the list number on the paragraph's first line. A `<graph>` or `<image>` narrower than its panel also follows its `horizontalAlign` now, rather than sitting at the panel's left edge.

- c1f245c: Two attributes that do nothing as written are now warnings at the attribute (DIAGNOSTICS-2.8), not silence:

    - **A percentage `height` on an expanded `<textInput>`**, or a percentage `width` on one that writes `expanded="false"`, is `doenet-w0269` and is ignored. An expanded input grows to fit what it holds, and a one-line input's line closes around it, so the percentage is a share of nothing. A width on a `<textInput>` that doesn't write `expanded` is not warned of, as it can be expanded by its `<answer>`.
    - **`labelPosition` on a `<booleanInput asToggleButton>`** is `doenet-w0217`, as the toggle button's label is in the button (#4212).

- bd2ab37: Slider: keep the handle where it was clicked instead of flashing back to its old value.

    When the mouse went up, the slider moved its handle to core's current value. If core had not answered the click yet, that value was still the old one, so the handle jumped back and then forward again once core caught up. This was easy to see in a document where each step sets off a long recompute. The handle now moves to core's value only when core's answer arrives. A slider bound to one with a coarser step still lands on core's adjusted value when the drag ends.

- b882842: Slider: send values from the slider's current `from`, `step`, and items.

    A slider turned its handle position into a value using the `from`, `step`, and items it had when it first appeared. If those changed later, moving the slider sent a value from the old range, so the slider seemed stuck or jumped to the wrong value. It now uses the current settings.

- cfe9682: Cells core: a `<slider>` checks its range. A step written as 0 or less is an error, and the slider's step is 1; a `from` written above `to` is an error, and the slider is not made. A range or a step that a value read from elsewhere makes impossible holds the slider at `from` and refuses a move, until it is possible again.
- cfe9682: Cells core: a slider in a graph is not drawn there, and one in a paragraph is drawn in it, each with a warning at what holds it (`doenet-w0107`). The slider keeps its value.
- 7290c2f: A section's own number, and small fixes to `<lorem>`, `<variantControl>` and the parser.

    - **`ownNumber`, a section's own place as a number (PROPERTIES-1.4).** `$s.ownNumber` is `3` for section 2.3, `2` for the second top-level section, and missing for a section with no number, such as a `<proof>`. Every sectioning component has it (`<section>`, `<problem>`, `<part>`, `<example>`, …), and one numbered as a list item has its number in the list. `sectionNumber` stays the text shown (`"2.3"`), which isn't a number: section 2.10 comes after 2.9. To compare where a section is, write `$s.ownNumber > 2`. A reference to `ownNumber` is checked for cycles at load just as `sectionNumber` is.
    - **A `<lorem>` reading the number of a section loads.** `<lorem generateParagraphs="$s.sectionNumber"/>` was a false circular-dependency error (`doenet-e0005`), wherever `s` was. A `<lorem>` now keeps its text until one of its attributes changes value. Before, it made new random text whenever anything it reads was recomputed, and replacing the text caused that recomputation again.
    - **`<variantControl numVariants="abc">` is an error at the attribute.** A value that isn't a number fell back to 100 variants, silently. It is now ignored, with a new error (`doenet-e0089`) at the attribute, as an empty `numVariants=""` already is.
    - **The parser decodes numeric character references in attribute values.** `numVariants="&#x33;"` and `numVariants="&#51;"` are `3`, as `&#x33;` already was in text. This applies to every attribute. Formatting a document now writes such a reference in an attribute as the character it stands for (`n="&#x33;"` becomes `n="3"`), as it already did for a named entity (`&nbsp;`). A character past U+FFFF (`&#x1F600;`) is now one character, in text too. A `$` written as a reference in an attribute stays text before `(` or `$` too, as it already did before a letter, and also when what follows is itself written as a reference: `&#36;(x)`, `&#36;&#40;x)` and `&dollar;(x)` are the text `$(x)`, not a reference to `x` (`&dollar;(x)` and `&dollar;&lpar;x)` were one before).
    - **A reference to a `<variantControl>` says what is wrong.** A `<variantControl>` shows nothing, and nothing can be read from it. `$vc.numVariants` said "No referent found", though `vc` exists, and `<p>$vc</p>` said the `<p>` has invalid children. `$vc` where a `<variantControl>` can be written made another one, which was ignored, silently. Each now names nothing, with a new warning (`doenet-w0199`) saying that a `<variantControl>` shows nothing and nothing can be read from it, and, for `$vc.numVariants`, that `numVariants` is one of its attributes. This includes the properties every component has: `$vc.hidden` is blank too, with the same warning. A tag made from one of its properties (`<number extend="$vc.numVariants"/>`) is missing, with the same warning.

    A `<fractionInput>` made from a property of another (`<fractionInput extend="$g.value"/>`) is now pinned by tests. It is an error (`doenet-e0062`) suggesting `bindValueTo`, as a `<mathInput>` made from any math is, rather than an input with no boxes.

    Part of #2509 (PR 39). Closes items 3–7 and 9 of #2623.

- d9b8af0: Small fixes: a boolean list entry's `fixed`, a letters repeat that hung, a 3D vector drag, actions of hidden content, a label's markup, and responses of an extended award.

    - **A reference to one entry of a `<booleanList>` is fixed as the entry's source is** (`<boolean extend="$bl[1]"/>` of a `<boolean fixed>`), as for every other list. So is an entry of a `<collect>`, `<sort>` or `<shuffle>` of booleans.
    - **A `<repeatForSequence type="letters">` whose `from` stops being letters** (`from="$tIn"` with `1` typed) shows nothing, and shows its letters again when `from` is letters, where it brought the document down.
    - **A `<vector>` in three dimensions whose head is dragged in a graph** keeps its third coordinate, where it became `NaN`. A symbolic coordinate (`pi`, `a`) stays as written.
    - **An action withheld from the page**, such as an `<updateValue>` in a `<conditionalContent>` that is no longer true, no longer fires on `triggerWhenObjectsClicked`, `triggerWhenObjectsFocused` or `triggerWith`, and what it is triggered by is no longer shown as clickable. Both come back when the content is shown again.
    - **A reference to a component's label** (`$ti.label`, `$P.label`, `$ans.label`, a button's or slider's) in a `<p>` keeps the markup of the `<label>` child it comes from (`<delete>`, `<em>`, math), and so does a reference to a `<label>` (`$l`), which is now a linked copy of it, as `<label extend="$l"/>` is. No reference to a `<label>` takes its `for`: `$l`, `<label extend="$l"/>` and `<label copy="$l"/>` show the label again without becoming a second label of its input, where an extend or copy did, and a screen reader read the input's name twice. A `for` written on the extend or copy itself still applies. An unlinked `<label copy="$ti.label"/>` is now a copy of the `<label>` child, as `<label copy="$l"/>` is of `l`, so it keeps the markup, and a reference inside it (`$ti`) follows its referent where the copy kept the text it had when made. In a `<text>`, an input, or a `<graph>`, it is the label's text, as before.
    - **An `<award extend="$aw">` or `<award copy="$aw">` with `referencesAreResponses`** records the references it names as responses, with their values and types, as the same award written out does, where it recorded none, all of the potential responses, or the ones named only after an update.
    - **A warning, `doenet-w0189`, when a `<repeat>` or `<repeatForSequence>` has the same `valueName` and `indexName`**, which made `$i` find two referents.
    - **A `<video>`'s `aspectRatio` with none given is the number 16/9**, so `$v.aspectRatio` shows `1.78`, where it stopped the document from loading. The reference pages and the editor's help show that default as `1.778`, and every numeric default that is not an integer to four significant digits.

    Docs: the `<variantControl>` example names the variants to include (`a c e g i`), as `variantsToInclude` takes names, not indices.

    Closes #2526. Closes #2175. Closes #2173. Closes #2179. Closes #2115. Closes #2120. Closes #2151. Covers item 6 of #2521.

- eea3a18: A `$` written as a reference is a `$` in the value, a reference after a character reference is located where it is written, and a `<variantControl>` error gives no advice that doesn't work.

    - **A `$` written as a reference is a `$` in the value.** `<textInput prefill="&#36;(x)"/>` prefilled `$`, an invisible zero-width space, then `(x)`, and `<text>&dollar;x</text>` was `$`, the space, then `x`. The space keeps the `$` from starting a reference, and is no longer in the value: these are `$(x)` and `$x`, in an attribute and in content. A math reads it too: `<math>&dollar;x</math>` and `<mathInput prefill="&#36;x"/>` were blank and are now `$x`, a dollar amount. A zero-width space written right after a `$` is removed too.
    - **A reference in an attribute after a character reference is located where it is written.** In `<math simplify="&lt; $nothing"/>`, the warning for `$nothing` was marked 3 characters early, by how much shorter `&lt;` is than what it stands for. Every reference, and every part of its path, is now marked where it is written, after any named (`&lt;`) or numeric (`&#x33;`) reference.
    - **A tag made from a `<variantControl>` doesn't advise writing the reference.** `<text extend="$vc"/>` of a `<variantControl>` is an error (`doenet-e0065`) that ended "To show it as it is, write `$vc`". A `<variantControl>` shows nothing, so the error now says that instead.

    Part of #2509 (PR 45). Closes #2637.

- dc5704a: `<sort>` no longer rebuilds its results every time its input changes order.

    A `<sort>` over values that a reader can change — points they drag, numbers they
    type — threw away everything it had produced and built it again whenever the
    order changed, and everything reading the sorted list had to find its components
    afresh. It now moves the results it already has into their new order, which it
    can do whenever the same things are being sorted. In a document that sorts forty
    dragged values, a drag that carries one of them past its neighbor costs a
    fraction of what it did, and the more of the document reads the sorted list the
    larger that difference is.

    A value that lands most of the way across the list in a single step is the
    exception, and `<sort>` takes the old route for it: what a rearrangement saves
    is the results that stay where they are, so once most of them would move there
    is nothing left to save and rebuilding is the cheaper of the two.

    Sorting a changed set of values — one added, one removed — rebuilds as before.

- 9acf22b: Loading a document with many unique variants no longer briefly takes hundreds of megabytes of memory.

    The variants chosen are the same as before.

- bac2faf: A `<spreadsheet>` can set the width of its columns, written the same way as in a `<tabular>`: a `width` attribute on a `<column>`, whether or not the `<column>` holds cells. Each width is a percentage of the width of the spreadsheet, so a column left empty for students to type into no longer has to be drawn narrow. Percentage widths carry over when the page is converted to PreTeXt, so a printed spreadsheet keeps its proportions.
- 5844af4: Worker: state saves no longer leave timers behind. A submission's immediate save now cancels the one-second save debounce an edit just before it had armed, instead of dropping its handle and letting it fire a second, redundant save a second later. Terminating a core now clears the save debounce and the 60-second database throttle its final save arms, and arms no new ones, so a terminated core is no longer kept in memory by its own timers and a Node process that runs many cores can exit.
- 7727628: Style 0 is the page's text. This is a breaking change in what authors see:

    - **Labels on unstyled objects take style 1's text color.** A `<label>` on a point, curve, line, polygon or other graphical object with no `styleNumber` is drawn in style 1's text color (blue in the default palette, `#2963FF`, and `#92B4FF` in dark mode), not black. A label takes its object's style, written or default; a `styleNumber` written on the `<label>` wins.
    - **`styleNumber="1"` written on text now colors it** in style 1's text color.
    - **A graphical object drawn as text is in the text color around it.** Outside a graph, a `<point>`'s coordinates, a `<vector>`, a `<line>`'s equation, an `<angle>` or a `<function>`'s formula (also `$f`, `<derivative>`, `<piecewiseFunction>` and the other function operators) is shown in the text color of its container's style, as a `<text>` there would be, and its own `styleNumber` doesn't color it. So are the entries of a list of points or vectors. Before, `<p><point styleNumber="3"/></p>` was style 3's color; now it is the page's text color, with an info (`doenet-i0067`) that says to wrap it in `<text styleNumber="3">` to color it. A reference `$P` in prose to a styled point in a graph is likewise the container's text color (a `<p>`'s, or a `<group>`'s around it), not the point's, and gets no info. In a graph nothing changes: the object and its label are in the object's style. A graphical object's `styleNumber` is still 1 by default, in a graph or in prose.
    - **`styleNumber="0"` on a graphical object is an error** (`doenet-e0108`): style 0 draws no graphics, and the object is drawn in style 1. A `styleNumber="0"` set around a graphical object stops there: `<section styleNumber="0"><graph><point/></graph></section>` draws the point in style 1. A 0 that reaches a graphical object through a reference (`<point styleNumber="$n"/>`) is read as if `styleNumber` weren't written, with an info (`doenet-i0048`) at it while the value is 0, or a warning when the DoenetML decides the 0.
    - **Unstyled text is unchanged.** Text, math and every other component that isn't a graphical object, with no `styleNumber` written on it or around it, is style 0, the page's text: black, and white in dark mode, in prose and in a graph alike. `$t.styleNumber` of unstyled text is now `0` (it was `1`). `styleNumber="0"` returns a component inside a styled container to the page's text. Graphical objects, functions, charts and buttons still default to style 1, wherever they are. A style that states no text color of its own, such as one a `<styleDefinition>` adds beyond the palette with only a line color, shows the page's text color.
    - **A palette restyles styles 1 and up.** Style 0 isn't part of any palette, so `<stylePalette>` and a reader's palette change graphs and text written with a style number, never unstyled text. An author can't redefine style 0: `<styleDefinition styleNumber="0">` is an error (`doenet-e0107`); before, it was read as style 1.
    - **The editor's style hints follow the same defaults.** The help for a style attribute and the style breakdown of `styleNumber` read text, math and other non-graphical tags as style 0, graphical objects, functions, charts and buttons as style 1, a 0 around a graphical object as stopping there, and a `<label>` as its object's style.

    Part of #2695.

- fde5b05: When an `<angle>` is an answer's response, `$ans.submittedResponse` now reads as the angle that was submitted. It used to read as π/2 whatever the angle was, so displaying it showed the wrong angle and comparing it, as in `<feedback condition="$ans.submittedResponse = pi/3">`, never matched.
- 533da99: A document that compares an answer's submitted response in an expression, such as `<feedback condition="$ans.submittedResponse = z">`, now loads again after a response has been submitted and saved. Previously, reloading the saved state stopped the document from loading. Submitted math responses, and responses of types that hold a math value such as points, are now math values again after a reload wherever they are read. A hand-graded answer submitted with a blank math response also stays incomplete after a reload, where it previously counted as answered and opened the next step of a `<cascade>`.
- d650b12: Viewer: a math input on a touch device keeps the device's own keyboard down only when the Doenet virtual keyboard is there to replace it.

    A viewer embedded with `addVirtualKeyboard={false}` used to suppress the device's keyboard anyway, so on a tablet or phone a reader had no keyboard at all for math inputs. Without the virtual keyboard, tapping a math input now raises the device's keyboard.

- ffc2916: A `<tabular>`'s column widths now take effect when the page is converted to PreTeXt for printing, keeping the proportions the table has on screen. Before, PreTeXt ignored them for cells of plain text, and widths adding up to more than 100% stopped the conversion.
- 694c0f8: `<tabular>` accepts `<column>` components, which set a column's width, alignment, and borders.

    A `<tabular>` divided its width evenly among its columns and gave an author no way to say otherwise, so a column of two-digit numbers was drawn as wide as a column of sentences. `<column>` is the answer PreTeXt gives with its `<col>`, with the same four settings: `width`, `hAlign`, `topBorder`, and `endBorder`. A `<column>` lands at the column its `colNum` names, or one past the previous `<column>`; a table may declare fewer than it has columns, and the columns no `<column>` lands at are left alone.

    A column's `width` is a percentage of the width of the `<tabular>`. A number of pixels works in the viewer, but only a percentage means anything to PreTeXt, so a percentage is what the documentation asks for.

    `hAlign` and `endBorder` are overrides rather than defaults for the whole table, and they resolve the way PreTeXt resolves them: a `<cell>` uses its own setting first, then its `<row>`'s, then its column's, then the `<tabular>`'s — skipping the row for `endBorder`, which a `<row>` has no setting for. (`topBorder` has no `<cell>` or `<row>` setting at all; a column's is simply drawn across the top of that column.) So a `<column hAlign="end">` right-aligns a column of numbers without touching the rest of the table, and a single `<cell endBorder="none">` still leaves a gap in a rule its column drew. A `<cell colSpan="…">` covers more than one column, so it aligns with the first column it covers and takes its `endBorder` from the last, where its trailing edge actually falls.

    Conversion to PreTeXt now carries the whole of a `<tabular>` across, not only its contents. Before this, `<tabular>`, `<row>` and `<cell>` reached the exporter through the pass-through fallback, which dropped every attribute: width, alignment, header rows, `colSpan` and all four borders were lost. They are now written in PreTeXt's own spelling — the borders as `top`/`bottom`/`left`/`right`, `hAlign="start"`/`"end"` as `halign="left"`/`"right"` — with each setting emitted on the element that established it rather than repeated on everything beneath it. Two things still do not cross: a `<tabular height>`, which PreTeXt has no attribute for, and a width given in pixels rather than as a percentage.

- cd31dc8: Tabular cells in narrow columns now shrink their side padding so their content stays between the column rules.

    A cell's side padding is 15% of the width of the columns it covers, at most the usual 10px, and follows the table's width as it changes. A table with many narrow columns, such as a row of single letters under `<column endBorder="minor" />` settings, now shows each letter centered between its rules instead of spilling past the right one. Columns of an ordinary width keep the full padding.

- cfe9682: Cells core: a text input bound to a number, an integer or a math, by its content or its `bindValueTo`, shows its text, and an entry is read back as a number's content (`2/4` is 0.5) or as math in text notation. One that reads as no number or no math is refused, and the value stays. Before, the input was refused as a value that doesn't fit.
- 7f1a486: Cells core: a text read as LaTeX (a `<text isLatex>`, or a math's `latex`) is the math its LaTeX writes wherever a math or a number reads it: a number or math made from it, one holding it, or one with it written inside. Before, it was a blank there (#4336).
- ebf0bc2: **Breaking:** text written in `<sort>`, `<shuffle>`, `<sortIndices>`, `<tally>`, `<indexOf>`, `<argMin>`, `<argMax>` and `<searchSorted>` is maths unless `type` says otherwise, as the text of a `<list>`, a `<repeat>`'s `for`, `<select>` and `<answer>` is. It was read as numbers when every piece named a number, and as texts otherwise.

    - `<sort>10 9 x</sort>` is `9, 10, x` (was the texts `10, 9, x`): when not every value is a number, the maths with a numerical value come first, ordered by it, and the others after them, ordered by their text. `<sortIndices>`, `<argMin>`, `<argMax>`, `<searchSorted>` and the categories `<tally>` finds use the same order. A math such as `i`, which has no real value, is one of the others (it was left where it was written).
    - Equality is decided pair by pair, as the order is, in `<indexOf>` and `<tally>`: two values that both have a numerical value are equal by it, a value with one and a value without differ, and two without one are compared by their text. One item no longer changes how the others compare: `<indexOf target="0.5">1/2 x</indexOf>` is `1`, as `<indexOf target="0.5">1/2 3</indexOf>` is, and `<tally>1/2 0.5 x</tally>` counts `1/2` and `0.5` as one category. A blank math (one holding `＿`, such as text that does not parse) equals nothing, another blank included: `<indexOf target="＿">＿ y</indexOf>` is `0`, `<tally>` counts a blank in no category and finds no category for it, and `<sort>` puts blanks last in the order written. A `<number>` with no value (`NaN`, such as `<number>x</number>`) is a blank too: `<sort>x $n 1</sort>`, `$n` such a number, is `1, x, NaN`.
    - `<sort>(3,4) (1,2)</sort>` is the tuples `(1, 2), (3, 4)` (was texts), so `<list>$so[1] $so[2]</list>` is a list of maths.
    - `<indexOf target="b">a b c</indexOf>` is `2` (was `0`): the `target` of `<indexOf>` and `<searchSorted>` is a math too, unless `type` says otherwise.
    - `<sort>3 1 2</sort>` is three maths, as `<list>3 1 2</list>` is; `1/3` stays `1/3`. `type="number"` asks for numbers.
    - Words need `type="text"`, as in a `<list>`: `<sort>banana apple</sort>` shows the maths `a p p l e, b a n a n a`; `<sort type="text">banana apple</sort>` shows `apple, banana`.
    - A `<tally>`'s inferred `categories` keep the type of its values: `<tally>1 2 1</tally>`'s are maths, and so are those of a `<tally>` of `<math>`s (they were texts).

- 53c3b18: Show the whole text value of a text `<slider>`. A slider of `<text>` items, such as one choosing among `apple`, `banana` and `grape`, showed its value beside the label split into comma-separated letters (`choose a fruit = *,a,p,p,l,e`) and now shows `choose a fruit = apple`. A text slider without a label, which shows only its value, showed `*apple` and now shows `apple`.

    Closes #2256.

- 32ffc67: Every type a reference reads is decided from the DoenetML when the document loads, or the reference is an error at load. A type is never worked out as the document runs.

    - **A reference to a property whose type the DoenetML doesn't decide is an error at load,** a new `doenet-e0091`, shown in place of the reference. This is an `<answer>` whose responses are of more than one type in places known only as it runs (beside a list whose length can change, responses a `<select>` or `<repeat>` makes, a `<conditionalContent>` whose cases hold different numbers of responses, several inputs of different types written `forAnswer` it, a path resolved only as the document runs), for `$ans`, `$ans.currentResponses`, `$ans.submittedResponse2` and the like, written bare, as a tag (`<math extend="$ans.submittedResponse2"/>`, or `<point extend="$ans"/>`, which reads its submitted responses) or in an expression. The answer itself still grades and records its responses. Before, such a reference was typed by what the run time found, and a tag made from it was checked only once shown.
    - **A missing response has its type** (TYPES-2.2): a reference to a `<choiceInput>` with nothing selected, an index past the end of a list, or a missing component is recorded as a missing value of its type (a text `＿`, a math `＿`, a number `NaN`, a boolean `false`), not as a blank math, and its type is decided at load. A reference that names nothing, also a property a component doesn't have (`$t.foo`), is a blank math, decided at load.
    - **A property made into points or vectors has that type at load** (TYPES-2.1): `$c.center`, `$pl.vertices`, `$pl.vertices[2]`, `$l.points[1]`, `$pg.vertex1` and `$v.displacement` are points or vectors, so `<text extend="$c.center"/>` is `doenet-e0065` at load, also in a case not shown.
    - **More answers are typed at load:** an answer whose sugar-made input is skipped or kept as its awards decide, a function as a response (a math in an award), an `<award copy>`, a `<collect isResponse>` of a tag, authored lists of known length (a `<pointList>` beside a `<vectorList>` is points then vectors), an answer made with `copy` or `copyWithState` that writes children of its own, and choices in a `<sort>` or `<shuffle>`, or holding a `<lorem>` (texts).
    - **A `<group>` in a `<tally>` or `<markers>`** counts each component it holds toward the one type, so a `<number>` beside a `<text>`, in the group or beside it, is `doenet-e0076`; before, the tally counted them all as texts, silently.
    - **An `extend` through a `<conditionalContent>` or `<select>` gets REFERENCES-1.9's errors:** `<answer extend="$cc" weight="2"/>` of a `<conditionalContent>` holding an `<answer>` in every case (or of a `<select>` holding one) is `doenet-e0083`, an input written inside it `doenet-e0084`, and a `<choiceInput>` extended the same way, written with new choices, `doenet-e0058` (or given `shuffleOrder`, `doenet-e0059`), at load, as for an extend of the answer or choice input itself. An extend through a `<group>` already had them.
    - **An empty `<tally>`'s categories are texts,** so `<point extend="$t.categories"/>` is `doenet-e0065` there too, where it was missing.
    - **An answer's responses of one type are one list,** as for any array property (PROPERTIES-1.1): a bare `$ans`, `$ans.currentResponses` or `$ans.submittedResponses` of an answer with two `<mathInput>`s is a `<mathList>`, where it was two maths. It shows the same, in a paragraph or a `<graph>`. Responses of more than one type are still one component of each.
    - No type is saved with an answer's submitted responses; a type saved by an earlier version is ignored.

- 29274b2: A reference written as a related tag is made from the value of what it references, so it shows that value converted instead of the tag's default (REFERENCES-2.2, VALUES-1.2).

    - **An input written as a related tag is made from its value.** `<point extend="$mi"/>` of a `<mathInput>` holding `(1,2)` is the point `(1, 2)`, and dragging it edits `mi`; it showed `(0, 0)`. `<text extend="$mi"/>`, `<math extend="$ti"/>`, `<number extend="$ti"/>`, `<boolean extend="$ti"/>` of a `<textInput>`, and `<math extend="$bi"/>`, `<text extend="$bi"/>`, `<number extend="$bi"/>` of a `<booleanInput>` show the input's value too, where they showed `＿`, an empty text, `NaN` or `false`, most with an "invalid children" warning (`doenet-w0107`).
    - **A boolean is `1` or `0` as a number or a math.** `<number extend="$b"/>` and `<math extend="$b"/>` of a `<boolean>` that is true are `1`, and writing `0` or `1` to them sets the boolean. They showed `NaN` and `＿`. Also, `<number convertBoolean>$b</number>`, holding one boolean, can now be changed: `1` and `0` set the boolean to true and false.
    - **A `<boolean>` made from a text is true or false while the text is that word**, in any case. `<boolean extend="$t"/>` of a `<text>` holding `true` is true; it was always false. While the text is any other word it is missing, with the info `doenet-i0053`, and writing to the boolean writes the word back.
    - **A property, and the selected value of a `<choiceInput>`, are checked against their value.** `<point extend="$P.x"/>` is missing, with `doenet-i0053`, as `$P.x` is never a tuple; it was a point whose value was a number. A point made from one coordinate, such as `<point extend="$c.throughPoints[1][1]"/>`, is missing too: to use the coordinate as a value, write `<math extend="$c.throughPoints[1][1]"/>`. `<point extend="$ci"/>` of a `<choiceInput>` of maths is missing when the selection is not a tuple as the point is made. A value read from an input or a property is checked again as it changes, except the selection of a `<choiceInput>`, which is checked only when the tag is made.
    - **The one component a composite holds is found through references in it.** `<point extend="$cc"/>` of a `<conditionalContent>` whose case holds `$m`, or holds another `<conditionalContent>`, `<point extend="$g"/>` of a group holding `$cc`, and `<vector extend="$h"/>` of a group holding `<point extend="$cc[1]"/>` show that component converted, `(1, 2)`, and follow it as cases switch or its value changes; they showed `(0, 0)` or `(1, 0)`. While it holds nothing, as when the nested `<conditionalContent>` has no case true, the tag is missing with the info `doenet-i0055`, which a tag made from a case that holds nothing, or from a group of empty groups, now gets too.
    - **A `<subsetOfRealsInput>` can be bound and extended.** `<mathInput bindValueTo="$sori"/>` and `<mathInput bindValueTo="$sori.subsetValue"/>` edit the input, and an unnamed `<subsetOfReals extend="$sori"/>` renders. Each failed to load ("object is not a tree node"). An answer records a `<subsetOfReals>` written or extended among its responses as its subset, as it does `$sori`; it recorded it as a math.

    Closes #2440, #2429 and #2437.

- 951502d: The typed list tags (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`, `<pointList>`, `<vectorList>`, `<intervalList>`, `<tupleList>`) are deprecated: each is read as the `<list>` of its type (`<mathList>` as `<list type="math">`; `<tupleList>` as `<list type="math">`), with a warning (`doenet-w0267`). One that extends another list is read as `<list extend>` with no `type`, since an extend takes its type from its source; its warning says to write `<list type="math">$g</list>` to make a list from something that isn't a list. A list of points or vectors has no `numDimensions` of its own: `$l.numDimensions` is an error that suggests `$l[1].numDimensions`. They leave the schema, so the editor no longer suggests them; it reports the same warning, checks the tag as a `<list>`, and offers a quick fix that rewrites it. Messages about such a list name `<list>`, and its count is `numItems`. A typed list tag written in another case (`<mathlist>`) is still an unknown tag; its error now suggests the `<list>` to write (`<list type="math">`), not the deprecated tag. The reference pages' attribute and property lists and the editor's help panel show a type that was a typed list as what it is, such as "list of points" for a `<polygon>`'s `vertices`, not `pointList`.

    In a `<list>` with `type`, a reference written inside an entry's brackets (`($mi, 5)` in a list of intervals, `⟨$x, 1⟩` in a list of vectors) is part of that entry, not an entry of its own.

    Part of #2678.

- 43af844: A `<fractionInput>` made with `extend` no longer warns of children that weren't written, a disabled or read-only input never shows an edit that wasn't entered, and two more `<variantControl>` mistakes are errors.

    - **A `<fractionInput>` made with `extend` no longer warns that children written inside it are ignored (`doenet-w0169`)**, when none were written. A `<fractionInput>` made with `extend`, `copy` or `copyWithState` now has only the two input boxes it gets from its source. Before, it was given two more of its own: an `extend` ignored them, with that warning, and a `copy` or `copyWithState` had them after its source's two, not shown, holding the same value.
    - **An input disabled while it holds an edit not entered enters it** (SAVING-2.4). A disabled input can't be focused, so it is treated like one that is hidden: the edit is entered when the input becomes disabled (by a drag that doesn't take focus from it, by what is typed into it, or by another input's edit being entered), and an input made disabled with an edit not entered (at a reload, or in a case shown again) enters it as it is made. The `answered` event is recorded, as when the reader leaves the input. Before, the input kept showing the edit, also after a reload and after being enabled again.
    - **Under `readOnly`, an input reloaded with an edit not entered shows the edit entered**, as its value. Nothing is saved, and no event is recorded. Before, it showed the edit typed over its value.
    - **An error while entering an input's edit after a request no longer rejects that request**, whose work was done, and the other inputs waiting are still entered. The error is logged.
    - **An empty `numVariants=""` on a `<variantControl>` is an error (`doenet-e0072`), and is ignored**: the default of 100 variants is used, and its other attributes are followed. Before, it gave one variant, silently. `<variantControl numVariants/>`, which was an error that made the whole `<variantControl>` ignored, now ignores only `numVariants`.
    - **A `<variantControl>` made with `extend`, `copy` or `copyWithState` is an error (`doenet-e0088`), and is ignored.** A document's variants are decided before anything else in it, so what the attribute references can't be read; write its attributes out instead. Before, `<variantControl extend="$vc"/>` was ignored silently, and with a reference among its attributes, as `numVariants="$n"`, the document didn't load ("Invalid reference in a primitive attribute").
    - **`doenet-w0044` writes the index of a property an action's target doesn't have**, as `styleDescription[1]`. Before, it wrote a literal `[idx]`.

    Items 3–9 of #2614.

- 214f7c4: A name in a `<variantControl>`'s `variantsToInclude` or `variantsToExclude` that is not a variant no longer stops the document from loading. The name is ignored, with an error at the attribute (`doenet-e0079`), and the other names are used: "`variantsToInclude` names `grape`, which is not a variant of this document. Its 3 variants are named `apple`, `banana`, `cherry`. The name is ignored." When `variantsToInclude` names no variant at all, every variant is included. Before, the document failed to load with the untranslated message "Cannot include variant grape as grape is a not variant name". This holds for the `<variantControl>` of a document and of a `<problem>` or other section.

    Names are compared without case, as before. With unique variants, a document has no more variants than it has unique ones, so a name past them (`c`, when there are two unique variants) is now not a variant, with the same error. Before, such a name was dropped from `variantsToInclude` silently, and when it was the only name the document failed to load; in `variantsToExclude` it did nothing, silently. For a document that loaded before, which variants it has and which variant each variant index gives are unchanged.

- 7207a18: An unlinked copy (`copy="$m"`) now keeps the value it was made with after the page is reloaded, even when its source has changed since; before, a reload made it again from its source as it was then. Its `fixed` and `fixLocation`, copied as written on its source, are made again on reload as before. Saved state grows mostly for copies whose source has changed.
- c1f245c: Cells core: an `<updateValue>` whose target is a `<choiceInput>` chooses the choice shown whose text is its new value, letter case and surrounding spaces ignored; one naming no choice changes nothing and gives an info (#3770).
- 6a19649: `<updateValue>` sets a list as a whole. Breaking: a list `target` (`target="$l"` of a `<list>`, `<numberList>`, `<mathList>`, `<textList>`, `<booleanList>`, `<pointList>`, …) is the list itself, no longer each of its entries, and `newValue` is read as a list of the list's entries, split at commas and spaces as the list's own content is: `newValue="1 3"` and `newValue="1, 3"` give two entries, `newValue="1"` one, and `newValue="$l 4"` adds 4 at the end (an empty `$l` adds nothing). So `<updateValue target="$scores" newValue="0">` now makes `scores` the one entry `0`, where it set every entry to `0`. The number of entries can change when they are the list's own, written as text in it or not written at all, kept through a reload; this makes an empty list settable, which it never was. When the entries come from elsewhere (`<list>$a $b</list>`, `<mathList><math>1</math><math>2</math></mathList>`, `<list>1 $a</list>`, `<list>$P.xs</list>`), a new value with the same number of entries is written to each (`$a` and `$b` change), and another number changes nothing, with the new warning `doenet-w0223` naming what the entries come from; so does a new value with the same number when an entry is a `fixed` component, a point fixed in place, or an entry of a `<sequence>`, rather than write the others alone, and a `<mathInput list>` bound to such a list now snaps back where it wrote the other entries; to add to such a list, write a list of its own in it and set that list (`<list name="l">$a $b <list name="more"/></list>`, `target="$more"`). A list that is only another list (`<list>$ml</list>`, `<list extend="$ml"/>`) or a `<group>` holding one list passes the new value to that list. A `<sequence>`, `<collect>`, `<sort>`, `<shuffle>` or `fixed` list takes no new value, and a list is not given more entries than its `maxNumber`; each is `doenet-w0223` too, which says why. An index (`$l[2]`, `$pl[2].x`) still sets one entry; an index past the last entry (`$l[1]` of an empty list, `$P.xs[3]` of a point in the plane) changes nothing, now with `doenet-w0043`, where it was silent. `doenet-w0223` is an info, not a warning, when what refuses can change: a count `newValue` gets from references, or a `fixed` or `fixLocation` written from a value (`fixed="$bi"`). A `<pointList>` given entries as a whole, also from a `<mathInput list>` bound to it, keeps all their coordinates (it kept only the first).

    Closes #2689.

- e263659: An `<updateValue>` reads `newValue` as its target's type (ACTIONS-1.3), so `type` is no longer needed.

    - **`newValue` is read as the type of the `target`**, decided when the document loads: a bare `$b` is b's tag, an input what it holds, and a property its type. `<updateValue target="$b" newValue="true"/>` now sets a `<boolean>` to true, and `<updateValue target="$t" newValue="bye now"/>` sets a `<text>` (or a `<textInput>`, `<codeEditor>` or `<label>`) to the text `bye now`. Before, `newValue` was a math unless `type` was written, so these left the target unchanged, silently (and `newValue="false"` only seemed to work on a boolean). A target that a `<group>`, a case of a `<conditionalContent>`, an option of a `<select>` or an iteration stands for is read as the component it stands for, and a list as its entries. A number and a math stay as they were.
    - **A `newValue` of a related type converts:** a `<math>` written into a `<text>` target is its text. `newValue="true"` (or `false`) on a `<number>` or `<math>` target is a type mix, a blank, with the boolean–number warning (`doenet-w0203`), as a `<boolean>` there already was.
    - **A written `type` that disagrees with the target is an error at load,** a new `doenet-e0096`, and is ignored: the target's type is used. One that agrees is allowed, and `math` and `number` agree with each other. A `type` that names no type is reported the same way, except on a target made as the document runs (below).
    - **A target that may be of more than one type is an error at load,** a new `doenet-e0097` (a `<conditionalContent>` showing a `<number>` in one case and a `<boolean>` in another): `newValue` is one value, read one way, so the `<updateValue>` changes nothing.
    - **A target whose content is made as the document runs,** such as a `<collect>`, is read as before: `newValue` is read as the written `type`, or as a math, and a `type` that names no type is an invalid value (`doenet-i0048`).

    A document that wrote a `type` disagreeing with its target (`type="number"` on a text target) now reads `newValue` as the target's type instead.

- faa17fe: A diagnostic caused by a value that can change now appears and goes away with its cause, instead of staying once reported. The info for an `extend` written as a different tag than content made as the document runs (such as `<text extend="$cc"/>` while the active case holds a point) goes away once the content matches again, and comes back if it stops matching: there is one of it while the mismatch lasts, naming the value as it is now, rather than one more each time it starts or the value changes. It is also withdrawn while the `extend` is in content that isn't there now, such as a case that isn't chosen, or once the `extend` is removed (an `extend` hidden with `hide` still reports it). A `copy` keeps the info it was made with, as it keeps what it shows, after a reload too. The warning for an index into a math whose value is a single expression (`$m[2]`) now follows the value too: it goes away once the value is a tuple, and is reported when a value that was a tuple becomes a single expression, which it used to miss. A `copy` such as `<math copy="$m[2]"/>` keeps the warning it was made with, as it keeps what it shows. In both cases the diagnostics after a save and reload match those before it.

    Closes #2442.

- 5022751: Each value of a `<numberList>`, `<mathList>`, `<textList>` or `<intervalList>` drawn in a `<graph>` is now drawn where the component it comes from is anchored, as `x` is at `(4,5)` in `<mathList><math anchor="(4,5)">x</math></mathList>`, with that component's `positionFromAnchor` and `layer`, and dragging it moves that component, unless the component or the list is fixed, its location is fixed, or it is not `draggable`. The values were all drawn at the origin, and dragging one moved nothing. This holds for a value from a reference to a component, such as `$m`, and from a list inside the list. A property of one value, such as `$l[1].anchor` or `$l[1].draggable`, is that component's, and `$l[1].fixed` is true when that component or the list is fixed. A value written as text, such as the `3` of `<numberList><number anchor="(1,2)">5</number> 3</numberList>`, or a reference to a property, such as `$m.x`, is drawn at the origin and cannot be dragged. In a graph, a `<collect>` of numbers, maths, texts, booleans or intervals, and a `<sort>` or `<shuffle>` of numbers, maths, texts or booleans, now keeps its values in one component, as it does outside a graph. Its numbers, maths, texts and intervals are drawn and dragged in the same way.
- f79190b: `<numberList>`, `<mathList>`, `<textList>`, `<booleanList>` and `<intervalList>` now keep their values in one component, drawn as before, instead of making one `<number>`, `<math>`, `<text>`, `<boolean>` or `<interval>` component per value. The values written out as text, such as `<numberList>1 2 3</numberList>`, make no component at all, and a reference such as `$a` among the values reads the value of `a` without copying it. A reference to all of a list, such as `$l`, is one component, and so is a reference to all of the values of a property, such as `$P.xs` of a point or `$l.text` of a list, where it is shown or held in a list. Documents with many lists, such as dot plots, create fewer components and load faster. The values read as before wherever they are used: as children, through an index such as `$l[2]` or `$l[$n]`, as a coordinate of an item such as `$l[2][1]`, as the coordinates of a point or the vertices of a polygon, in an attribute such as `xs="$l"`, with `mergeMathLists` and `maxNumber`, in a comparison of unordered lists, and in an input bound to one of them, such as `<mathInput bindValueTo="$l[2]"/>`, which writes to the value, or to the child it comes from. A list of one value is that value (`<math>2 $l</math>`), and an empty list is nothing, as before. A value written to an item of a list that was written as text is saved with the list; a state saved before this change does not restore it. Four uses differ. Text among the values that a `<group>`, `<repeat>` or `<conditionalContent>` gives, as in `<numberList>5 <group>6 7</group> 8</numberList>`, now gives values, as does text beside an `<interval>` in an `<intervalList>`; both used to be left out. An item written as its own component, such as `<math displayDigits="5">pi</math>` in a `<mathList>`, is shown with the display settings it sets, and with the list's for the ones it does not set, in the list, through an index such as `$l[1]` and in a property such as `$l[1].number`; the list's settings used to apply to every item. An index past the last value of a list, such as `$l[$n]` with `n` too large, reads nothing without a warning, as for the other components that hold a list of values, and among the values of another list it adds none, as before; a value another component does not have, such as `<numberList>$P.xs[3] 5</numberList>` or `$P.z` for a point in the plane, or a `<choiceInput>`'s `selectedIndex` before a choice is selected, is there a blank value (`NaN`, `＿` or an empty text), where it used to add none. `$l.isResponse` is one value for the whole list, where it used to be one per value; the five lists now list it among their properties, with `hidden`, `fixed`, `disabled` and `fixLocation`, and a `<numberList>`, `<mathList>` and `<intervalList>` the display settings (`displayDigits`, …), which read each item's own settings (`$l[1].displayDigits` is that of an item that sets its own, where it used to be the list's).
- f46fbb4: Which value a tag may be made from, and what an `extend` may be given, are now decided when the document loads, with a message that says what to write. These are breaking changes for documents that relied on the old behavior:

    - **A text is never read as a boolean.** `<boolean extend="$t"/>` of a `<text>`, `<label>`, `<textInput>` or `<choiceInput>` of texts is an error (`doenet-e0065`) suggesting `<boolean>$t = true</boolean>`; it read the words `true`/`false`. A text where a boolean is wanted (`<boolean>$t</boolean>`, a `<when>`, `hide="$t"`, `<booleanInput bindValueTo="$t"/>` or `<booleanInput>$t</booleanInput>`, a `<booleanList>` of a `<textList>`) is a blank with a warning (`doenet-w0203`) suggesting the comparison; it was a silent `false`. The keywords `true` and `false`, and a boolean shown as a word in a text, are unchanged.
    - **A component becomes only what it stands in as.** `<math extend="$line"/>`, `<text extend="$ion"/>`, `<text extend="$l"/>` of a `<label>`, and a `<math>` or `<text>` of an `<m>` still work. A type past that is an error naming the property to write: `<number extend="$line"/>` suggests `<number>$line.slope</number>`, `<text extend="$line"/>` suggests `<text>$line.equation</text>`, and with no such property (`<boolean extend="$ion"/>`) it suggests nothing; it was a silent `NaN`, `false` or a blank with "Invalid children". The same component in a `<number>`, `<math>`, `<text>` or `<boolean>` it can't stand in for (`<number>$line</number>`) is a blank with a warning naming the property. `<label extend="$m"/>` of a math, and `<label extend="$t"/>` of a text or a `<textInput>`, are errors suggesting `<label>$m</label>`; they made a label.
    - **An angle can be made from a math** (`<angle extend="$m"/>`, also from a number or a text), as its measure in radians, and a `<text>` from an angle works. An angle is made only from such a value: `<angle extend="$P"/>` of a point, vector, coords, `<matrix>` or `<line>` is an error (`doenet-e0065`); made from a math whose value is a tuple, vector or list, or from a text that isn't a number (`hello`), it is missing with an info (`doenet-i0053`) until the value is a measure.
    - **A number made from a text that isn't a number is missing** (`hello`, a blank, or `1e3`, which a `<number>` doesn't read as a number; a LaTeX text, `<latex>` or `$m.latex`, is read as LaTeX, so `\frac{1}{2}` is `0.5`), shown as a blank with an info (`doenet-i0053`), not `NaN`, until the text is one.
    - `<booleanList extend="$ml"/>` of a `<mathList>`, and any list made from a list of a type its entries can't be made from, is an error at load, not a blank with a warning.
    - The message for an input made from a value suggests the input holding it: "To edit `$m`, write `<mathInput>$m</mathInput>`" (a `<choiceInput>` keeps `bindValueTo`), as do the warnings for an input bound to a value of another type. An input whose value isn't the type of the value it is made from (`<booleanInput extend="$n"/>` of a number or a text, `<mathInput extend="$b"/>` of a boolean) names the input that edits it instead (`<mathInput>$n</mathInput>`, `<textInput>$t</textInput>`, `<booleanInput>$b</booleanInput>`).
    - **Children written inside an `extend` of a value or an object are an error** (`doenet-e0057`). `<number extend="$n">5</number>` of `2` was `25`, and `<math extend="$m">+1</math>` was `x + 1`, silently. The message suggests the new tag holding the reference (`<math>$m+1</math>`, `<text>$t there</text>`, `<m>$e+1</m>`, and for a `<boolean>` the two joined by `and` or `or`, `<boolean>$b and false</boolean>`) or, for an object or an input, `copy` (`<point copy="$P">(3,4)</point>`). An extend of a container (a section, `<p>`, `<graph>`, `<feedback>`, …, and a `<group>` or `<module>`) may still be given children, which are added, and a `<title>`. A `<label>`, `<shortDescription>` or `<description>` may be written inside an extend of a tag that takes one (a `<point>`, an input, a `<graph>`); on a tag that takes none it is an error like any other child: `<number extend="$n"><label>L</label></number>` was a silent `NaN`, `<text extend="$t"><label>L</label></text>` of `hi` was `hiL`, and a `<point>` given a `<shortDescription>` was blank with "Invalid children"; the message says to remove it. A `copy` may be given anything. An extend whose reference names nothing (`<math extend="$nothing">+1</math>`) is, as before, a blank with the warning that it names nothing (`doenet-w0104`).

    Closes #2659, #478, #2668.

- 4102fd3: A reference shown in the text of a paragraph, label, table cell, section or the document, such as `$n` in `<p>The value is $n.</p>`, now creates one small component that the viewer draws, in place of a full copy of the referenced component and the shadow attribute components that came with it. Documents with many such references load faster and use less memory. What the reader sees is unchanged: the value is shown with the referenced component's display settings, and `$t` of a component with `hide`, style or typesetting settings is hidden, styled and typeset as it is (as before, `$t.value` is not). A reference with nothing to read shows nothing, and a click on a reference to a click target still counts as a click on it. A `<collect>` still finds such a reference, as a component of its type, with the referenced value and settings, and does not find one with nothing to read. An index written as an element inside a math, such as `<math>$l[<indexOf target="3">$l</indexOf>]</math>`, no longer stops the document with a circular dependency.
- c89822f: A reference to one entry of a list used only for its value, such as `$l[$i]` inside `<math>$l[$i]+1</math>` or inside a `<repeatForSequence>`, now resolves its own reference instead of being made by a copy component. This applies to lists whose entries always have one type: `<numberList>`, `<mathList>`, `<tupleList>`, the `<row>` and `<column>` of a `<matrix>`, `<textList>`, `<booleanList>`, `<sampleRandomNumbers>`, `<selectRandomNumbers>`, and the list operators `<sortIndices>`, `<tally>`, `<binCounts>`, `<indexOf>`, `<searchSorted>`, `<cumulativeSum>`, `<cumulativeProduct>`, `<cumulativeMin>`, `<cumulativeMax>` and `<differences>`. A reference written between the brackets of any reference, such as the `$i` of `$l[$i]` or of `$s[$i]` into a `<sequence>`, is also one small component when it refers to a number, where it used to be a copy and an integer. Documents that index lists inside a repeat, such as dot plots, load faster and use less memory. What the reference shows is unchanged as the index changes and as the list grows or shrinks, and a write through it still reaches the list. A reference to an entry past the end of such a list no longer reports a "Could not find prop" message beside its "No referent found" warning, and a value written through such a reference, as into `<mathInput bindValueTo="$l[5]"/>` on a three-entry list, is no longer kept: the input goes on showing nothing, as one bound to `$P.xs[$i]` past a point's last coordinate already did. A `copy` of a component holding such a reference, as `<p copy="$p"/>` of a `<p>` holding `<math>$l[5]+1</math>`, now shows the reference empty, as the original does, where it used to leave it out. A reference to an entry past the end, such as `$l[5]` of a three-entry `<numberList>`, gives a `<function>` the formula `＿` where it used to give `0`, and shows `＿` in a `<latex>` where it used to show nothing. Inside a repeat iteration, a `<group>` or an unlinked copy, `!=` between such a reference and a text, as `$tl[$v] != $ti` with a blank `<textInput>`, is now false, as it is elsewhere; it used to be true there. An index that reads the component holding the reference, or a component containing it, as in `<number name="i">$l[$i]</number>` or `<number name="i">$s[$i]</number>`, is now reported as a circular dependency that stops the document, as `<number name="n">$n</number>` already was.
- 111f2ea: A reference used only for its value, such as `$n` inside `<math>$n+1</math>`, `$i` inside a `<repeatForSequence>`, or `$P.x` inside a `<number>`, now resolves its own reference instead of being made by a copy component that resolved it for it. When the document already says what the reference reads (a number, math, text or boolean: a component's own value, or a prop or coordinate such as `$P.x` or `$mi.immediateValue`), the reference is one component with a handful of state variables, and the copy component with its dozens of state variables and dependencies is not created. Documents with many such references load faster and use less memory. What the reference shows is unchanged, and a write through it still reaches the referenced component. A reference whose referent or type is only known once the document runs, such as `$l[2]` into a list or the value of a `<repeat>` over a list, is still resolved by a copy. In a repeat iteration, a `<group>` or an unlinked copy, such a reference with nothing to read (an index that is not a number or is out of range, a referent that failed to build) shows `＿` as it does elsewhere, where it used to show nothing. `<function>$P.z</function>`, for a point in the plane, now has the formula `＿` where it used to have `0`, and `<latex>$P.z</latex>` shows `＿` where it used to show nothing. A reference to a `<function>`'s global minimum, maximum, infimum or supremum when none is found, such as `$f.globalMinimumLocation` for the function `x`, or any of them for a function of two variables, now has nothing to read: two such references are not equal, and a math operator such as `<sum>` leaves it out. A circular-dependency error through a reference that resolves itself no longer lists an internal `<_copy>` among the components involved. Such a reference to a component that is itself an error (for example, one whose `copy` attribute is invalid) shows an empty value, and the error is no longer reported a second time at the reference.
- e76047a: Answers that check inputs placed elsewhere in the document, as assignments that put their inputs in the text do, load faster and use less memory. The saving is in the references inside an `<award>` that its `<answer>` records as responses: those in `<answer><award><when>$mi = x</when></award></answer>` when the answer has no input of its own, and those an award names in `referencesAreResponses`. In one such assignment, loading took 12% less time, and the loaded document 18% less memory.

    Answers award the same credit, and record the same responses with the same types, with three exceptions. An answer that records as a response a reference to an entry that is not there, such as `$l[$i]` with `$i` past the end of a `<numberList>` or a `<choiceInput>`'s `selectedIndex` before a choice, now always records it as one empty response, so the number of responses no longer depends on where the answer is or on whether the entry is there. Before, it recorded nothing inside a `<group>`, a repeat or a copy, nor for a reference directly in an `<award>`, among the children of a `<considerAsResponses>` or in an operator such as `<sum>` or `<and>`, and recorded an empty text for one in a `<text>`. This holds for most lists whose entries always have one type, such as `<numberList>`, `<mathList>` and `<textList>`; some entries are recorded as before, such as those of a `<pointList>`, a `<split>`, a `<sequence>`, a `<collect>` or a list in a copied `<module>`. Second, a reference to a `<function>`'s global minimum, maximum, infimum or supremum when none is found, such as `$f.globalMinimumLocation` for the function `x`, now has nothing to read. An answer records it as an empty response where it recorded `NaN`, `$f.globalMinimumLocation = $g.globalMinimumLocation` for two such functions now gives no credit, and `<sum>$f.globalMinimumValue 5</sum> = 5` gives full credit. The third exception is rare. An `<award extend>` whose own `referencesAreResponses` names an entry its source award reads by an index that changes (`$l[$i]`) now ignores that name throughout, as it already did when the source answer had an input of its own. Before, the answer began recording only that entry once the index changed.

- 4bb6235: A reference to a whole point, line, angle, function or other component that has no value of its own, where only its value is read, such as `$P` in `<boolean>$P = (1,2)</boolean>` or `<math>2$P</math>`, now creates one small component that reads the point's coordinates (or the line's equation, the angle's radians, …), in place of a full copy of the point and the copies of everything it holds, such as a `<constrainTo>`'s targets. Documents that compare a point many times load faster and use less memory. Values, and values written back through such a reference, are unchanged. A `<collect>` from the component holding such a reference, such as `<collect componentType="point" from="$b"/>` for a `<boolean name="b">` holding `$P`, no longer finds a copy of the point in it. A reference that an `<answer>` with no input of its own records as a response, or one shown in a paragraph or placed in a graph, is a copy as before. `<answer>$P</answer>` inside `P`'s own label now compares the answer to `P`'s coordinates, where before it stopped the document with a circular dependency.
- a54b457: A reference used only for its value, such as `$n` inside `<math>$n+1</math>` or in an attribute like `displayDigits="$n"`, now creates one small component in place of a full copy of the referenced component and the shadow attribute components that came with it. Documents with many such references load faster and use less memory. What the reference shows is unchanged, and a write through it still reaches the referenced component. A reference now agrees with the component it refers to on whether that component can be changed and whether it is unordered, which an author can see in two ways. A `<mathInput>` bound to an expression such as `$r + $w` now changes `w` in some cases where `r` cannot be changed and the write used to be refused, such as when `r` is a fixed `<mathInput>` or a `<math>` holding only a fixed component. And a comparison with a reference to a math that is unordered because of what it holds, such as `$m = (2,1)` with `<math name="m">$u</math>` and `u` unordered, is now true. One more visible difference: a `<collect>` no longer gathers the component such a reference used to create, so `<collect componentType="number">` over a section containing `<math>$n+1</math>` or `<text>$n</text>` no longer lists a second copy of `n`.
- 031288d: A `<variantControl>` no longer stops a document from loading. Each case that did is now an error at the attribute, and the document loads with a fallback:

    - Names that exclude every variant (`numVariants="2" variantsToExclude="a b"`, or `variantsToInclude="a" variantsToExclude="a"`) are an error (`doenet-e0087`), and every variant is included. Before, the document failed with "No variants selected based on variantsToInclude, variantsToExclude, and the number of variants available".
    - A name repeated in `variantNames`, compared without case (`variantNames="x X y"`), is an error (`doenet-e0086`), and the first is kept: here the variants are named `x`, `y`, and then `c`. Before, the document failed with "Duplicate variant names specified".
    - An empty `variantsToInclude=""` is an error (`doenet-e0072`), and the attribute is ignored. Before, the document failed with "Cannot specify a blank variantsToInclude attribute of a variantControl".
    - A reference (`$v`) in any attribute of a `<variantControl>` is ignored, with an error at the attribute (`doenet-e0085`), and what is written beside it is kept: a document's variants are decided before anything else in it, so a reference can't be read there. Before, a reference in `variantsToInclude`, `variantsToExclude` or `variantNames` made the document fail to load; one in `numVariants` or `uniqueVariants` made the whole `<variantControl>` an error, with the untranslated message "Invalid reference in a primitive attribute", so its other attributes were ignored too; and one in `seeds` gave the warning "Invalid format for attribute seeds", yet was still taken as one of the seeds.

    A `<problem>`'s or other section's `<variantControl>` is now followed wherever the section is, and its variants are unique just as they would be in a document with unique variants. Before, that held only when the variants of the document, and of every section around the problem, were unique. When they weren't (`uniqueVariants="false"`, a randomization whose variants can't be counted, or too many variants to be unique), what happened depended on where the count of variants stopped:

    - If it stopped before the problem (`uniqueVariants="false"` on the document's or a surrounding section's `<variantControl>`, or a randomization before the problem that couldn't be counted), the problem's `<variantControl>` was ignored, along with any error in it: its variants came from those around it.
    - If it reached the problem (too many variants, or a randomization after the problem that couldn't be counted), the problem had the variants its `<variantControl>` says, but two of them could show the same content.

    This changes which content such a problem shows in a given variant of the document. Where its `<variantControl>` was ignored, other random choices in the same document or section, before or after the problem, can change too, as the problem now picks its variant from the same random sequence. An attempt saved before the change still shows the content it was saved with.

    Closes #2579.

- b8f16e1: A vector with only `x` is a vector in the plane, as a point is, and what isn't coordinates is blank wherever it is given, with one message:

    - **Breaking: `<vector x="3"/>` is `(3, 0)`, two-dimensional**, as `<point x="3"/>` is; it was the one-dimensional `3`. `x`, `y` or `z` written alone give at least two components, the others `0`, so such a vector is drawn and dragged in the graph's plane. Content still gives its own number of components: `<vector>(7)</vector>` and `<vector displacement="3"/>` are one-dimensional.
    - **A set or an interval given as coordinates is a blank, as an array is**: `<point>{5,6}</point>` and `<point>(5,6]</point>` have a blank coordinate, with the warning `doenet-i0053` suggesting `(5, 6)`. They were the set and the interval.
    - **A math holding an array as an entry of a `<pointList>` or `<vectorList>`** (`<pointList>$m (1,2)</pointList>` with `m` being `[3,4]`) is a blank entry with the same message, a warning when the math is written and an info when it comes from an input, also where an object reads it (`<lineSegment endpoints="$m (1,2)"/>`, a polygon's `vertices`). It was the array.
    - **A blank coordinate takes no drag**: dragging `<vector>$arr</vector>`, `<point>$arr</point>`, or a line segment, polygon or vector list with `$arr` as an entry, of `[5,6]`, leaves `arr` as it is; it wrote the dragged number to it.
    - **One cause, one message**: a `head`, `tail`, `endpoint`, `through` or `direction` that isn't coordinates (`tail="[1,2]"`) gives only its own `doenet-i0053`, not also the vector's or ray's dimension mismatch, and a copy of a vector or ray whose pieces disagree doesn't report the mismatch again at its own place.
    - **The message about a list entry that isn't coordinates is at the list** inside a `<repeat>` or `<group>` too; it was at the `<repeat>` or `<group>`.
    - **Messages say what was written**: the ray's dimension mismatch (`doenet-w0006`) names the attributes and their counts, as the vector's does; the message for content that `x` and `z` override no longer says `y`, which is `0`, is given; `<vector head="[3,4]"/>` shows a blank, not `＿ - 0`. In other languages, the vector's and ray's dimension mismatch is shown in English until it is translated again, since the old translations didn't say what disagrees.

    Closes #2778.

- 30f6103: A `<vector>` takes its displacement in the same order as a `<point>` takes its coordinates, and a written `xs` comes before the content (VALUES-2.6).

    - **A vector's `x`, `y` and `z` come first**, then `displacement` or `xs`, then its content, coordinate by coordinate, as a point's do. `<vector x="3" y="4">(5,6)</vector>` is `(3, 4)`, where it was `(5, 6)`; `<vector x="3">(5,6)</vector>` is `(3, 6)`; `<vector x="3" displacement="(5,6)"/>` is `(3, 6)`; `<vector z="7" displacement="(1,2)"/>` is `(1, 2, 7)`. Dragging such a vector writes each coordinate where it comes from: to `x`, `y` or `z` where one is written, and to the rest otherwise. `<vector x="3" y="4">$nothing</vector>` is `(3, 4)`, no longer missing.
    - **A written `xs` gives the whole value, as `coords` and `displacement` do**, so it comes before the content: `<point xs="3 4">(5,6)</point>` and `<vector xs="3 4">(5,6)</vector>` are `(3, 4)`, where the content was used, and `<vector xs="3 4"><point>(5,6)</point></vector>` is `(3, 4)`, where the point inside was used.
    - **`doenet-w0202` warns of content these attributes override entirely**: `<vector x="3" y="4">(5,6)</vector>`, `<point xs="3 4">(5,6)</point>`, and content that isn't a tuple and gives one coordinate, such as `<point x="1">5</point>`, which gave no warning.
    - **Content written on a copy replaces the source's `x`, `y`, `z`, `xs`, `coords` and `displacement`** along with its content: `<point copy="$S">(3,4)</point>` of `<point name="S" x="1" y="2"/>` is `(3, 4)`, where it was `(1, 2)`. Those written on the copy still come first, also when the source's content had made one of the same name: `<point copy="$S" coords="(7,8)">(3,4)</point>` of `<point name="S"><math>(1,2)</math></point>` is `(7, 8)`, where it was `(3, 4)`. The same holds for a copy of a property: `<point copy="$V.head">(7,8)</point>` is `(7, 8)`, where the content was ignored.
    - **A value passed to a module replaces its default's whole value**: with `<point name="P" xs="1 2"/>` (or `x="1" y="2"`, or `coords="(1,2)"`) in `<moduleAttributes>`, `P="(3,4)"` on a copy of the module is `(3, 4)`. So it is for a default whose content is a reference or a tag, such as `<point name="P">$A</point>` or `<point name="P"><math>(1,2)</math></point>`, which kept its own value, with a warning. The default's other attributes stay.
    - **Dragging a point or vector whose `x` is written** writes only the other coordinates to a vector inside it: `<point x="3">$V</point>` of `<vector name="V">(1,2)</vector>` keeps `V`'s first coordinate, which a drag used to replace with an internal marker.
    - **Dragging a point keeps a coordinate that `y` or `z` adds past a short `xs` or content**, as a vector's drag does: `<point z="7" xs="1"/>` or `<point z="7">(1)</point>` dragged to `(-1, -2)` is `(-1, -2, 7)`, where the `-2` was lost and it was `(-1, 0, 7)`.
    - **A `<latex>` shows a missing child as `＿`**, as a `<text>` does: `<latex>a $nothing b</latex>` is `a ＿ b`, where it was `a b`. This reverses the earlier change that made `<latex>$nothing</latex>` `""`: it is `＿`.
    - **A value written into a `<latex>` with one child**, such as from a `<textInput>` bound to it, goes to that child. It used to stop with an error.

- 78249a8: The `vertices` of a `<polyline>` or `<polygon>` that names a whole list of points, such as `vertices="$points"`, is now read by the polyline or polygon instead of through a copy of the list. Documents that draw lists of points this way do less work. What documents compute and display, and how their vertices drag, is unchanged.
- 328d180: A YouTube video watched all the way through now gives a `fractionWatched` of exactly 1, so credit awarded for watching it, including through `<answer type="videoWatched">`, reaches 100%. Watching without pausing used to leave it a fraction of a second short, such as 0.9993, because only the start of a segment was rounded to the beginning of the video, never also its end.

    `fractionWatched` now also counts the video as fully watched when the part left unwatched is at most 2 seconds and at most 1% of the video, never exceeds 1, and is 0 rather than `NaN` or `Infinity` before the video's duration is known.

- 00a3551: Editor: Cmd/Ctrl+clicking a line near the end of a document no longer scrolls the whole editor page along with the viewer, which used to leave a blank band below the editor.

    Visually-hidden text in the viewer, such as an input's short description, was positioned relative to the page instead of the viewer. Far down a long document it made the page taller than the editor, so scrolling the viewer to an element scrolled the page too. That text now stays inside the viewer's scroll area.

    Also in the editor, clicking a link to another part of the document now scrolls its target into view; it used to land above the top of the viewer, out of sight.

    Viewer: clicking a `<subsetOfRealsInput>` number line now adds the point under the pointer even when the page is scrolled sideways or the input sits inside a positioned element; such clicks used to land at the wrong value.

- 848bc77: Viewer: `@doenet/doenetml/i18n.js` exports the viewer's localization runtime, so a page that also runs another Doenet viewer shares one copy of it, and the click-to-navigate choices and the viewer's base styles are modules of their own. Nothing changes for a page with one viewer.
- 265f760: A closed virtual keyboard no longer takes Tab stops. The closed tray was only slid below the bottom of the window, so its close button and every key stayed in the Tab order, and a keyboard user tabbing on from a math input passed through several dozen controls that could not be seen. The closed tray's keys and close button are now inert; the tab that opens the tray is still reachable, and once the tray is open its keys are Tab stops as before. Closing the tray while focus is on one of its keys or its Close button now moves focus to that tab, rather than leaving it on a control that is no longer shown.
- c0d3d96: A diagnostic caused by a value that can change is now an info rather than a warning, and it lasts only while the value causes it, so that a warning means the DoenetML should change and a document waiting for its reader to fill in an input gives infos, not warnings, for these checks. The same check is still a warning when what causes it is decided by the DoenetML: written as a literal, or a reference to something that can't change. No diagnostic codes change.

    A value can change when it comes from an input, an `<answer>`, a random choice, the case that is shown, or something the reader can write to: what an input's `bindValueTo` names or its child references (`<mathInput>$a</mathInput>` and `<textInput><text>$t</text></textInput>` write the reader's input to `a` and `t`), unless the input is `fixed`, the `target` of an `<updateValue>`, `<animateFromSequence>` or `<callAction>`, and anything in a `<graph>` that isn't `fixed` or, for a point, line or other shape, given `fixLocation`, which the reader can drag, with what it references (not an index, such as `n` in `bindValueTo="$l[$n]"`, which is only read); what a cell of a `<spreadsheet>` references, unless the cell, its row or column, or the spreadsheet is `fixed`, which an edit to the cell writes to; and whether a hint, solution or section is open or a video is playing. This includes content that isn't shown yet and each iteration of a `<repeat>`. A reference to something that can't change, such as `bins="$edges"` of a `<numberList name="edges">0 5 2</numberList>`, gives a warning, as the literal would.

    - **An index from a value that names nothing:** `$l[$i]` or `$r[$i]` while `i` is blank or 0 gives an info when `i` can change, such as an input, which goes away once `i` names an entry. `$l[0]` is still a warning, and so is `$l[$i]` with `<number name="i">0</number>`.
    - **An index into a value that is a single expression:** `$m[2]` is an info when `m`'s value can change, such as one that comes from an input. It is a warning when the value can't change, as in `<math name="m">5</math>`.
    - **Geometry, functions and other math built from values:** for example, a `<circle>` or `<function>` through a point that uses a blank input, a `<line>` or `<ray>` whose points or dimensions come from inputs, a function `domain`, an `<odeSystem>`'s variables, `<solveEquations>`, `<eigenDecomposition>` and `<matchesPattern>` (`doenet-w0002`–`w0004`, `w0006`, `w0008`, `w0017`, `w0027`, `w0031`, `w0035`–`w0040`, `w0042`, `w0045`–`w0048`, `w0054`, `w0056`–`w0059`, `w0082`, `w0117`, `w0122`).
    - **Sampling from parameters that come from values:** for example, `<sampleRandomNumbers type="gaussian" standardDeviation="$s"/>` while `s` is blank (`doenet-w0051`, `w0052`, `w0126`–`w0133`, `w0135`–`w0137`, `w0165`, `w0166`).
    - **Charts, counts and index operators of values:** for example, a bar chart of a value from an input that is not a number, a chart `type`, `bins` or `barWidth` from a value, or `<searchSorted>` of values that are out of order while a student types (`doenet-w0134`, `w0139`–`w0144`, `w0146`, `w0148`–`w0161`, `w0164`). Their infos (`doenet-i0049`, `i0050`, `i0052`) now also go away when their condition ends.
    - **A `<collect>` from content that isn't shown:** `<collect from="$cc.S"/>` while the case holding `S` isn't active gives an info when the case's condition can change (`doenet-w0072`), and a warning when it can't, as for `condition="false"`, whatever writes to the case's content. A `from` that names nothing is still a warning. So is a `componentType` that names no type, unless it comes from a value (`w0073`).
    - **The target of an `<updateValue>` or `<animateFromSequence>` that holds nothing now**, such as a composite with no replacements or a list with no entries, gives an info when what it holds can change, such as a case whose condition comes from an input (`doenet-w0043`). It is a warning when it can't, as for `condition="false"` or an empty `<mathList>`, and a missing target is still a warning.
    - **A graph's `grid`, bounds, `width` or `aspectRatio` from a value** that is invalid gives an info (`doenet-w0062`–`w0064`, `w0118`, `w0119`, `w0174`). A `grid` from a reference was silent before.

    - **A select that can't select because of a reference to something that can't change** is now an error when the document loads, as when the attribute is written as a literal: for example, `<selectFromSequence to="2" numToSelect="$n"/>` with `<number name="n">3</number>`. One that reaches an input or another random choice still leaves the selection missing with an info (`doenet-e0032`, `e0035`, `e0036`, `e0041`–`e0047`, `e0051`).

    - **Brackets that don't balance in a list written as text** (`doenet-i0058`) are an info only in a list of texts, such as `<textList>a) apple, b) banana</textList>`, where they are valid text. In any other list, such as `<mathList>(1, 2</mathList>`, or the options of a `<select>` or the `for` of a `<repeat>` of maths (their default type), they are a warning.

    A copy of a component reports at the same level as its source.

    Closes #2422.

- 8b8c729: A whole object dragged moves rigidly when it can and otherwise deforms, unless it is `rigid` or preserves similarity: then a drag only ever moves it as its attributes allow.

    - **Behavior change:** a whole object dragged when its points read one value in different ways, such as `<lineSegment endpoints="($x, 1) (2$x, 3)"/>` dragged by (2, 0), takes what its points' writes give, with the first write winning, and deforms: `x` is 3 and the segment runs from (3, 1) to (6, 3). It used to shift the rest by how far one point missed, so `x` became 5. The same holds for a `<vector>`, `<polyline>`, `<polygon>`, `<triangle>`, `<rectangle>`, `<regularPolygon>`, and a `<line>` or `<circle>` through such points. An object whose points agree still moves rigidly, also when they agree only up to rounding.
    - A `<polyline>`, `<polygon>` or `<triangle>` that is `rigid` or has `preserveSimilarity` never ends a drag deformed, or moved in a way its attributes don't allow: it translates only with `allowTranslation`, turns only with `allowRotation` and about the center `rotateAround` chooses, scales only with `allowDilation` and no nearer the center than `minShrink`, and a drag never flips it (only the reflect action does). When constraints move some of its vertices (points on grids, say), it snaps to the nearest allowed move that every vertex's constraint accepts: a `rigid` polygon with `P` on the unit grid and `Q` on a grid offset by (0.5, 0.5) with x step 1/3, dragged by (0.6, -0.2), moves by (1, 0). When there is no such move, the drag is refused: the shape stays where it was, what its vertices read is left as written (`<math>1/3</math>` stays `1/3`), and its `triggerWhen` actions run only once a drag is kept, so a refused drag sets none off. This includes a drag whose points read one value in different ways, turning it by one vertex when its vertices read one value (`vertices="($x, 1) ($x+1, 3) (5, 5)"`), and vertices on grids of different spacing, all of which used to deform it.
    - The `allowReflection` attribute's description now says it controls the reflect action (`reflectPolyline`, or `reflectPolygon` on a polygon) and that drags don't check it; a drag of a shape that is `rigid` or has `preserveSimilarity` never reflects it.
    - The `minShrink` attribute's description now says what it is: the least distance from the dragged vertex to the rotation center when a drag dilates the shape (it said scaling factor).

- 2d8bb6d: From outside, content that is not shown acts as missing, and content shown again follows what changed while it was not shown (SAVING-1.1).

    - **An action on content that is not shown does nothing.** A `<callAction>` or `<updateValue>` whose `target` is in a case of a `<conditionalContent>` that is not true, or in an iteration a repeat no longer has, leaves it unchanged and reports an info (`doenet-i0060`), where it acted on it: `<callAction target="$cc.ans" actionName="submitAnswer"/>` pressed while the case was hidden submitted the answer, losing its credit. This includes one triggered by `triggerWhen` as the case is hidden. Once the target is shown again, the action reaches it.
    - **Reading content that is not shown no longer changes it.** A paragraph showing `$cc.ans.justSubmitted` while the case was hidden made the answer lose its "just submitted" mark, so a section's check-work button counted the unchanged answer as another attempt. An answer in a repeat that shrinks to no iterations and grows again keeps the mark, whatever reads it meanwhile.
    - **Content shown again follows what changed while it was not shown, and keeps what did not.** A `<mathInput bindValueTo="$x"/>` in a hidden case, with `x` changed meanwhile, shows the new value when the case is shown again after a reload, where it showed what was typed before. An answer whose response changed meanwhile is no longer "just submitted" when shown again, in the session or after a reload, and stays so when nothing changed. An input's edit not yet entered is kept as long as its value has not changed. This holds for a case of a `<conditionalContent>` with several cases, which is made again when shown.
    - **`copyWithState` of a sampler shows its source's samples.** `<sampleRandomNumbers copyWithState="$s"/>`, and the same for `<samplePrimeNumbers>` and `<sampleMultivariateRandomNumber>`, shows the samples `s` drew, where it drew its own. Samples drawn as the document loads are kept through a reload even when the reader has done nothing since, where a reload drew them again. A `copy` still draws its own. So does a `copyWithState` made before what its source draws from is there, as when `numSamples`, `exclude` or another parameter comes from a `<group>` written after both: it draws from what the group gives, and the source then still draws again at each reload, as before.
    - **A `copyWithState` of a module keeps its carried choices when a module attribute written as a `<mathList>` or `<textList>` reaches them**, as for a `<numberList>`: `<module copyWithState="$m1" ex="5 7"/>`, where `ex` is the `exclude` of a `<selectFromSequence>` in the module, now gives the warning `doenet-w0186` and keeps excluding what the source excluded, where the written value applied silently.
    - **A copy through a `<conditionalContent>` that extends another keeps its case through a reload.** `<p copy="$e.p"/>` with `<conditionalContent extend="$cc" name="e"/>` keeps showing the case it was made from, as `<p copy="$cc.p"/>` does, where a reload made it from the case shown then.

    Closes #2152, #2325, #2174 and #2477. Item 2 of #2485.

- e2847e4: Tags made with `extend`, `copy` or `copyWithState` from what a case or pick shows, or from a list held in a composite:

    - **A `<repeat>`, `<select>`, `<collect>`, `<sort>`, `<sequence>`, `<selectFromSequence>` or other tag that makes its own content is made by `extend`, `copy` or `copyWithState` only from a reference that always names the same written tag of its kind** (`$r`, `$sec.r`, `$g.r`, `$outer[2].inner`). A reference that names it through a `<conditionalContent>` or a `<select>`, which names a different tag, or nothing, as what is shown changes, is now `doenet-e0071` when the document loads, with a message saying so: `<repeat extend="$cc.r"/>` of a repeat named `r` in a case of `cc` (even in one case only), `$s.r` of one in an option of a `<select>` that picks one, and `$s[2].r` of a select that picks several, also when the branches are in an iteration or a copy (`$outer[1].cc.r`). These were allowed, and followed the case or pick shown. So is `<sequence extend="$cc"/>` of a `<conditionalContent>` or one-pick `<select>` holding a `<sequence>`, also in an iteration or a copy (`$outer[1].cc`), which was allowed too. `<repeat extend="$cc"/>` was already `doenet-e0071`; its message now says the same. Showing it (`$cc.r`) is unchanged.
    - **A `<group>` made from a `<selectFromSequence>`, `<selectRandomNumbers>` or another chooser or sampler that picks one value is `doenet-e0065`**, as one made from a `<number>` is: it stands for that one value. It was a group holding the value.
    - **A `<group>` made from a name after an index into a repeat inside a `<conditionalContent>`** (`<group extend="$r[1].m"/>` of a `<math name="m">` in the template) is `doenet-e0065`, as it is outside one. It was allowed.
    - **A scalar tag made from an iteration, a case or a group holding a list whose entry count the DoenetML decides is `doenet-e0064` at load**, as made directly: `<mathList>$ml2</mathList>` and `<mathList extend="$x"/>` count the entries of the list they name. A `<math>` made from an iteration, a case or a group holding a list of one entry is that entry; it was a blank when the list was a reference (`<repeat for="1">$x</repeat>`) or in a case. One whose count a value decides (`<mathList>$a 2</mathList>`, `<sequence length="$n"/>`) is missing, with a `doenet-e0064` warning, while it isn't one; it showed the entries together in one math. One holding a list of no entries is missing with a warning that says so; it was a blank with no message.
    - **`doenet-e0064` says "may hold up to" a count** when a `<conditionalContent>` beside other components may show nothing. A `<conditionalContent>` whose case holds one component beside an empty `<else>`, and another component beside it in a group, made from the group, is now `doenet-e0064`; it was a blank with no message.

- b254348: Writes and identity: a write to `fixed` through a property or a list entry is refused, a drag that writes one value twice keeps the first write, and an unnamed answer keeps its `rootName` across a reload.

    - **A write to `fixed` through a reference to a property is refused** (ATTRIBUTES-2.4, #2235). An input bound to the `fixed` of `<math extend="$m.value" name="r"/>`, `<math extend="$P.x" name="r"/>` or `<mathList extend="$P.xs" name="r"/>` fixed `m` or `P`, and one bound to that of `<number extend="$m.value" name="r"/>` or `<number extend="$ml[1]" name="r"/>` fixed `r`; each now snaps back and nothing changes, as one through `<math extend="$ml[1]"/>` already did. A bare reference to an input is its value (`<math extend="$mi"/>`, `<boolean extend="$bi"/>`), so a write to its `fixed` is refused too, where it fixed the input or itself. An `extend` made of another type (`<number extend="$m"/>`, `<vector extend="$P"/>`) fixed only itself; it now shares its source's `fixed` and `fixLocation` as any `extend` does. The rest is as before and now pinned by a test: an `extend` (and a component inside an extend of a container) shares its source's `fixed`, so the write goes to the source and can be undone; a `copy`, or a reference with `fixed` written on it, changes only itself; a `<sequence>`'s entries can't be unfixed.
    - **A component made from one entry's `fixed` or `fixLocation` no longer stops the document.** `<booleanInput>$ml[1].fixed</booleanInput>` or `<boolean extend="$ml[1].fixed"/>` of a `<mathList>`, `<numberList>`, `<textList>` or `<booleanList>` failed to load ("Cannot read properties of undefined"). It now shows the entry's `fixed`, as `<boolean>$ml[1].fixed</boolean>` does, and a write through the input is refused, as one through the entry is.
    - **A drag that writes one value twice keeps the first write, during the drag and on release** (INTERACTION-2.4, #2257, #1510). For a point that is the first coordinate's, as it already was for a point that is not in a list. A point in a `<repeat>` or `<repeatForSequence>` made a list kept the last write instead: dragging `<point>($x, $x)</point>` to (3, 4) set `x` to 4, and now sets it to 3, as when the repeat is not a list. A `<rectangle width="$l" height="$l"/>` whose corner is dragged flashed between the two sizes and jumped on release; it now follows the width, so it is the same on every frame and on release. A rectangle whose height reads its width (`height="$R.width"`), dragged off the diagonal by its far corner, is now as wide as the drag, where it was as tall.
    - **An answer with no name path is reported by its state id** (SAVING-2.5, #2365). The `rootName` on an `<answer>`'s or `<pretzel>`'s `submitted` event was `_id_` and the component's index for an unnamed answer, or one in an unnamed copy, and that index can change when a page is loaded again with saved work, splitting the answer's submissions between two ids. It is now the answer's state id (such as `/~a/4` or `/6|3`), the same on every load. Unnamed answers' event ids change from `_id_` and the index to the state id; named answers are unchanged. The viewer's answer response button now asks for responses by the same `rootName` (the DOM id of an unnamed answer is still `_id_` and its index).

    Closes #2235, #2257, #2365.

- 948733b: Written inputs, one diagnostic per cause, names the branches type differently, and what a function or a reference is given (#2731).

    - An input written in a `<textInput>` is `doenet-e0100`, as in a `<mathInput>`: its children are its value. It was a positionless `doenet-w0107` from the hidden `<text>`.
    - A `copy` whose source is a name in an iteration of a repeat (`copy="$r[1].c"`) is read at load, so the input it pastes, or the `inline` of a `<choiceInput>` it copies, is checked as for any other source. A `<group copy>` of a `<conditionalContent>` or `<select>` pastes what its cases or options hold, so an input there is `doenet-e0100` in a tag that doesn't show it.
    - An inline `<choiceInput>` or `<answer>` made with `copy` or `extend` from one shown as a list of choices, one of whose choices holds an input, is `doenet-e0100` at the copy; the input showed as `＿` in its menu.
    - An input made from an `<answer>` (`<choiceInput copy="$a"/>`, `<mathInput copy="$a"/>`) is `doenet-e0065` at load. It was an uncoded internal error, or stopped the document, and a `<choiceInput>` made from an inline `<answer>` was read as inline, giving a false `doenet-e0100`.
    - One cause, one diagnostic: an input written in an `extend` is `doenet-e0100` alone (no `doenet-e0057` or `doenet-w0169` beside it, and `doenet-e0057` for other children suggests a form without the input); a list's item that is an error of its own (`doenet-e0091`, `doenet-e0093`, `doenet-e0094`, or a repeat's value whose `for` is `doenet-e0081`) gives no `doenet-w0213`; a value holding an error in a list (`<math><bogus/></math>`, `<math><mathInput/></math>`) is read as that error, so a list, sort, tally, repeat or comparison reading it adds no `doenet-e0076`, `doenet-e0081` or `doenet-w0203`; a tag made from a `<sort>` or `<shuffle>` in error, or from a list holding only errors, adds no `doenet-e0064` or `doenet-e0065`.
    - A list tag of a name the cases declare with different types (`<mathList extend="$cc.x"/>`, `<list extend>` through an iteration or a copy, a `<textList>` in one case and a `<mathList>` in another) is `doenet-e0094`, as `<list>$cc.x</list>` is. A scalar tag (`<math extend="$cc.x"/>`) stays `doenet-e0066`, now naming the cases and their tags instead of suggesting `<math>$cc.x</math>`, which is `doenet-e0094` itself.
    - A collection of numbers in one case and of maths in another (`<numberList name="x">` and `<mathList name="x">`, or a `<list>` of each) is one type, a collection of maths, so `$cc.x`, `<list extend="$cc.x"/>` and `$cc.x[1]` work as the case changes. A scalar `<number name="x">` in one case and `<math name="x">` in another stays `doenet-e0094`.
    - A repeat with `type` written types every item of its `for` (`<repeat for="$nl" type="math">` of a `<numberList>`, a `<sequence>` or a `<collect>` of numbers has math values), in each iteration and in the messages that name it. A referenced `<choiceInput>` in a mix of types is named by its value's type.
    - What isn't a value given to a function by itself (`$$f($c)` of a `<circle>`, `$$f($g)` of a `<group>` of several, also as what a `<conditionalContent>` shows or in an `<evaluate>`'s `input`, as is a case holding several components, which was spread) is `doenet-w0203` at the reference and a blank, as a list of them is. The message suggests the property to write, or a `<collect>` to make a group's components a list. An input or slider given so is still given its value (`$$f($s)`).
    - A name every case or option declares as a list, given to a function (`$$f($cc.x)`, `$$f($s.x)`), gives the shown list's items as the arguments, as `<evaluate input="$cc.x">` does; it was a blank with no diagnostic. A list of what aren't values there is `doenet-w0203`. Lists whose items are of different types there (maths in one case, circles in another) stay `doenet-e0094`, as for the reference alone.
    - `doenet-e0064` suggests no index into a list or group whose items can't make the tag either; it says so instead.
    - The editor reports a list's `type` or a `<collect>`'s `componentType` naming a tag in another case (`type="Math"`) as `doenet-w0197`, as the core does, and names the list's type as the core reads it.
    - The info `doenet-i0065` for a text entry holding a comma is reported once, at the list that shows it: not again at a list that is another list's item, nor at a hidden list, once their entries are computed.

    Part of #2731.

- 28649e7: A YouTube `<video>` that resumes from a saved position, such as when a student comes back to an assignment, now shows the video ready to play at that point. Before, it could be left as a black box with no controls, so the video could not be restarted. A saved position is also no longer reset to the start while the video is still loading.

## 0.7.27

### Patch Changes

- ef11eec: Add `<chart type="box">`.

    ```xml
    <chart type="box">
      <shortDescription>Scores by section</shortDescription>
      <yLabel>score</yLabel>
      <series><label>9am</label>52 61 63 68 70 71 75 78 84 91</series>
      <series><label>1pm</label>44 55 58 60 62 65 66 70 72 96</series>
    </chart>
    ```

    A box plot per series, side by side. This is the first chart type whose `<series>` holds **raw observations** rather than one value per category, and that turns the axis around: a whole series is now one position on it, which is what every plotting package means by `aes(x = group, y = value)`. So a box chart has no categories — its positions are its series, named under each box by that series' own `<label>` — and writing `categories` on one is reported rather than dropped in silence, since the names are text an author wrote for a reader. `$chart.categories` reports nothing for a box plot for the same reason.

    The box runs from the first quartile to the third with the median drawn across it; the whiskers reach the furthest observation within one and a half interquartile ranges of the box, with a cap across each end; and an observation beyond that is drawn as a point of its own. A whisker ends on a datum that is in the data rather than on the fence, and a side whose quartile is already the extreme gets no whisker, since the box's own edge is the mark. A series of one observation, or of one value repeated, draws as a line at that value — every one of the five numbers is there.

    The vertical axis is the data's and is not anchored to zero, as a line or scatter chart's is not: a box plot's numbers are positions on a scale rather than lengths measured from a baseline. A box chart draws no legend whichever way `legend` is written, because the names are already under the boxes and a legend would spend width to repeat the axis; `$chart.showLegend` reports that.

    Every `<series>` now reports its own summary — `minimum`, `quartile1`, `median`, `quartile3`, `maximum` and `outliers` — whatever chart was drawn from it, so a sentence or an `<answer>` beside the picture can say what the picture shows. These come from the same definition `<summaryStatistics>` uses, extracted so that a table of quartiles and a box plot of the same column cannot disagree on the page. They are interpolated percentiles, not Tukey's hinges, which differ on some sample sizes.

    Each box carries its five-number summary as an annotation and each outlier its own, so a box plot is navigable by screen reader like every other chart. They are the first chart annotations that need words to be read at all — five numbers at one position have nothing but their naming to tell them apart — so the wording is a translatable message rather than English built in the worker.

    An observation that is not a finite number is left out of the summary rather than read as zero, and the chart says so: a dropped observation moves every quartile of the box drawn from it and leaves nothing on the page to notice.

    `<summaryStatistics>` reports the same median it always did on any column of ordinary numbers, and a different one at two edges of the range a number can hold. Its median is now computed by ordering the values and taking the middle one, or the midpoint of the two middle ones — the same value the 50th percentile interpolates to, and unchanged for every column whose values are ordinary. Two things change:

    - A column near the top of the range no longer overflows before it halves. The median of a column of `1e308` and `1.5e308` was reported as infinite and is now reported as `1.25e308`.
    - Values are ordered by size rather than by a comparison that reads values agreeing to twelve significant digits as equal, so a column of readings that close reports its middle value rather than whichever of them happened to be written first: the median of `1 1.0000000000001 1.00000000000005` was reported as `1` and is now reported as `1.00000000000005`. `quartile1` and `quartile3` still order such a column by that comparison and are as unreliable on it as they were before.

    Closes #1880.

- 2ac19a7: Add `<chart>`, a chart of values with named categories. `type` picks which chart is drawn; `bar` is the first.

    ```xml
    <chart type="bar" categories="North South East West" displayValues>
      <shortDescription>Population by region</shortDescription>
      <yLabel>people</yLabel>
      <number>41</number><number>63</number><number>18</number><number>78</number>
    </chart>
    ```

    One tag with a `type` rather than a tag per chart. A pie chart, a box plot and a scatter plot differ in how the same list of values is drawn rather than in what an author is doing, so the choice belongs in an attribute — where it can also be computed, letting a document chart the same data both ways without duplicating the tag around it.

    `type` has **no default**. `<chart>` on its own draws nothing at all and warns that no chart type was named, and a type it does not recognize is reported and then treated the same way. Defaulting to `bar` would let documents come to rely on it, and `bar` is not the chart most authors reach for first.

    A rejected attribute value now says which of the two things happened to it. Where the attribute has a default, the message still names the value used in its place — "Invalid value `sideways` for attribute `displayMode`, using value `block`". Where it has none, the attribute is dropped rather than replaced, and the message now says so: "Invalid value `pie` for attribute `type`, ignoring it", where it used to report a fallback to `null` — a value no author could have written. Seven attributes are in that second group, `<chart type>` among them.

    Bare numbers are read as values, so `<chart type="bar">41 63 18</chart>` draws three bars without wrapping each in a `<number>`.

    Categories are labels rather than values: the bars are evenly spaced whatever a category says, so `categories="1 5 6"` writes 1, 5, 6 under three equally spaced bars. They are read as text, so a number, a word, or a `<tally>`'s own `.categories` all name bars the same way — `<chart type="bar" categories="$counts.categories">$counts</chart>` charts a tally with nothing else to write.

    A value that is not a finite number gets no bar, and that is reported as a warning. Its place on the axis is kept, so the remaining bars stay under their own categories rather than shifting along.

    The vertical axis scales itself: one tick above the tallest bar so it never touches the frame, and labeled values a whole number of steps from zero, which is the baseline the bars are measured from. `yMin` and `yMax` override it, and may each be set on their own; bars are still measured from zero, so a bound that crosses them cuts them off at the frame and a bar lying entirely outside it does not appear. A value of zero keeps its slot and its category label, so a `<tally>` category nothing landed in does not drop out of the chart.

    `size` and `width` and `aspectRatio` size a chart the way they size a `<graph>`, and `barWidth` is the fraction of its slot each category fills. `values`, `categories`, `yMin`, `yMax`, `barWidth` and `aspectRatio` all read back off the chart, and the last four report **what it was drawn with** — the axis an automatic chart chose for itself, and the fallback used in place of a width or a ratio the chart could not honor.

    Every bar carries its category and value as an annotation, so the chart is navigable by screen reader rather than merely present, and a `<shortDescription>` becomes the description of the figure as a whole. The chart renders through PreFigure, whose runtime is fetched the first time a page draws through it. A `<chart>` with no type draws nothing, so it fetches nothing either.

    Closes #1833.

- f298e0f: Add `<chart type="histogram">`, the last of the six chart types.

    ```xml
    <chart type="histogram" bins="-4 -3 -2 -1 0 1 2 3 4">
      <shortDescription>200 draws from a standard normal distribution</shortDescription>
      <yLabel>count</yLabel>
      $z
    </chart>
    ```

    One bar per bin, adjacent with no gap, over a numeric axis of cut points. Like `type="box"`, the `<series>` holds **raw observations**; where a box plot summarizes them into five numbers on their own scale, a histogram **counts** them, so it is the one type whose bars are measured in something the data does not contain — each bar is as tall as the number of observations that fall in its bin. The bars are adjacent because a histogram's positions are neighboring stretches of one continuous scale, where a bar chart's are separate things.

    The binning happens in the worker rather than in the drawing, which is the whole reason PreFigure's own `<histogram>` is not used: `$chart.binCounts` is one number per bar and `$chart.binEdges` the cut points in order, so a document can state the intervals, put the counts in a table, or ask about them in an `<answer>` beside the picture. The counting is shared with `<binCounts>`, extracted so that a table of counts and a histogram of the same column cannot disagree on the page, and `closed` is read the same way there and here: `left` by default, so a bin runs `[a, b)`, with each outermost cut point belonging to its own bin either way, so an observation sitting exactly on the first or the last of them is counted. (An observation _beyond_ the outermost cut points belongs to no bin; that is what the message below is for.)

    `bins` takes either shape. One number is a number of equal-width bins and is used exactly — five bins are five bins, and `binCounts` reports five numbers. The one exception is a sample whose whole range is too narrow to divide, where the interpolated cut points would repeat: a column of two adjacent doubles asked for five bins gets the one bin those numbers support. Two or more are the cut points themselves, the same list `<binCounts>` takes. Written neither way, the cut points are chosen from the data: Sturges' rule sets a target number of bins, and the width is the span divided by that target, rounded _up_ onto the 1, 2, 5 ladder, starting at a multiple of itself. Rounding up keeps the count at or below the target — ten values spanning 7 get four bins of 2 where Sturges asked for five — and both roundings are what make the cut points numbers a reader recognizes and a document can state. The horizontal axis is then labeled at those cut points, every k-th one where there are many bins, rather than at a step of its own.

    A histogram draws one series, and says so where there are more: two samples counted into the same bars would have to be stacked or drawn through each other, and neither is a reading a histogram can be given without being told which was meant. Compare two samples as box plots, or by counting them with `<binCounts>` and drawing grouped bars — both are now recipes in the "Charting a Simulation" guide.

    Each bar carries the stretch it covers and its count as an annotation, so a histogram is navigable by screen reader like every other chart, and the count is named in words for the same reason a box plot's five numbers are: three bare numbers in a row say nothing about which of them is measured up which axis. A bin nothing fell in is still drawn and still annotated — an empty bin is part of the shape of a distribution.

    Seven things are reported rather than passed over in silence:

    - an observation that is not a finite number, which falls in no bin;
    - a series past the first, which is not drawn;
    - a `bins` of one number that is not a whole number of bins from 1 to 1000, naming the value it was given;
    - cut points that do not climb, or that are not all finite — a bar with no far end is not one a picture can hold, which is where this parts company with `<binCounts>`;
    - an observation outside an author's own cut points, which is information rather than a warning: bins an author wrote may deliberately leave data out, and bins the chart chose always cover the data;
    - `categories`, which a histogram has no positions for — its bars are named by the cut points they run between;
    - `barWidth`, which a histogram has no gap to widen into.

    The reference page now has a section per chart type, each saying what a series holds for it, and every attribute section says which types it affects. Closes #1881, #1882 and #437 — the six chart types that issue set out are now all shipped.

- 32af628: Add `<chart type="line">` and `<chart type="scatter">`, and a numeric horizontal axis for them.

    ```xml
    <chart type="scatter">
      <xLabel>height</xLabel>
      <yLabel>weight</yLabel>
      <series x="1.5 1.6 1.7 1.8"><label>control</label>55 62 70 79</series>
      <series x="1.5 1.6 1.7 1.8"><label>treated</label>58 66 72 84</series>
    </chart>
    ```

    The two types go together because they need the same thing and nothing else does: a horizontal axis that carries numbers. A bar chart labels its axis with one tick mark per category, at 1, 2, 3 — a category is a label and the spacing between them means nothing. A scatter plot's `x` is a measurement, so the distance between two points is part of what the chart says.

    `<series x="…">` gives a series its horizontal coordinates, read against the values position by position. A value with no `x` beside it cannot be placed and is reported rather than drawn, which is what a series given fewer coordinates than values produces. One series carrying an `x` settles the axis for every series in the chart, so a series that gives none alongside one that does has no coordinates for any of its values and is reported the same way — placing it at 1, 2, 3 instead would put it by position on an axis measured in something else.

    `type="line"` reads either kind of axis. Without an `x` its points sit under `categories`, exactly where a bar chart's bars sit, so `<chart type="line" categories="Mon Tue Wed">12 19 15</chart>` needs no coordinates at all; with an `x` the axis carries numbers. That is what makes one type serve both a time series and a category-by-category comparison. A scatter falls back the same way when no series carries an `x` at all — its points take the same slots, and with nothing joining them the chart reads as a dot plot down the categories. Points are never re-ordered — a path that doubles back is drawn as one, because a path through time is a real chart and sorting it would quietly draw something else.

    A line draws a marker at each point unless `markers="false"`. The default is not only about how a short series reads: a marker is an element, and an element is what an annotation can point at, so with markers off a screen reader can reach the line but not walk it point by point. `displayValues` prints each point's value above it on a line or scatter chart as it does above a bar, and does so whether or not the markers are drawn.

    `xMin` and `xMax` bound the horizontal axis, mirroring `yMin`/`yMax`, and report what the chart was drawn with. They apply only where the axis carries numbers; a bar chart, and a line or scatter chart no series of which carries an `x`, ignore them and report nothing for them.

    Neither axis of a line or scatter chart is anchored to zero. A point is not a length measured from a baseline, so there is nothing for the axis to be measured from — forcing zero into the axis of a scatter of adult heights would push every point into a corner. A bar chart still always includes zero, because its bars are measured from it.

    Part of #437.

- 3073c50: Add `<chart type="pie">`.

    ```xml
    <chart type="pie" categories="North South East West">
      <shortDescription>Population by region</shortDescription>
      41 63 18 78
    </chart>
    ```

    One slice per value, each one that value's share of the total. The slices run clockwise from twelve o'clock in the order the values are given, rather than sorted by size, so a pie beside a bar chart of the same data reads as the same data. `categories` names them.

    The shares are taken against the largest value rather than against the sum, which is the only way the ratios survive data at the top of the double range: a sum saturates there, and two values of `1e308` drawn as shares of a saturated total came out as a 200-degree slice beside a 160-degree one. Ordinary data is unaffected: the ratios are the same in exact arithmetic, and the angles agree to within the last of the twelve digits one is written to.

    A pie is the one chart with no axes, so it reads neither `xMin`/`xMax` nor `yMin`/`yMax`, and `$chart.xMin` and the other three report nothing for one. An `<xLabel>` or `<yLabel>` has no axis to name either: it is not drawn, and the chart says so rather than dropping the text in silence — put it in a `<title>` instead. A pie is also the one chart that colors _within_ a series: its slices are what a reader tells apart, so each takes the next `styleNumber` in turn. The run starts at the drawn series' own number, so `<series styleNumber="4">` draws a pie's first slice in the style a bar chart of that same markup draws its bars in, and the slices after it continue from there.

    The slice names go in the legend, and around the rim at each slice's middle when `legend="false"` leaves no legend to hold them — so they are always somewhere. `displayValues` prints each value beyond the rim, beside its slice's name where that is there too, which keeps a pie's text off its marks the way every other type already keeps it off theirs: a value inside a slice is unreadable against a dark fill, and against a patterned one there is no single color that would read. An `outsideRight` legend is then placed past those values where the chart is wide enough to hold both, and beside them where it is not; and a `<title>` is lifted clear of them only as far as the margin it was granted. That last part is shared with the other types, so a line or scatter chart drawn entirely at or below zero — where the horizontal axis and its numbers move to the top of the box — now places its title low enough to fit where before it could be drawn partly outside the picture.

    Four things a pie can be asked to draw and cannot, each reported on its own because the fix for each is different: a value that is not a finite number, a negative value (a slice is a share of a total, and a pie has no baseline for one to hang from), values that total zero, and more than one `<series>` — a pie draws the first and says so. A value left out is left out of the total as well, so the remaining slices are shares of what was actually charted. A value of zero is a share of nothing and gets no slice, but keeps its place in the run of colors.

    Every slice carries its name and value as an annotation, so a pie is navigable by screen reader like every other chart.

    Closes #1879.

- f1bb837: Give `<chart>` several series, a title and a legend.

    ```xml
    <chart type="bar" categories="North South East West" layout="grouped">
      <title>Population by region</title>
      <shortDescription>Population by region, 2024 against 2025</shortDescription>
      <yLabel>people</yLabel>
      <series><label>2024</label>41 63 18 78</series>
      <series><label>2025</label>45 60 22 80</series>
    </chart>
    ```

    `<series>` is one group of the data. Every standard statistical plotting package describes a chart the same way — data, a mark, and encodings that map the data onto position and color — and this is that shape in markup: `type` is the mark, a `<series>` is the group the color encoding splits on, and its children are the values. That is what lets the chart types still to come take the data each of them needs: one value per category for a bar or a line, a column of observations for a box plot or a histogram.

    A chart written with bare values and no `<series>` has one unnamed series holding them all, so a simple chart stays as simple as it was.

    A series carries its own `<label>`, which names it in the legend, and its own `styleNumber`. Series take consecutive style numbers unless one names its own, so several groups come out in different colors without being asked to; `<chart styleNumber="3">` starts its series at 3, and a chart of one series is drawn in exactly the style the chart asked for.

    `layout` says how the series share a category's slot. `grouped`, the default, stands them side by side and divides `barWidth` between them, so the bars can be compared across categories and across series alike; `stacked` puts them one above another so each slot shows its total, with negative values stacking downward from the baseline rather than through the positive ones.

    A `<title>` child is drawn above the chart, inside the picture rather than beside it, so it survives being printed or exported — and it becomes the caption of a tactile rendering, which no text placed around the chart could do.

    The legend is drawn as soon as a series has a label, keyed off the bars themselves so its swatches cannot disagree with the colors they name. `legend="false"` suppresses it, and `legendPosition` says where it goes: **outside the plot to the right by default**, in a margin widened to hold it, which is where ggplot2 and Vega-Lite put one and is the only placement that cannot cover the data — a legend three series deep occupies the top third of the plot's right-hand edge, which any chart with tall bars on the right will reach. `outsideBottom` spends height instead of width. The four inside corners — the same names `<legend>` already uses inside a `<graph>` — spend neither and may overlap, which is the author's choice to make. `$chart.showLegend` reports whether a legend is drawn rather than whether one was asked for, so it is false for a chart whose series carry no labels and for one whose named series have no value that could be drawn.

    A screen reader now walks the chart series by series and then bar by bar within a series, instead of meeting every bar of every group as one flat list.

    `$chart.values` is every value in the chart, series by series; `$chart.numSeries` says how many groups there are, and a named `<series>` reports its own `values` on its own.

    Values written beside a `<series>` belong to no group and are not drawn, which is now reported rather than left to be inferred from a missing bar.

    `hide` works on a `<series>` and on a chart's `<title>`, which it previously did not. A hidden `<series>` is left out of the chart **entirely** — out of the drawing the way a hidden `<point>` is left out of a `<graph>`, and out of `values`, `numSeries` and the categories the axis is as long as. That last part is a deliberate choice rather than a precedent: `hide` elsewhere in DoenetML suppresses rendering without touching data, and a `<binCounts hide>` still feeds a chart. A series exists only to be drawn, so a chart's totals describe the chart a reader can see — `<sum>$c.values</sum>` beside a chart with a hidden series reports what is on the page rather than a number nothing accounts for. The series itself still reports its own `values` under its own name, and hiding one does not recolor the series after it. Hiding the **chart** is a different thing from hiding its series: `<chart hide>` takes the picture off the page without emptying it, so a `<sum>` of its values written beside it still totals what the chart holds.

    A series the author did not label is announced to a screen reader as "series 2" rather than as a bare "2", which was indistinguishable from the categories and values announced on the levels either side of it. The phrase is localized, so it is not English generated in the worker.

    A stacked chart whose segments total more than a double can hold is now drawn against the top of its frame, rather than coming back from PreFigure with the overflowing part of it missing, and `displayValues` labels are drawn over every bar rather than under the segment stacked above them.

    The reference page is reorganized around this, and the sampling-simulation walkthroughs that were on it move to a new **Charting a Simulation** guide. `<chart>` also gains its first browser tests, covering the renderer hand-off, the build request, the framing, and screen-reader navigation of the series.

    Part of #437.

- 9415cc1: A reference to a list keeps the list's commas, and the whitespace an author writes around the items of a list no longer lands in front of a comma.

    `$r[1]` and `$g` showed `1234` where the composite they name showed `1, 2, 3, 4`, in the rendered list and in `text` alike. A reference that lands on a composite copies its replacements, and did so recursively down to plain components — which is what makes `$mp[1]` reach the point inside a repeat item rather than the `<setup>` beside it — but recursing that far also flattened away every composite in between, and with it the `asList` that made the replacements a list. The recursion now stops at a composite that can be a list of its own, so the reference copies that composite and the list survives; composites that cannot be a list are still recursed through, so what a reference resolves to is unchanged.

    Whitespace at the end of a list item no longer lands in front of the comma that follows it. `<group asList><group><number>1</number> </group><group><number>2</number> </group></group>` read `1 , 2` and now reads `1, 2`.

    The whitespace an author puts between the items of a list group is where the commas go, in `text` as in the rendered list. `<group asList><number>1</number> <number>2</number></group>` had a `text` of `1, , 2`; it now reads `1, 2`, and an empty composite among the items, such as a sequence of length zero, changes nothing.

    Underneath, the commas were being worked out four times over from the same data — once for the renderers, once for `text`, once for the string a `<math>` parses, and once for the FlatDast the prototype renderers read. Those four now share one implementation of the grouping, so where the commas go is decided once for all of them.

- dcab96a: A component that builds other components reports its own failure rather than
  taking the page with it.

    - A `<repeat>` over a repeat whose body holds a `<setup>` now builds the
      document. It blanked the page before, whatever the inner repeat was wrapped
      in. The inner repeat still produces nothing from each iteration, which is a
      separate question about what a reference to such an iteration means.
    - Wherever a component that produces other components fails to record the names
      of what it produced, an error now appears in its place and the rest of the
      document renders, as it already did for some such failures.
    - The same failure while the document is being used — while a component is
      changing or hiding what it produces — is now reported too. It previously went
      to the browser console only, so the change silently did not happen and nothing
      on the page said why.

- b01246e: Editor: stop warning about `<group>`, `<repeat>` and friends inside `<math>`, `<numberList>` and other containers that take one specific component type.

    These composites expand to copies of whatever the author puts inside them, so the schema cannot predict what they become and must accept them wherever their content would be accepted. `<math>1 + <group>2 3</group></math>` and `<numberList><sort>3 1 2</sort></numberList>` both work, but the editor flagged them as invalid. This affects `<group>`, `<repeat>`, `<repeatForSequence>`, `<select>`, `<module>`, `<collect>`, `<shuffle>` and `<sort>`, plus `<setup>`, which produces no replacements at all and so is now allowed anywhere. The tag completion menu offers them in those containers too.

    One known gap: the editor no longer flags `<setup>`, `<sort>` or `<collect>` alongside an `<option>` inside `<select>`, which still fails to build (#1875).

    In the other direction, `<split>` and `<intersection>` do have predictable replacement types — `text` and `point` respectively — so they are now checked against those. That widens where they are accepted (a `<point>` is welcome in more places than "any graphical component" was) while correctly rejecting `<split>` inside graphical-only containers such as `<constrainTo>`. `<sortIndices>` keeps its own `number` replacement type rather than following `<sort>`, so it is still rejected where a number doesn't belong.

- ac3b666: A point that has been dragged can be loaded again when it carries a constraint.

    A `<point>` with no coordinates of its own, held to a curve, function or similar
    object by a `<constrainTo>` or an `<attractTo>`, saved a position that the
    document could not read back. The reader saw the problem go blank, and
    because the position was already saved, it went blank on every later visit too —
    there was nothing they could do on the page to recover, while a reader who had
    not dragged the point was unaffected.
    `<endpoint>` and `<equilibriumPoint>`, which are kinds of point, behaved the
    same way.

    Saved positions now come back as the kind of value the rest of the document
    expects, so the point returns to where it was dragged.

    Closes #1939.

- baa6096: Add counting operators: `<tally>` and `<binCounts>`.

    `<count>` reports how many values a list holds. These two answer the more ordinary question asked of data — _how many of each?_ — which is the second half of any sampling activity: with them, you can say not only which subpopulation every individual landed in but how many landed in each.

    **`<tally>`** counts how many times each category appears. It is type-generic, comparing values exactly as `<sort>` does, so it counts a `<textList>` as readily as a `<numberList>`.

    ```xml
    <textList name="fruit">apple fig apple pear fig apple</textList>
    <tally name="t">$fruit</tally>   <!-- 3, 2, 1 over apple, fig, pear -->
    ```

    Name the categories with `categories` to fix which are counted and in what order; omit it and the categories are the distinct values present, in sorted order — sorted rather than first-seen, so the same data reads the same way however it arrived. Either way they read back as `.categories`, so a table or a chart is driven off the same component that did the counting. Declaring them is also what keeps a slot for the categories nothing matched: `<tally categories="1 2 3 4">` over a sample that never produced a 3 still reports a 0 in third place, so the counts stay lined up with the categories they are counts of.

    A category is read to match the values, so there is nothing to declare for it: `categories="apple fig"` counts words, `categories="true false"` counts booleans, and `categories="1/2 1"` counts halves, each still labeling its count as it was written. `type` is what bare string children are read as — `<tally type="text">apple fig apple</tally>` — and, written out, it also decides how `categories` is read.

    **`<binCounts>`** counts how many values fall into each interval between the cut points given by `bins`, which is what a histogram of a continuous quantity needs. `n + 1` cut points define `n` intervals, and they read back as `.binEdges`, so whatever displays the counts can say what interval each covers. Bare numbers are read as values, the way `<sum>` reads them, so `<binCounts bins="0 1 2">0 1/2 1 3/2 2</binCounts>` counts five of them.

    A value landing exactly on a cut point has to be counted on one side or the other, and there is no universal convention — NumPy, matplotlib and Julia close bins on the left; R, pandas and Excel close them on the right. `closed` chooses, and defaults to `"left"` (`[a, b)`), matching the class intervals of most statistics textbooks. Whichever way it points, **the outermost cut point is always included**, so neither the smallest nor the largest value is silently dropped. A value outside the outermost cut points falls in no bin, and so does a `<number>` whose content does not parse, so `<binCounts>` counts need not sum to the size of the sample. A value that is not numeric _by type_ is a different matter: a text or a boolean is something no pair of cut points could ever hold, so rather than dropping it and reporting counts that quietly mean less than they say, `<binCounts>` warns and reports 0 for every bin.

    Both are composites that create their counts fresh as `<number>` components, so `$counts[2]`, `<sum>$counts</sum>` and `<numberList>$counts</numberList>` all work on the result, and a count reads as a number wherever one is expected, including as a path index. Bins that do not describe a set of intervals, values matching none of the declared categories, and a `categories` that names the same category twice are all reported rather than left silent.

    Together with the operators already in place, a sampling simulation takes the same handful of tags whatever the size of the sample — no `<repeat>` over the draws, and one count per category however many were drawn:

    ```xml
    <numberList name="pop">30 45 12 60</numberList>
    <cumulativeSum name="cum">$pop</cumulativeSum>
    <number name="total"><sum>$pop</sum></number>

    <sampleRandomNumbers name="draws" type="discreteUniform" from="1" to="$total" numSamples="500" />
    <searchSorted name="which" target="$draws">$cum</searchSorted>
    <tally name="counts" categories="1 2 3 4">$which</tally>
    ```

    The same answer is available in one step as `<binCounts bins="0 $cum" closed="right">$draws</binCounts>`, without the intermediate list of subpopulation indices — use whichever you also want to show.

    Closes #1832.

- 9331461: A mistake in one element no longer blanks the whole document.

    - An index into a list that is empty or short right now renders as nothing and
      fills in later, instead of stopping the page. `$myList[$myChoices.selectedIndex]`
      before anything is selected is the common way to meet this.
    - A `<function>` whose formula cannot be differentiated reports no extrema, and
      `<derivative>` of one gives an empty derivative, rather than the document
      failing to build. `<function><math>1</math><numberList>3 1 2</numberList></function>`
      is one such formula.
    - A `<select>` builds when a `<setup>`, `<sort>` or `<collect>` sits beside its
      options. For a `<select>` of plain `<option>`s, which option a seeded activity shows
      is unchanged. Where the extra child itself contains something that produces variants
      — a `<select>` inside a `<setup>`, say — seeded selection used to give up and fall
      back; it now works, so such an activity can show a different option than before.
    - `<substitute>` reads its `type` the same way everywhere. `type="TEXT"` and
      `type=" text "` are the `text` they look like, and a value the element cannot
      use — misspelled, or empty — is reported once, saying what it was treated as,
      instead of twice with two different answers and a blank page.

    When a document genuinely cannot be built, the failure now says what broke
    instead of offering a retry and a reload that cannot help.

- e49a50d: A half-typed function call no longer stops the document building.

    ```xml
    $$g($$f(<math>3</math>)
    ```

    That is what `$$g($$f(<math>3</math>), 2)` looks like partway through being typed, and the editor
    parses on every keystroke — so what the reader saw was not a message about the missing
    parenthesis but a blank page. The only `)` in it belongs to the inner call, and the outer
    reference was committing to being a call on the strength of it. It now declines and
    leaves its text alone, as every other unfinished shape here does. A very long run of
    brackets or parentheses in one span of prose used to fail to parse for an unrelated
    reason, and no longer does either.

    Formatting a document no longer changes what it means.

    ```xml
    <p>$(x)hi</p>
    <p>$(x)[1]</p>
    ```

    Both came back rewritten: the first as `$xhi`, a reference to a component nobody named,
    and the second as `$x[1]`, a reference _with an index_ where the author had written a
    reference followed by the text `[1]`. `$(…)` ends a reference's path, so the parentheses
    are now kept wherever dropping them would let what follows be read as part of the
    reference — and still dropped where it could not be, so `$(x).5` and `$(x) hi` come back
    as `$x.5` and `$x hi`.

    A bad index no longer quietly stops a function reference being called.

    ```xml
    <p>$$F[$(x)[<math>3</math>]](3)</p>
    ```

    The inner brackets cannot be read as an index, which was reported. What was not reported
    is that the `(3)` had stopped being a call and was rendering as text. The call is built
    now, and the index still says what is wrong with it.

    A diagnostic about markup written between index brackets is reported once, however deeply
    nested — it used to double with each level — and no longer names components that are not
    yours. An element in brackets that turns out to be in error drew a second warning about
    invalid `<_copy>` children beside the real message; that warning is gone, and the real
    one stayed.

    Converting a v0.6 document now keeps `$(b/c).d` as a reference followed by the text `.d`.
    v0.6 read it that way — a prop access went inside the parentheses, as `$(b/c.d)` — and the
    conversion was turning it into a property access the author never wrote.

- a9828c1: Add hypergeometric, binomial, and Poisson distributions to `<sampleRandomNumbers>` and `<selectRandomNumbers>`.

    Until now the only distributions available were `uniform`, `discreteUniform`, and `gaussian`, so there was no way to sample count data without building it by hand.

    `type="hypergeometric"` counts the successes obtained when drawing `numDraws` items _without replacement_ from a population of `numTotal` items containing `numSuccesses` successes. `type="binomial"` counts the successes in `numTrials` independent trials that each succeed with the given `probability`, defaulting to a single fair trial. `type="poisson"` is determined entirely by its `mean`, which defaults to 1 rather than the 0 that `gaussian` uses, since a Poisson distribution with mean 0 always returns 0.

    The `mean`, `variance`, and `standardDeviation` properties report the exact values for each new distribution. Invalid parameters produce `NaN` for both the samples and those properties, along with a warning describing what is wrong. Those warnings are shown wherever the document's other warnings are, rather than only in the browser console; the long-standing warning about an invalid `gaussian` mean or standard deviation is now shown there too.

    Because these distributions are drawn one item, trial, or event at a time, parameters that would need more than ten million draws for a single sample are refused the same way impossible ones are, rather than leaving the page unresponsive while they ran. The limit is far above any population, trial count, or rate that arises in practice; it is there so that mistyping an extra digit reports a problem instead of freezing the activity. Parameters an order of magnitude below it are still sampled as asked, with a warning that sampling may be slow.

    A fractional `numSamples` now draws the same count from every distribution, rounding up as `uniform` always has. Alongside unusable parameters — a `gaussian` with a negative `variance`, say — a fractional count used to break the document instead of reporting `NaN`.

    Counts must also be whole numbers small enough to stay exact — up to about nine quadrillion. Past that, neighboring whole numbers stop being distinguishable, so drawing from such a population would not do what it says; it is refused rather than sampled.

    The new distributions draw with the generator's full precision rather than its default 32 bits, so a success rarer than about one in four billion — a large population with few successes, or a very small `probability` — happens as often as asked rather than being rounded up to that floor. The hypergeometric is exact for every population it accepts; a `binomial` `probability` below about one in nine quadrillion is smaller than any value a draw can take, so it occurs at that floor instead, which would take on the order of nine quadrillion samples to notice.

    A `gaussian` whose spread or center describes no distribution now reports `NaN` for `mean`, `variance` and `standardDeviation`, as the other distributions already did, instead of reporting a plausible-looking spread beside `NaN` samples; an infinite spread is recognized as unusable rather than sampled. The explanation also survives a reload, and `<selectRandomNumbers>` holds its distribution parameters fixed alongside the selection they produced.

- 93a28ab: A reference's path now carries on past an element written between its index brackets.

    ```xml
    <pointList name="pts">(1,2) (3,4)</pointList>

    <p>$pts[<number>2</number>].x</p>
    ```

    renders `3`. Until now the path stopped at the bracket and the `.x` was left as literal
    text beside the whole point. A property, a further index, or both may follow —
    `$pts[<number>2</number>].xs[1]` works the same way — and what is claimed is exactly what
    a written-out path would have claimed, so a space or a stray dot still ends the reference
    where it always did.

    Editor support inside the brackets has caught up. With the cursor in an element written
    there, tag and attribute completion and the help panel work again, a reference written
    there resolves, and a name given to that element can be referenced from the rest of the
    document.

    An invalid attribute on an element in an index now names the component as written. A lone
    `<number>` between the brackets is converted to a whole number on the way through, and the
    error reported that conversion's `<integer>` — a component the author never wrote.

    A reference whose index cannot be worked out now reports instead of stopping the document.

    ```xml
    <numberList name="myList">100 300 200 50</numberList>
    <indexOf name="io" tolerance="1e-6" target="100">$myList</indexOf>

    <p>$myList[$io]</p>
    ```

    `tolerance` is not an attribute of `<indexOf>`, which was already reported — but the
    reference then failed outright and the reader got a blank page with the explanation lost
    along with it. The mistake is now shown, the rest of the document renders, and the
    reference says why it came up empty. A computed index on a function reference that is then
    called, as in `$$f[$k](3)`, stopped the document the same way and no longer does.

    An element index on a function reference that is then called now works, where it was
    previously left as literal text with a warning.

    ```xml
    <group name="fs">
      <function variables="x">x^2</function>
      <function variables="x">x^3</function>
    </group>
    <numberList name="powers">2 3</numberList>

    <p>$$fs[<indexOf target="3">$powers</indexOf>](3)</p>
    ```

    renders `27`. An index written before a function reference's arguments picks which
    function to call, so this asks the same question `$$fs[2](3)` does, with the position
    worked out rather than written down. `$$fs[$i](3)` was what stopped the document before,
    and it is what made this shape unsafe to accept.

    A function reference written as another's argument is now called wherever it sits, not
    only in the last position.

    ```xml
    <function name="f" variables="x">x^2</function>
    <function name="g" variables="a b">a+b</function>

    <p>$$g($$f(<math>3</math>), 1)</p>
    ```

    renders `10`. It rendered `3 x² + 1` before: an element written among a call's arguments
    is what makes that call need reassembling after the fact, and only the final argument was
    being reassembled, so the inner call never happened. Written last —
    `$$g(1, $$f(<math>3</math>))` — the same call has always worked.

    Two shapes gained a warning they should always have had. Brackets written after a function
    reference's arguments cannot index, and `$$f(3)[<number>1</number>]` has said so for a
    while — but `$$f(<math>3</math>)[<number>1</number>]` and
    `$$fs[<number>2</number>](3)[<number>1</number>]` said nothing at all. All three now give
    the same reason.

- b98fe49: An element can now be written between a reference's index brackets.

    ```xml
    <numberList name="myList">100 300 200 50</numberList>

    <p>$myList[<indexOf target="100">$myList</indexOf>]</p>
    ```

    renders `100`. Until now the element there was silently dropped as an index: the
    reference expanded in full, the brackets survived as literal text, and the element
    rendered its value between them — `100, 300, 200, 50[1]` — with nothing reported.

    Any element works, not just `<indexOf>`, and the brackets may hold a mixture of text,
    references and elements the way `$myList[$k + 1]` already could. What is written
    between the brackets sees the rest of the document, so a reference in there resolves
    as it would anywhere else — `$myList[<indexOf target="$wanted">$myList</indexOf>]`
    finds `$wanted` — and the element is not rendered where it was written. Naming the
    element and referencing it — `<indexOf name="io" …/>` then `$myList[$io]` — is still
    the better form when the same position is wanted more than once, and is the way to
    reach a property after the index, as below.

    One more shape is left alone for a different reason: an index on a function reference
    that is then called, as in `$$f[<number>1</number>](3)`. An index there picks which
    function to call rather than part of what it returns, and a computed one is not
    supported, so the brackets stay literal and warn rather than failing to build. To index
    what a call returns, give the result a name and index that.

    Two rough edges to know about. A reference's path stops at the index, so
    `$pts[<number>2</number>].x` renders the point and a stray `.x` rather than the
    x-coordinate; name the element and write `$pts[$i].x` for that. And editor support
    inside the brackets lags: once the brackets balance, attribute and tag completion and
    hover no longer see the element between them, though while they are still unbalanced —
    which is most of typing — it is an ordinary child and the editor behaves as usual.

    Three shapes still cannot take an index, because the reference has already ended before
    the brackets: `$(x)[…]`, where the closing paren ended it, `$$f(1)[…]`, where the
    argument list did, and `$x{z}[…]`, where a `{…}` block did. They still render the
    element between literal brackets, as they always have, but each now warns and says what
    to write instead — for `$(x)[…]` give the element a name and write the index inside the
    parentheses, as `$(x[$idx])`, and for `$$f(1)[…]` give the result of the call a name and
    index that.

    For `$x{z}[…]` the remedy is to delete the braces, because **`{…}` written after a
    reference is not v0.7 notation.** It is left over from v0.6. The parser still accepts
    it, but nothing downstream reads it: whatever is written inside has no effect at all.

    ```xml
    <number name="x">7.123456789</number>

    <p>$x{displayDigits="8"}</p>                     <!-- renders 7.12      -->
    <p><number extend="$x" displayDigits="8" /></p>  <!-- renders 7.1234568 -->
    ```

    Attributes belong on an element, as the second line shows — which is what the v0.6 to
    v0.7 converter already produces, so upgraded documents are unaffected and this is only
    a trap for v0.7 written by hand. Note that only the index case says anything: a `{…}`
    block on its own is still discarded silently, and the notation is expected to be
    removed in a future version.

    Writing an element as a function reference's argument — `$$f(<math>3</math>)` — no longer
    stops the document. It parsed correctly, but registering the names in it hit a node
    whose parent was the reference rather than an element, and the document failed to load.

    A comment written among those arguments no longer renders. `$$f(<!-- c --><math>3</math>)`
    showed `9 c²` — the comment's own words arrived as content and were read as maths — and
    an XML instruction leaked the same way. Both are now removed before the document is
    built, as they already were everywhere else, while still surviving a reformat.

- c874e0d: Keep an index inside an attribute such as `target` pointing where it did when the content holding it is copied.

    Copying content whose attribute references something by index, as in

    ```xml
    <numberList name="m">11 22 33 44</numberList>

    <repeatForSequence from="2" to="3" valueName="i" name="items">
      <updateValue target="$m[$i]" newValue="99" type="number" />
    </repeatForSequence>

    <repeat for="$items" valueName="v">$v</repeat>
    ```

    lost the index in the copy: the two buttons written by the `repeatForSequence` set `m[2]` and `m[3]` as intended, but the copies the `<repeat>` made rendered as buttons with no target and did nothing when pressed, warning "No referent found for reference: `$m[$i]`". Where the `<repeat>` also named its items `i`, evaluating such a copy raised "Something went wrong as path index is not an integer" instead.

    An index inside a reference in content already followed its copy; one inside a reference in an attribute now does too, so each copied button changes the entry of `m` the button it was copied from changes. That holds however the content was copied — by a `<repeat>`, by a `<collect>`, by a `<shuffle>`, or by an `extend` of an enclosing section — and for the other attributes that take references: a copied `<ref to="$m[$i]">`, for one, now links to the entry the reference it was copied from links to.

- 7ffbbf5: Recognize an index written inside a reference in two places that were quietly dropping it.

    `referencesAreResponses` now records the input an index names when that index is itself a reference, or an expression written around one such as `$inputs[$i - 1]`:

    ```xml
    <setup><group name="inputs"><mathInput name="a" /><mathInput name="b" /></group></setup>
    <repeat name="r" for="1 2" valueName="i">
      <answer>
        <award referencesAreResponses="$inputs[$i]"><when>$inputs[$i] = 1</when></award>
      </answer>
    </repeat>
    ```

    Written with a literal index — `$inputs[1]` — an award like this recorded the response all along. Written with `$i`, it graded correctly but stored nothing: `currentResponses` and `submittedResponses` came back empty, with no warning, so a question scored right and kept no answer. Inside a `<repeat>`, where the index is the iteration value, `$i` is the only thing there is to write.

    The two writings of the index need not match letter for letter, only land in the same place: `referencesAreResponses="$inputs[$holder.i]"` matches a `<when>` that says `$inputs[$i]`.

    An index that cannot be applied is now reported when it is written in a `target`. `<updateValue target="$p.styleDescription[1]" />` names an index on a property that is not a list, and said nothing at all; the same reference in `extend` or in ordinary text has always warned `Cannot reference index $p.styleDescription[1]`. The warning arrives when the target is read — on the press for `<updateValue>`, at once for a running `<animateFromSequence>` — which is where those components' other target warnings already arrive.

    Closes #1845. `<callAction target="$p.styleDescription[1]" />` remains silent and #1565 stays open for it: it rejects any property in a `target` before an index is ever applied, so it needs a message about the property rather than this one about the index.

- c5f39d5: Read a list operator's bare string children as what they look like, instead of refusing them.

    `<sort>d a b</sort>` rendered nothing at all. So did `<tally>apple fig apple</tally>`, `<shuffle>d a b</shuffle>`, and every other component that reads its children as a list of comparable values. Each reported that a `type` attribute was required, ignored the string, and produced an empty result — for markup that says exactly what it means.

    They are now read by their content: every whitespace-separated piece naming a number makes the list numeric, and anything else makes it text.

    ```xml
    <sort>10 2 1</sort>          <!-- 1, 2, 10   — ordered by value -->
    <sort>d a b</sort>           <!-- a, b, d    — ordered alphabetically -->
    <sort>10 2 x</sort>          <!-- 10, 2, x   — one word, so all text -->
    <tally>apple fig apple</tally>
    ```

    This is the rule the values already followed when they arrived as components: `allAreNumeric` is true only when every value is numeric, and a single text among numbers sends the whole list to a text comparison. Applying it to bare strings means an author who writes `1 10 3` and an author who references a `<numberList>` get the same answer.

    A piece names a number when Doenet's own math parser works one out of it, so `1/2`, `2^3`, `sqrt(4)`, `pi` and `min(1,2)` all count, and `x`, `2x`, `true` and `NaN` do not. JavaScript's numeric literals are not consulted, so `1e5` and `0x10` are words here: scientific notation has to be asked for and is spelled with a capital `E`, and hexadecimal is not DoenetML notation at all. An author who wants an exponent read writes `<mathList parseScientificNotation="true">1E3 2 5E2</mathList>` and references it.

    `type` is now an override rather than a requirement, for when the look is misleading — `007 008` counts the numbers 7 and 8, and `type="text"` keeps the leading zeros. It still governs only bare strings; a referenced component keeps the type it already has.

    A `type` naming something that is not one of the four is now reported and then **dropped**, so the string children are read exactly as they would be with no `type` at all. It used to be replaced with `math`, so `<tally type="txt">apple fig apple</tally>` read its three words as maths and reported its categories as `a p p l e` and `f i g`. This covers the string children only: `categories` and `target` resolve an invalid `type` separately and still replace it, so `<tally type="txt" categories="apple fig">` counts nothing either way.

    Two diagnostics are retired in place and one is added: `doenet-w0013` asked for a type nothing needs any more, and `doenet-w0014` named a `math` fallback that no longer happens. `doenet-w0145` replaces the second and says what now occurs.

    Affects `<sort>`, `<shuffle>`, `<sortIndices>`, `<tally>`, `<argMin>`, `<argMax>`, `<indexOf>` and `<searchSorted>`. Only `<sort>` and `<shuffle>` have shipped, and two existing documents change:

    - One that mixes a reference with a bare string. `<sort>$mi 3</sort>` used to sort the reference alone and drop the `3`; it now sorts both.
    - One with a `type` that is not one of the four. Those strings used to be read as maths, so `<sort type="txt">1/2 2 1</sort>` rendered `1/2, 1, 2` and now renders `0.5, 1, 2`, and `<sort type="letters">d a b</sort>` produces text rather than maths, so `.latex` on an item no longer resolves. Both already reported the type as invalid.

- bb9c5a2: Fix two defects in the automatic commas placed between the replacements of a list composite.

    A `<math>` containing a list next to a component froze the document. To decide whether the comma-separated list needs parentheses around it, the core looks at what sits on either side of it, walking past whitespace to find it — but that walk never advanced its index, so it never ended when the neighbor was a component rather than a string. `<math><number>3</number> <numberList>1 2</numberList></math>`, and the same with the list first, both hung.

    Commas also appeared around a replacement that cannot be a list item, whenever the composite was not the first thing in its container. A composite holding something that can't be part of a list — a `<me>`, say — is shown without commas, but the record of which replacements are eligible was kept in step with the parent's children rather than with the composite's own, so the answer slid by however far the composite sat from the start. `<p><group asList><numberList>1 2</numberList><me>x</me></group></p>` was correct while `<p>lead <group asList><numberList>1 2</numberList><me>x</me></group></p>` was not.

- d7b0338: Add list operators: cumulative scans and index-returning operators.

    Ten new components in two families. Until now every math operator reduced a list to a single value — `<sum>`, `<min>`, `<mean>` — so nothing turned a list into another list, and nothing reported a _position_ within one.

    **Cumulative scans** map a list to another of the same length: `<cumulativeSum>`, `<cumulativeProduct>`, `<cumulativeMin>`, `<cumulativeMax>`, and `<differences>`, which is one shorter and undoes `<cumulativeSum>` apart from its first value. They accumulate numerically when every input is a number and symbolically otherwise, so `<cumulativeSum>x y z</cumulativeSum>` gives `x, x+y, x+y+z`. The result is an ordinary list: `$cum[3]`, `<sum>$cum</sum>` and `<numberList>$cum</numberList>` all work on it, and rounding attributes pass through to each value.

    **Index-returning operators** report a position rather than a value: `<argMin>`, `<argMax>`, `<indexOf>`, `<searchSorted>` and `<sortIndices>`. Indices are 1-based to match `$list[1]`, and `0` means "no such element". They order values exactly as `<sort>` does: numerically when every value is numeric, alphabetically otherwise. Because DoenetML already indexes by reference, a returned position composes with any list in the document: with `<argMax name="best">$scores</argMax>`, the top scorer is `$names[$best]`. `<sortIndices>` accepts everything `<sort>` accepts, including `sortByProp`, so `$names[$perm[1]]` orders one list by another list's ordering.

    The `target` of `<indexOf>` and `<searchSorted>` is a _list_, and the result has one position per target. A single target still reads as a single index, so `$pop[$which]` works as before, but a thousand targets are searched by one operator rather than a thousand. That is what makes sampling from a weighted population three lines, where a `<repeat>` stops being practical long before the sample is interesting:

    ```xml
    <numberList name="pop">30 45 12 60</numberList>
    <cumulativeSum name="cum">$pop</cumulativeSum>
    <number name="total"><sum>$pop</sum></number>
    <sampleRandomNumbers name="draws" type="discreteUniform" from="1" to="$total" numSamples="500" />
    <searchSorted name="which" target="$draws">$cum</searchSorted>
    ```

    Two existing behaviors change. `<sort>` and `<shuffle>` no longer force an explicit `type` onto reference children, which used to fuse a referenced list into the single string it renders as: `<sort type="text">$names Zoe</sort>` now sorts four names rather than the two values `"Ann, Cal, Bob"` and `"Zoe"`. The one thing this removes is coercing a reference to a different type. And `<sort type="boolean">true false</sort>`, which silently rendered nothing at all, now orders booleans as text, putting `false` before `true`.

    `<searchSorted>` requires the list it is given to be in ascending order, and checks that it is. Out of order, it reports `0` instead of a position and warns, rather than returning a number that looks like a position but describes no arrangement of the list. Equal neighbors are in order — a run of them is what `side` is about — and a value that compares with nothing, such as a number that does not parse, neither confirms nor refutes the order and is passed over — the position reported steps over such a value rather than dropping it, so it still comes after everything the target sorts above. `<indexOf>` asks only whether a value is present, so it searches any list at all.

    Getting a `0` out of an index operator is reported when it means the question could not be answered: omitting `target` is a warning, unsorted values for `<searchSorted>` is a warning, and having no values to look through is an info message. A target simply absent from the list is not reported — that `0` is what `<indexOf>` is for.

    The `type` attribute of `<sort>`, `<shuffle>` and the five index operators now declares the values it accepts — `number`, `math`, `text` and `boolean` — so the editor offers them and anything else is flagged as it is written. The set is unchanged; it was simply never declared. `<sort>`, `<shuffle>` and the sequence components (`<sequence>`, `<selectFromSequence>`, `<repeatForSequence>`, `<animateFromSequence>`) now highlight the few attributes that define what they do, so the editor and the reference pages lead with those.

    Closes #1816. Closes #1817. Closes #1823. Closes #1831. Closes #1945.

- 2813fcc: Keep the parentheses on a reference when a letter, digit or underscore follows it and
  would otherwise be read as part of the name. Printing DoenetML no longer turns `$(x)_0`
  into `$x_0`, which meant something different.
- 0281713: Add `<sampleMultivariateRandomNumber>`, which draws a vector-valued random number.

    Every existing sampling component produces numbers that are independent of one another. This one draws a single sample whose numbers are drawn _together_: `numInCategories` describes a population split into categories, `numDraws` items are drawn from it without replacement, and the component expands to one number per category giving how many of the drawn items came from each. The counts always sum to `numDraws`.

    ```doenet
    <p>An urn holds 5 red, 3 blue, and 2 green marbles. Draw 4 without replacement:</p>
    <p><sampleMultivariateRandomNumber name="draw" type="hypergeometric" numInCategories="5 3 2" numDraws="4" /></p>
    <p>Red: $draw[1], blue: $draw[2], green: $draw[3]</p>
    ```

    The `numCategories`, `numTotal`, `means`, and `variances` properties describe the distribution, and the `resample` action draws a fresh set.

    `type` accepts only `hypergeometric` so far, and is required rather than defaulting to it. It is unlikely to remain the most natural default — a joint normal distribution is the more usual multivariate one — so naming the distribution in every document means adding others later cannot change what an existing document does.

    Invalid parameters produce `NaN` for the samples and for `means` and `variances`, along with a warning describing what to change; `numCategories` and `numTotal` go on reporting the population the component read. Because each category is drawn in turn, parameters that could need more than ten million random draws for a single sample are refused the same way, instead of leaving the page unresponsive while they ran.

    Counts must be whole numbers small enough to stay exact — each category, the population they add up to, and `numDraws` all up to about nine quadrillion. Past that, neighboring whole numbers stop being distinguishable, so drawing from such a population would not do what it says; it is refused rather than sampled.

    Each category's count is drawn as a hypergeometric against the part of the population not yet accounted for, so the whole vector is drawn exactly, with no smallest probability it rounds away, for every population accepted.

- 279b2b6: Stop two core traversals from taking exponential time when composites nest inside one another.

    A repeat whose iterations refer to the previous iteration, as in

    ```xml
    <numberList name="vals"><sequence from="1" to="16" /></numberList>

    <repeatForSequence from="1" to="16" valueName="i" name="cumSums">
      <number><conditionalContent>
        <case condition="$i=1">$vals[1]</case>
        <else>$cumSums[$i-1] + $vals[$i]</else>
      </conditionalContent></number>
    </repeatForSequence>
    ```

    hung the document rather than loading it. At 8 iterations it took 4 seconds and at 10 it took 3 minutes, with each further iteration multiplying the cost by about four, so the 16 iterations above would have needed several days.

    The cost was not in evaluating the recurrence. Components form a directed acyclic graph rather than a tree: a composite's replacements are spliced in as children of the composite's parent while the composite goes on pointing at them as replacements, so the same component is reachable along several paths. Each iteration of the repeat above adds a `<conditionalContent>` → `<group>` → copy chain, which makes the previous iteration reachable four ways, and two traversals walked every path separately:

    - `allPotentialRendererTypes`, which collects the renderers a document may need to load, recursed into children and into replacements. It now walks each component once, which loses nothing because every path contributed to the same set of renderer types.
    - `ancestorsIncludingComposites`, used when propagating dependency blockers, walked up both the parent chain and the chain of the composite a replacement came from — chains that converge on the same ancestors. It now remembers the ancestors it has already worked out for a component.

    The renderer types collected are unchanged. The example above loads in a few seconds, and cost now grows with the number of components rather than exponentially.

    Documents that nest composites only a few deep — the overwhelming majority — were never affected and are unchanged.

- 232baf3: Upgrade the bundled PreFigure runtime from 0.6.7 to 0.7.6.

    Nothing a Doenet author writes behaves differently. The upgrade was checked
    against the parts of PreFigure the renderers actually depend on, and they are
    unchanged: every element and attribute the graph and chart renderers emit is
    still accepted, `alignment_displacement` — which fixes where a label or legend
    sits relative to its anchor — is byte-identical, and the legend's geometry
    (`outer_padding`, `vertical-skip`, the key width and the box width formula) is
    the same. The `fill-pattern` vocabulary is unchanged, so patterned fills keep
    their meaning.

    What is new upstream is mostly elsewhere: circuit diagrams, an adapter schema,
    and `hticks`/`vticks` for controlling tick marks, none of which Doenet emits
    yet. Two changes are worth having. `annotations.py` now skips comments and
    processing instructions rather than trying to annotate them, which is a class
    of crash rather than a cosmetic fix. And the MathJax label extraction now
    resolves its XPath in the XHTML namespace, which is how labels are found at
    all when the label tree carries one.

    Two schema definitions were also relaxed: `coordinates` and `group` moved from
    an interleave of element groups to a free choice of them, which permits the
    mixed ordering our diagrams already emit.

    The chart and graph renderers reserve their margins from measurements taken
    against a real PreFigure render — how wide a legend's key is drawn, how wide a
    character is at 14px. Those measurements were taken at 0.6.7 and none of the
    constants behind them moved in 0.7.6, so no margin needed recalibrating. The
    opt-in live suites (`RUN_LIVE_PREFIGURE_VALIDATION=1`) measure the drawn
    geometry rather than predicting it, and are the check to run against the build
    service once it is upgraded to match.

- c7803ee: Finish resolving a reference that indexes into a repeat nested inside another repeat.

    With the repeats inside a `<p>` or any other element, a reference to an inner item written directly in the document dropped its last index. `$a[2][1][3]` and `$a[2].b[3]` returned the whole inner repeat — all three of its items rather than the third — and `<number extend="$a[2][1][3]" />` written that way came out as `NaN`, since it was extending three items rather than one. The same references written inside a `<p>` of their own, or as the content of a `<number>`, were already correct: those are resolved after the repeats have expanded, and so never passed through the intermediate state that got stuck.

    A reference resolved before the repeat it indexes into exists gets a provisional answer, to be resolved again once that repeat expands. The second resolution did run and did find the right component, but the reference kept the component it had been paired with the first time: the flag marking it as mid-resolution was left set when an attempt gave up early, and while that flag is set the reference is never told to rebuild what it points at. The flag is now cleared however the attempt ends.

- ae0b2c9: Stop warning that a repeat's `valueName` has no referent when a reference lifts it out of the repeat.

    Referencing one iteration of a repeat, as in

    ```xml
    <repeatForSequence from="1" to="5" valueName="i" name="xiValues">
      <number>$i</number>
    </repeatForSequence>
    <m>x_3 = $xiValues[3]</m>
    ```

    copies the iteration's `<number>` — and the `$i` inside it — to where the reference appears. The copy was then re-resolved from where it landed, and `i` lives inside the repeat, invisible from the `<m>`, so the document reported "No referent found for reference: `$i`" even though the reference had resolved and the value showed correctly. The warning went away if the reference or the `<number>` wrapper was removed, which is what made it look spurious.

    Re-resolving from where a copy lands is what lets each iteration of a repeat bind `$i` to its own value, so that stays. A copy that lands somewhere the name is out of scope now falls back on resolving the reference where the component it shadows sits — which is where the reference came from and still points — and keeps falling back however many times the reference has been copied, so referencing the `<m>` above stays quiet too.

    A reference that resolves nowhere still reports the same warning it always did, at the same place.

    Closes #1424.

- 6dd9fce: Stop a repeat's `valueName` from capturing a same-named reference inside an index of the items it repeats over.

    Repeating over iterations that index something by the iteration value, as in

    ```xml
    <mathList name="popSizes">1163 1164 292 290</mathList>

    <repeatForSequence from="1" to="4" valueName="i" name="countByPop">
      <round>$popSizes[$i]</round>
    </repeatForSequence>

    <repeat for="$countByPop" valueName="i">$i</repeat>
    ```

    took the whole document down with "Something went wrong as path index is not an integer". A repeat names each item it creates after its `valueName`, so the `<round>` copies here are named `i`; the `$i` inside `$popSizes[$i]` that each copy carried then found the copy it sits inside rather than the iteration value it was written to mean. Indexing by the component the index belongs to is circular, so the index came out an error rather than an integer, which is a state the reference machinery treats as impossible.

    A reference copied inside a path index now shadows the one it was copied from, the way a copied child does, and a reference that resolves onto a component containing it now prefers a candidate origin that resolves elsewhere. Together those keep the copied `$i` pointing at the iteration value it named in the original.

    A reference that means its own container and has nowhere else to resolve from, such as the `$P` in `P`'s own label, still resolves the way it did.

    An index written inside an attribute rather than inside the content — the `$i` of `<updateValue target="$m[$i]" />` — is not covered. Copying content that holds one still loses the index, as it did before.

- b4334a5: Report the answers, not the weights, on a section-wide check-work button whose answers all carry `weight="0"`.

    A container worth no points is credited in full — that is how a reader gets credit for a document that asks nothing of them, and how a section with no answers stops blocking a `<cascade>`. A section whose answers all carry `weight="0"` was falling under that rule, so its `sectionWideCheckWork` button turned green and read "Correct" however the answers had been filled in, and colored every answer under it green. The button and the coloring now weigh those answers equally: a wrong answer reads "Incorrect", one right of two reads "50% Correct". A zero-weight subsection inside a weighted one is read the same way, so its answers reach the enclosing button in place of its full marks.

    Scores are unchanged. A section holding no answers is still credited in full, a zero-weight answer beside a weighted one still counts for nothing, and the credit reported for the section, for the document, and to a `<cascade>` deciding whether to advance is exactly what it was.

- f1bb837: Editor: report a `<series>` written outside a `<chart>`, and stop reporting a narrowed child merely for being wrapped in a composite.

    A `<series>` means nothing outside a `<chart>`, but the schema had it inheriting from `_base` and so accepted it at the root of a document, in a `<section>`, and in every other container that takes arbitrary content — where it would be built, drawn by nothing, and never mentioned. It is now narrowed to the one element whose child groups name it, so the editor says "Element `<series>` is not allowed inside of `<section>`" where the mistake was made, and tag completion stops offering it where it cannot go.

    That narrowing is the mechanism `<shortDescription>` already used, and it had a matching gap: a component narrowed this way no longer reaches the `_base` that a content-transparent composite's child groups are written in terms of, so `<chart><repeat><series>…</series></repeat></chart>` was reported as a series in the wrong place — as `<chart><group><shortDescription>…</shortDescription></group></chart>` already was. A composite that takes arbitrary content and expands to copies of it is accepted wherever its container accepts children, and by the same argument it now accepts whatever its container would have. Building one series per group of the data is exactly what a `<repeat>` is for. A composite that takes named children instead — `<select>`, which takes `<option>`, and `<collect>`, which takes none — is left alone, so the editor still reports anything else written inside one.

    Part of #437.

- d28c0c3: A `<spreadsheet>` now shows which of its cells are header cells and which cannot be edited.

    `header` on a `<row>` inside a `<spreadsheet>` draws that row's cells in bold — the
    attribute already marked a header row inside a `<tabular>`, but a spreadsheet ignored it.
    It is emphasis only: a header row is edited like any other, and it is left on the ordinary
    cell background so that it is not confused with the grid's own `A`, `B`, `C` and `1`, `2`,
    `3` labels.

    ```xml
    <spreadsheet minNumRows="3" minNumColumns="3">
      <row header><cell>Name</cell><cell>Type</cell></row>
      <row><cell>Gandalf</cell><cell>wizard</cell></row>
    </spreadsheet>
    ```

    `fixed` on a `<cell>` now makes the grid refuse the edit rather than take it back. The cell
    is greyed and clicking it opens no editor, though it can still be selected and copied. Until
    now a fixed cell looked and behaved like any other until the user pressed enter, at which
    point their typing reverted with nothing said. `fixed` on a `<row>` covers that row's cells,
    and `fixed` on the `<spreadsheet>` itself makes the whole grid read-only, including the
    positions no `<cell>` fills.

    Marking up the text inside a cell — `<em>`, `<alert>` — still has no effect, since a cell
    contributes only its text to the grid. `header` is how a row is set apart.

    A header row is announced as a header, not only drawn as one: its cells carry the
    `columnheader` role, which is what a `<tabular>` says by rendering a header cell as a `<th>`.
    Handsontable draws every data cell as a `<td>`, so without it a screen reader met a header row
    as ordinary data.

    PreTeXt export marks an authored header row with `header="yes"`, alongside the generated
    `A`, `B`, `C` row that already carried it — PreTeXt allows a `<tabular>` more than one header
    row. It is necessarily coarser than the grid, since `header` belongs to the row: a header row
    narrower than the grid marks its empty remainder too.

- 7b93b42: `<summaryStatistics>` now summarizes values written in the document, and is available to authors.

    It was excluded from the schema, autocomplete and the reference docs, with a comment saying it would stay that way "until the data-source story is implemented" — its only input was a column of a `<dataFrame>`, and a data frame could only load a CSV over a URL. So it could not see data that lives in the document, which is where a simulation's data lives.

    The data-source story has a much smaller answer than a data-frame platform: **the data can just be in the document.**

    ```xml
    <numberList name="scores">72 91 65 88 79 91 84</numberList>

    <summaryStatistics name="stats">$scores</summaryStatistics>

    <p>The mean is $stats.mean and the median is $stats.median.</p>
    ```

    Every statistic is a readable property as well as a table cell, so a sentence and the table cannot disagree. Values that are not numbers count as missing and are left out, which is why `count` reports how many values were usable rather than how many were given.

    Bare numbers work as children, so `<summaryStatistics>4 9 2</summaryStatistics>` summarizes three values without wrapping each in a `<number>`. They are read as `<sum>` reads them, so a bare `1/2` is half rather than nothing.

    `statisticsToDisplay` chooses the columns. `default`, `all` and `fiveNumberSummary` name a set of statistics rather than excluding the ones written beside them, so `statisticsToDisplay="default sum"` shows the standard selection _and_ the sum; whatever order they are asked for in, the columns appear in a fixed order. `fiveNumberSummary` is the minimum, quartiles, median and maximum — the five values a box plot draws, named so a document can say what it means rather than list five statistics.

    **The `source`/`column` data-frame path is removed rather than kept.** It could not have worked: `sourceName` depended on a `dependencyType` of `attributeTargetComponentNames`, declared through an attribute option `createTargetComponentNames`, and neither name exists anywhere else in the codebase — no dependency type is registered under it. Because `sourceName` was defined unconditionally, _every_ use of `<summaryStatistics>` threw while its dependencies were built, whether or not a `source` was given. The component has never run. Summarizing a data frame can come back with the data-frame story, written against dependency types that exist; `<dataFrame>` itself is untouched and still excluded.

    Four further things that could only surface once the component ran at all:

    - The statistics are plain numbers, but they were passed to `roundForDisplay`, which takes and returns math-expressions — it threw, and would have handed the renderer an `Expression` to put in a table cell. They are now lifted into an expression for rounding and rendered back to a string.
    - `count` was rounded along with everything else, so `displayDigits="3"` would have reported 1234 observations as 1230. A count is an exact tally and is no longer rounded, while every other statistic rounds in the table and in a reference to it alike.
    - An empty list reached `sum`, which reduces without an initial value, and `Math.min`, which answers `Infinity` for nothing. Reachable now that children supply the data — a `<repeat>` that produced nothing — so every statistic but `count` reports nothing rather than failing.
    - `padZeros` and `avoidScientificNotation` were accepted as attributes but had nothing to act on: the rounded value went to the table with no display parameters written out with it, so `displayDecimals="3" padZeros` would have shown a mean of 1.5 as `1.5`, and `avoidScientificNotation` would have left a small mean in scientific notation. Both now apply, alongside `displayDigits`, `displayDecimals` and `displaySmallAsZero`.

    The table itself is drawn for the first time, so it is drawn properly: its cells take the spacing `<tabular>` gives its own, a rule separates the headings from the values, and the caption is the table's `<caption>` — its accessible name — rather than a paragraph that happens to sit above it. It had declared a border color and a border radius that nothing could apply: `border-color` is not inherited, so a color declared on the `<table>` never reaches a cell, and a border radius does nothing on a table with collapsed borders. The rule under the headings now carries the theme color itself.

    Also removed: `byCategoryColumn`, an attribute that was declared but never implemented; and the renderer's `width`/`height` styling, read from state variables the component does not define, so both were always `undefined`. The caption no longer names a column, since there is no longer a column to name. Every one of its 346 translations was written around that column name, so all of them are retired with it: a reader in another language sees the English caption until it is translated again.

    The `statisticsToDisplay` values — `default`, `all`, `fiveNumberSummary`, and the twelve statistics — now reach autocomplete and the reference page, which the component's own comment noted they did not.

    Closes #1834.

## 0.7.26

### Patch Changes

- 5872790: A `handGraded` answer no longer stops a `<cascade>`, and no longer holds a
  section's title banner gray.

    A hand-graded answer keeps a credit of 0 until an instructor grades it, which
    happens well after the reader is done with the document. A cascade step
    containing one therefore never reached full credit, and the reader was left
    there with no way forward however much they wrote.

    Such an answer now counts as complete as soon as the reader submits a response
    that is not blank; submitting an untouched input does not count, except for a
    `<booleanInput>`, whose unchecked box is itself an answer. The same rule colors
    the title banner of a `boxed` or `collapsible` section, so a section whose
    questions have all been answered shows as completed rather than waiting for a
    grade the reader cannot see.

    The new `completedColorRequiresCredit` attribute opts a section's banner back
    into waiting for the real credit, and is inherited by the sections within it.
    It affects only the color, never when a cascade advances. Either way the
    reported `creditAchieved` is unchanged — a hand-graded answer is still awaiting
    its grade.

- fd6ce8f: An attribute that refers back to the component it is on is reported as a
  circular dependency instead of hanging the page.

    `<selectFromSequence name="a" from="1" to="10" numToSelect="2" exclude="2$a[1]"/>`
    asks for a selection that cannot be made until the exclusion is known, and an
    exclusion that cannot be evaluated until the selection is made. The two chased
    each other — no warning, no error, the tab growing until it ran out of memory —
    and the same happened for any attribute written in terms of the component's own
    values: `<sequence name="a" from="1" to="10" exclude="$a[1]"/>` among them, and
    the matching shapes on `<select>`, `<repeat>`, and `<conditionalContent>`.

    Doenet had recognized the cycle all along and raised its usual error naming the
    components involved; the error was being dropped rather than reported, because
    the step that raised it was started and never waited for. It is waited for now,
    so the cycle is reported.

    The report arrives as the document's failure, which is what a circular
    reference has always done — `<math name="m">$m</math>` fails a document the
    same way. Confining the report to the component at fault, as a composite that
    reports a cycle in its own replacements manages to, is left for later.

- b70a5c6: The context-sensitive help explains what a `width` or `height` accepts.

    With the cursor on one of these attributes, the help panel now lists the forms its value
    may take — `600`, `600px`, `6in`, `450pt`, `15cm`, and, for a width, `50%` —
    along with a note naming the unit each carries. Each attribute is offered only
    what it honors: a height gets the absolute forms, since a percentage there has
    no page height to measure itself against, and a `<sideBySide>` width gets the
    percentage, since it divides a row into shares. The `width` of a `<graph>`,
    `<image>` or `<video>` is marked as choosing the nearest `size` preset rather
    than being used exactly.

    The panel keys off the attribute's type rather than its name, so every attribute
    taking a single size is covered. A size default also reads as `120px` now,
    instead of as the internal `{"size":120,"isAbsolute":true}` — in the reference
    tables as well as the panel.

- c39ee37: Offer a retry when a document's core cannot be started.

    The failure pane advised reloading the page, which is the wrong advice on the page that produces most of these failures: a section that starts many documents at once on a slow device. Reloading restarts all of them, and the reader who tried it was worse off the second time.

    A failed document now offers **Try again**, which starts that one document over — a fresh saved-state load and boot ladder, without reloading the page or re-parsing the bundle — and shows that it is working rather than leaving a blank pane while it boots. The message beside the button leaves out the reload advice, and still names contention when that is what the failure is attributable to.

    The offer is made once per document. A retry that fails too is shown the previous message, whose advice to reload is by then the honest next step, and no further button — so the reader is never left clicking at a document that will not start. A viewer handed a different document — an editor recompile, a host moving on to the next activity — starts the count over.

    Both panes are announced now, since a reader who cannot see them is otherwise told nothing about what their click did: the button removes itself when clicked, so the "Initializing…" pane that replaces it reports politely that the retry is working, and the failure pane interrupts the way a failed renderer already does.

    A message raised while a document was still starting no longer outlives it: a host that reports it cannot produce the saved state puts its message where the document would be, and a document that then starts is no longer left behind it.

    A boot-scheduling host needs no changes to keep up: a retry that succeeds reports `initializedCallback` as any boot does, which is what clears the `failed` mark the `@doenet/standalone` coordinator put on the activity, and a retry that fails reports `coreStartFailedCallback` again.

- 59a59e0: Editor: keep offering element names when the character after the cursor cannot be part of a tag name.

    Typing `<` opened the element menu, and typing the first letter of the tag name emptied it, whenever the character immediately following the cursor was one that ends a tag name, such as `}`, `{`, `)`, `]`, `$`, `&`, `%`, or `\`. The menu now stays open and filters by what has been typed, as it does when nothing follows the cursor.

    The case that surfaces this is a tag typed inside a brace group of typeset math, such as an input in the bounds of an integral: because the editor closes brackets as you type, `<me>\int_{` is already `<me>\int_{|}` by the time you type `<`, so every tag written there hit this.

    The context-help panel follows the same correction: while you type such a tag name it now describes the element being named, rather than listing the elements allowed inside it.

    Closes #1767.

- fc5cbf3: Render a `<textInput>` or an inline `<choiceInput>` in place inside typeset math.

    An input written inside `<m>`, `<me>`, `<men>`, or an `<mrow>` of an `<md>` is now drawn where it is written, inside the typeset expression, instead of being flattened to its current value. The motivating case is an aligned `<md>` derivation where the reader fills in the missing step in the place that step belongs; the rows stay aligned around the input, because the space it needs is measured before the display is typeset.

    Not every input can be embedded. A `<choiceInput>` that is not `inline` or an `expanded` `<textInput>` is too large to sit in a line of mathematics, a `<textInput>` with a relative `width` (`%` or `em`) has nothing to measure against, and math drawn on a graph is a single picture with no room for a control; each of those also renders as it did before, and now warns that the input is not being drawn inside the expression.

    The public `latex`, `text`, and `math` properties still report a filled-in input's value — for a choice input, the choice it has selected, which previously contributed nothing — so `$m.latex` remains the static rendering of the expression, and an input left empty now leaves a blank there instead of nothing. Previously it contributed nothing at all, which did not leave a gap so much as delete a term: `<m>x = <textInput/> + 3</m>` produced `x =  + 3`, in which the `+` is no longer an operator but a sign. It now produces `x = \underline{\hspace{2em}} + 3`; `text` reads `x = ＿ + 3`, and `math` keeps its shape as `x = ＿ + 3` rather than collapsing to a bare placeholder.

    A PreTeXt export writes those blanks out as `<fillin>`, the element PreTeXt's own content model provides for them, so an exported worksheet shows a gap where the reader is meant to write. An input the reader has already filled in exports its value instead.

    An embedded input is described to a screen reader by the expression it sits in — `<m>x = <textInput/> + 3</m>` reads as "x equals blank plus 3" — unless the author names it with a `<shortDescription>`, a `<label>`, or a `<label for>`. Its visible label is not drawn, since there is nowhere inside an equation to put it; a `<label>`'s text becomes the input's accessible name instead, and a `<shortDescription>` given alongside it remains its description.

- df46355: Render a `<mathInput>` in place inside typeset math.

    A math input written inside `<m>`, `<me>`, `<men>`, or an `<mrow>` of an `<md>` is now drawn where it is written, alongside the text and choice inputs that could already be. The motivating case is an aligned `<md>` derivation in which the reader writes the missing step, as mathematics, on the line that step belongs to.

    A math input is the one input that grows as the reader types — in both directions, with the caret inside it — which is why it could not be embedded before. The room reserved for the field follows it exactly, growing and shrinking with it, and the expression is re-typeset around it in the same frame as each keystroke when that is cheap enough — which it is for an expression of ordinary size — and a beat behind when it is not, so that a large display does not hold up the typing. A centered display recenters as the field grows, by half of each character; drawn in step with the keystroke, that reads as the expression breathing rather than jumping. The input keeps its caret while the expression is re-typeset around it. An author who places a reference such as `$mi.immediateValue` _before_ the input in its row should expect the input to move over as it is typed into.

    `<mathInput>` gains a public `latex` property, the committed value written as LaTeX. This is what a field embedded in an expression contributes to that expression's `latex`, `text`, and `math` — so `<m>x = <mathInput/></m>` reports `x = \sqrt{2}` rather than the plain-text `x = sqrt(2)` it would otherwise have reported — and it is available to authors in its own right, as `<math>` has had it.

    A field left empty leaves a blank in those properties, and a PreTeXt export writes it out as a `<fillin>`, exactly as an empty text input already did. Inside an expression the field's visible label is not drawn, since there is nowhere in an equation to put it; the expression names the field to a screen reader instead, unless the author names it with a `<shortDescription>`, a `<label>`, or a `<label for>`. The typeset preview, when an author asks for one, opens above the field rather than beside it, where the rest of the equation is.

    Math drawn on a `<graph>` is a single picture with no room for a control, so a math input there renders as it did before, and now warns to say so.

- b70a5c6: An expanded `<textInput>` carries its check-work button beneath it.

    An expanded input fills the width it is given, so a button beside it was
    squeezed against the right margin, its label wrapping onto a second line that
    the button's fixed height then clipped. The button now sits under the input, as
    it already does under the choices of a non-inline `<choiceInput>`, and it is the
    full labelled button by default there — `forceFullCheckWorkButton` is no longer
    needed to get one, and `forceSmallCheckWorkButton` asks for the compact one. A
    word-sized input is unchanged: its small button still rides beside it on the
    line. An expanded input's `<description>` popover moves under it too, travelling
    with the button.

    Every check-work button now grows to hold a label that wraps, rather than
    clipping it, which a long translated label could run into anywhere.

- b70a5c6: An expanded `<textInput>` is sized by its `width` and `height` again.

    The textarea an expanded input renders had dropped both dimensions from its
    style, so it fell back to the browser's default box — about twenty columns and
    two rows — no matter what was authored, and `width` and `height` did nothing.

    An expanded input now also takes a relative width: `width="50%"` is half the
    column it sits in, where before a percentage resolved against the input's own
    shrink-to-fit row and produced an arbitrary size. Its default width is now 100%
    rather than 600 pixels, and it never grows wider than the column even when an
    absolute width asks for more, so it shrinks to fit a narrow window. The width of
    a word-sized (not `expanded`) input is unchanged.

    On a `<graph>` a text input is drawn as a one-line field however it is written,
    so `expanded` no longer changes its size there: it is the same width as any
    other input on the graph. A percentage width has nothing to be a share of on a
    graph, so an input given one falls back to the word-sized 100 pixels rather than
    to the arbitrary size it used to get.

    The reference table and the help panel now name the two defaults, and say that
    `height` applies only to an expanded input.

- fba4ff8: Export an `expanded` `<textInput>` as room to write on, rather than as a one-line blank.

    An expanded text input is a text area for a long answer, so on paper it should be blank space, not the short `<fillin>` rule a one-line input exports as. This covers a hand-graded `<answer type="text" handGraded expanded />`, which sugars in such an input. PreTeXt writes that space as a `workspace` attribute on the block the space follows, and only leaves the space inside a printout division — so a document holding an expanded input is exported as a `<handout>`: either the section containing the input, or the whole document when it has no sections. The space is as tall as the input, so `<answer handGraded><textInput expanded height="3in" /></answer>` exports as `workspace="3in"`, and two expanded inputs in one paragraph get room for both.

    The space is left where the reader is meant to write. An input written inside a paragraph puts the space after that paragraph; one written outside any paragraph — an `<answer>` on a line of its own — gets a paragraph of its own standing where it stood, so the space stays inside the problem or list item that asked the question rather than after it. Where that input was written among a run of text — as in `<li>Why? <answer type="text" handGraded expanded /></li>`, or beside an expression such as `<m>2+2=</m>` — the new paragraph takes in the run, since a list item holds either a run of text or blocks and never a mix. Only the input itself gives way to the space, so an answer's label still asks its question in front of it.

    A document with no expanded input is exported exactly as before. Wrapping it in a printout would change how the page reads — a printout carries its own heading, a print-preview bar, and its own page geometry — so the wrapping only happens where the space is needed. No PreTeXt printout may hold a section, so where the space has nowhere to go — the input's section holds sections of its own, or the input sits outside every section of a document that has them — the input still exports as a `<fillin>`.

    In the printed output, that space is now drawn: PreTeXt leaves the height of a workspace to the javascript behind its own print preview, which a printed DoenetML document does not load, so the height is written into the page instead. PreTeXt's print-preview controls, which need that same javascript, are dropped from the page along with the other on-screen navigation.

- 87edd1f: Remove two unreachable plural branches from the Khmer catalog and stop any
  catalog from gaining another.

    Khmer has a single plural category, so the `[one]` branches in its
    `attempts-remaining` and `answer-show-responses` could never be selected. Both
    were byte-identical to the default beside them, so nothing rendered
    differently; what changes is that the dead text is gone.

    `lint:i18n` now fails on any catalog that names a plural category its own
    locale cannot select — whether because CLDR gives the locale no such category,
    or because CLDR has no data for the tag at all and the branch would be chosen
    by the runtime's default language.

- 412efd0: An activity embedded in a page that does not speak SPLICE no longer tells readers their saved work could not be loaded.

    Canvas listens for messages on every page it serves and answers any it does not recognize with `error: { code: "unsupported_subject" }`, quoting the id it was sent. So a Doenet activity embedded in a Canvas page got that back for its `SPLICE.getState` request, from a page that is not a host at all — and the viewer read it as a host reporting a failure. Readers were told their saved work was unavailable on an activity that has no saved work and nothing wrong with it; before the notice moved beside the document, the same reply replaced the activity entirely.

    The viewer now recognizes that platform vocabulary — `unsupported_subject`, `unauthorized`, `wrong_origin`, `bad_request` — as a page saying it will not act on what was asked of it, which is the same to the viewer as no answer at all: it is logged and dropped, and the request stays open for a host that does speak SPLICE. Those four codes are reserved for that; a host's own load failures reach the reader under any other code.

    An error the viewer cannot put on screen — one with no string `message` — is now logged and dropped too, rather than shown as "Invalid response to getState". That named the host's bug to a reader who could do nothing about it, over a document that was working. An error carrying text but no `code` is now shown rather than discarded.

    Closes #1795.

- b489f95: Stop the virtual keyboard tray from leaving an unhandled promise rejection behind when it is torn down.

    The tray is a React root of its own, shared by every viewer on the page and unmounted when the last of them goes away. Its keys are `<MathJax>` elements, and a typeset can still be in flight at that moment: unmounting clears the elements' refs, so the typeset reaches MathJax with a null element and rejects with `Typesetting failed: Cannot read properties of null (reading 'contains')`. Nothing is rendered wrong by it — the tray is on its way out — but the rejection is unhandled, so it reaches `window.onunhandledrejection` and any error reporting a host has wired up there. It became easier to hit now that focusing a math input on a touch device opens the tray by itself.

    `MathJaxContext` now takes a `signal`, and the tray aborts it as it tears the tray down. A `<MathJax>` element reaches the engine in stages — waiting on the context promise, then on `startup.promise`, and only then reading the element it is to typeset — so each stage is gated on the signal: once aborted, none of them proceeds and no typeset starts against a tree that is going away. The rest of the engine is passed through untouched, since it is the page's one shared MathJax and cancelling the tray's view of it must not disturb anyone else's.

- a092ce4: A host that cannot produce a document's saved state no longer takes the document away.

    The viewer does not wait for the host's answer to `SPLICE.getState` — it boots and restores if state arrives — and the request stays open until an answer carries usable state. So an error could land on a document that had been on screen and worked in for minutes, and it replaced that document with a red box nothing but a page reload cleared.

    What the host says is now a notice beside the document, in the reader's language and carrying the host's own words. The document, and the work in it, stay where they are, and the host is not told the document failed. A reader who cannot see the notice is told about it politely, without being interrupted in what they were doing.

    The failure pane also follows a rule instead of an arrival order. It is reserved for failures that leave no document at all — a core that never started, saved state that could not be read — so a document that failed to start and a host that could not produce its saved work no longer overwrite each other: the pane says the core never started, and what the host said is shown beneath it. The **Try again** button stays with the failure it addresses, rather than following whichever message settled last.

- 0912dfc: `<legend>` honors its `layer` attribute and can draw an opaque box behind itself.

    A legend's swatches, and its box, are now drawn at the DoenetML `layer` the
    legend asks for, offset the same way the rest of a graph's contents are.
    `<legend layer="3">` therefore sits above a `layer="2"` rectangle, where before
    it was painted underneath one. A legend now defaults to `layer="1"` rather than
    `layer="0"`, so that it still sits above everything on the default layer, as its
    marker swatches did before.

    Its labels are a different matter, and the `layer` does less for them: they are
    drawn as HTML overlaid on the board, so they paint above the graph's contents
    whatever layer is asked for. Lowering a legend's layer sends its swatches behind
    a curve but leaves its labels in front — the same asymmetry that made the
    opaque-rectangle workaround look half-broken.

    The new `boxed` attribute draws an opaque box behind the legend, so a curve
    passing behind it is hidden rather than tangled up with the labels. The box
    paints the graph's background color, or the `backgroundColor` of the legend's
    `<styleDefinition>` when one is set, and is bordered so it reads as a panel in
    both light and dark presentation.

    Legend labels now follow the theme, and the legend's `<styleDefinition>`, rather
    than being painted black whatever the theme was: they read white on a dark canvas
    and take the style definition's `textColor` when one is set, so an author who
    paints the box a color of their own can name the text color that reads against it.

    A `<legend>` inside a `<graph>` also honors `hide` at last: it was drawn whether
    or not it was hidden, which `boxed` would have made plain, since a hidden legend
    would still have painted an opaque box over the graph.

    Legend labels are also kept on one line. A label too long for the room beside
    its swatch used to wrap, which made it taller than the single row the legend
    gives each entry — overlapping the entry below it and overflowing the box drawn
    around them. It now runs past the graph's edge instead.

    Closes #1717.

- 2d73ffa: A legend's swatches now follow the document's theme.

    Every swatch was painted with the light-mode color of the object it stands for,
    whatever the theme, so in dark mode a legend could disagree with the objects it
    describes: a curve drawn in its dark-mode color beside a swatch drawn in its
    light-mode one. A swatch is now painted with the color the current theme calls
    for, and is repainted when the theme is switched, alongside the box and the
    labels, which already were.

- 5196324: A legend is now redrawn in place instead of being rebuilt from scratch.

    Every change to a `<graph>`'s legend — a label whose text depends on something
    the student changes, a style, the graph being panned or zoomed, the position or
    the box — used to delete every swatch and label and create them again. With
    MathJax labels that meant a fresh typesetting pass each time, and the legend
    visibly flashed and shifted.

    The legend now keeps its objects and updates them: a label whose text changed is
    given the new text, a swatch takes the new colors, and everything moves to the
    new geometry. What still has to be built or thrown away is only what cannot be
    carried over — an entry the legend gains or loses, an entry that changes what
    kind of swatch it draws, a label that gains or loses latex or moves to a new
    layer, the backing box as `boxed` is switched on or off, and everything at once
    when the legend is hidden. Switching the box on no longer takes the swatches and
    labels with it, which is the difference.

    Closes #402.

- ea79074: Math can now be written with MathJax's `units` extension.

    `\units` typesets a quantity beside its unit with the spacing a typesetter
    would use, instead of leaving authors to approximate it with `\,` and
    `\mathrm`. The same extension supplies `\unitfrac` and `\nicefrac`.

    ```
    <m>\units{9.8}{\text{m}/\text{s}^2}</m>
    ```

    Documents embedded in a page that provides its own MathJax now render the same
    way they do on doenet.org. Doenet reuses such an engine rather than clobbering
    it, which meant none of Doenet's configuration applied there — `\units` and
    macros such as `\var` typeset as their own names. Doenet now teaches that engine
    its macros and packages before rendering.

- 6144b32: The `text` property of an `<md>` reads an aligned display whose rows use a
  literal `&`.

    `<md><mrow>q &amp;= \sin(x)</mrow></md>` and the same display written with
    Doenet's `\amp` macro render identically, but only the macro spelling was
    stripped before each row was parsed. A row aligned with `&` could not be read,
    and `text` silently handed back the raw LaTeX — `\notag` and `\\` included —
    instead of the plain-text expression.

    Both spellings are stripped now, by one helper shared with the accessible name
    of a math input embedded in an `<mrow>`. That name reads a marker opening a row
    correctly too, rather than consuming the `\\` row break before it.

- 2bf1527: Three message catalogs are now identified by the code of the language they are
  actually written in rather than by the macrolanguage code above it: Northern
  Kurdish is `kmr` (was `ku`), Komi-Zyrian is `kpv` (was `kv`) and Meadow Mari is
  `mhr` (was `chm`). Each of the three shares its macrolanguage with a language
  that has a separate catalog here — Central Kurdish, Komi-Permyak and Hill Mari
  — so the old names claimed to cover readers they could not serve.

    A host that supplies its own catalog for one of these languages through
    `localeResources` keeps being served its own copy, whether it keys it on the
    old code or the new one. Locale negotiation now treats an alias as an extra
    fallback rather than a replacement, so a host catalog keyed on the old code is
    still preferred over the bundled one — which also fixes the same latent problem
    for `no`, `tw` and `man`.

    Documents keep working unchanged. `<document lang="ku">`, `lang="kv"` and
    `lang="chm"` still reach these catalogs, as do the new codes, and a browser
    sending either form is served the same way it was before. `<document lang>`
    autocomplete now offers the new codes, still under the English names CLDR gives
    the macrolanguage — "Kurdish", "Komi", "Mari" — because ICU canonicalizes each
    new code back onto it.

    One deployment does need a change: a host that serves its own copy of the
    catalog directory alongside the bundle and has hand-placed a translation in
    `ku/`, `kv/` or `chm/` must move it to `kmr/`, `kpv/` or `mhr/`. The viewer now
    fetches the new directory names, and a locale whose files 404 falls back to
    English rather than failing the render. A copy the build takes from the package
    picks up the new names on its own.

- 7a33de5: Seed unreviewed message catalogs for fifteen more languages of the Americas:
  Kalaallisut (`kl`), Inuktitut (`iu`), Yucatec Maya (`yua`), Qʼeqchiʼ (`kek`),
  Garifuna (`cab`), Mískito (`miq`), Papiamentu (`pap`), Sranan Tongo (`srn`),
  Jamaican Creole (`jam`), Guadeloupean Creole French (`gcf`), Saint Lucian
  Creole French (`acf`), Guianese Creole French (`gcr`), Belize Kriol (`bzj`),
  Aukan (`djk`) and Saramaccan (`srm`). A document declaring one of them now
  renders its style descriptions, section headings, boolean words, answer
  buttons, editor chrome and diagnostics in that language instead of falling
  back to English.

    Inuktitut is written in Canadian Aboriginal syllabics and has a dual, so a
    count in it selects one of three forms rather than one of two. It also leaves
    the geometry nouns to fall back to English rather than writing them in roman letters inside a syllabic sentence, so a
    style description in Inuktitut is part English by design.

    An Inuinnaqtun (`ikt`) reader is served English rather than the Inuktitut
    catalog, because Inuinnaqtun is written in roman letters and that catalog is
    written in syllabics. Nine of the fifteen are creoles and none of them is
    reachable through its lexifier: `gcf` does not answer a request for French,
    and French does not answer a request for `gcf`.

    All fifteen leave the two chemistry tables to fall back to English, since
    school science across these communities is taught in Dutch, Danish, Spanish,
    French or English.

- 1beb269: Seed unreviewed message catalogs for fifteen more languages of the Caucasus and
  the Kurdish-speaking world: Abkhaz (`ab`), Adyghe (`ady`), Kabardian (`kbd`),
  Avar (`av`), Lezgian (`lez`), Dargwa (`dar`), Lak (`lbe`), Tabasaran (`tab`),
  Ingush (`inh`), Karachay-Balkar (`krc`), Kumyk (`kum`), Nogai (`nog`), Talysh
  (`tly`), Kurmanji Kurdish (`ku`) and Central Kurdish (`ckb`). A document
  declaring one of these languages now renders its style descriptions, section
  headings, boolean words, answer buttons, editor chrome and diagnostics in it
  instead of falling back to English. The chemistry element tables are
  deliberately left out of all fifteen and still fall back to English.

    Central Kurdish is written in the Perso-Arabic script and renders right to
    left, the eleventh such catalog. Kurmanji beside it is Latin and renders left
    to right, and a reader arriving under a Southern Kurdish code (`sdh`) or the
    ISO 639-3 code for Kurmanji (`kmr`) now reaches it rather than English; a
    Sorani reader keeps reaching the Sorani catalog rather than being folded onto
    Kurmanji.

    Two of the fifteen are locales CLDR has no name for, so Lak and Tabasaran now
    supply their own names to `<document lang>`'s autocomplete instead of appearing
    as bare codes.

    Every string is machine-generated and has not been read by a speaker; each
    catalog says so in its header. Three carry an additional confidence caveat
    worth naming: `locales/tly` (Talysh) is the least certain of the fifteen,
    `locales/dar` (Dargwa) records that seven of its colour words are still
    Russian, and `locales/nog` (Nogai) records that its editor vocabulary is
    largely coined. Correcting any of this needs no permission.

- 3ee5557: Seed unreviewed message catalogs for two Bantu languages of Uganda: Chiga
  (`cgg`, Rukiga) and Soga (`xog`, Olusoga). A document declaring either now
  renders its style descriptions, section headings, boolean words, answer
  buttons, editor chrome and diagnostics in that language instead of falling
  back to English, and `<document lang>` autocompletes both from CLDR's own
  names.

    Both sit at 439/575 keys rather than the 445 recent batches reach. The two
    chemistry element tables are left out for the school-system reason — Uganda
    teaches science in English from upper primary, so the fallback is the language
    the periodic table is actually taught in — and six further keys are left out
    deliberately: the three remaining chemistry prose messages, so the chemistry
    group falls back entire rather than appearing half in Rukiga and half in
    English inside one sentence; `noun.slope-field` and `noun.vector-field`, where
    neither language has a term and a phrase would have been the seed's invention
    rather than a word; and `noun.rectangle`, where the descriptive phrase either
    language would use means _four-sided figure_ and so names a quadrilateral, not
    a rectangle.

    Both are written in Latin script, left to right, with the initial vowel — the
    augment — written as part of the word, so a line is «omurongo» and
    «olunyiriri» rather than «murongo» and «lunyiriri». Both put a describing word
    after its noun and agree it with the noun's class rather than with a gender,
    so `$gender` carries a class token: five classes in Soga and five in Chiga.
    Neither keeps English's order of the three style adjectives, because both
    render the dash pattern as an associative phrase — «na tucweka», «n'obutundu»
    — which cannot sit between two adjectives, so both read width, colour, then
    pattern.

    CLDR has plural rules for both, and the class prefix does the marking rather
    than a suffix, so «ekirikuruga» and «ebirikuruga» differ at the front of the
    word rather than the end. Not every noun does: a class 9/10 noun is spelt the
    same in both numbers and the number shows on what agrees with it instead, and
    where the counted noun is one that does not inflect at all — a Lusoga class-15
    verbal noun — the two branches are the same string. Each header says which of
    the three its counted selects are doing rather than coining a countable noun
    to hide it.

    This batch was assembled as **fifteen** languages of Kenya, Uganda and
    Tanzania and thirteen were left out rather than shipped: Kamba, Gusii,
    Kalenjin, Luyia, Masai, Meru, Samburu, Taita, Embu, Teso, Shambala, Vunjo and
    Machame. Attempted honestly they came to between 0 and 91 keys of 575 — against
    the 439 the two that ship reach — and they are recorded on #1655 with the
    coverage each reached and the orthography each attempt settled. `lint:i18n`
    does not report them at all, because no catalog for them exists to be partial;
    a document declaring one of the thirteen renders in English exactly as it did
    before.

    These two are machine-generated seeds pending review by speakers (#1521), and
    each file's header says so and names where it is weakest. Both name the loan
    language they keep openly — English, not Swahili — and both name a near
    relative already on this roster as the first thing a reviewer should hunt for:
    Luganda intrusion in Soga, which is catchable because Lusoga writes `dh` where
    Luganda writes `z` or `j`, and Ankole rather than Kigezi vocabulary in Chiga,
    which is not catchable by a rule and so is stated as a question instead.

    Numbers written into a message render in Latin digits in both, so a digit
    inside a sentence matches the count formatted beside it.

- 7272b46: Seed unreviewed message catalogs for fifteen more regional and minority
  languages of Europe: Aragonese (`an`), Extremaduran (`ext`), Ladino (`lad`),
  Mirandese (`mwl`), Walloon (`wa`), Arpitan (`frp`), Norman (`nrf`), Lombard
  (`lmo`), Emilian (`egl`), Ladin (`lld`), Cornish (`kw`), Manx (`gv`), Bavarian
  (`bar`), Northern Frisian (`frr`) and Romani (`rom`). A document declaring one
  of them now renders its style descriptions, section headings, boolean words,
  answer buttons, editor chrome and diagnostics in that language instead of
  falling back to English.

    All fifteen are written in the Latin script and lay out left to right — which
    took a fix rather than nothing. CLDR maximizes `lad` to the Hebrew script
    Judeo-Spanish was written in for four centuries, so a Ladino document would
    have laid a Latin catalog out right to left; `directionOf` now follows the
    script a catalog is actually written in for a bare tag, while a tag that names
    its script, such as `lad-Hebr`, still gets that script's direction.

    Twelve of the fifteen put a shape's adjectives behind its noun, so an Aragonese
    document reads «linia gorda discontinua roya» where a Bavarian one reads «dicke
    gstrichlte rode Linie». Fourteen agree those adjectives with the noun's gender:
    twelve by an ending, and Cornish and Manx by an initial mutation instead —
    «tew» before a masculine noun and «dew» before a feminine one. Northern Frisian
    writes one invariant form, which is Mooring's grammar rather than a gap in the
    seed.

    Five of the fifteen have plural rules of their own in CLDR, ending a run of two
    batches with none. Cornish reaches all six plural categories from ordinary
    counts — the third language on the roster whose rules do, after Welsh and
    Arabic — and its catalog writes four of them by name; Walloon's singular covers
    zero as well as one; Manx and Ladin each declare a `many` no realistic count in
    these messages reaches — Manx's belongs to counts written with a decimal
    fraction, which none here are, and Ladin's only to exact whole millions — and
    neither catalog writes a branch for it.

    The other ten have no rules at all, so a category branch in one of them would be
    chosen by whatever language the runtime fell back to. Two consequences show in
    the messages themselves. `field-function-wrong-num-outputs` forks on how many
    outputs a component needs rather than on a count's grammar, so all ten write the
    exact-value branch `[1]` where English writes the category `[one]` — the same
    mechanism `attempts-remaining`'s `[0]` uses — while the five with rules of their
    own keep the category. And where a `[one]` would have read the same words as its
    default, it is dropped rather than written twice, which is why Lombard and
    Emilian have fewer count forks than the English they were seeded from.

    The chemistry element tables are left out of all fifteen, so a document in one
    of these languages still shows the element names in English. Thirteen are the
    school-system case — chemistry is taught in Spanish, Portuguese, French,
    Italian, German or English wherever these languages are spoken, and each
    catalog's header names which. Ladino and Romani are the two whose speakers are
    spread across several school systems, so there is no single language to point
    at.

    `<document lang>` autocompletes all fifteen. Norman and Ladin are offered from
    hand-written entries, since CLDR gives neither tag an English name or an
    endonym — though it does have plural rules for Ladin, and names for it in a
    scattering of other languages, Italian and Czech among them.

    These are machine-generated seeds pending review by speakers (#1521), and each
    file's header says so and names where it is weakest. Ten of the fifteen are
    Romance languages sitting beside a national Romance language whose words are
    one respelling away, so every header names the written standard it follows —
    the Academia de l'Aragonés proposal, OSCEC, Aki Yerushalayim, the Convenção
    Ortográfica, _rifondou walon_, ORB, Jèrriais, classical Milanese, Bolognese,
    Ladin Dolomitan, the Cornish Standard Written Form, traditional Manx
    orthography, Central Bavarian, Mooring and the Romani Union alphabet — and says
    what it borrowed and from where.

    Numbers written into a message render in Latin digits in every one of the
    fifteen, so a digit inside a sentence matches the count formatted beside it.

- 19b00e5: Seed unreviewed message catalogs for fifteen more regional languages of
  Europe, five Germanic, five Romance and five Slavic: Norwegian Nynorsk (`nn`),
  Scots (`sco`), Swiss German (`gsw`), Colognian (`ksh`) and Limburgish (`li`);
  Friulian (`fur`), Venetian (`vec`), Ligurian (`lij`), Piedmontese (`pms`) and
  Neapolitan (`nap`); Upper Sorbian (`hsb`), Lower Sorbian (`dsb`), Kashubian
  (`csb`), Silesian (`szl`) and Rusyn (`rue`). A document declaring one of them
  now renders its style descriptions, section headings, boolean words, answer
  buttons, editor chrome and diagnostics in that language instead of falling
  back to English.

    Norwegian Nynorsk is complete, the periodic table included. The other fourteen
    leave the chemistry element tables out and still fall back to English for
    them; each catalog's header says why in its own words.

    `<document lang>` autocompletes all fifteen, and CLDR has a name for every one
    of them, so no hand-written roster entry was needed.

    No existing reader is sent anywhere new. `no` still resolves to Bokmål: a
    reader who says only `no` has not said which written standard they read, and
    pointing it at the new Nynorsk catalog would be a substitution rather than a
    canonicalization.

    Eight of the fifteen have CLDR plural data and use it; the other seven write
    no category branch at all, because nothing could select one correctly. Upper
    and Lower Sorbian write a living grammatical dual, and Colognian a `zero`, both
    selected by their own CLDR rules.

- 68d412e: Seed unreviewed message catalogs for eleven more languages of Oceania:
  Marshallese (`mh`), Chuukese (`chk`), Pohnpeian (`pon`), Kosraean (`kos`),
  Gilbertese (`gil`), Niuean (`niu`), Tokelauan (`tkl`), Tuvaluan (`tvl`),
  Rarotongan (`rar`), Wallisian (`wls`) and Bislama (`bi`). A document declaring
  one of them now renders its style descriptions, section headings, boolean
  words, answer buttons, editor chrome and diagnostics in that language instead
  of falling back to English. The chemistry element tables are deliberately left
  out of all eleven and still fall back to English.

    These are the first catalogs to carry the messages that name a blank inside
    typeset math and the warning about an input that cannot be drawn there.

    `<document lang>` autocompletes all eleven. Wallisian is offered as "Wallisian
    (Fakaʻuvea)" from a hand-written entry, since CLDR has no name for the tag in
    any language.

    No existing reader is sent anywhere new: none of the eleven was previously
    folded onto another catalog.

    The catalogs are not equally complete, and each says in its own header where it
    stands. Nine write their own vocabulary throughout, and two write the catalog's
    frame in the language around English technical nouns. Nothing was invented to
    fill a gap.

- 3c4f5b8: Seed unreviewed message catalogs for fifteen more languages of the Silk Road:
  Crimean Tatar (`crh`), Gagauz (`gag`), Karakalpak (`kaa`), Khakas (`kjh`),
  Southern Altai (`alt`), Mazanderani (`mzn`), Gilaki (`glk`), Northern Luri
  (`lrc`), Balochi (`bal`), Hazaragi (`haz`), Muslim Tat (`ttt`), Zazaki
  (`zza`), Shughni (`sgh`), Dungan (`dng`) and Wakhi (`wbl`). A document
  declaring one of them now renders its style descriptions, section headings,
  boolean words, answer buttons, editor chrome and diagnostics in that language
  instead of falling back to English.

    Five of them — `mzn`, `glk`, `lrc`, `bal` and `haz` — are written in the
    Perso-Arabic script, so a document declaring one lays out right to left. The
    mathematics inside it does not: notation stays left-to-right, as it already
    does in Arabic and Hebrew.

    The chemistry element tables are left out of twelve of the fifteen and still
    fall back to English. The exceptions are `mzn`, `glk` and `lrc`, which carry
    the Persian table unchanged, because chemistry in Māzandarān, Gilan and
    Lorestan is taught, examined and printed in Persian and that list is the one
    those readers actually use. `locales/glk` and `locales/lrc` translate every
    key, as `locales/nn` does. `locales/ttt` additionally leaves ten of the longest
    diagnostics messages in English and says so in its own header.

    `<document lang>` autocompletes all fifteen. Khakas, Wakhi, Dungan, Shughni
    and Hazaragi are offered from hand-written entries, since CLDR has no name for
    those tags in any language.

    Two macrolanguages gain members, so some readers who reached English before
    now reach a catalog: a Northern Zazaki (`kiu`) reader reaches `locales/zza`,
    and Western (`bgn`) and Eastern (`bgp`) Balochi readers reach `locales/bal`.
    Both catalogs' headers say which variety they are written in, so a reader
    served through one of those entries may meet spellings they have to adjust to.
    No reader is moved off a catalog they already reached.

    The catalogs are not equally complete, and each says in its own header where it
    stands — `locales/ttt` marks itself the least certain, `locales/sgh` records
    that its diagnostics are a Tajik and Russian loan register with a Shughni
    frame, and `locales/kjh` records that Khakas has almost no written technical
    register to draw on. Nothing was invented to fill a gap.

- b3856ea: Seed unreviewed message catalogs for fifteen more languages of South Asia and
  its diaspora: Awadhi (`awa`), Chhattisgarhi (`hne`), Magahi (`mag`), Marwari
  (`mwr`), Garhwali (`gbm`), Kumaoni (`kfy`), Newar (`new`), Sylheti (`syl`),
  Tulu (`tcy`), Mizo (`lus`), Khasi (`kha`), Garo (`grt`), Saraiki (`skr`),
  Brahui (`brh`) and Fiji Hindi (`hif`). A document declaring one of them now
  renders its style descriptions, section headings, boolean words, answer
  buttons, editor chrome and diagnostics in that language instead of falling
  back to English.

    Five scripts: Devanagari for the six Hindi-belt and Uttarakhand catalogs and
    for Newar, the Bengali script for Sylheti, Kannada for Tulu, Latin for Mizo,
    Khasi, Garo and Fiji Hindi, and Perso-Arabic for Saraiki and Brahui. **Saraiki
    and Brahui lay out right to left**, which takes the roster's right-to-left
    catalogs from sixteen to eighteen; the other thirteen lay out left to right.

    Thirteen of the fifteen put a shape's adjectives in front of its noun, as
    English does. Khasi and Mizo put them behind it, so a Khasi document reads
    «lain bakhraw badash basaw» where a Garo one — the same state, the other
    order — reads «dal·gipa dashgipa gitchak lain». Saraiki is the one catalog of
    the fifteen that agrees its adjectives with the noun's gender; the other
    fourteen write one invariant form, which is a fact about the language in eight
    of them and a stated gap in the seed in six.

    The chemistry element tables are left out of all fifteen, so a document in one
    of these languages still shows the element names in English. Thirteen are the
    school-system case — chemistry is taught in Hindi, Nepali, Bengali, Urdu or
    English wherever these languages are spoken — and Marwari has no settled list
    of all 118 in any case. Tulu is the one whose neighbour cannot help either:
    a Tulu pupil meets the table in Kannada, and `locales/kn` omits it too. Each
    catalog's header says which case it is in.

    `<document lang>` autocompletes all fifteen. Chhattisgarhi, Garhwali, Kumaoni,
    Sylheti, Garo and Saraiki are offered from hand-written entries, since CLDR
    has no name for those tags in any language.

    These are machine-generated seeds pending review by speakers (#1521), and each
    file's header says so and names where it is weakest. In the nine Indo-Aryan
    catalogs, and in Newar beside them, the technical vocabulary is largely
    borrowed — Hindi in the six Hindi-belt and Uttarakhand catalogs, Nepali in
    Newar, Bengali in Sylheti, Urdu in Saraiki — and
    what is the language's own is the grammar around it and, more often than not,
    the colour words. Every header declares that rather than leaving it to be
    discovered.

    Numbers written into a message render in Latin digits in every one of the
    fifteen, so a digit inside a sentence matches the count formatted beside it.

- 14d2009: Seed unreviewed message catalogs for fifteen languages of maritime and
  mainland Southeast Asia: Buginese (`bug`), Makasar (`mak`), Banjar (`bjn`),
  Gorontalo (`gor`), Nias (`nia`), Toba Batak (`bbc`), Iban (`iba`),
  Kadazandusun (`dtp`), Pangasinan (`pag`), Chavacano (`cbk`), Tausug (`tsg`),
  Maranao (`mrw`), Shan (`shn`), Mon (`mnw`) and S'gaw Karen (`ksw`). A document
  declaring one of them now renders its style descriptions, section headings,
  boolean words, answer buttons, editor chrome and diagnostics in that language
  instead of falling back to English.

    Twelve are written in the Latin script and three — Shan, Mon and S'gaw Karen —
    in the Myanmar script. All fifteen lay out left to right, so nothing about
    direction changes.

    The chemistry element tables are left out of all fifteen, so a document in one
    of these languages still shows the element names in English. None of the
    fifteen is a language chemistry is taught in: secondary science in these
    regions runs in Indonesian, Malay, English or Burmese, so there is no settled
    list of element names in Buginese or Mon to write down, and an invented one
    would be worse than the English. Readers in the English-medium systems get
    their own school vocabulary; the rest get a second language rather than a
    first. Each catalog's header says which case it is in.

    `<document lang>` autocompletes all fifteen. Chavacano, Tausug, Maranao, Mon
    and S'gaw Karen are offered from hand-written entries, since CLDR has no name
    for those tags in any language; Chavacano is listed as "Chavacano (cbk)"
    because both «Chavacano» and «Chabacano» are in live use for it and the
    catalog does not choose between them. Two of the fifteen are offered under the
    name CLDR gives them rather than the one their catalog writes — "Batak Toba"
    for `bbc` and "Central Dusun" for `dtp` — because the autocomplete fills gaps
    in CLDR and never overrides it.

    Malay gains its members, so many readers who reached English before now reach
    a catalog: Brunei Malay (`kxd`), Kedah Malay (`meo`), Pattani Malay (`mfa`),
    Central Malay (`pse`), Sabah Malay (`msi`), North Moluccan Malay (`max`)
    and Manado Malay (`xmm`) and twenty-five other varieties now reach
    `locales/ms`. The list has thirty-three entries; the thirty-third is Standard
    Malay (`zsm`) itself, which already reached that catalog because ICU rewrites
    the tag. `locales/ms` is Standard Malay, so a reader served through one of the
    thirty-two may meet spellings they have to adjust to. A Pattani reader who writes in Jawi is served Rumi.
    Indonesian, Minangkabau and Banjar readers are deliberately left out of that
    list, because each has a catalog of its own. Coastal Kadazan (`kzj`) readers
    reach the new `locales/dtp`. No reader is moved off a catalog they already
    reached.

    Numbers written into a message render in Latin digits in every language,
    including the three written in the Myanmar script, so a digit inside a sentence
    matches the count formatted beside it and the mathematics around it.

- a6e6d3e: Seed unreviewed message catalogs for fifteen more Uralic languages of northern
  Europe and Siberia: Southern Sami (`sma`), Lule Sami (`smj`), Inari Sami
  (`smn`), Skolt Sami (`sms`), Kildin Sami (`sjd`), Veps (`vep`), Livvi-Karelian
  (`olo`), Karelian (`krl`), Võro (`vro`), Meänkieli (`fit`), Moksha (`mdf`),
  Komi-Permyak (`koi`), Hill Mari (`mrj`), Khanty (`kca`) and Mansi (`mns`). A
  document declaring one of these languages now renders its style descriptions,
  section headings, boolean words, answer buttons, editor chrome and diagnostics
  in it instead of falling back to English. The chemistry element tables are
  deliberately left out of all fifteen and still fall back to English.

    Two of the new catalogs change where an existing reader is sent. A
    Komi-Permyak (`koi`) reader was previously served the Komi-Zyrian catalog and a
    Hill Mari (`mrj`) reader the Meadow Mari one, because each is a member of a
    macrolanguage the roster had a catalog for; both now reach their own catalog
    instead. Readers arriving under the other members of those macrolanguages
    (`kpv`, `mhr`) are unaffected, and a Moksha (`mdf`) reader who previously
    reached English now reaches Moksha.

    Two contrast warnings now reach the reader in the language they were written
    for. `style-definition-insufficient-contrast` selects a branch by a symbolic
    key the core passes in, and Meänkieli's catalog had translated two of those
    keys along with the prose around them, so a text-on-background and a
    text-on-canvas warning both fell through to the wrong branch; both select
    correctly again. A Efik reader gets the same repair in
    `variant-attribute-wrong-type-for-sequence`, whose catalog had dropped the
    "a number" branch entirely and answered "an integer" for both — that one
    predates this batch and is fixed here because the check that found it is new.

    Four of the fifteen are locales CLDR has no name for, so Kildin Sami,
    Livvi-Karelian, Khanty and Mansi now supply their own names to
    `<document lang>`'s autocomplete instead of appearing as bare codes.

    Every string is machine-generated and has not been read by a speaker; each
    catalog says so in its header. Five carry an additional confidence caveat worth
    naming: `locales/kca` (Khanty) and `locales/mns` (Mansi) record that much of
    their editor and diagnostics vocabulary is coined rather than attested, and
    that a further set of words — "error", "line", "page", "figure" and the
    school-genre section names — is still unadapted Russian because the seed could
    establish no Khanty or Mansi form,
    `locales/sjd` (Kildin Sami) is the least certain of the five Sami catalogs,
    `locales/vro` (Võro) records that two of its messages read with the wrong case
    and that its word for a right-hand side is probably the word for "good", and
    `locales/mdf` (Moksha) names the six Erzya residues it still carries — the
    ablative ending, the abessive ending, the word for "equal", everything derived
    from the word for "many", the demonstrative and the word for a part — where the
    seed could not establish the Moksha form. Nine other catalogs now record, in
    the same way, a word of their own that carries two concepts at once and that
    the seed could not split.
    Correcting any of this needs no permission.

- ae70028: Keep the worker when a document's boot is restarted mid-handshake.

    A boot restarted while the first one was still shaking hands with its core worker used to run a second initialization on the same worker, interleaved with the first. Three ordinary things restart a boot that way: a host answering `SPLICE.getState` at once, as doenet.org's assignment page does; a source edit, attempt change, locale switch or retry landing mid-boot; and `render` turning true on a viewer still priming its worker. The second initialization then initialized from a document DAST the first had already released, its handshake failed with a misleading `Cannot create normalized dast root before source is set`, and the boot ladder discarded the worker as wedged and booted a replacement — so the document rendered a worker and a WASM compile late, and on a page sharing one worker among documents the discard quarantined that worker for its siblings too.

    Initializations are now serialized per worker: a boot that finds one in flight waits for it to settle, then runs whole on the worker it found — no failed handshake, no discarded worker, no replacement to boot. The second initialization still runs (skipping it when nothing has changed is #1800); what is gone is the failure and the second worker. They queue in the order they were asked for, so the worker ends up holding the document on screen even when an older initialization's external references were slow to fetch. A restarted boot's handshake watchdog counts from its turn on the worker, so the wait behind the initialization ahead of it does not come out of the time its own handshake was given; and an initialization the viewer has already moved on from steps aside instead of running — at its turn, or as soon as another is queued behind it — so that wait is for the one initialization already on the worker and no more. The worker itself now refuses to initialize twice from one source and says why, and a refused initialization no longer leaves the worker's call queue held.

    Closes #1533.

- 0b5a848: Editor: keep suggesting a hyphenated snippet name across its hyphens.

    Nine of the ten completion snippets have hyphenated names, and the menu emptied on the hyphen: typing `<answer` offered `answer-labeled`, and typing the `-` that comes next offered nothing at all. The same happened to `<multiple-`, `<table-`, `<video-` and `<if-`. The suggestions now survive the hyphen, so a snippet can be reached by typing its name straight through.

    More generally, a tag name is now recognized as one whatever character it ends on — `.`, `:` and accented letters behaved like `-` — so the context-help panel no longer describes the enclosing element while a name is being typed.

    Closes #1780.

## 0.7.25

### Patch Changes

- 2086cb3: Offer the values of `renderMode`, `marker`, and `grid` in autocomplete and context help, and check them when a document runs. `<odeSystem renderMode>` is deprecated in the process.

    Each of these attributes accepted a fixed set of words that lived only in the
    renderer's `if`/`else` chain, so the schema surfaced them as free text and an
    author had no way to discover or check what to write.

    - `<math renderMode>` now declares `inline` and `display` and matches them
      case-insensitively; an unrecognized value falls back to `inline` with a
      diagnostic instead of silently rendering inline. The renderer's other two
      modes are deliberately not offered on `<math>`: `numbered` needs an equation
      tag that only `<me>`, `<men>`, and `<odeSystem>` supply, and `align` needs `&`
      markers that a `<math>` expression cannot carry — use `<md>` for that.
    - `<odeSystem renderMode>` is deprecated and removed. `align` was always its
      only workable value — the rendered LaTeX carries `&` markers and its own
      `\tag`, which no other mode's delimiters can hold — so the mode is now fixed
      by the component. The attribute is dropped during DAST normalization with a
      deprecation warning, so existing documents keep working and render as before
      rather than failing on an unknown attribute. (Since the mode is no longer an
      attribute, `$theOdeSystem.renderMode` is no longer available as a public
      reference.)
    - `marker` is split per tag, since the two sets do not cross. `<ul>` declares
      `disc`, `circle`, and `square` and enforces them: they are the complete set,
      so they now match case-insensitively and an unusable value is reported
      instead of silently reverting to the level default. `<ol>` offers `1`, `a`,
      `A`, `i`, and `I` as suggestions only, because the renderer matches on the
      first character and decorated forms like `1.` or `a)` are legitimate.
    - `<graph grid>` lists its values as suggestions too, since it also accepts
      two numbers for the spacing, and now offers `1 1` and `2 2` alongside the
      named spacings so the numeric form stays discoverable.

    `<summaryStatistics statisticsToDisplay>` gains the same list, but only as
    runtime validation: the component is experimental and excluded from the schema,
    so the values do not reach autocomplete yet. An unrecognized statistic is now
    dropped with an info diagnostic instead of being ignored in silence.

- fbb802c: Free a boot slot when a document's core fails to start.

    Hosts that cap how many documents boot at once released a slot only from `initializedCallback`, so a failed boot held one until the manager's own watchdog expired: 90 s for the `@doenet/standalone` coordinator and for windowed `@doenet/doenetml-iframe` viewers, 30 s for the docs site's editors. The queue that exists to keep a page from overloading was starved by the failures themselves.

    `DoenetViewer` and `DoenetEditor` gain **`coreStartFailedCallback`**, the failure counterpart of `initializedCallback`. It fires once per core-start attempt and covers every way a start can end without a core: handshake retries exhausted, a rejected evaluation, or a document-state load that failed. A windowed `@doenet/doenetml-iframe` viewer releases its slot on the signal whether or not the host passed a callback of its own, and the docs site's editors release theirs the same way.

    The standalone bundle posts `bootFailed` to a parent-page coordinator, which frees the slot and marks the activity `failed` — still budgeted and still parkable, but parking skips the state flush, since a failed realm has no core to answer one and whatever it last reported is already warehoused. A later attempt in that realm that does start a core clears the mark, so an activity that recovers flushes its state like any other. A failure that lands while the activity is already parking is not lost either: the flush in flight will never be answered, so the coordinator stops waiting for it — detaching at once off-screen, and keeping the `failed` mark if the reader scrolled back mid-flush.

    The coordinator script also accepts `data-boot-watchdog-ms`, the one option that had no data attribute.

- ca59f06: Deliver a core boot's result only while it still owns the document.

    Getting a document on screen is a chain of waits — hash the source, read any saved state from IndexedDB, hand shake with a fresh worker, evaluate — and a rebuild during any of them (a locale switch, an editor recompile, new source from the host) leaves the previous boot still running. Both boots drive the same core worker, so the older one's result is no longer its to deliver: whichever way its evaluation ends, it now stands aside rather than rendering a superseded document over the new one or putting the "could not be started" screen over a document that booted fine.

    The rule covers what a boot delivers _while_ running, not only its final result: a superseded initialization no longer announces the old document's structure or resolved language, and a superseded core's mid-evaluation deliveries — renderer updates, diagnostics, score reports, clipboard writes, host events, solution-view requests, and the async renderer-chunk loads that commit the document's React tree — are dropped rather than written under the identity of the document that replaced it. Only a boot whose viewer has gone away disposes what it created; after a rebuild there is a successor that has already inherited it. The safety net that turns an unexpected throw during a boot into a visible error follows the same rule, and additionally stays quiet once the boot has already put its document on screen — the last thing a boot does is call `initializedCallback`, and a host handler that throws there must not replace the document it was told about. The state load that _precedes_ a boot obeys the same rule: a load that has been overtaken now stops, rather than seeding the successor's core with the state saved for the document it replaced or reporting its own failure as that document's.

    At most one boot runs per document at a time. A viewer brought back after being prepared off-screen restarted its boot on every re-render until that boot finished, and the two then tore down each other's worker — on that path aborting the render outright and leaving the viewer dead.

- fd13acc: Put a held-back cascade step's message on the same row as its number.

    A `<problem>`/`<task>`/`<part>` that a `<cascade>` is holding back shows one thing — the `<cascadeMessage>` telling the reader what to finish first — and its number was drawn a line above that message rather than beside it. A list item lines its number up with the first child that renders something, and a held-back step was treated as rendering nothing at all, so the message led nothing: the item dropped out of the numbering layout it uses for every other item and the message kept the top margin that pushed it onto a second row.

    This also qualifies the previous release's "a `<cascadeMessage>` no longer takes the lead", which was true only of a hidden one: while the step is held back the message is the one thing on screen, and it does take the lead there.

    The message is now the child such a step lines its number up with, which is what it always was on the screen. Nothing changes once the step is revealed: the message is hidden then, and the content behind it leads as before. Nothing changes for a step with a title or a box of its own either — those draw their number in a heading, with the message below it, exactly as they did.

- 5cee7e9: Make a `<codeEditor>` inside a dark-mode document use the dark editor theme.

    The `<codeEditor>` renderer mounts the same `EditorViewer` the authoring editor
    does, but never told it which theme to use, so it fell back to the light-mode
    default. Inside a dark-mode document that left light syntax colors — chosen for
    contrast on a white canvas — painted on the dark canvas, and plain text content
    in particular came out nearly invisible. The renderer now reads the document's
    resolved theme from context and passes it down, so the embedded editor's
    canvas, gutters, and syntax highlighting follow the surrounding document.

- 3b70595: Size the core-worker watchdog to the contention it actually faces.

    An Active Calculus reader on a 2020 dual-core MacBook Air saw every Doenet activity in a Runestone section fail with "The document viewer could not be started". The handshake budget was a fixed 15 s, measured on developer hardware where the handshake "stays bounded under CPU pressure". On that machine it is not bounded: a page starting many documents at once pushes a perfectly healthy handshake past 15 s, and the watchdog then makes the document unloadable on exactly the contended machines the guard exists for.

    The budget now scales with handshakes-per-core, read page-wide from a shared Web Lock that every realm mid-handshake holds, and is capped so a genuine hang is still recovered from. The census gates nothing and is independent of any boot scheduling, so it works on pages whose host schedules boots itself — which is where cores can share a worker thread and contention matters most. `doenetGlobalConfig.coreHandshakeWatchdogMs` still overrides the budget outright, for a deployment whose handshake is slow for reasons contention cannot explain (one using `fetchExternalDoenetML`, say).

    Retries back off exponentially with jitter instead of re-piling a fresh multi-MB worker 250 ms after one just failed, which was positive feedback exactly when the machine could least afford it.

    A timeout on a demonstrably contended page no longer reports the worker as wedged. In shared-core mode that suspicion quarantines the host worker: the suspected core is killed and retried, no new cores join the host, and the retried and new cores land on a replacement worker whose multi-MB bundle must spawn and compile under the very contention that produced the false alarm.

    A failure attributable to contention now says so — that several documents were starting at once, and may take longer on a slower device — instead of presenting an unexplained error. The general failure message is reworded to match: "This document could not be started", where it said "The document viewer could not be started".

- ced96e0: Let the contention-aware watchdog reach a document's first boot attempt.

    The page-wide handshake count is cached and refreshed in the background, so every reading is answered by the refresh before it — and a realm's first handshake has none. Its first attempt therefore sized itself as though it were the only boot on the page, and the contention-scaled budget only took effect from the first retry. That inverts the intent: the widening exists for a page where many activities boot at once, and a fresh iframe on such a page is exactly the attempt it never reached.

    The census seat a boot already takes now reports the count it was granted against, counted from inside the grant — the boot path gains no suspension point, and the count rides on a lock operation that was happening anyway. Taking a seat is as quick as it ever was; the figure follows a moment later and moves a deadline that is already running, so nothing waits for it. A later reading only ever grants more time, never less, and an explicit `doenetGlobalConfig.coreHandshakeWatchdogMs` still wins outright. A timeout on that first attempt is now attributed to the page it actually ran on, so it comes back with the busy-page wording rather than an unexplained error.

- 38b92ca: Let the first usable answer to a document's `SPLICE.getState` be the one that counts.

    A page can hold more than one listener willing to answer that request. On a Runestone or SCORM page running the standalone coordinator there are two: the coordinator, which answers a restored activity out of the in-page warehouse it filled when it parked the activity, and the book's own persistence layer, which answers out of durable storage. Both answers were processed, so the document was rebuilt from whichever one happened to arrive last — and the durable one, being a round trip to storage, generally arrives second while carrying older work than the reader had just done. A reader who typed something, scrolled past the activity, and scrolled back could find the answer they gave before that reverted to an earlier one.

    A request now has a single answer: the first that carries state for this document wins, and later answers to it are ignored. Within a page load the coordinator's warehouse is the fresher of the two and answers first, so the reader keeps their work; on a boot the warehouse cannot answer — the first visit of a session, say — the persistence layer is the only answerer and restores as before. An answer with no state does not consume the request, so a host with nothing saved for an activity cannot shut out a better answer still on its way.

    Each answer also rebuilt the document from scratch, so on such a page every restore paid for a full core start whose result was immediately thrown away. Only the winning answer rebuilds now.

    An error from one listener no longer hides the document another restores. A listener with nothing to offer can report a failure rather than stay silent, and a failure carries no `message_id`, so it leaves the request open for a listener that does have state — but the error it put on screen was never cleared when that state arrived, leaving the reader looking at a load failure with their restored work behind it.

- 85caf7c: Save a reader's most recent work when the page goes away or the viewer is taken down, not only when a host asks for it.

    The core throttles its state reports to a host at sixty seconds, so a host's copy of a reader's work can be a minute behind what is on screen. Only an explicit flush request from the host — or the reader submitting an answer — closed that window, and a document can go away with neither: the tab is closed, a new URL is typed, an external link is followed, a backgrounded mobile tab is discarded, or an app navigates in place and unmounts the viewer. Up to a minute of answers could be lost. Documents that keep no local copy — the default for embeds, and what a graded assignment on doenet.org uses — had nothing to fall back on.

    The viewer now flushes whatever the throttle is holding back when the page hides, on both `pagehide` and a `visibilitychange` to hidden (a backgrounded tab can be discarded without firing anything else), and when the viewer itself unmounts. The work reaches the host through the ordinary state-report channel, so a host saves it exactly as it saves a routine autosave.

    Getting the payload out in time is the whole difficulty: `pagehide` can end the document as soon as the handler returns. That is no budget for a round trip into the worker that holds the state, so the core now mirrors each throttled payload out to the page as it is built and the viewer keeps it in hand. Nor is it budget for a posted message, which only queues work an unloading document is destroyed before it does; the report is delivered to a host's listeners directly instead, in the same shape a posted one arrives in. Nothing is torn down on the way, so a page that comes back — returning to a backgrounded tab, or a back/forward-cache restore — carries on with its core intact and its work already saved.

    A host has to hold up its end of that for the last moment to count, and the READMEs now say so: the listener receiving the report must write synchronously — `navigator.sendBeacon`, or a synchronous store — because a listener that defers to a `fetch` or a timer is discarded along with the document. For the same reason a `@doenet/doenetml-iframe` host that consumes reports through the `reportScoreAndStateCallback` prop instead of the message keeps its old exposure on an unload: that call crosses the frame boundary as a posted message.

- d5dfb21: Show a reader the load failure their host reported, even when the host quotes the request's `message_id`.

    A viewer asks its host for saved state with `SPLICE.getState`, and a host that cannot produce it answers with an error. The shape the protocol originally specified — an error carrying no `message_id` — was handled, but the branch that handled it hung off the id _not_ matching, so a host that quoted the request's id instead had its error dropped. Quoting it is the natural thing for a host to do: it is what its own answers carrying state do, and what every other request/response pair in the protocol does.

    Nothing hung as a result, because the viewer never waits for this answer — it boots fresh and reboots seeded with whatever state arrives. The failure was quieter than that. The reader carried on in a document started without the work they had saved, with nothing on screen to say why, while the host believed it had reported the problem.

    An error is now surfaced whether it quotes the open request's id or carries none, and one quoting a different id is ignored, since that id belongs to another request — one some rebuild has already replaced, or another viewer's on the page. A response carrying state is unchanged: it is read only when it quotes the request it answers, because replies reach every viewer in the window and `cid` alone cannot tell two of them apart. An error still does not close the request, so a page holding a second listener — the `@doenet/standalone` coordinator beside a book's own persistence layer — can still restore the document after the first answerer has failed.

- 5231472: Viewer: size the virtual keyboard's controls for a fingertip on touch devices.

    Every control in the keyboard tray was built for a mouse pointer. On a phone or
    tablet the tab that opens the tray was 48x24, the button that closes it 24x24,
    the layout tabs (`123`, `f(x)`, `ABC`, `αβγ`, `$%∞`) 30x25, and the keys
    themselves 39x40 — all under the 44px minimum a fingertip needs, which is the
    figure in both Apple's HIG and WCAG 2.5.5. The tab that opens the tray was the
    worst of them, since it is the only way in and had to be found before anything
    else could be tapped.

    On a device whose primary pointing device is coarse, those controls are now at
    least 44px in the direction that was short: the open tab is 64x44, the close
    button 44x44, and the layout tabs and keys are 44px tall. Key width is left to
    the row layout, which shares the row out evenly — a phone cannot fit twelve
    44px-wide keys across, and forcing it would only cause an overflow. What the
    extra room buys on a tablet is wider keys: the keyboard may now spread to 48rem
    rather than 42rem, so a key grows to 48px there instead of staying at 40px in
    the middle of an empty row.

    The tray also stops short of the height that would carry its own tab off the
    top of the screen — floor as well as ceiling, so a window shorter than the
    tray's usual 280px no longer pushes the tab out of reach either. It hangs the
    tab exactly its own height above the tray, so a taller tab needs a taller gap;
    on a phone held sideways, where the tray is tall enough to reach that limit,
    the tab was being clipped.

    Where the tray has no room for the whole keyboard — the same phone held
    sideways, or any short window — the keyboard now scrolls inside the tray
    instead of running off the bottom of the screen, so the rows that were cut off,
    the number pad among them, can be reached. Taller keys would have cut off more.
    The tab and the close button stay where they are while it scrolls, and the tray
    opens onto the top of the keyboard however far it was scrolled last time, so the
    layout tabs are in view whenever it opens.

    Nothing else changes for a reader with a mouse, including on a narrow window:
    the sizing is keyed on the primary pointer being coarse, which is the same test
    the viewer already uses to decide whether to suppress the device's own
    on-screen keyboard. The scrolling is the exception, and deliberately so — a
    window too short for the keyboard cut it off whatever was pointing at it.

    Closes #449.

- 35acd91: Fix matrix, vector, and tuple arithmetic losing an entry whose value works out to one.

    Subtracting a matrix that has an entry of `-1`, as in `<math simplify>$A + $B - $C</math>`, gave a wrong answer or no answer at all. Distributing the minus sign over the entries turned that entry into the product `(-1)(-1)`, which simplified to an empty product rather than to `1`, so the entry dropped out of the sum. Where the rest of that entry's sum was negative, the entry silently came out one too small; where it was positive, evaluating the expression failed outright and the document reported an internal error. Subtracting tuples and vectors with an entry of `-1` behaved the same way.

- 10fea3d: Show one `<cascadeMessage>` at a time in a `<cascade>`.

    A `<cascadeMessage>` nested inside a section was shown by every held-back
    section at once, so a cascade of three problems displayed "finish problem 1"
    and "finish problem 2" simultaneously — one of them describing a step the
    learner cannot see the point of yet. A message now shows only while its section
    is the _next_ one, the one that becomes visible as soon as the current section
    is completed; sections further down show only their number and title, as a
    held-back section with no message of its own already did.

    Where an author has put messages in both places, the two placements now
    negotiate rather than both appear: a section's own message is the more specific
    of the two, so when the next section has one, it is shown and the `<cascade>`'s
    own `<cascadeMessage>` children stay hidden for as long as it is. A cascade's
    own message continues to serve every gap that the next section does not cover
    itself.

    A `<cascade>` nested inside another waits its turn the same way: its own
    `<cascadeMessage>` children used to be shown while it was still several steps
    away, so a cascade of cascades spoke from every level at once. Each cascade now
    shows at most one message, and only once it is the next step.

- 2155e94: Fix plain-text labels being invisible in dark mode on prefigure-rendered graphs.

    Point, line/vector, and angle labels without LaTeX, along with graph axis
    titles, are rendered by PreFigure as native SVG `<text>` elements. Without an
    explicit color, PreFigure leaves these unstyled, which defaults to opaque
    black and disappears against a dark canvas. Math/LaTeX labels were unaffected
    since they render through MathJax, which already uses the page's text color.
    Plain-text labels now carry an explicit color that follows the page's
    light/dark theme.

- 5c94445: Shrink the eagerly-parsed standalone bundle by lazy-loading the editor stack
  (#1437). The `EditorViewer` behind both `DoenetEditor` and the `<codeEditor>`
  renderer now loads through a `React.lazy` boundary (an editor chunk that
  still fails to load after the retries renders the same inline
  renderer-failed-to-load message the viewer renderers use, keeping the rest of
  the page mounted), `@doenet/standalone` is
  code-split (`doenet-standalone.js` plus lazy `chunks/` resolved relative to
  the bundle URL). The split bundle pins its chunk URLs to its own version at
  runtime when served from a floating CDN tag (`@latest`, a version range, or no
  version), so an already-cached entry keeps loading its own release's chunks
  across releases instead of 404ing on the next release's hashes; under any
  other URL (self-hosted, exact-version) chunks resolve relative to the bundle
  URL as before. The `onload` contract of PreTeXt-style pages is preserved:
  `window.renderDoenetViewerToContainer` / `renderDoenetEditorToContainer`
  exist at `load` (queueing until the bundle finishes evaluating), and
  `window.doenetGlobalConfig` values a host sets at `load` are honored —
  `@doenet/doenetml` now adopts a host-created config object instead of
  replacing it, and a host-chosen `doenetWorkerUrl` stays in force (the
  bundle's own worker-URL resolution and version pinning defer to it).
  A second copy of the bundle loaded on the same page now stays fully inert
  instead of taking over the render globals: its worker-URL write and its
  `window.renderDoenet*ToContainer` / palette globals both defer to the first
  copy's, so every document pairs one release's UI with that same release's
  worker. When two copies load concurrently, render calls a host queued against
  one copy's `onload` stubs replay through the first copy that finishes
  loading — never stranded, even if the copy that installed the stubs fails to
  finish loading — and editor handles captured from a stub keep working after
  that hand-off.
  Duplicate copies of the component schema are eliminated
  (five down to two, none of them eagerly loaded). Hosts that evaluate the bundle from a Blob or `srcdoc` URL, where
  relative chunk imports cannot resolve, can use the new single-file
  `doenet-standalone-inline.js` published beside it. The `CodeMirror` component
  is now exported from `@doenet/doenetml/codemirror.js` instead of the main
  `@doenet/doenetml` entry, so importing the viewer no longer parses the editor
  stack.
- 37c99b6: Serve the core WASM as its own file beside the worker script instead of inlining it into the worker bundle as a base64 data URL. The worker fetches it at run time (from beside its own script, or from a jsDelivr URL pinned to the built release as a last resort) and hands the response to streaming compilation, so the browser's URL-keyed machine-code cache shares one compilation across all workers, iframes, and repeat page views — and the worker bundle shrinks from ~15 MB to ~6.3 MB. Single-file consumers (the inline-worker entry, the VS Code extension) still work with no network access: they bake the WASM in as a `data:` URL the worker decodes without fetching.

    Closes #1438.

## 0.7.24

### Patch Changes

- 78516e9: Editor: suggest, describe, and insert only text that is actually a reference.

    Autocomplete opened on every `.`, including one ending a sentence. It now opens only when the period continues an unfinished reference path — `$P.`, `$P.coords.`, `$rep[$i].`, `$(P.` — and a list that is already open closes as soon as the cursor leaves the name it is a list of names for, so typing `$P.(`, `$P."`, `$P. `, a second `.`, the `[` and `]` of an index, or anything but a name after a bare `$`, no longer leaves a stale list — or, once the reference is behind the cursor, the whole element menu — on screen.

    Three places also offered the forms `$(P).coords` and `$P.(coords)`, which read as a reference followed by literal text: a macro ends at the `)` of `$(P)`, and the grammar has no parenthesized property form. Member completions, the help panel, and the annotation skeleton snippet now all use the form that works.

    Completing a member into a path that needs the richer `$(…)` identifier syntax — because of a hyphen, say — rewrites the macro instead of parenthesizing one segment: accepting `my-p` after `$base.my` now gives `$(base.my-p)`, and accepting `p1` after `$s.sub-sec.` gives `$(s.sub-sec.p1)`. The help panel names paths the same way, the annotation skeleton writes `$(my-seg.endpoints[1].x)`, and completing a hyphenated name that takes an index inserts `$(my-rep[])` rather than `$(my-rep)[]`, whose macro ends before the index.

- 182de88: Fix illegible link and text contrast in description panels, especially in dark mode. The panel is the info button/popover (inline) or expandable `<details>` (block) attached to an image, video, graph, or input, so the fix reaches all of them; the link color change reaches every `<ref>` link as well.

    The attribution links generated from `licenseCodes` (and from `authorName`/`imageName`) were plain anchors with no color of their own, so they fell through to the browser's `#0000EE` — 1.2:1 against the dark panel, and worse once visited. `<ref>` links used `--mainBlue`, which is identical in both themes and reached only 1.6:1. Links now use a new `--linkText` custom property that differs per theme.

    The panel also painted surfaces of its own (`--revealButtonSurface` for `<details>`, a hardcoded `hsl(204 4% 16%)` for the popover) rather than the canvas. Style-definition contrast is checked statically against the canvas, so authored text colors could clear that check and still be unreadable inside the description. Both surfaces now use `--canvas`/`--canvasText`, which makes the existing guarantee hold there. Since neither panel has a fill to set it apart, both are outlined with a new `--panelBorder` custom property that meets WCAG's 3:1 non-text contrast against the canvas, replacing the popover's hardcoded near-canvas border (and its arrow's matching stroke), which was all but invisible in either theme.

- e973402: Editor: remove the small gap between the diagnostics/help panel's scrollbar and the editor's trailing edge.

    The inline padding that insets the panel text was applied to the panel's non-scrolling wrapper, so it pushed the scrolling element — and with it the scrollbar — in from the editor's edge. The padding now lives on the panel content instead, leaving the scrollbar flush against the resizer while the text keeps the same inset.

- 7c62983: Editor: make the selection unmistakable, and give the two hints that were competing with it channels of their own.

    The editor paints three things around text — the selection, the other occurrences of the selected text, and the tag pair under the cursor — and off the shelf all three were fills of nearly the same strength on the dark canvas: the selection at 1.32:1 against the canvas, the tag pair at 1.51:1, the occurrences at 4.51:1. The loudest was the one that mattered least, and authors reported the selection as effectively invisible and as getting lost against the tag-pair highlight.

    The selection is now 3.48:1 against the dark canvas — 3.27:1 on the line holding the cursor, where the active-line tint is painted over it, so it clears WCAG's 3:1 for non-text contrast either way — and 1.96:1 against the white one, up from 1.28:1. What was holding it down is that the fill is painted _behind_ syntax-colored text that has to stay readable on top of it, which capped how far it could move before the dimmest token fell below WCAG AA. Selected text now gets a single high-contrast color of its own, the way a native selection in any other input on the page does (white on dark at 5.39:1, near-black on light at 9.64:1), so the palette no longer sets the ceiling. Light mode also stops using the neutral gray the gutter is painted in, so the selection no longer reads as editor chrome.

    Occurrences of the selected text used to be marked in CodeMirror's stock `#99ff7780` green, which shouted over the selection it was echoing and, on the dark canvas, dropped every syntax token to between 1.35:1 and 3.5:1 — under AA. They are now a quiet blue drawn from the selection color, at 1.18:1 light and 1.47:1 dark, with every token clearing AA on top. The dark comment gray is a shade lighter (`#8b949e` → `#9ba4ad`) so that tint can register at all and still keep comments readable on it; comments stay plainly quieter than body content.

    The tag pair the cursor sits in is now outlined rather than filled, in a channel neither fill can be mistaken for, with the outline clearing 3:1 against the canvas in both modes.

    Ctrl+D (select-next-occurrence) used to blank out every occurrence mark on the first press — `highlightSelectionMatches` returns nothing at all once the selection holds more than one range, so the guidance disappeared exactly when a multi-cursor edit was relying on it. It is replaced by an equivalent that keeps marking whatever copies have not been taken yet, so each press visibly moves one occurrence from the hint color into the selection. Selections of a single character, or of nothing but whitespace, no longer mark anything.

    Also fixes the editor canvas in dark mode outside `EditorViewer`: `@uiw/react-codemirror` appended a theme of its own after ours whose only rule painted the editor white, leaving a dark-mode editor sitting on white anywhere the app's own belt-and-suspenders CSS override did not reach.

- a97239f: `<slopeField>` and `<vectorField>` take their function as a child rather than a `function` attribute, and gain a `variables` attribute.

    The `function` attribute is gone. A field's function is now written inside the component, either as a bare expression — `<vectorField>(y, -x)</vectorField>` — or as a `<function>` child, which may be a reference to one declared elsewhere. The two ways of saying the same thing were doing the same work: the bare expression was already being turned into a `<function>`, and the attribute created one too, so an author had to pick between forms that could not differ.

    The new `variables` attribute names the inputs of a bare expression, in order, and defaults to `x y`. `<slopeField variables="s t">s - t</slopeField>` reads that equation in the letters its author wrote it in, rather than requiring an explicit `<function variables="s t">` for the sake of two names. It is the same `variables` a `<function>` takes, and it is moved onto the wrapping `<function>` rather than read, so the names may themselves be references: `<vectorField variables="$v1 $v2">(r, -q)</vectorField>`, beside a pair of `<mathInput>`s named `v1` and `v2`, lets a student say which axis `q` names and which `r` does, and the field is redrawn as they type. It has no bearing on a `<function>` child, which names its own variables and is used exactly as written; writing both warns, rather than letting one of them silently do nothing, as does writing `variables` on a field with no expression inside it at all.

    A field also no longer takes a `<label>`. It covers the whole visible region, so there is nowhere for a label to sit, and none was ever drawn; one written on a field is now reported as the invalid child it is rather than accepted and ignored. The `labelIsName`, `applyStyleToLabel` and `maskLabel` attributes go with it, having nothing left to name, style or mask. `<pegboard>` is in the same position and loses its label too.

    A field whose function takes a single input now respects that function's `domain`. Such a function was being called with the lattice's `y` as a second argument, which is not a second input but a flag that suppresses the domain check, so marks were drawn right across the interval the function's author had excluded — everywhere except along `y = 0`.

- bb2b146: Graph: stop axis tick spacing from flickering between two values while a point is dragged.

    The number of minor ticks was chosen from the major-tick interval, but JSXGraph derives that interval from the number of minor ticks — it keeps a minimum pixel gap between minor ticks, so a larger minor count pushes the interval up. At some board scales the two never agree, and because the choice was remade on every render, the axis kept alternating between the two answers for as long as renders kept arriving. `<graph aspectRatio="2" ymin="-6" ymax="6" size="large">` was one such scale: dragging a point flipped the y axis between ticks every 2 and ticks every 1.

    The minor-tick count is now chosen by evaluating the candidates rather than iterating toward a fixed point that may not exist, so it settles; and it is recomputed only when something it depends on — the region the board shows, the canvas it is drawn in, or the axes themselves — actually changes, rather than on every render.

- 0754686: Line a list item's number up with a labeled `<choiceInput>` however it is wrapped, and stop a hidden first child from taking the lead.

    A labeled block `<choiceInput>` leading an `<ol>`/`<ul>` list item drew the item's number beside the first choice instead of beside the question label, because the label was rendered in a `<legend>` and a browser aligns a list marker with the content _after_ a legend. #1668 fixed that only where the core could tell the input it was leading a list item, which left the bug in place for wrappers that pass no such signal on — `<li><p>`, `<li><span>` and `<li><em>` all still drew the number a line low. The label now renders in an equivalent `<div>` wherever it appears, so nesting the input in anything at all keeps the number on the label's row. Its accessible name is unchanged (`aria-labelledby` names the fieldset either way) and so is its position on the line.

    A list item — an `<li>`, or a `<problem>`/`<task>`/`<part>` rendered as one — lines its number up with its first child, and suppresses that child's top margin. A child hidden with `hide` counted as that first child even though nothing of it renders, so the child behind it kept its top margin and lost its claim on the number. In `<li><p hide/><answer><choiceInput/></answer></li>` that put the marker beside the first choice instead of beside the question label. The first child that actually renders is now the one used, so hidden content can sit at the front of a list item without disturbing it.

    This holds at every level the number's alignment is passed down. Hiding a composite counts: a `<repeat hide>` or `<conditionalContent hide>` at the front of an item is skipped along with the replacements it stands in for. And every component that hands the alignment on now applies the same test to its own children:

    - A wrapper that leads the item — a `<div>`, `<blockQuote>`, `<stack>`, or `<sideBySide>` panel — so `<li><div><p hide/><answer><choiceInput/></answer></div></li>` lines up the same way the unwrapped item does. A wrapper also stops leading with a child that draws nothing anywhere, such as an `<animateFromSequence>`.
    - A `<sideBySide>` leading the item, which took its top-or-baseline alignment from its first panel whether or not that panel was shown. `<li><sideBySide><p hide/><graph/></sideBySide></li>` was laid out as though it led with a paragraph; it now top-aligns, exactly as it does with the hidden panel deleted.
    - An `<answer>` leading the item, which pointed at its first block `<choiceInput>` even when that input was hidden. The item now falls back to its usual alignment instead of lining the number up against an input nobody can see.

    A `<cascadeMessage>` no longer takes the lead either. It is hidden whenever the step around it is revealed, so a `<problem>` that opened with one gave its number, and the top-margin suppression, to a message the reader cannot see.

    Only a child's own `hide` counts, though. Hiding a _container_ does not re-pick the lead of anything inside it: a hidden `<ol>`, a hidden section, and a `<cascade>` step held back until earlier ones are done all hide their contents while leaving each item leading with exactly the child it would lead with if shown.

    An `<li>` leading with a box that offers no first line of text — a `<graph>`, `<image>`, `<video>`, `<figure>` or `<tabular>` — had its number drawn at the bottom of that box rather than beside its top. That was tracked separately as [#1673](https://github.com/Doenet/DoenetML/issues/1673), and the entry for it in this same release draws the number beside the top of such a lead instead. Two things this entry named as left over are deliberately still left over there: an item leading with a `<matrixInput>` keeps its number on the row its label sits on, which is where it belongs; and a `<p>` alone in a table cell keeps its own top margin, so an item leading with a `<tabular>` built that way now has its number on the item's first row with the cell's text a row below it.

- c9dd764: Fix `<ol>`/`<ul>` list markers misaligning with a labeled `<choiceInput>` first child.

    An `<ol><li>` whose first child was a labeled `<choiceInput>` (on its own or inside an `<answer>`) drew its "1." beside the first choice instead of beside the question label. The label was rendered in a `<legend>`, which a browser treats specially inside a list item: it aligns the item's marker with the content _after_ the legend. A block `<choiceInput>` now renders its label in an equivalent `<div>` instead — same accessible name, same position on the line — so the marker stays on the label's row wherever the input is nested (see the accompanying entry, which finishes this off for wrappers such as `<li><p>` that pass no list-item signal along).

    A list item's first child also gets the spacing a section's first child has always had: its top margin is suppressed. That is invisible in most lists, where the margin already collapsed into the 16px spacing around it. Where it shows is a list that mixes item shapes — an item of plain text followed by an item starting with a block (`<p>`, `<pre>`, `<blockQuote>`, `<graph>`, `<image>`, `<video>`, `<spreadsheet>`, `<tabular>`) no longer leaves a blank line between the two, matching the spacing two plain-text items already had. Likewise, a `<sideBySide>` leading a list item now top-aligns its panels the way it does inside a `<problem>`/`<task>` rather than stretching them.

- 968a347: Draw a list item's number beside the top of a leading `<graph>`, `<image>`, `<video>`, `<figure>` or `<tabular>` instead of at its bottom.

    An `<ol>`/`<ul>` list item leading with one of these had its number drawn after all of the item's content — for a graph, at the _bottom_ of the graph, some 250px below where a reader looks for it. The browser draws a list item's number on the item's first line of text, and the box these components render offers none of its own, so the browser fell back to putting the number last. Such an item now gets an empty first line at the top of its content for the number to sit on, taking no space of its own; the number lands exactly where the number of an item beginning with ordinary text lands. A container around the block lines up the same way: a `<graph>` inside a `<div>`, a `<sideBySide>` panel, a `<blockQuote>`, a `<stack>`, a `<pre>` or a `<figure>` is placed as one written directly in the item. A `<table>` is the exception, and for the ordinary case wants to be: it draws a name of its own — _Table 1_ — as the item's first line, and that name is the line the number belongs on. So a `<table suppressTableNameInTitle>` around one of these blocks, which leaves no such line, still has its number drawn at the bottom.

    A leading `<spreadsheet>` had the same missing first line show up the other way round: rather than putting the number last, the browser reserved a blank line at the top of the item to hold it. The number was in the right place, but the spreadsheet started a line below it. That line is gone too — the spreadsheet starts beside its number, and the item is a line shorter.

    Only items whose leading content has no first line of its own are affected, so an item that begins with text keeps the browser's own placement. That distinction is the point: a `<matrixInput>` puts its label on the matrix's last row and an item leading with inline math has a taller first line than a plain one, and in both the number belongs on that line rather than at the top of the item.

    A `<figure>` leading a list item also passes the item's top-margin suppression on to the content it holds, as the other container components do, so the number and the figure's content start on the same row. A `<caption>` is skipped when a container looks for the content the number lines up with, since it is drawn below that content whatever its position among the children.

    These items now line up exactly as the corresponding `<problem>`/`<task>`/`<part>` list items do, which draw their own numbers instead of asking the browser for one. For a leading `<figure>` that agreement is new on both sides: a `<problem>`, `<task>` or `<part>` beginning with a figure now draws its own number beside the top of the figure's content and suppresses the figure's top margin as well, where before it put the number on a baseline the figure had no text on.

    Closes #1673.

- d21fbc5: Fix `<odeSystem>` failing with "numeric is not defined" in the browser.

    Any document containing an `<odeSystem>` rendered as that error banner instead of a document, and any graph of a solution drew no curve. The solver, `dopri`, comes from numeric.js, bundled inside math-expressions. numeric builds most of its helpers at load time with the `Function` constructor, and the generated bodies reference a bare `numeric` — resolvable only if numeric has registered itself on the global object. It did that solely through Node's `global`, which neither a browser main thread nor a web worker has, so every generated helper threw the first time it was called, and `dopri` reaches them immediately. The worker's evaluation and the main-thread renderer's curve sampling both went through that path, so both failed.

    Fixed upstream in math-expressions 2.0.0-alpha95, which registers numeric itself; this bumps to it.

- e6064be: Fix a `<pegboard>` removed from a document coming back, and stop it taking a `<label>` it cannot draw.

    A pegboard listens for the graph's bounding box changing so that it can re-tile as the graph is panned or zoomed. That listener was never removed. The board outlives a pegboard taken out of the document — one inside a `<conditionalContent>` that switches off, say — so the next pan or zoom found no pegs and built a fresh set. Those pegs belonged to no component, so nothing could ever remove them; only reloading cleared them. The listener is now registered once, when the pegboard arrives, and removed when it goes.

    A `<pegboard>` also no longer takes a `<label>`. It fills the whole visible region, so there is nowhere for a label to sit, and none was ever drawn — one written on a pegboard was read and then dropped. It is now reported as the invalid child it is.

- 6c812b5: Add message catalogs for twelve African and Berber languages: Northern Sotho, Swati, Venda, Tsonga, Kikuyu, Bemba, Luo, Sango, Fula, Kabyle, Standard Moroccan Tamazight and Tachelhit.

    `documentLocale` and `<document lang>` work for all twelve with nothing configured, and each reaches `<document lang>`'s autocomplete. Northern Sotho, Swati, Venda and Tsonga complete South Africa's spoken official languages, which now all have catalogs. Fula is an ISO 639-3 macrolanguage, so Maasina, Adamawa, Nigerian and the other Fulfulde codes reach its Pulaar catalog too. Tifinagh is new to the roster with Tamazight and Tachelhit and needed nothing from `direction.ts`, since it runs left to right; Kabyle is in Latin letters, because that is what CLDR fills a bare `kab` in as, and a reader arriving under `ff-Adlm`, `kab-Tfng` or `shi-Latn` reaches the catalog and gets the script it is written in.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. All twelve leave the two chemistry tables to English, and unlike recent batches they split no ways at all: every one is the school-system case, across a row of education ministries that teach secondary science in English, Afrikaans, Portuguese, French or Arabic. Afrikaans, in the same South African classrooms, supplies the whole table — which is a fact about the medium of instruction rather than about either language.

- 1c07eb6: Seed unreviewed message catalogs for four more African languages: Mende
  (`men`), Umbundu (`umb`), Kimbundu (`kmb`) and Zarma (`dje`). A document
  declaring one of these languages now renders its style descriptions, section
  headings, boolean words, answer buttons, editor chrome and diagnostics in it
  instead of falling back to English. The chemistry element tables are
  deliberately left out of all four and still fall back to English.

    Every string is machine-generated and has not been read by a speaker; each
    catalog says so in its header. Correcting one needs no permission.

    Zarma is a member of the Songhay macrolanguage, so readers arriving under
    `ddn`, `hmb`, `khq`, `ses`, `tda` or `twq` now reach it as well. A bare `son`
    is deliberately still served English: CLDR has no opinion about which Songhay
    variety it means, so choosing one would be a guess rather than a published
    fact.

    Umbundu and Kimbundu are the first catalogs in the roster centred on Angola,
    and Mende the third for a language of Sierra Leone.

- c39e46d: Add message catalogs for Ilocano, Waray, Hiligaynon, Kapampangan, Bikol, Balinese, Minangkabau, Acehnese, Madurese, Tetum, Tongan, Fijian, Tahitian, Chamorro and Tok Pisin.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="ilo"` and `<document lang="to">` work with nothing configured, and all fifteen reach `<document lang>`'s autocomplete.

    The batch takes the roster across the Philippines, the Indonesian archipelago, Timor-Leste, Polynesia, Micronesia and Papua New Guinea, and it brings the first Bikol macrolanguage fold: `bcl`, `bto`, `cts` and the other members reach the Central Bikol catalog rather than falling to English.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

- 3a3acd3: Add a message catalog for Klingon, the roster's first constructed language.

    `documentLocale="tlh"` and `<document lang="tlh">` work with nothing configured, and Klingon reaches `<document lang>`'s autocomplete. `tlh` is a registered IANA primary subtag, so it negotiates like any other individual language; `tlh-Piqd` reaches the Latin catalog, since Unicode does not encode pIqaD.

    This is an **unreviewed machine-generated seed**, and every file says so in its header. It is also the first catalog that is partial for a lexical rather than a curricular reason: Klingon's lexicon is closed — every word in it is one Marc Okrand has published — so words such as _parabola_, _attribute_ and _variant_ simply do not exist. It translates 160 of the 562 keys, using Okrand's published geometry vocabulary where it exists («gho» circle, «mey'» polygon, «chav» function) and leaving the rest to English rather than inventing roots, which is what makes seeding safe here as everywhere else.

    Markers and regions now build their one-colour description through the same message a stroke does. Every catalog writes that branch as the identity, so no language's output changes.

- a8be1de: Seed unreviewed message catalogs for twelve more languages, all written in
  Cyrillic and all spoken in the Russian Federation: Bashkir (`ba`), Chuvash
  (`cv`), Yakut (`sah`), Tuvan (`tyv`), Buryat (`bua`), Kalmyk (`xal`), Udmurt
  (`udm`), Komi (`kv`), Erzya (`myv`), Mari (`chm`), Ossetian (`os`) and Chechen
  (`ce`). A document declaring one of these languages now renders its style
  descriptions, section headings, boolean words, answer buttons, editor chrome
  and diagnostics in it instead of falling back to English. The chemistry element
  tables are deliberately left out of all twelve and still fall back to English.

    Three of the twelve are ISO 639-3 macrolanguages, so a reader arriving under a
    member code now reaches the catalog rather than English: Mongolia and China
    Buriat (`bxm`, `bxu`) reach Buryat, Komi-Permyak (`koi`) reaches Komi, and Hill
    Mari (`mrj`) reaches Mari. Each of those catalogs is written in one standard —
    Russia Buriat, Komi-Zyrian, Meadow Mari — and says so in its own header.

    Every string is machine-generated and has not been read by a speaker; each
    catalog says so in its header. Five carry an additional confidence caveat —
    `locales/cv`, `locales/tyv`, `locales/udm`, `locales/xal` and `locales/ce` —
    and two of those are worth naming: `locales/xal` (Kalmyk) is the least certain
    of the twelve, and `locales/ce` (Chechen) is the one catalog that agrees words
    with a noun class and is honest that it could verify the class markers but not
    the class of every noun it needed. Correcting any of this needs no permission.

- 9f2a2e1: Add message catalogs for twelve South Asian languages: Sanskrit, Maithili, Bhojpuri, Konkani, Dogri, Bodo, Manipuri, Santali, Kashmiri, Dhivehi, Tibetan and Dzongkha.

    `documentLocale` and `<document lang>` work for all twelve with nothing configured, and each reaches `<document lang>`'s autocomplete. Konkani and Dogri are ISO 639-3 macrolanguages, so Maharashtrian Konkani (`knn`) and Kangri (`xnr`) reach their catalogs too. Three scripts are new to the roster — Ol Chiki for Santali, Thaana for Dhivehi and Tibetan for both Tibetan and Dzongkha — and Kashmiri and Dhivehi bring the right-to-left catalogs to ten, needing nothing from `direction.ts`. Manipuri is written in Bengali letters rather than Meetei Mayek, because that is what CLDR fills a bare `mni` in as; its header says so and says a `mni-Mtei` catalog beside it is owed.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. All twelve leave the two chemistry tables to English, for five different reasons the headers set out: seven are the school-system case, Bodo and Sanskrit have no settled list of all 118 to seed from, Santali has neither the schooling that reaches the table nor a list behind it, Dhivehi has both halves at once, and Tibetan alone has the names but no single convention to reproduce — while Dzongkha, in the same script, is partial for the opposite reason. Kashmiri's header additionally records that its adjectives should agree for gender and that this seed does not attempt it.

- 570cd8d: Seed unreviewed message catalogs for ten more languages: Baoulé (`bci`), Bini
  (`bin`), Bulu (`bum`), Jola-Fonyi (`dyo`), Efik (`efi`), Ewondo (`ewo`),
  Kpelle (`kpe`), Loma (`lom`), Susu (`sus`) and Urhobo (`urh`). A document
  declaring one of these languages now renders its style descriptions, section
  headings, boolean words, answer buttons, editor chrome and diagnostics in it
  instead of falling back to English. The chemistry element tables are
  deliberately left out of all ten and still fall back to English.

    Every string is machine-generated and has not been read by a speaker; each
    catalog says so in its header. Several of the ten — Ewondo, Bulu, Bini,
    Urhobo, Jola-Fonyi, Susu, Kpelle and Loma — carry an additional honest
    confidence caveat in their headers: low online lexical coverage for these
    languages means heavier reliance on English or French loanwords, and Loma in
    particular is the least digitized language seeded so far. Correcting any of
    this needs no permission.

- c3d8556: Seed unreviewed message catalogs for six more West and Central African
  languages: Kongo (`kg`), Fon (`fon`), Nigerian Pidgin (`pcm`), Krio (`kri`),
  Kabiyè (`kbp`) and Temne (`tem`). A document declaring one of these languages
  now renders its style descriptions, section headings, boolean words, answer
  buttons, editor chrome and diagnostics in it instead of falling back to English.
  The chemistry element tables are deliberately left out of all six and still fall
  back to English.

    Every string is machine-generated and has not been read by a speaker; each
    catalog says so in its header. Correcting one needs no permission.

    Kongo is a macrolanguage, so a reader arriving under `kwy`, `ldi`, `kng` or
    `kon` now reaches it as well. Kituba (`ktu`, `mkw`) is deliberately _not_ folded
    onto Kongo: it is a creole of Kikongo rather than a variety of it, and a Kituba
    reader would be served a different language.

    Kabiyè has no CLDR language name, so it takes a `LOCALE_NAME_FALLBACKS` entry
    and appears as "Kabiyè (Kabɩyɛ)" in `<document lang>`'s autocomplete and context
    help rather than as the bare code "kbp".

- 90a33ae: Add message catalogs for eleven West and Central African languages: Rundi, Nyankole, Luba-Lulua, Kituba, Mooré, Dagbani, Dyula, Mandinka, Ga, Tiv and Kanuri.

    `documentLocale` and `<document lang>` work for all eleven with nothing configured, and each reaches `<document lang>`'s autocomplete. Kanuri is an ISO 639-3 macrolanguage, so the Manga, Bilma and Tumari codes reach its Central Kanuri catalog too; `man`, the Manding macrolanguage, is the first this repository has catalogs for three _members_ of rather than for itself, and it reaches Mandinka because CLDR's likely-subtags resolves a bare `man` to the Gambia. Rundi's directory is named `rn` and needs no alias, since `Intl.getCanonicalLocales` already rewrites `run` to it. A Manga Kanuri reader arriving under `kby-Arab` reaches the catalog and gets Latin, which is the same debt `ha-Arab` and `ff-Adlm` already carry.

    Locales that CLDR has no name for are now labelled with a name instead of with their own code in `<document lang>`'s autocomplete and context help. That covers `dag`, `ktu` and `mnk` from this batch — now "Dagbani (Dagbanli)", "Kituba (Kikongo ya leta)" and "Mandinka (Mandinkakaŋo)" — and also fixes `nah`, added in an earlier batch, which had the same gap and now reads "Nahuatl (Nāhuatl)".

- 3c33536: Add `<slopeField>` and `<vectorField>` graphical components for drawing direction fields on a `<graph>`.

    `<slopeField>y - x</slopeField>` draws the slope field of a differential equation as tick marks on a lattice; `<vectorField>(y, -x)</vectorField>` draws a two-output function as arrows, either scaled by magnitude or normalized to show direction alone. Both take their function inside the component, either as a bare expression or as a `<function>` child, which may be a reference to one declared elsewhere and may take one input or two. A bare expression is read as a function of both `x` and `y`; a `<function>` child keeps whatever variables its own author named. Given a function with the wrong number of outputs for the component, a field draws nothing and warns, naming the sibling component that does want it. The lattice they are sampled on is set by `dx`, `dy`, `xoffset` and `yoffset`, which mirror `<pegboard>`'s attributes of the same names, along with `markLength` (measured in pixels) and `maxMarks`. A slope mark is centered on its lattice point, sampling the tangent line through it, while a vector field's arrow has its tail on the lattice point so it shows the vector at that point.

    Authors previously built these by nesting `<repeatForSequence>` to emit one `<lineSegment>` per lattice point, which does not scale: the reactive core has to evaluate several math expressions per mark and JSXGraph creates an SVG element for each one. A field of a few hundred marks built that way takes about 16 seconds to appear; `<slopeField>` draws a field of comparable density in about 1 second, using a constant number of SVG nodes instead of one per mark, because the whole field is a single curve whose coordinate arrays carry NaN pen-ups between marks.

    Two things follow from doing the geometry in the renderer that the hand-built version could not do. The field re-tiles from the live bounding box as the graph is panned or zoomed, rather than being pinned to a hard-coded range; and marks are sized in pixels, so they stay the same length and show the true visual angle even when the axes are not equally scaled — the hand-built version was only correct under `identicalAxisScales`. `maxMarks` bounds the work by coarsening the lattice when zoomed out, rather than leaving the mark count unbounded.

- bd38f21: Viewer: make the virtual keyboard usable on phones and tablets.

    On a touch device the Doenet keyboard and the device's own on-screen keyboard
    were competing for the same screen. Tapping a math input raised the system
    keyboard, which on iOS covered the Doenet keyboard tray outright; on Android,
    dismissing it was futile, because pressing a Doenet key blurred the input and
    the refocus that followed summoned the system keyboard again.

    A math input on a touch device now sets `inputmode="none"` from the outset —
    not merely once the tray is open, which would be too late to stop the system
    keyboard appearing at the first input the reader taps — so the device leaves
    its own keyboard down. Focus, the caret, selection, and any physical keyboard
    still work as before. The tray also declines focus when it is pressed, so the
    input no longer blurs and is no longer refocused on every key. Tabbing into
    the tray does not end the edit either — the keys still go to the input that
    was left, and what was typed is committed once focus leaves the tray for
    somewhere other than that input. Closing the tray hands the device's keyboard
    back; the choice is remembered, so the tray stays shut, and the system
    keyboard keeps coming up, as the reader moves between math inputs until they
    ask for the Doenet keyboard again. When the
    system keyboard is the one in use, it no longer capitalizes or autocorrects
    what is typed into a math input.

    The tray now follows focus on touch devices: it opens when a math input takes
    focus and gets out of the way when focus moves to something else, such as a
    text input, whose editing wants the device's own keyboard. Several viewers can
    share a page; the tray stays open while any of them has a math input focused.
    On a desktop the tray remains under manual control, exactly as before.

    Which input the keyboard types into is now recorded explicitly rather than
    inferred from a 100 ms window between a blur and a tray press. Besides being
    deterministic, that decouples typing from `document.activeElement`, which is
    the prerequisite for operating the keyboard from the keyboard (#747). The
    record is also taken correctly for a math input focused the instant it
    appears, which used to leave the virtual keyboard typing nowhere until the
    reader left that input and came back to it.

    Note for embedders of `@doenet/doenetml-iframe`, where the wrapper hosts the
    tray and the iframe holds the viewer, and the two can come from different
    releases — a `doenetmlVersion` or `standaloneUrl` naming a particular release,
    a document declaring an `xmlns` version that the wrapper's version
    autodetection pins to, or simply a wrapper installed before the viewer it
    loads from the CDN. A viewer from this release **can** be driven by a tray
    from before it: the old tray announces itself by the `accessed` message it
    sends as it takes focus, and its keys are then delivered to the math input the
    same press blurred a moment earlier, with the caret given back afterwards —
    including when the press carried no key, such as opening the tray while
    already editing an input. Only that input, and only that moment: a press made
    after the reader has left a math input of their own accord types nowhere and
    moves no caret, as before. Under such a tray the Doenet keyboard is the only
    one on offer on a touch device: the tray does not follow focus, so the reader
    opens it themselves as they always did with it, and closing it does not hand
    the device's own keyboard back, because that tray has no way to report that
    they asked for it. This is the pairing that arises the moment a new viewer is
    published under an already-deployed wrapper, so it is the one worth keeping
    working — without it, a phone reader would meet a math input that raises no
    keyboard at all and a Doenet keyboard that types nothing.

    The opposite pairing cannot be rescued from the viewer's side: a viewer from
    before this release typed only in response to a blur that this tray no longer
    causes. An embedder pinning a viewer older than this release should pin the
    wrapper with it. Physical keyboards are unaffected either way.

    Closes #1692.

## 0.7.23

### Patch Changes

- e8253e7: Fix `@doenet/standalone` rendering every language in English.

    The bundle published as 0.7.22 never requested a message catalog. A document declaring `<document lang="ar">` was recognized in every visible way — it laid out right to left, negotiated its locale, labelled itself `lang="ar"` — and then read "Check Work", because the catalog that would have said otherwise sat unfetched beside the bundle.

    The one file held two copies of `@doenet/i18n`: one built from source for `src/index.tsx`, which installs the loaders that fetch the served catalogs, and one already compiled into `@doenet/doenetml`, which is the copy the viewer resolves a language through. The loaders are module-level state and do not cross between instances, so the viewer's copy held none, judged every language unloadable, and fell back to English — which is exactly what it is supposed to do when a catalog cannot be reached, and therefore said nothing about it.

    `@doenet/doenetml` now re-exports `setLocaleLoaders` and `fetchLocaleLoaders`, and `@doenet/standalone` reaches them through the same entry point its viewer comes from, which makes the setter and the reader one instance. A host installing its own catalogs should import them from `@doenet/doenetml` for the same reason.

    Two guards, because neither half of this was visible: `npm run check:i18n-instances` fails the build when any built package holds more than one copy of `@doenet/i18n` in one script, and a component spec renders a document in a language only a served catalog carries and asserts the request goes out.

## 0.7.22

### Patch Changes

- ca0e785: Keep the whole check-work widget in one language.

    The button rested on a label in the document's language and then reported "Correct", "37% Credit" or "Response Saved" in the reader's, so an activity declaring `lang="es"` read with `uiLocale="en"` said "Revisar" and then "Correct" on the same control.

    The button, its verdict, the attempts-remaining message beside it and the validation state announced on the input now all follow the document. An author can name that button from their own prose — "Pulsa el botón $ans.submitLabel" — and a sentence that names the button has to name what the button actually says, so the label, the prose pointing at it, and the verdict are all one language.

    Nothing changes when the reader's language and the document's agree. Where they differ the whole widget is now the document's — including when an activity declares no language at all, which counts as English: a reader who set `uiLocale="es"` used to see a Spanish "Correcto" beside an English "Check Work", and now sees the control wholly in English. One language on one control is the trade.

    Error boxes still follow the reader: a diagnostic is addressed to whoever is looking at the screen, and no authored prose ever refers to one.

- 84e1ec6: Write the names the chemistry components generate in the document's language: all 118 element names, the name an ion takes, and the message shown where a symbol names nothing.

    Symbols, formulas, and anything an author's `<award>` compares against by value are unchanged. Only what is displayed as prose moves. An element's periodic group, its phase at STP and its metal category read as words but are compared as values — `$atom.groupName = Noble Gas` — so they stay as the atom database spells them in every language.

    An ion's name is now looked up rather than derived. English builds an anion's name by stripping a trailing "ine" and adding "ide", with a small table for the words that rule does not fit — that is English morphology, and no other language derives its anion names that way. Each language supplies its own names instead. A transition metal's oxidation state keeps its Roman numeral, which is international, but where it sits and how it is punctuated is now the catalog's to say.

    A document that declares no language reads exactly as it did before.

- fd3ee74: Translate Chinese into both scripts: `zh-Hans` for Simplified and `zh-Hant` for Traditional.

    Catalogues the pair by script rather than leaving Simplified as a plain `zh`, which is what makes a Traditional reader reach Traditional text. Locale negotiation tries the region-stripped tag before it consults likely-subtags, so a catalog named `zh` would answer `zh-TW`, `zh-HK` and `zh-MO` ahead of `zh-Hant` — a reader in Taipei would be served Simplified. Named by script, `zh-CN` and `zh-SG` reach `zh-Hans`, the Traditional regions reach `zh-Hant`, and a bare `zh` reaches `zh-Hans`, which is what it means.

    `<document lang="zh">` and `documentLocale="zh"` therefore render Simplified, as the tag says. `zh-Hans` and `zh-Hant` are what `<document lang>`'s autocomplete offers, as _Simplified Chinese (简体中文)_ and _Traditional Chinese (繁體中文)_.

    The Traditional catalog is a full translation rather than a character conversion of the Simplified one, and follows Taiwan usage where the two diverge — 預設 over 默认, 變數 over 变量, 質數 over 素数, 元件 over 组件, 參照 over 引用. A table's rows and columns are 列 and 欄, the opposite assignment to the mainland's, so the matrix and data-frame messages are not a mistranslation of their Simplified counterparts. Several elements are named differently too, 矽 for silicon among them.

    Both remain **unreviewed machine-generated seeds**, as their headers say. Both are complete, so neither leans on the other, and a Traditional reader never falls through to Simplified: `zh-Hant` and every region that implies it negotiate to `["zh-Hant", "en"]`.

- 97d65a5: Editor: Add bidirectional click-to-navigate between the source editor and the rendered preview.

    Clicking a rendered element now moves the editor's cursor to (and reveals/centers) its source location, and moving the editor's cursor scrolls the preview to follow, debounced so it doesn't fight active typing. Works in both the VS Code extension's preview panel and `DoenetEditor`'s built-in CodeMirror editor. Clicks on a graph navigate to the `<graph>` source, clicks on the graphical elements inside it (point, vector, line, ray, lineSegment, circle, polygon, polyline) navigate to the element's own source, and drag releases don't navigate.

    Implementation notes: the core now includes each component's source `position` in its renderer instructions; `DocViewer` maintains an id-to-position map from that stream to power a delegated capture-phase click handler and a `scrollToSourceOffset` prop; the line-family renderers report clicks on their JSXGraph elements through a `DocContext` callback at the same click-vs-drag disambiguation point that powers `triggerWhenObjectsClicked`. Content brought in by a copy (e.g. `$g` or `<graph extend="$g">`) navigates to the copy the author wrote where it renders, not to the copied component's original definition.

    Also fixes `@doenet/codemirror`'s library build, whose Vite config pointed `lib.entry` at `CodeMirror.tsx` instead of `index.ts` — silently dropping any runtime (non-type-only) export added to `index.ts` from the built bundle that `@doenet/doenetml` consumes.

- 67835f6: Editor: click-to-navigate now requires Cmd+click (macOS) / Ctrl+click (Windows/Linux), like go-to-definition, so plain clicks interact with the document without moving the editor.

    - Preview → editor (both the VS Code preview panel and `DoenetEditor`): navigation to an element's source fires only with the modifier held, including clicks on graph boards, margins, and individual graph elements (Cmd/Ctrl+Enter is the keyboard equivalent on a focused graph element). The element's normal click behavior still fires alongside navigation.
    - `DoenetEditor` editor → preview: the debounced follow-the-cursor scroll is replaced by Cmd/Ctrl+click on a spot in the source, which scrolls the preview to the element rendered from that offset. Typing and plain cursor moves never scroll the preview. `Cmd/Ctrl+Alt+P` does the same for the cursor's position, so the gesture is reachable without a mouse. The code editor otherwise reads that same modifier as "add another selection range", so mouse-driven multiple selections are turned off in it: the gesture leaves a single cursor where you clicked, and extra cursors now come from `Cmd/Ctrl+D` instead.
    - VS Code editor → preview keeps following the cursor, as it does today, since the VS Code API exposes no mouse modifiers for editor clicks and so has no way to spell the web editor's Cmd/Ctrl+click gesture. Two additions: a `Scroll Doenet Preview to Cursor` command bound to `Ctrl+Alt+P` (`Cmd+Alt+P` on macOS), rebindable from the Keyboard Shortcuts UI and the same chord as the web editor — on macOS that chord otherwise toggles the find widget's Preserve Case, which the new binding takes over while the text of a Doenet file has focus; and a `doenet.preview.scrollPreviewWithEditor` setting (default on, like VS Code's own `markdown.preview.scrollPreviewWithEditor`) that turns the cursor-following off, leaving the command as the only thing that moves the preview.
    - For host apps driving `DoenetViewer` directly: `onSourcePositionClick` now fires only for modified clicks, so a host no longer has to filter plain ones out itself. `scrollToSourceOffset` is unchanged for hosts that drive it from a moving cursor, but a host that drives it from a discrete gesture should set it back to `null` between requests, so that repeating the same offset scrolls again.

    Since touch devices have no modifier key, click-to-navigate is unavailable on touch.

- becd31c: Context help now names the shortcut that works on a Mac: Option+I.

    The panel's "Press Ctrl+Space to see all N components" footer named a key
    combination Mac users cannot use. CodeMirror binds a literal Control+Space on
    every platform, but macOS claims Control+Space for "Select the previous input
    source", so the keystroke is swallowed before the editor sees it. CodeMirror
    ships mac-only alternates for that reason, and the panel now points at one of
    them (Option+I) when running on a Mac; other platforms still see Ctrl+Space.
    The authoring guides that point at the autocomplete menu name the Mac
    alternate too.

    Closes #1537.

- ca53727: Render the editor's context-help panel in the reader's language.

    The panel that explains whatever the cursor is on was the last English surface left inside the editor. Its labels, its placeholder, and the sentences it writes about a reference — "`$m` is a reference to `<point>` (line 4)" — now come from the catalogs, with Spanish alongside.

    Those sentences stay whole rather than being split at the markup inside them, so a translation decides where each quoted name sits and how the sentence is punctuated around it. Element names, attribute names and `styleNumber` stay as written, and the descriptions the panel shows still come from the schema, which is generated from the documentation and is not translated.

- c205608: Editor: fix the code editor's text-selection highlight so highlighted (selected) text stays legible, especially in dark mode.

    The selection highlight was rendering with CodeMirror's built-in light lavender (`#d7d4f0`) in every mode: the theme's own selection rule never took effect (CodeMirror's base theme targets the selection with a higher-specificity selector), and the editor was never told it was in dark mode, so it also fell back to CodeMirror's light-mode defaults. On the dark canvas the near-white and brightly-colored syntax tokens were then washed out under the pale highlight — and clicking away from the editor made it worse, reverting the blurred selection to the base light-gray default.

    The dark-mode selection is now a dark navy (`#092c4d`) that keeps every syntax token — down to the dim comment gray — at WCAG AA contrast (≥ 4.5:1) while still reading as a selection, and light mode now correctly uses its intended neutral gray. The override matches CodeMirror's base-theme selector for both the focused and blurred states, and the theme now passes the real brightness to CodeMirror so its base defaults align.

    The light-mode comment color is also darkened slightly (`#656d76` → `#5c636d`) so highlighted comments clear WCAG AA against the light selection background too (they previously sat at ~4.1:1); it remains above AA on the white canvas.

    Adds `@doenet/codemirror` Cypress component tests (`selectionAccessibility.cy.tsx`) that select highlighted code and assert the WCAG contrast between each rendered token color and the actual selection-background color, in light mode, dark mode, and after the editor is blurred. (`cy.checkA11y` can't be used for this: axe-core cannot resolve CodeMirror's separate selection layer / `::selection` pseudo-element and instead compares tokens against a phantom white background.)

- 4ef80b6: Fix a "Found a duplicate componentIdx" crash when content containing a dynamic index reference (such as `$p[$i]`) is repeatedly removed and recreated.

    A reference with a dynamic index creates a hidden copy to resolve the index (for example, the copy that evaluates `$i` in `$p[$i]`). That copy lives in the referencing component's internal reference resolution rather than among its children or attributes, so deleting the component left the copy behind. When the surrounding composite — for instance a `<conditionalContent>` case or the branch of a `<triggerSet>` — later recreated its replacement and reused the same reserved component indices, the leaked copy's index collided and the activity errored. Deletion now also removes the copies created for reference-path indices, so such content can be recreated cleanly.

- d798fb3: Warn that the `description` attribute is deprecated in favor of a `<shortDescription>` child.

    `<image description="A tree" />` has quietly gone on working since version 0.6: normalization rewrites the attribute into a `<shortDescription>` child, so it still supplies the alt text. But the attribute is in neither the schema nor the documentation, which left old source being carried forward with no indication that it is writing something no longer supported. It now says so, on all ten components that accepted it — `<image>`, `<video>`, `<graph>`, `<answer>` and the `<*Input>`s — and keeps working exactly as before.

- f363e32: Offer the languages DoenetML has translations for as autocomplete and help for `<document lang>`.

    Typing `lang="` in the editor now lists each language by tag, named in English
    and in itself — `es` as "Spanish (español)" — and the context-help panel shows
    the same list under "Suggested values". The list comes from the catalogs in the
    repository, so a language added later appears in both places without anyone
    maintaining a second copy of it.

    They are suggestions, not a constraint. `lang` still takes any BCP-47 tag, and
    a document in a language nobody has translated the interface into is not a
    mistake: its tag reaches the rendered `lang` attribute, where a screen reader
    picks a voice and the browser hyphenates, with only the prose the core computes
    falling back to English. So the editor draws no squiggle under a tag it does
    not recognize, the help panel says "Suggested values" rather than "Allowed
    values" so it does not claim a rule nothing enforces, and typing an unlisted
    tag unquoted still gets the same offer to quote it that any free-text attribute
    gets.

- 164d88e: Render the editor's own chrome in the reader's language.

    The viewer chrome was translated; the editor's was not, so a reader who set `uiLocale="es"` — or opened a document declaring `<document lang="es">` — got a Spanish document inside an English editor. It showed worst in the Diagnostics panel, where a translated message sat beside an untranslated `Line #2`.

    The footer, the diagnostics and responses panels, the variant picker, the accessibility button and the update button all follow the same language now, and that language is the one the viewer resolved rather than the one the surrounding host chrome uses — so the two halves of the editor can never disagree. Spanish translations ship with it.

- f630ca2: Show the editor's diagnostic tooltips in the reader's language: the message, the severity heading above it, and the accessibility headings.

    Hovering a squiggle was the last place a diagnostic stayed English no matter who was reading. The checks the language server runs as you type — an unrecognized element, one in a parent that doesn't accept it, an unknown attribute, a value outside its enumeration — now read in the same language as the Diagnostics tab beside them.

    The lint panel and what a screen reader announces follow the same text, so no surface of one diagnostic disagrees with another. A document that declares its own language is read in that language here too, the same as everywhere else the reader's language is left unset.

    A language that arrives after the editor is already up — a host switching it, or a `<document lang>` the viewer has only just parsed — redraws the squiggles that are already marked, rather than leaving them in the previous language until the next edit.

    Also fixes squiggles disappearing when the editor re-renders. Re-rendering `<DoenetEditor>` reconfigures the CodeMirror instance behind it, which used to discard every diagnostic on screen — and nothing brought them back until the language server next published. The editor now carries the lint state in its own configuration, so what is marked stays marked.

    With no locale configured anywhere, every tooltip reads exactly as it did before.

- b97857e: Render the red error box inside a document in the reader's language, instead of leaving it English beside a Diagnostics panel that was already translated.

    The same error reported in two places used to read in two languages: the panel showed the reader's, the box in the document showed the English the worker wrote. The box now renders from the same code and arguments the panel does, so the two agree.

    The line the error was found on follows the reader too. It is a message with a line number in it rather than a sentence the worker assembles, so a translation can put the number where its own language wants it.

    An error that has no code yet still shows the English it arrived with, unchanged.

- e8d9809: Editor: stop the hover from showing one problem twice, and let error messages
  be translated like every other diagnostic.

    Errors raised while the source is being turned into components are thrown, not
    built, and the `_error` component they become had nowhere to keep the code
    naming the situation — so an error was the one diagnostic that could only ever
    reach the reader in English. It now carries the code and its arguments through,
    and the invalid-component-type, repeated-attribute and invalid-attribute errors
    are translatable wherever diagnostics are shown — the Diagnostics panel, the
    editor hover, and a host's `setDiagnosticsCallback`. The error box drawn in the
    document itself still reads in English; that is a separate step.

    That also fixes what would have surfaced as duplicate squiggle text: the LSP
    merges the parser's copy of a diagnostic with the worker's echo of it, and once
    the echo is rendered in the reader's language the two are no longer the same
    string. A record is now matched by its message and, when it has one, also by
    its code plus the arguments filling it in — agreeing on either makes it the
    same diagnostic, so a copy that has a code and one that doesn't still collapse
    while they agree on the English. The arguments are part of the match because a
    code names a message template rather than one occurrence of it: a single
    component can report the same code twice with different values, and both still
    reach the author.

- abf2779: Graph: warn about an unusable `grid` value instead of failing.

    A `grid` whose pieces could not be parsed — `grid="(1, 2)"`, where the space falls inside the parentheses — took the whole document down with a red `Expecting ) or ]` box. It is now reported as an invalid value like any other.

    Values that were already ignored in silence, such as `grid="(1,2) (3,4)"`, `grid="0 1"`, and `grid="1"`, now say so: the warning names the value and the forms `grid` accepts. A value that comes from a reference stays quiet: `grid="$gx $gy"` is unusable until the reader fills the inputs in, and `grid="$choice"` is how a reader picks `none`, `medium`, or `dense` in the first place.

    The editor's own description of `grid` was offering values it never accepted — `off`, `minor`, `major`. It now describes the values it does accept.

- dd4f83e: Graphs: stop math drawn inside a graph from taking a keyboard tab stop.

    A graph is presented to assistive technology as a single image named by its `<shortDescription>` — or hidden entirely, when it is `decorative` — so a label drawn inside it is not separately reachable. MathJax, though, marks every expression it renders as focusable, which put a tab stop on each math label in the graph: `<graph><label><m>A</m></label></graph>` made keyboard users stop on an `A` that is not in the accessibility tree and does nothing when focused.

    Math drawn inside a graph is now skipped when tabbing. Math elsewhere on the page is unchanged, as are the graph's own keyboard-navigable objects and any input or button anchored in it — those still take focus as before.

- 2049662: Agree the Hindi word joining a fill pattern to the shape it fills. `वाला` is itself an adjective that agrees with the shape, so a filled line with dots now describes itself as `बिंदुओं वाली हरी भरी हुई रेखा` rather than putting a masculine word in front of a feminine noun.
- dd10466: Translate more of the words the core computes into a document: boolean words, the default submit-button labels, and the `if`, `or` and `otherwise` a piecewise function writes around its branch conditions.

    A `<boolean>` or `<booleanInput>` in a Spanish activity now reads "verdadero" and "falso" where an author interpolates `$b.text` into their prose. The _value_ is untouched: `true` and `false` are DoenetML syntax, so an `<award>` comparing against them, and saved state holding them, work the same in every language. Where a boolean is read back out of text — `$b.text` bound to an input — both spellings are accepted.

    An answer's submit button says "Revisar" instead of "Check Work" in a Spanish activity, and the same for a section-wide check-work button. Only the _default_ is translated: `submitLabel="Ready?"` is the author's own wording and passes through verbatim in every language, including when it happens to match the English default.

    `<intComma>` groups by the document's own conventions rather than always in English — `25.236.501,35` in Spanish or German, `12,34,567` in Hindi. It still groups rather than rounds, so a value written with trailing zeros keeps them.

    `<pluralize>` works by running an English model over its text, and there is no equivalent for an arbitrary language. In a document written in another language it now leaves the text alone and says so, rather than silently doing nothing — unless the author supplied a `pluralForm`, which needs no model and is used in every language, with `basedOnNumber` choosing between the two forms. `<lorem>` stays Latin in every language, which is what placeholder text is for.

    Numbers inside mathematics keep `.` as their decimal separator in every language. A decimal comma is a real and wanted feature, but it has to arrive on the input side at the same time — until then, changing it would change what a grader compares rather than only how it looks.

    An answer's or section's `showCorrectness` and `colorCorrectness` are now properties an author can reference as `$a.showCorrectness` and `$a.colorCorrectness`, reporting the resolved values after any enclosing section's setting, hand-grading and the activity-wide flag are taken into account. The raw attribute values behind them, and the raw value behind a submit label, are no longer reachable under their internal names.

    With no locale configured, every one of these reads exactly as it did before.

- ea07d40: Give stable codes and translatable messages to the remaining directly authored
  diagnostics in the worker: the PreFigure renderer's fallbacks, `<updateValue>`,
  `<copy>`, `<collect>`, `<dataFrame>`, `<answer>` and section-wide check work,
  `<module>` attributes, `<conditionalContent>`, `<slider>`, pretzel validation,
  `<mathInput>` function names, and invalid attribute values. Lists and counts in
  these messages now agree through the catalog rather than through string
  concatenation.
- 0110575: Give stable codes and translatable messages to the diagnostics raised by the
  math components: `<circle>`, `<function>`, `<sequence>` and
  `<selectFromSequence>`, `<animateFromSequence>`, `<odeSystem>`, `<angle>`,
  `<parabola>`, `<intersection>`, and the ionic-compound and eigendecomposition
  helpers. Counts inside these messages now agree with their nouns through the
  catalog rather than through string concatenation.
- 5760bf2: Give stable codes and translatable messages to another 48 diagnostics, covering
  accessibility checks, `<label>`'s `for` attribute, `<sideBySide>`, `<sort>` and
  `<shuffle>`, attract and constrain targets, and index ordering. The
  section-heading contrast warning now picks its dark-mode wording from the
  catalog and formats its ratio for the reader's locale instead of assembling
  English in the caller.
- 5873ff7: Translate the diagnostics that explain why unique variants could not be
  determined, and the warnings the PreFigure graph conversion raises.

    These were the largest group of messages still reaching authors only in English.
    Three helpers built them on their callers' behalf, so roughly sixty messages sat
    behind three diagnostic constructions — invisible to the migration's own
    progress count, and unreachable by any translation.

    The English is otherwise unchanged. The one exception is a PreFigure warning
    about a descendant with no component type, which now names it `<?>` rather than
    `<unknown>`: the subject of these warnings is handed to the message as an
    argument, so an English word there is one no translation can reach.

- e2ddc2d: Stop reporting the core's broken invariants as diagnostics.

    Eighteen messages raised when something inside the core does not add up — a
    state variable that should exist and doesn't, an array index past the end of
    its own array, a parent that vanished before its children were added — no
    longer reach the diagnostics list. They name state variables and component
    indices, never anything in the document, and there is nothing an author can do
    about one. They are now plain English lines on the console, worded exactly as
    before.

    Three more named something an author had written, and those become two
    translated warnings that say only that part: an index that cannot be applied
    now reads ``Cannot reference index `$p.styleDescription[1]` `` and is marked on
    the reference that wrote it rather than on whatever it pointed at, and a
    `<callAction>` whose `actionName` the target does not have now reads
    ``Cannot call submitAnswer on component `$p` `` rather than quoting a component
    index no author has seen.

- c021a4b: Translate the parser's diagnostics — the unclosed tags, mismatched quotes,
  invalid names and deprecation notices an author sees before anything runs, and
  usually the first Doenet message a beginner ever reads. Spanish included, so a
  `uiLocale="es"` reader now gets them in Spanish rather than in English.

    A parser error reaches the editor twice: once from the language server and once
    as the worker's echo of it. Both copies now carry the same stable code, so the
    editor recognizes them as one error and shows the translated one, instead of
    the same problem twice in two languages.

    The seventeen hand-written deprecation notices, which differed only in the
    attribute and component names they mentioned, are now three messages — one per
    shape — with the component name chosen in the catalog rather than pasted in
    beforehand, so a translation can place or drop that clause as its own grammar
    requires.

- 79fedef: Add a `lang` attribute to `<document>` and `documentLocale` / `uiLocale` settings to the viewer and editor, laying the groundwork for translated activities.

    `<document lang="es-MX">` declares what language the content is written in. The rendered activity then carries a matching `lang` attribute, so screen readers pronounce the content with the right voice and rules — an accessibility improvement that applies today, before any strings are translated.

    `<document>` also gains a public `locale` property reporting the language tag actually in effect, whether that came from an authored `lang` or from the host.

    Hosts can supply the same information from outside the document with the new `documentLocale` prop (`data-doenet-document-locale` on a standalone container), and can set the language of the surrounding interface separately with `uiLocale`, which defaults to following `documentLocale`. An authored `lang` always wins over the host's setting: the author knows what language they wrote in. Both settings are available through `DoenetViewer`, `DoenetEditor`, `@doenet/standalone`, and `@doenet/doenetml-iframe`; the React components additionally take a `localeResources` prop for supplying translated message catalogs.

    Language tags are accepted in any casing (`ES-mx` works the same as `es-MX`), and a blank tag counts as not set.

    Content itself is not translated yet. With the default locale, output is unchanged.

    Also corrects two long-standing errors in the `@doenet/standalone` README: it showed `data-doenet-*` settings on the inner `<script type="text/doenetml">` element, when they are read from the container element only, so attributes written on the script have never taken effect; and its usage example called a global named `renderDoenetToContainer`, which does not exist — the exported globals are `renderDoenetViewerToContainer` and `renderDoenetEditorToContainer`.

- e818298: Translate the viewer's own interface, and ship Spanish.

    Buttons, panel headers, error messages, and screen-reader announcements — "Correct", "Response Saved", "Max credit available: 80%", "1 attempt remaining", "Show footnote", the "(click to open)" beside a solution, hint, or collapsible section heading, the "This document contains errors!" banner, the matrix input's row and column controls, the subset-of-reals input's mode buttons, the orbital diagram's row, box, and arrow buttons, the ⓘ tooltip on an input's description, the virtual keyboard's labels — now come from message catalogs instead of being written into the code. Setting `uiLocale="es"` (or `data-doenet-ui-locale="es"` on a standalone container) renders all of it in Spanish, with no other configuration. An activity that declares `<document lang="es">` gets the Spanish interface automatically, since the interface follows the content's language unless a host says otherwise.

    Counts are pluralized by the rules of the language being rendered rather than by English's, so Spanish says "queda 1 intento" and "quedan 2 intentos" where English says "1 attempt remaining" and "2 attempts remaining".

    Hosts can supply their own catalogs through `localeResources` to add a language or correct a translation DoenetML ships.

    With no locale configured the interface is unchanged, apart from the startup message, which now reads "Initializing..." rather than "Initializing....".

- 9ccf23a: Translate style descriptions, and ship the Spanish vocabulary.

    "thick dashed blue line", "filled blue circle with a thick red border", "green square", "black with a yellow background" — the words `styleDescription`, `styleDescriptionWithNoun`, `borderStyleDescription`, `fillStyleDescription`, `textStyleDescription`, `textColor`, and `backgroundColor` report now come from message catalogs. An activity set to Spanish, by `documentLocale="es"` or by declaring `<document lang="es">`, describes its graphics in Spanish with nothing else configured.

    These are the words authors interpolate into their prose with `$line.styleDescription`, and the words a screen reader announces for a graph, so they follow the language the activity was _written_ in rather than the reader's interface language.

    Word order and agreement belong to the language, not to the code that assembles the sentence. Spanish puts adjectives after the noun and inflects them to match its gender, so it says "línea discontinua gruesa roja" where English says "thick dashed red line", and "círculo azul relleno con un borde grueso rojo" where English says "filled blue circle with a thick red border" — including agreeing the border's adjectives with the word for border rather than with the shape around it.

    A word an author writes themselves — `lineColorWord="chartreuse"`, `markerStyleWord`, or a CSS color asked for by name like `rebeccapurple` — is left exactly as written.

    A shape that names itself after another, such as a triangle or a rectangle, is now described with its own noun rather than by rewriting the finished English sentence, so `$triangle.styleDescriptionWithNoun` reads correctly in every language.

    Hosts can supply their own catalogs through `localeResources` to describe graphics in a further language, or to correct a translation DoenetML ships — the same way they already could for the interface.

    With no locale configured, every description reads exactly as it did before, with one exception: a `<regularPolygon>` reports its side count through the locale's own number formatting, so a thousand-sided one now reads "1,000-sided regular polygon" rather than "1000-sided regular polygon". Every side count anyone writes in practice is unaffected.

- 0ccc589: Give warnings and errors stable codes, and translate the first of them.

    Every diagnostic that has moved into the message catalogs now carries a permanent code — `doenet-w0001`, `doenet-i0001` — alongside its message. A code names one situation forever, whatever language the message is shown in and however the wording is later revised, so it is something to cite in a bug report or filter on. It reaches an embedding page on the diagnostic record, and the editor's language server publishes it in the standard LSP `code` field; nothing displays it on screen yet, which arrives with the documentation pages the codes will link to.

    Because a diagnostic now carries its code and the values that fill its message in, rather than a finished sentence, it can be shown in the reader's language. Diagnostics follow `uiLocale`, not `documentLocale`: they are addressed to whoever is looking at the screen, so a Spanish-speaking student working a French activity reads the activity in French and its warnings in Spanish. Setting `uiLocale="es"` now reports `<line>`, `<lineSegment>`, `<ray>` and `<vector>` diagnostics in Spanish with nothing else configured.

    Lists inside a message are assembled by whichever language ends up rendering it, rather than pieced together as English and handed over as a finished string. So the verb agrees with the list beside it — "slope is ignored" for one attribute against "slope and length are ignored" for two — and a message that has no translation yet keeps both its sentence and its list in English instead of mixing the two.

    Also fixed: a host that files its `localeResources` under a locale tag `Intl` cannot parse — `en_US`, the POSIX spelling, rather than `en-US` — no longer renders that catalog's messages that count things as `{???}`. That covers the chrome's "attempts remaining" and submitted-response counts as well as the new diagnostics: the host's own wording is used, with English counting and number conventions.

    The remaining messages still report in English and are unaffected. With no locale configured, every diagnostic reads exactly as it did.

- ab82a9d: Translate the last of the worker's author-facing diagnostics: circular
  dependencies in a copy or composite, references that resolve to nothing or to
  several things, children that do not match what a component accepts, an
  attribute value that falls back to its default, and the embed's
  DoenetML-version failure.

    Circular dependencies were reported by two components in two places with the
    same wording; they now share one code, so a host filtering on it catches both.

- 284ff85: Give the language server's schema checks stable diagnostic codes, so the squiggles the editor draws under an unrecognized element, a misplaced one, an unknown attribute, or a value outside its enumeration can be translated and cited.

    These were the last author-facing diagnostics composing their English at the point they were raised, with no name a bug report could quote or a host could filter on. Each now carries a code and the values that fill its message in, alongside the English it has always shown, and the same sentences are in the message catalogs for translators.

    The check for a name that does not start with a letter shares its code with the parser's identical check rather than taking a second name for one mistake, which also lets the editor collapse the two reports into one entry.

    Every message reads exactly as it did before.

- a23df7c: Viewer: show the right choice in an inline `<choiceInput>` that has a hidden choice.

    A hidden choice still occupies an index, but the inline input looked its selected
    choice up by position in the list of _visible_ options. Every choice after a
    hidden one therefore displayed its neighbor's text — or, for the last choice,
    fell back to the placeholder as though nothing were selected. Only the display
    was wrong; the recorded answer was always correct.

- 7725b8d: Viewer: announce inline `<choiceInput>` options by their text, not "[object Object]".

    The inline choice input passed each choice's rendered content to react-select as
    the option label. React-select stringifies that label for the announcements it
    writes to its aria-live region (and for typeahead filtering), so screen readers
    heard "[object Object], 1 of 3" instead of the choice text, and typing to filter
    the list matched nothing.

    Each option now carries its plain text alongside the rendered content: the text
    supplies the accessible name and the filter string, while the rendered content —
    which may contain math, images, or styled text — is still what is drawn in the
    menu and in the displayed value.

    With `selectMultiple`, the button that removes a selected choice was likewise
    named "Remove [object Object]"; it is now named after the choice text too, in
    the reader's language.

    Closes #1613.

- 11e7ba3: Write every number in Latin digits, whatever the locale counts in.

    CLDR gives a locale a default numbering system, and for a number of languages it is not Latin. A warning's contrast ratio, a count in a message, and `<intComma>`'s output all went through `Intl` under the document's or the reader's own tag, so under such a locale they came back written in that locale's own digits.

    What localizes is now the punctuation and never the ten characters: German still groups with periods, India still groups in twos, and `4.53` is `4.53` everywhere. Two things made this the answer rather than the reverse. A number in prose sits beside numbers that are not — a contrast ratio is written `4.53:1` with the `1` a literal in the message, a line number is read off a gutter the editor draws itself, an author's `styleNumber="3"` is quoted back at them — and localizing the digits split those across two scripts rather than moving them together. And mathematics is Latin-digit regardless, so a document whose prose counted one way and whose equations counted another would be worse than either alone.

    In the Arabic script the separator moves with the digits, because CLDR pairs one set with the other: Persian writes `٬` and `٫` around its own digits and `,` and `.` around these, so a Persian document now writes `1,000.50` where it wrote `۱٬۰۰۰٫۵۰`. Everywhere else the separator is untouched. A tag that asks for a numbering system itself (`zh-u-nu-hanidec`) is overridden too — one answer per product, not per tag.

    No currently shipped language moves: every catalog in the repository is one CLDR already counts in Latin digits, and each of the twenty renders byte-for-byte what it did. What changes is what the next languages will do — Bangla, Assamese, Marathi, Nepali and Burmese are all otherwise ready to seed, and this is what was standing in front of them.

- 07b1f24: Graphing: add new ways to define a `<lineSegment>` via `slope`, `length`, `midpoint`, and `midpointOffset` attributes, plus a public `midpoint` property giving its actual midpoint.

    A `<lineSegment>` can now be positioned without giving both endpoints explicitly:

    - `midpoint` (attribute) — a reference point on the segment, located at its midpoint by default.
    - `slope` and `length` — the segment's x-y direction and its signed defining length (a negative `length` flips the endpoints). The public `length` state variable still reports the Euclidean distance between the endpoints.
    - `midpointOffset` (clamped to `[-1, 1]`) — where the `midpoint` point sits along the segment: `-1` = first endpoint, `0` = midpoint, `1` = second endpoint.
    - `midpoint` (property) — a public state variable giving the segment's actual midpoint (the average of its endpoints), with `midpoint.x`/`midpoint.y` access and a translation inverse. It equals the `midpoint` attribute point when `midpointOffset` is `0` and differs from it when `midpointOffset` is nonzero.

    These combine so a segment can be defined by an endpoint plus `midpoint`, an endpoint plus `slope`/`length`, `midpoint` plus `slope`/`length`, or `slope`/`length` alone. When one endpoint and `midpoint` are given, the second endpoint is placed so the given point sits at the `midpointOffset` position of the segment — by default the midpoint, so `endpoints="(1,2)" midpoint="(2,3)"` yields endpoints `(1,2)` and `(3,4)`. Dragging a graph handle keeps the opposite endpoint fixed while the midpoint tracks its position, and dragging a referenced endpoint translates the segment (for the slope/length cases). When none of the new attributes are given, behavior is unchanged. The generated schema recognizes the new attributes in editor diagnostics.

    Closes #1376.

- 5427160: List items: fix a leading child that renders nothing breaking the layout of a `<part>` or `<task>`.

    A list item aligns its hanging number against its first visible child. Children that render nothing — `<setup>`, `<variantControl>`, `<animateFromSequence>`, `<solveEquations>` and the like — were still eligible to be chosen, so the child that actually rendered first kept its top margin and never reported the alignment it needs. A `<part>` starting with a `<setup>` followed by a `<graph>` (or image, video, tabular, spreadsheet, or block `<choiceInput>`) put its number at the bottom of that content instead of the top.

    Also, a section no longer hides its `<setup>` and `<variantControl>` along with its content. Hiding a `<setup>` hid everything defined inside it, which stripped hidden pieces out of the text of those definitions — so text defined in the `<setup>` of an unrevealed `<cascade>` step came back incomplete.

- 2e3bce0: Viewer: let screen readers read the list marker of an item that starts with a `<p>`.

    A `<p>` renders as `<div class="para">`, and any wrapper element between the
    `<li>` and its text stops a screen reader from folding the item's `::marker`
    into the item's own text. VoiceOver then landed on the marker as a separate
    object and announced "list marker" rather than "1. Apples, 1 of 3", so an
    ordered list whose items each held a `<p>` lost its numbering out loud. The
    paragraph that leads a list item is now presentational, which restores the
    accessibility tree a plain `<li>Apples</li>` produces.

    Paragraphs are also exposed as paragraphs now: a `<div>` carries no paragraph
    semantics on its own, so every `<p>` — outside a list, and every one in a list
    item beyond the leading one — gets an explicit `paragraph` role. Nothing about
    the visual layout changes.

    Closes #662.

- 046bcc0: Load Spanish on demand like every other translation, leaving English as the only language carried inside the JavaScript.

    Spanish was inlined back when it was the only translation there was. With more of them every release, a language earns its place in the bundle by being worth its weight to every consumer — including the ones who never read it — and no single language clears that bar. This takes about 116 KB off `@doenet/standalone`, which carried the Spanish catalogs in its bundle and again in its core worker, and moves them out of `@doenet/doenetml`'s entry chunk into code-split chunks of their own. It also makes the rule uniform: English terminates every fallback chain, everything else arrives on demand.

    Nothing needs configuring. `documentLocale="es"` and `<document lang="es">` work exactly as before — `@doenet/doenetml` code-splits the Spanish catalogs into their own chunks, and `@doenet/standalone` serves them from the `locales/` directory beside the bundle, the same way it already served every other language.

    What changes is when they arrive. A Spanish document now paints in English for as long as the catalog takes to load and then re-renders in Spanish, because a document's language is fixed for the lifetime of the core that renders it and is not known until the source has been parsed. That was already true of every other language; Spanish now behaves the same. A host that wants Spanish on the first frame can still pass the catalogs in as `localeResources`, which take precedence over anything shipped and are in hand before the first render.

- 95c16a9: Load message catalogs for languages that are not inlined into the bundle.

    Only English is carried inside the JavaScript. Every other language now arrives on demand: `@doenet/doenetml` code-splits each catalog into its own chunk, and `@doenet/standalone` — which is one file by construction, so it cannot code-split — serves them from a `locales/` directory beside the bundle. The viewer does the loading itself, so `documentLocale="de"` and `<document lang="de">` work with nothing configured, and a host's own `localeResources` still take precedence over anything shipped.

    Adding a language is now a directory under `packages/i18n/locales/`: no bundling decision to make, and no registry of languages to keep in step with it. At roughly 16 KB gzipped per translation, inlining every language would have put the cost of all of them on everyone who uses one, or none.

    `@doenet/standalone` therefore ships a new `locales/` directory, which should be served alongside `doenet-standalone.js`. Nothing breaks if it is not: those fetches fail quietly and the language falls back to English, which is what it does today.

- 95c16a9: Stop a language switch from discarding the reader's work, and give a nested `<document lang>` the catalog it needs.

    Two problems with loading catalogs on demand, both invisible while every language in use was inlined.

    Changing `uiLocale` rebuilt the core. The catalogs for the reader's chrome and for the document's content live in one map, and the core was rebuilt whenever anything in that map changed — so a reader switching language pulled down a chrome catalog the core never reads, and lost every answer they had typed. The rebuild is now gated on the catalogs the core actually renders from: the content's. Switching the reader's language re-translates the chrome in place, as it always did for a language that happened to be inlined. The gate reacts only to a catalog _arriving_, so an activity whose `<document lang>` disagrees with the host's `documentLocale` — or a host that changes `documentLocale` mid-session — builds its core once rather than twice.

    A nested `<document lang="es">` inside an activity written in another language never had its catalog requested, so its subtree rendered in English however long you waited. The languages a source declares are now read from the source itself, which is where an author wrote them — so the catalog is on its way before the core is built, rather than after the core has already computed that subtree's prose. `lang` takes a plain string and nothing else, so reading it this way finds every language the core could have rendered in. The exception is content that is not in the source yet: a _nested_ `<document lang>` inside DoenetML pulled in by an external reference still renders in English. An activity that is itself pulled in that way is unaffected — its language is read from the expanded source.

    A viewer given `render={false}` — a document a host has asked about but is not showing — started a second core worker every time it re-rendered, and abandoned the one before it. A catalog finishing loading is one of the things that re-renders such a viewer, so the waste was easy to reach once catalogs load on demand. It now primes one worker and reuses it.

    All three applied to every language that is not inlined, which today is every language but English.

- 394bc01: Give the physical-side attributes on inputs and tabulars a logical `start`/`end` vocabulary.

    `labelPosition` on `<textInput>`, `<mathInput>`, `<booleanInput>`, `<choiceInput>`, `<matrixInput>` and `<fractionInput>` now takes `start` and `end` instead of `left` and `right`. The label sits beside the input in DOM order, which mirrors with the writing direction, so under `dir="rtl"` the old names said the opposite of where the label went.

    The tabular border attributes — `left`, `right`, `top` and `bottom` on `<cell>`, `<row>` and `<tabular>`, inherited from PreTeXt — become `startBorder`, `endBorder`, `topBorder` and `bottomBorder`, and are drawn with logical CSS so they follow the writing direction rather than staying pinned to a physical edge. `halign` takes `start` and `end` alongside `center` and `justify`. All three components now declare these vocabularies, so autocomplete and the editor's help panel offer the allowed values, and `<row>` and `<cell>` read them without regard to case the way `<tabular>` always has.

    `resultsLocation` on `<codeEditor>` and the host-facing `viewerLocation` prop take `start`/`end` too. The editor and viewer panels are placed in DOM order and already mirrored with the writing direction, the way panes conventionally do in a right-to-left interface; only the names claimed otherwise. Hosts passing `left`/`right` to `viewerLocation` keep the layout they had.

    `<sideBySide>` panel margins are drawn with logical CSS as well. The two `margins` entries have always been read in the order the panels are laid out, and now the margins mirror with the panels under `dir="rtl"` instead of staying on fixed sides. The attribute keeps its name and values.

    Documents using the old names and values keep working: they are migrated with a deprecation warning naming the replacement. `labelPosition` on graph components such as `<point>` and `<line>` is unchanged — it places a label in coordinate space, which does not mirror.

- a4ba205: Editor: cut the bundled DoenetML language server roughly in half.

    The server reached `@doenet/utils` through its root barrel for a single
    function, dragging math-expressions, the AST helpers and the URL utilities into
    the bundle alongside it. Those math-input function-name helpers now have an
    entry point of their own, taking the built server from 2.3 MB to 1.1 MB
    minified (640 KB to 317 KB gzipped). The server ships inline inside the code
    editor, so every package that embeds the editor downloads and parses that much
    less before the first cursor-help request can be answered.

- 79f138f: Give the Marathi fill description the noun its colour agrees with. `describeFill` hands the colour the gender of the fill, and the pattern words have genders of their own, so a shape filled with horizontal lines described itself as `निळे आडव्या रेषा` — a neuter adjective in front of a feminine plural noun. It now names «भरण» and hangs the pattern off वापरून: `आडव्या रेषा वापरून निळे भरण`.
- 1d98f2e: `<matchesPattern>`: add a `parameters` attribute, so a pattern can require the same subexpression in more than one place.

    `parameters` names the variables in `pattern` that stand for a subexpression instead of themselves. A name repeated in the pattern has to match the same subexpression each time, which is what the blanks written `()` cannot say — each of those matches independently of the others. So `pattern="sin(a)^2+cos(a)^2" parameters="a"` accepts `sin(x)^2+cos(x)^2` and turns down `sin(x)^2+cos(y)^2`.

    `patternMatches` comes back in the order the parameters were named, and a parameter that does not occur in the pattern holds its place there as a blank and warns, so an author's `$m.patternMatches[2]` keeps meaning the second name they wrote. A name listed twice is one placeholder and takes one place in that list.

    Specifying `parameters` also makes `()` a literal blank rather than a placeholder — a pattern cannot ask for both kinds at once, and a pattern that wants a literal blank matched needs `matchExpressionWithBlanks` as before. `parameters` is a list of variable names, the same kind `<function variables>` and `<solveEquations variables>` take, so a plain symbol or a subscripted one is a parameter and anything else is ignored with a warning. A function name counts, which makes `pattern="f(x)+f(y)" parameters="f"` match `sin(x)+sin(y)` and not `sin(x)+cos(y)`.

    Leaving `parameters` off changes nothing.

    Closes #1315.

- e70ee64: Show angle brackets and norm bars in a math input whose `prefillLatex` writes them without `\left` and `\right`.

    `<mathInput prefillLatex="\langle 2, 3 \rangle" />` rendered an empty field. The vector reached the input's `value` correctly — only the field the reader looks at was blank, so the prefill was invisible. MathQuill recognized `\langle` as a delimiter but had no rule for what follows it, so it took only the one block an ordinary LaTeX command takes — just the `2` — and had nothing left to give `\rangle`. That failed the parse of the whole expression, and a math field whose LaTeX will not parse renders as empty. `\left\langle 2, 3 \right\rangle` worked, but that is not how the brackets are usually written.

    An opening delimiter written without `\left` now takes everything up to its matching partner, the way it behaves when typed: `\langle 2, 3 \rangle`, `\langle \rangle`, `\lVert x \rVert`, and nestings of them all render. One with no partner — `\langle 2, 3`, or `\langle` by itself — keeps all of its contents and shows the same half-open bracket typing one produces, rather than closing after the first term.

    The closing delimiter no longer takes a term of its own either, which fixes anything written after a matched pair: `\lVert v \rVert^2` drew the `\rVert` around the exponent, rendering ‖v‖‖²‖, and now renders the norm squared. A closing delimiter with nothing to close still leaves the field blank, and now does so wherever it sits — `2 \rangle 3` used to render 2⟨3⟩, wrapping whatever followed the stray delimiter in a pair of its own.

    Closes #1336.

- 9fdb73f: Let a nested `<document lang>` reach the rendered page.

    An inner `<document lang="es">` already resolved its language in the core and had its computed prose translated, but nothing in the DOM said so: the `lang` attribute was only ever written for the activity as a whole, so a screen reader read the Spanish subtree with an English voice.

    The inner document now carries its own `lang` — but only when its language differs from the one already in effect around it. A nested document that merely restates the surrounding language adds no attribute, since the DOM already says it.

- 163127a: Improve the hex/rgb-to-color-word algorithm used for style descriptions.

    `resolveColorWord` (used to name colors in core-computed style descriptions such
    as "thick red line") previously matched inputs against curated anchors using raw
    RGB Euclidean distance, which misnamed many author-supplied colors that were
    nowhere near an edge case — e.g. `#0072b2` (blue) became "cyan", `#c22047`
    (crimson) became "brown", and `#a99d96` (warm gray) became "yellow".

    Matching now happens in a perceptual space: near-neutral (low-chroma) colors are
    classified as black/gray/white by lightness before any hue matching, and the
    remaining colors are matched against the anchors using the CIEDE2000
    color-difference metric. A few gap-filling anchors (crimson, wine, mid/sky blue,
    mid cyan, muted purple) were added. Because color words feed the accessibility
    descriptions read by screen-reader and colorblind users, this makes those
    descriptions substantially more accurate for author-supplied colors.

    The built-in palettes previously pinned explicit `*Word` descriptors to work
    around the old matcher. With the improved matcher, 221 of those overrides are now
    redundant (the matcher derives the identical word) and have been removed; every
    palette's fully expanded style definitions still resolve to the identical color
    word for every key (the only difference is key ordering, irrelevant for a
    field-keyed object). The
    overrides that remain are those where the canonical twelve-word vocabulary is too
    coarse for the intended name (e.g. "olive", "teal", "gold", "indigo", "magenta")
    or where the matcher rounds a borderline hue to a neighbouring family.

- dd99082: Graph: draw the grid in the prefigure renderer.

    `grid` was silently ignored when a `<graph>` rendered with `renderer="prefigure"`. It now draws, using PreFigure's own `<grid>` element:

    - `grid` (or `grid="medium"`) lets PreFigure pick the spacing from the axis limits, so the grid follows the graph's bounds.
    - `grid="dense"` subdivides that spacing to add the finer lines.
    - `grid="dx dy"` places lines on multiples of `dx` and `dy`, as the Doenet renderer does.

    The grid is drawn behind the axes and the graph's contents, and takes a dimmer stroke in dark mode. A spacing so fine that it would fill the graph with thousands of lines is dropped with a warning.

- 817ae69: Added a `styleOverrides` prop to `<DoenetViewer>` and `<DoenetEditor>` that lets a host application pass reader (end-user) style overrides — per-styleNumber remappings of colors and other style settings, e.g. colors a color-blind reader can better distinguish. Overrides win over everything authored in the document (`<styleDefinition>` and `<stylePalette>` alike), update live when the prop changes, never produce author-facing diagnostics, and keep text style descriptions truthful by re-deriving color words (with dark-mode colors derived from the reader's light-mode colors when not supplied). A reader can also switch the whole document to one of the built-in style palettes by name (e.g. `grayscale` for readers who distinguish styles by lightness alone): the reader's palette replaces all authored styling, style numbers beyond its size wrap around onto it, and per-styleNumber overrides apply on top. The format is exported as the `ReaderStyleOverrides` type.
- f08da0c: Graphing: a `<rectangle>` that binds one of its sizes to the other, such as `<rectangle name="R" width="4" height="$R.width" />`, can now be dragged and resized.

    Previously, dragging such a rectangle could leave it pinned along one axis, and dragging a corner resized it in unpredictable ways rather than following the pointer. It now translates freely, and dragging a corner resizes it while keeping it square. This applies whether the rectangle is anchored on a center, on a specified vertex, or on neither.

    Rectangles without a self-referential size are unaffected.

- b685d7a: Editor: Fix missing property autocomplete and context help for references to a name that is reused across sibling scopes.

    Given two `<exercise>` sections that each contain a `<point name="P">`, `$P.styleDescription` resolved correctly at runtime, but typing `$P.` in the editor offered no property suggestions and the context-help panel said nothing about `styleDescription`. Both features now describe the point inside the same `<exercise>` as the reference, matching what the document renders.

    Both features share one resolver lookup, which used to begin its search above the enclosing `<exercise>`, where both points named `P` are in view; the ambiguous name left the editor with nothing to offer. The lookup now starts from inside the enclosing element, the same place a bare `$P` reference was already resolved from.

- d384b18: Lay documents out right-to-left when their language is written that way.

    DoenetML emitted no `dir` anywhere, and a browser will not infer one from `lang`. An Arabic document therefore rendered right-to-left text in a left-to-right box: punctuation landed on the wrong end, and a run mixing Arabic with a Latin identifier came out in the wrong visual order. The stylesheets were written in left and right throughout, so every indent, gutter and hanging list number pointed away from the text it belonged to.

    The viewer now labels the document with its direction beside its language, and the chrome around it with the reader's — two attributes rather than one, because a reader whose language runs the other way from the activity's is the case this exists for. A nested `<document lang>` carries its own. Where a piece of chrome drawn inside the document runs the opposite way to it, it re-declares itself; where the two agree, nothing is added.

    Mathematical notation does not mirror. Graphs, the math input and its keyboard, matrices, the spreadsheet, sliders, number lines, orbital diagrams and the source editor all stay left-to-right inside a right-to-left document. What does mirror is the prose: indents, list numbering, the paginator, feedback and hint headers, the editor toolbar.

    Translated chrome now isolates its interpolated values, which is what keeps a Latin identifier from scrambling the words around it. English is unchanged, byte for byte. Content computed in the worker is unchanged too — those strings become state variables an author can interpolate and an `<award>` can compare, where an invisible character would be a silent wrong answer.

    No right-to-left catalog ships yet: `<document lang="ar">` turns the page around and leaves the words in English. Arabic and the six other languages this unblocks — Persian, Hebrew, Urdu, Pashto, Sindhi and Uyghur — follow separately.

- 66127ee: Sections: fix children silently disappearing when a section contains a `<stylePalette>`, `<styleDefinition>`, or `<feedbackDefinition>`.

    Each of those configuration children shifted the section's rendered-child indices by one, so content at the end of the section was silently dropped — one child for each configuration child present.

- bbd7081: Write the word a sectional block calls itself in the document's language: section, example, problem, part, proof, solution, answer, hint, and the rest.

    The heading a section builds around that word moves with it. "Section 2: Limits" used to be assembled by concatenation — the word, a space, the number, then a colon or a period before the title — which is English order and English punctuation written into the code. It is now one message per shape, so a translation can order and punctuate each one on its own terms.

    The word is keyed by the element an author writes rather than by an internal class name, so `<subsection>` and `<subsubsection>` share the word for section, and a block whose name the author set with `renameTo` keeps their word in every language.

    An unnumbered block such as `<proof>`, asked to include its number, used to render the word "null" where the number would have gone. It now renders no number, which is what it has.

    A block whose `renameTo` is empty, or is nothing but blank space, likewise renders no name, rather than the space and colon that used to be written around the word that isn't there.

    Apart from those, a document that declares no language reads exactly as it did before.

- 2049662: Add a message catalog for Arabic, the first language DoenetML is translated into that is written right to left.

    It covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="ar"` and `<document lang="ar">` work with nothing configured, and Arabic reaches `<document lang>`'s autocomplete under its own name. The page turns around with it: the words are Arabic and the layout runs the way they are read, while graphs, equations and math input stay left to right inside it.

    This is an **unreviewed machine-generated seed**, and every file says so in its header. Nothing falls back silently: a key the translation is missing renders in English.

    Arabic counts a phrase six ways where English counts it two, and is the first catalog to need a dual: a count of exactly two selects a form carrying no number at all, and none, three to ten, eleven to ninety-nine and everything above take four further forms of their own. Its adjectives follow the noun and agree with it in gender, so a styled line describes itself as `خط أحمر متقطع سميك`. Where English welds a preposition to an interpolated value, the Arabic message names what the value is instead, since a one-letter preposition cannot be attached to an argument.

    Element and anion names are included: Arabic has a settled chemical nomenclature, and it is the one a student meets in their own textbook.

- 342afad: Add message catalogs for Irish, Scottish Gaelic, Welsh, Breton, Icelandic, Faroese, Basque, Catalan, Galician and Maltese.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="cy"` and `<document lang="cy">` work with nothing configured, and all ten reach `<document lang>`'s autocomplete with their names in their own spelling.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    Western Europe was the last of the map with holes in it, and the holes were not small ones: Catalan and Galician between them have more speakers than several languages already here. What the batch is really about, though, is the **Celtic four**. Irish, Scottish Gaelic, Welsh and Breton mark an adjective as heavily as any language in the repository and do it at the _front_ of the word rather than the end — a feminine noun softens whatever follows it, so «dearg» is «dhearg», «coch» is «goch», «du» is «zu». The trigger is the noun, and the noun's gender is already a token these messages carry, so all four select on `$gender` alone and not one of them writes a `$role` branch. Welsh goes a step further than the other three: some of its adjectives have a feminine form of their own before the mutation lands, so «gwyn» becomes «gwen» and only then «wen».

    The other six are the counterweights. **Icelandic** and **Faroese** are the batch's case languages, and they part company on one noun: both dative clauses land on `-um` in Icelandic because «jaðar» and «bakgrunnur» are masculine, while Faroese «bakgrund» is feminine and takes `-ari`, making it the one catalog here whose two dative branches differ. **Basque** has more cases than either and selects on neither argument, because a Basque case is a suffix on the last word of the whole noun phrase — it lands on «batekin», a word the catalog writes, never on a placeable. **Maltese** is the one Semitic language written in Latin letters, and its feminine is a change of vowels rather than an ending: «aħmar» → «ħamra». **Catalan** and **Galician** are the plain gender-agreeing case, with the adjectives after the noun.

    Also the largest spread of plural categories yet in one batch: Welsh has six, Irish, Breton and Maltese five, Scottish Gaelic four. Maltese's are not a scale — eleven to nineteen go back to a singular noun, so `many` there reads like `other` and not like `few`.

- 69b72c5: Add message catalogs for Bulgarian, Croatian, Serbian, Slovenian, Macedonian, Albanian, Lithuanian, Latvian, Estonian and Belarusian.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="hr"` and `<document lang="hr">` work with nothing configured, and all ten reach `<document lang>`'s autocomplete with their names in their own spelling.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    Central and Eastern Europe and the Balkans were the largest remaining gap on the map, and what makes the batch interesting is that it pulls `$gender` and `$role` apart. Every inflecting catalog before this one needed both at once, so nothing had yet shown that they are independent. Here **Estonian** has fourteen cases and no gender whatsoever — it forks on `$role` alone, and its `noun-gender` answers a single constant the way English's does — while **Bulgarian** and **Macedonian** have three genders and no cases at all, so they fork on `$gender` alone and consult `$role` nowhere. Neither catalog needed a change outside itself, which is the argument working as designed.

    The remaining seven use both. Croatian, Serbian, Slovenian and Belarusian each pick their own nouns for the two clause heads and so land on four different arrangements: Croatian's border is masculine `rub` and Serbian's feminine `ивица`, so the same instrumental is `-im` in one and `-ом` in the other; Slovenian's text and background are _both_ neuter where Croatian's and Serbian's split across two genders. Lithuanian's four heads are all masculine and its clauses need no gender fork; Latvian splits them across two genders and needs a different case in each, and marks its background with a genitive after `uz` that happens to be spelled like the nominative feminine — a branch written out anyway so a correction to one does not silently move the other.

    **Albanian** is the odd one and the batch's counterpart to Yoruba and Igbo: it puts its describing words after the noun, so `style-with-noun` and `style-filled-with-noun` reorder rather than substituting into the English frame. Its agreement is carried by a proclitic article — `i`, `e`, `të` — rather than by an ending, and half its colour vocabulary is unarticulated loans (`blu`, `gri`, `kafe`, `rozë`) that select on nothing at all. Which words fork is a fact about the word, not about the position.

    Slovenian is the first European catalog to need CLDR's `two` — only Arabic and Hebrew needed it before — because it has a living dual, so two attempts are `2 poskusa` and neither the singular nor any plural will serve. **Latvian** needs `zero`, which only Arabic needed before and which does not mean "none" — it covers every number ending in 0 and the whole of the teens. Both still spell out `[0]` by number, because the English wording changes for zero as well as the noun and a category cannot say that. Slovenian and Belarusian carry four categories; Latvian, Croatian, Serbian and Lithuanian three; and Bulgarian, Macedonian, Albanian and Estonian the two English has.

    All ten supply the 118 element names and 12 anion names, so the count of deliberately partial catalogs stays at twenty-one: every one of these school systems teaches chemistry in its own language with settled nomenclature.

    Serbian is catalogued as `sr` in Cyrillic, which is what CLDR fills a bare `sr` in as; a reader arriving under `sr-Latn` reaches it and gets Cyrillic, the same asymmetry `pa-Arab` already has. No locale in this batch needs an entry in `LANGUAGE_ALIASES` — `sh`, the retired Serbo-Croatian code, is canonicalized to `sr-Latn` by `Intl.getCanonicalLocales` on its own and lands there too.

- 046bcc0: Add message catalogs for eight more languages: French, German, Italian, Dutch, Russian, Somali, Chinese, and Hmong Njua.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the ~214 warnings and errors. `documentLocale="de"` and `<document lang="de">` now work with nothing configured, and all eight appear in `<document lang>`'s autocomplete with their names in their own script.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. So is Spanish, which shipped first and was never anything else; its four catalogs now carry the same header. English is the source of truth and the only language anyone has read. They are a starting point for the community translation platform (#1521), not finished translations: expect wording to be corrected. Nothing falls back silently — a key a translation is missing renders in English, which is what makes seeding safe.

    The style descriptions are not word-for-word translations, because they cannot be. Each language declares the grammatical gender of every noun it describes and inflects its adjectives to agree: German and Russian across three genders, Dutch across _de_- and _het_-words, French and Italian across two, and Chinese, Somali and Hmong Njua across none. German and Russian also carry the case their border clause governs, so "with a thick border" comes out "mit einem dicken Rand" and "с толстой границей" rather than agreeing with the wrong thing.

    Somali and Hmong Njua deliberately leave the 118 element names and 12 anion names untranslated rather than invent a chemical nomenclature; those render in English until a chemist who writes the language supplies them.

- cc43fde: Add message catalogs for Bosnian, Yiddish, Northern Sami, Luxembourgish, Western Frisian, Low German, Romansh, Occitan, Asturian, Sardinian, Sicilian and Corsican.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="oc"` and `<document lang="bs">` work with nothing configured, and all twelve reach `<document lang>`'s autocomplete, eleven of them labelled with their endonym beside the English name.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    This is the roster's first batch of **European regional and minority languages**, and it is the largest gap left in a roster that already had every European national language. What it is not is one linguistic story: the twelve share a continent and almost nothing else, and the catalogs differ from each other more than any of them differs from `de` or `es`.

    **Two answer `$role`, and only two.** `bs` forks on it the way `locales/hr` does — and the fork lands on a different word, because `locales/hr` calls a border «rub», which is masculine and takes the instrumental `-im`, while `locales/bs` calls it «ivica», which is feminine and takes `-om`. `yi` forks on it too, taking a dative after «מיט» and «אויף»; it is the only right-to-left catalog in the roster that does. Everything else in the batch marks a clause position on a preposition rather than on the adjective, so a fork would write one string twice.

    **Yiddish is the roster's eighth right-to-left catalog, and it needed no code.** `direction.ts` already lists `yi` and the retired `ji`, and `Intl.Locale` canonicalizes `ji` on its own, so nothing was added to `LANGUAGE_ALIASES` either. It is also the odd one out among the eight: its adjectives _precede_ the noun and it has three genders, so its composition messages read like `locales/de`'s rather than like `locales/ar`'s. Its digraphs are written as two letters each — «וו», «וי», «יי» — rather than as the precomposed ligatures U+05F0–U+05F2, which render identically and compare unequal; that is how CLDR spells the endonym the roster labels it with.

    **Northern Sami is the batch's dual.** CLDR gives it `one`, `two` and `other`, so its counted messages have three branches where English has two — and the noun does not do what English does across them either, standing in the nominative singular after «okta» and the genitive singular after «guokte» and every higher numeral, so that the dual and the plural share a form that neither shares with the singular. Wherever anything else in the branch still differs, both are written out anyway, because a later correction to one of them is unlikely to be a correction to both. Its adjectives are the opposite case from Yiddish's: the attributive form agrees with _nothing_ — not case, not number, and there is no gender — so «asse čáhppes» is the phrase in every position, and `styleDescriptions.test.ts` pins that as an identity rather than as a difference, which is what would catch someone adding a `$role` fork the language has no use for.

    **Luxembourgish met the affix rule in a shape the README had not seen.** A masculine attributive is underlyingly `-en`, but the _Eifeler Regel_ drops the `n` before most consonants and at the end of a phrase — and whether it survives is decided by the _following_ word, which in `style-stroke` is `{ $color }` or nothing at all. That is "an affix cannot be welded to a placeable" met as a sandhi rule rather than as a case ending or an article, and the catalog writes the dropped form, which is right before every noun in its own table and right phrase-finally. It and `nds` are also the two that fold a regular polygon's side count into a compound — «regelméissegt 5-Eck», «regelmatig 5-Eck» — whose head is `-Eck` rather than their word «Polygon», so `noun-gender` answers neuter for `regular-polygon` and the adjectives wrapped around the phrase agree with the compound.

    **The six Romance catalogs are where the `$part` split finally earns its keep.** `oc`, `ast`, `sc`, `scn`, `co` and `rm` all put their adjectives after the noun, and all six split `noun-regular-polygon` the way `locales/es` does — head «poligòn regular», tail «de 5 costats» — so `style-with-noun`'s `[noun-tail]` branch is now exercised by six catalogs rather than by the one the argument was designed for. The tail lands directly in front of the fill pattern's own preposition, so each of the six chose one that cannot be read as continuing it: Occitan counts a shape's sides with «amb» in isolation and the catalog still says «de N costats», because «amb 5 costats amb punts» would read as a single clause listing two things. `styleDescriptionLocale.test.ts` runs Occitan through the whole worker path for it.

    **Plurals.** Bosnian keeps `few`; Sicilian's third category is `many`, which selects only for a large round number in compact notation and so is unreachable from these messages, and its header says so rather than leaving a reader to wonder. Where a language does not make a distinction English makes — Low German's «warrt övergahn» for one attribute and for several, Northern Sami's «vástádusa» after every numeral, Frisian's count of tries — the select is dropped rather than written out twice identically, and a comment says which.

    **Scripts and tags.** `bs` is Latin, so a reader arriving under `bs-Cyrl` reaches it and gets Latin; `nds` is the German-based Northern Low Saxon orthography, so `nds-NL` reaches it and gets that. Both are the asymmetry `pa` and `sr` already have, and the answer to each is a second catalog beside the first rather than a rename of it. `negotiate.test.ts` holds all of this — plus `ji` → `yi` and `sme` → `se` — against the real roster.

    **Two written standards over a spread of varieties**, and both catalogs say which they are: `sc` is the Limba Sarda Comuna and `rm` is Rumantsch Grischun. A deployment that wants Campidanese or Vallader supplies its own catalog as `localeResources`; correcting the shipped file toward one sentence by sentence is what would leave it in two standards at once, which is the trade `locales/jv` and `locales/su` already make with speech level.

    **Corsican is the one of the twelve whose endonym comes back as its English name.** `supportedLocales.ts` asks `Intl.DisplayNames` for a language's name in itself, CLDR has no Corsican-language data to answer with, and the fallback is English — so the label drops its parenthesis and reads "Corsican" once rather than "Corsican (Corsican)". It is not the first to do that: `ak`, `ceb`, `fil`, `hnj`, `mg`, `mi`, `ny` and `sm` already read that way. Nothing here hand-writes around it — the same rule that makes `ny` read "Nyanja".

    **Chemistry.** Bosnian supplies the 118 element names and the 12 anion names; the other eleven leave them to fall back to English. Bosnian is the Swahili case — its schools teach chemistry in it out of textbooks that print the whole table — and its list is close to `locales/hr`'s without being a copy: «kalaj» against Croatian's «kositar», «hlor» against «klor», «hemijski» rather than «kemijski». Of the eleven, nine are the school-system case in six different school systems (French for Occitan and Corsican, Spanish for Asturian, Italian for Sardinian and Sicilian, Dutch for Frisian, German for Low German and Luxembourgish, and German again for Romansh's upper grades). Northern Sami is the one where the schooling _is_ in the language and the table still does not settle: a pupil meets the Norwegian, Swedish or Finnish names depending on which side of a border the school is, and those three differ. Yiddish has the vocabulary in its scientific writing and no school system teaching secondary chemistry in it.

- b9112d1: Add message catalogs for Bangla, Assamese, Marathi, Nepali and Burmese.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="bn"` and `<document lang="bn">` work with nothing configured, and all five reach `<document lang>`'s autocomplete with their names in their own script.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    All five count in their own digits by CLDR's reckoning, and none of them writes numbers that way here — that is the digit policy that had to land first, and it is why this batch could be seeded at all.

    Marathi is the fullest test yet of the agreement machinery: three genders where Hindi has two, and an oblique adjective before a postposition, so a border reads `जाड काळी` standing alone and `जाड काळ्या किनारीसह` inside the clause. Nepali, written in the same script, forks neither way — its adjectives mark gender only for animate nouns and never go oblique. Bangla, Assamese and Burmese inflect none of this, and put their postpositions behind the noun where English puts them in front.

    Assamese, Nepali and Burmese leave the 118 element names and 12 anion names untranslated, joining Somali, Hmong Njua and Amharic: there is no settled chemical nomenclature in any of the three to seed from, and the English fallback is what a student meets in a textbook. Bangla and Marathi do have one and supply it — so Bangla and Assamese part company here despite sharing a script, which is exactly why they are two catalogs.

- fd3ee74: Add message catalogs for Japanese, Korean, Vietnamese and Indonesian.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="ja"` and `<document lang="ja">` work with nothing configured, and all four reach `<document lang>`'s autocomplete with their names in their own script.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    All four have a single plural category and no adjective agreement, so the style descriptions needed word order rather than inflection. Japanese and Korean put modifiers before the noun; Vietnamese and Indonesian put them after, as Spanish does. Japanese spells every style word as a noun and joins them with の, because an i-adjective would be ungrammatical in the one branch that has no noun to modify.

    Vietnamese deliberately leaves the 118 element names and 12 anion names untranslated. Its school chemistry has moved from the transliterated names to the IUPAC forms, which are the English words already shipped, so the fallback is what the current curriculum uses; the older names can be added as keys by anyone who wants them.

- c06508d: Add message catalogs for Haitian Creole, Quechua, Guarani, Aymara, Nahuatl, Kʼicheʼ, Mapudungun and Ojibwe.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="qu"` and `<document lang="ht">` work with nothing configured, and all eight reach `<document lang>`'s autocomplete.

    These are the roster's first languages indigenous to the Americas, and they close the one whole continent a 124-locale roster had nothing from.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    Fix a fallback bug they uncovered: `qu`, `ay`, `gn` and `oj` are ISO 639-3 macrolanguages and `nah` an ISO 639-3 collection, and CLDR's likely-subtags folds exactly one member of a macrolanguage to it and leaves the rest unresolvable. A reader arriving under `quh` (Bolivian Quechua), `ciw` (Chippewa), `ojb` (Northwestern Ojibwa) or `gui` (Bolivian Guarani) was served English even where a catalog for their macrolanguage existed. Negotiation now folds every member code onto the wider code its catalog is named for.

- 05bf701: Add message catalogs for Wolof, Bambara, Akan, Ewe, Lingala, Shona, Southern Sotho, Setswana, Tigrinya and Ganda.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="sn"` and `<document lang="lg">` work with nothing configured, and all ten reach `<document lang>`'s autocomplete, eight of them labelled with their endonym beside the English name.

    All ten also carry `deprecated-attribute-to-child`, the diagnostic added alongside them, so no locale in the batch lands already one key behind.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    This is the second sub-Saharan batch, and it goes back for the two largest things the first one left out: **Bantu south of the equator**, which the first reached only through Swahili, Zulu, Xhosa, Kinyarwanda and Nyanja, and **francophone West and Central Africa**, which it did not reach at all.

    Five of the ten agree an adjective with its noun's **class**, and they use the `$gender` argument as a class token exactly the way `locales/sw` does — the whole reason that argument was named for a position rather than for a case. What is worth reading is how differently five languages do the same thing:

    - **Shona** does not bolt a prefix onto an unchanged stem. In class 5 the stem's own first consonant changes with the prefix, so «-tema» is «dema», «-chena» is «jena» and «-kobvu» is «gobvu». The table cannot be derived from the stems and is written out in the header.
    - **Luganda** carries six classes, the widest table here, because its own geometry words land where the others' do not: «olunyiriri», a line, is class 11, and «akasaale», a ray, and «akatonnyeze», a point, are class 12 — the diminutive, which is where a small thing goes whether or not it is small on purpose.
    - **Southern Sotho** and **Setswana** additionally need a qualificative _particle_ — «mola _o_ motenya» — and both leave it out on purpose, because the same string is what `backgroundColor` reports standing alone, where a bare particle would be a fragment. That is the trade `locales/sw` already makes with its associative.
    - **Lingala** is the case where the device barely reaches. Its inventory of true adjectives is small and no colour word is in it — most of them are invariable French loans, and the three native ones are cited in one shape — so the concord touches two adjective stems and one participle and no more. Recording that is the point: a smaller table here is a fact about Lingala, not an unfinished one.

    **Tigrinya** is the one that uses `$gender` for a gender. It is Semitic, the agreement is internal rather than suffixed — «ጸሊም» → «ጸላም», «ረጒድ» → «ረጓድ» — and it is also the only language in the batch whose adjectives _precede_ the noun, so its composition messages keep the English order while the other nine invert it. Its Ge'ez runs left to right, so `direction.ts` needs nothing.

    The four West African languages are the batch's counterweight, and they answer one question four ways: **what does a description do when the language inflects nothing?** **Wolof** has noun classes and still ignores `$gender`, because the class in Wolof rides on the determiner and the relative marker and never on the adjective. **Bambara** marks an adjective with the qualifier suffix `-man` rather than agreement. **Akan** and **Ewe** mark nothing at all on the adjective and put it after the noun.

    Plurals split the batch too. CLDR gives Wolof and Bambara one category each, and Akan and Ewe have two that no counted message here can use — an Ewe noun takes no plural after a numeral, and the two nouns Akan counts carry their plural prefix in the singular already — so all four drop their selects rather than write a `[one]` that repeats its `[other]`. The five Bantu languages keep theirs and change the noun inside them, except that in Shona and Luganda it is decided per message by the class of the noun being counted: Shona's «edzo» is class 5 and takes «ma-», while «mhinduro» is class 9 and its plural is spelled the same; Luganda's «akabonero» becomes «obubonero», while «okumenya» is a class 15 verbal noun with no plural at all and «amagezi» is class 6 and already plural. So in both, some counted messages keep their selects and the rest drop them.

    **Akan needs an alias, and Fante deliberately does not get one.** `ak` is the macrolanguage and the catalog is Asante Twi. `tw` is the retired code for Twi and the tag an author is as likely to type, and `Intl.getCanonicalLocales` leaves it alone rather than rewriting it the way it rewrites `iw` and `in` — so `negotiate.ts` maps `tw` to `ak`, the second entry `LANGUAGE_ALIASES` has ever needed. Fante is left out for the reason Nynorsk is: it is a written standard of its own, and answering `fat` with an Asante Twi catalog would be a substitution rather than a canonicalization. `negotiate.test.ts` holds both halves against the real roster.

    **Chemistry.** All ten leave the 118 element names and the 12 anion names to fall back to English, and unlike the batches before them they split no ways at all: every one is the school-system case. Secondary science is taught in English across Ghana, Zimbabwe, Botswana, Lesotho, Uganda, Eritrea and Tigray, and in French across Senegal, Mali and both Congos, so in all ten the fallback _is_ the curriculum. That is a fact about ten education ministries rather than about ten languages.

    **Naming.** `lg` appears in the roster as **Ganda**, `st` as **Southern Sotho** and `tn` as **Tswana**, because `Intl.DisplayNames` renders them that way and `supportedLocales.ts` is derived rather than hand-written — the same split `ny` already has between Nyanja and Chichewa. All three catalogs' headers say so.

    Setswana and Southern Sotho are close enough to raise the question of why they are two files: they are two standard languages with two orthographies and two vocabularies, and `locales/tn` writes «kgotsa», «boammaaruri» and «-hibidu» where `locales/st` writes «kapa», «nnete» and «-fubedu». That is the same reason `hr` is a directory of its own rather than a script of `sr`.

- 2049662: Add message catalogs for Persian, Hebrew, Urdu, Pashto, Sindhi and Uyghur, which with Arabic completes the set of right-to-left languages DoenetML is translated into.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="he"` and `<document lang="he">` work with nothing configured, and all six reach `<document lang>`'s autocomplete with their names in their own script.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English.

    Direction turns out to be the only thing these six have in common. Hebrew counts in three plural categories and agrees its adjectives with the noun they follow; Persian agrees nothing with anything and has no gender at all; Urdu, Pashto and Sindhi put their adjectives in front of the noun and inflect them again in front of a postposition — Urdu and Sindhi in both genders, Pashto only in the feminine — so Urdu's catalog is closer to Hindi's than to Arabic's; Uyghur is Turkic and marks its cases with suffixes, which is a different reason for the same restructuring Arabic needed — an affix cannot be attached to an interpolated value, so the message names what the value is or reaches for a word that can stand beside it.

    Pashto, Sindhi and Uyghur leave the 118 element names and 12 anion names untranslated, joining Somali, Hmong Njua, Amharic, Assamese, Nepali and Burmese: there is no settled chemical nomenclature in any of the three to seed from, and the English fallback is what a student meets in a textbook. Persian, Hebrew and Urdu do have one and supply it — so the line runs through the Arabic script rather than around it.

- 79f138f: Add message catalogs for Tamil, Telugu, Kannada, Malayalam, Gujarati, Punjabi, Odia, Thai, Malay and Filipino.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="ta"` and `<document lang="ta">` work with nothing configured, and all ten reach `<document lang>`'s autocomplete with their names in their own script.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    This batch covers the major languages of Indian schooling and adds the three of mainland and maritime Southeast Asia that a Doenet activity is likeliest to be read in. Eight of the ten have a script of digits recorded for them in CLDR — Tamil, Telugu, Kannada, Malayalam, Gujarati, Punjabi, Odia and Thai — and none of them writes a number that way here, which is the digit policy that had to land first.

    Gujarati and Punjabi are the ones that exercise the agreement machinery. Gujarati has three genders, so a border reads `જાડી કાળી` — feminine, agreeing with `કિનારી` rather than with the shape the border surrounds — and a filled circle is `ભરેલું વાદળી વર્તુળ`, neuter, in the same sentence. It agrees on gender alone: it has an oblique, but every clause position its adjectives reach lands on a feminine noun or on none at all, so no position spells the word differently. Punjabi falls the opposite way round from Hindi: its feminine `ਕਿਨਾਰੀ` spells the border alike in both positions while its masculine `ਪਿਛੋਕੜ` sends the background colour oblique, so `ਪੀਲਾ` standing alone becomes `ਪੀਲੇ ਪਿਛੋਕੜ ਉੱਤੇ` inside the sentence — one clause position out of the four, which is the whole of Punjabi's `$role` fork. Both name the fill so that its colour has a noun of the right gender to agree with: a dotted blue circle reports its fill as `ટપકાં વાળી વાદળી ભરણી`. The other eight inflect none of this; Thai, Malay and Filipino put their adjectives after the noun, and the rest keep the English order and postpose the adposition instead. Tamil and Telugu mark a fill pattern with a free participle rather than a bound postposition, because joining one to a word the catalog never sees would have to reshape that word's ending.

    Filipino is where a plural category is least like a count. CLDR splits `fil` by the linker a numeral takes — `one` is every number whose Tagalog word ends in a vowel and takes `-ng`, and `other` is 4, 6, 9 and anything ending in them, which take the separate `na` — so `one` catches five and `other` catches four. Every message that stands a count in front of a noun selects on it for that linker. Filipino marks number itself with the free word `mga` instead, and a message that wants a singular selects `[1]` by number.

    The seven catalogs of India call a `<label>` a label rather than a name, following the four already here that do: `name` is a DoenetML attribute these same messages talk about, and "must have a short description or a name" sends an author to the wrong one.

    Filipino is catalogued as `fil`, and `tl` reaches it without an alias because `Intl.Locale` canonicalizes the deprecated code before negotiation sees it — `negotiate.test.ts` now holds that against the real roster. Punjabi is `pa` in Gurmukhi, following the rule that a directory is named for a script only where two scripts of one language are translated separately.

    Kannada, Punjabi and Filipino leave the 118 element names and 12 anion names untranslated, joining Somali, Hmong Njua, Amharic, Assamese, Nepali, Burmese, Pashto, Sindhi, Uyghur and Vietnamese. Kannada has two nomenclatures a textbook may draw on in one chapter and picking either would misreport the other; Punjabi's secondary chemistry moves to English terminology; and Philippine science is taught in English from the intermediate grades, so there the English fallback is already the curriculum. Tamil, Telugu, Malayalam, Gujarati, Odia, Thai and Malay do have a settled set and supply it — so Tamil and Kannada part company here despite neighbouring school systems, which is exactly why they are two catalogs.

- e8278da: Add message catalogs for Khmer, Lao, Sinhala, Javanese, Sundanese, Cebuano, Malagasy, Māori, Samoan and Hawaiian.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="km"` and `<document lang="haw">` work with nothing configured, and all ten reach `<document lang>`'s autocomplete, named there the way CLDR names them.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    The batch closes the last large gaps in Asia and opens the Pacific. **Khmer** and **Lao** are isolating languages that inflect nothing at all and write no space inside a phrase, so their descriptions close up flush around every placeable; **Sinhala** marks case with a postposition that never touches the adjective in front of it, which is why it takes no `$role` branch for a reason English does not have. **Javanese** and **Sundanese** each had to choose a speech level, since a catalog cannot leave that open, and both are written at their unmarked everyday level throughout — ngoko for Javanese, loma for Sundanese — with the choice recorded in every file header. **Cebuano** turns on its linker «nga», which joins a noun to each of its adjectives, and on the fact that CLDR's plural rule for it (inherited from Filipino's, which splits on a numeral's linker) does not apply, because a Cebuano numeral takes the invariable «ka». **Malagasy**, **Māori**, **Samoan** and **Hawaiian** all put the adjective after the noun and mark number on the article rather than on the noun, so none of them selects on a count.

    Only Javanese and Sundanese supply the 118 element names, taking the Indonesian scientific vocabulary their schools teach chemistry in while keeping their own words for the substances known long before the elements were — «wesi», «beusi», «walirang», «warangan». The other eight leave those 130 keys to fall back to English, each catalog stating its own reason.

- b06cabb: Add message catalogs for Swahili, Zulu, Xhosa, Kinyarwanda, Chichewa, Hausa, Yoruba, Igbo, Oromo and Afrikaans.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="sw"` and `<document lang="sw">` work with nothing configured, and all ten reach `<document lang>`'s autocomplete with their names in their own spelling.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    Sub-Saharan Africa was the largest region with no catalog at all, and five of these ten are Bantu — which is what makes the batch interesting rather than routine. A Bantu adjective agrees with its noun's **class**, not with a gender, and `$gender` turned out to carry that unchanged: `noun-gender` answers `c3`, `c5`, `c6`, `c7` or `c9`, and every describing word selects on it. Nothing outside the catalogs had to learn what a noun class is. Swahili gives each of the four classes a shape lands in its own pair of forms off the same two stems — `mstari mnene mwekundu`, `duara nene jekundu`, `kipande cha mstari kinene chekundu`, `pembenyingi nene nyekundu` — and Zulu and Xhosa need two concord tables rather than one, because whether a word takes the adjective concord or the relative concord is a fact about the word: `omkhulu` and `obomvu` describe the same class-3 line with different prefixes.

    Hausa is the one whose `noun-gender` answers with a real masculine and feminine — the sense `$gender` was named for, agreed with a linking `-n`/`-r` — and it selects on it nowhere, because not one of the describing words it needs is a true adjective: the colours and the widths are the invariable `mai …` construction and the fill patterns are bare noun phrases. The genders are written into `noun-gender` anyway, so a translator reaching for `farin`/`farar` later finds them already decided. Oromo has gender too and answers `m` throughout, because every noun it names is a derived form or a loan; its header says which noun would have to arrive for a fork to be worth writing. Afrikaans is the mirror of both: Dutch splits its nouns into de-words and het-words and its catalog forks on every colour, and Afrikaans is that catalog with the split taken out.

    Swahili and Kinyarwanda land on opposite sides of the same gap. An attributive colour noun wants an associative particle whose shape comes from the class, and the identical string is also what `backgroundColor` reports standing alone, where the particle would be wrong — and `$role` is `standalone` in both places. Swahili writes the colour bare; Kinyarwanda writes the particle in, because `icyatsi` without it does not read as a colour at all.

    Only Afrikaans and Swahili supply the 118 element names and 12 anion names. The other eight join the thirteen catalogs that leave them to English: secondary science across those systems is taught in English, French or Afrikaans, so the fallback is what a learner meets in their own textbook rather than a gap in the translation. That line runs through a language family as well as through a script — Swahili supplies them and Zulu, Xhosa, Kinyarwanda and Chichewa do not.

    Chichewa is catalogued as `ny` and shows in the roster as **Nyanja**, which is what CLDR renders that code as; the two names are one language. No locale in this batch needs an alias — `sw-KE`, `sw-TZ`, `af-ZA` and the rest all filter to their catalog on their own.

- 3280643: Add message catalogs for Ukrainian, Czech, Slovak, Greek, Romanian, Hungarian, Finnish, Swedish, Danish and Norwegian Bokmål, which fills in Northern and Eastern Europe alongside the Western European languages DoenetML already had.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="uk"` and `<document lang="el">` work with nothing configured, and all ten reach `<document lang>`'s autocomplete under their own names.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English.

    All ten supply the element and anion names, so no locale in this batch is partial.

    `no` reaches the Bokmål catalog as well as `nb` does. It is the macrolanguage tag, so no directory is named for it, but it is what a hand-typed `<document lang="no">` says and what several browsers still send — and filtering negotiation would otherwise have answered it with English. Nynorsk (`nn`) still falls back to English, being a written standard of its own rather than a spelling of this one.

    What these ten have in common is a constraint the right-to-left work met first: an affix cannot be attached to an interpolated value. Hungarian and Finnish weld case endings whose shape depends on the word they land on, Romanian's definite article is a suffix, and Czech and Slovak vocalize a preposition according to what follows it — so several messages are restructured rather than translated in place, and `packages/i18n/README.md` now writes the constraint down once for every language rather than as a right-to-left curiosity.

- cc5cb5e: Add message catalogs for Armenian, Georgian, Azerbaijani, Kazakh, Kyrgyz, Uzbek, Tajik, Turkmen, Mongolian and Tatar.

    Each covers all four namespaces — the viewer chrome, the editor and language-server surfaces, the prose the core computes into a document, and the warnings and errors. `documentLocale="kk"` and `<document lang="kk">` work with nothing configured, and all ten reach `<document lang>`'s autocomplete with their names in their own spelling.

    These are **unreviewed machine-generated seeds**, and every file says so in its header. Nothing falls back silently: a key a translation is missing renders in English, which is what makes seeding safe.

    The Caucasus, Central Asia and the Turkic belt were the largest remaining gap on the map, and the batch is the counterweight to the last one. Where Central and Eastern Europe pulled `$gender` and `$role` apart, nine of these ten select on **neither** — the Turkic languages and Mongolian inflect a great deal and never on the words a style description places, because what carries a clause there is a suffix on the noun and an attributive adjective in front of it does not move. **Armenian** is the same answer from an Indo-European grammar with seven cases.

    Only **Georgian** forks, and it shows the argument at its narrowest: an adjective drops its final -ი in the dative and nowhere else, and only one of the four positions is a dative, so its catalog writes out a single `$role` branch — «წითელი» everywhere but «ყვითელ ფონზე». **Tajik** is the other pole, and it needs no fork at all to be interesting: it is Persian in Cyrillic, its adjectives follow the noun, so it reorders the composition messages, and the izafat linking them is written rather than left as an unwritten vowel, which makes it the one catalog anywhere that welds onto a placeable an affix whose shape that placeable decides. What keeps that sound is the words it puts in reach of the frame — «нур» rather than «шуоъ» for a ray — since the izafat does reshape a ъ- or ӣ-final word. The README now carries that case where the rule is stated.

- 4a64c4a: Show the `<select>` family's error boxes in the reader's language.

    `<select>`, `<selectFromSequence>` and `<selectPrimeNumbers>` replace themselves with a red box when nothing can be selected, and that box was built from a finished English sentence. It was the last error box that stayed English on a page rendering in any other language.

    The twenty-two messages behind it now carry the same stable codes every other diagnostic does, with Spanish translations alongside. Two failures that read as one — a sequence whose values all share a factor, and a sequence that ran out of draws looking for a coprime pair — are separate codes, because they are separate situations.

    The English text of every box is unchanged, except that a count of a thousand or more is now written the way the reader's language writes numbers — "Cannot select 1,500 components" rather than "1500".

- 80877e0: Graphs: a labeled `<vector>` or `<polyline>` draws its label only once, instead of repeating it on every draggable handle.

    A `<vector><label><m>x^2</m></label></vector>` in a graph drew three copies of its label: the intended one beside the arrow, plus one at the head and one at the tail. A `<polyline>` did the same at each vertex. Only the component's own copy was typeset, so with a `<m>` label the extra copies appeared as raw LaTeX — `\(x^2\)`.

    The extra copies came from the invisible points each renderer creates as drag handles. Those points inherit the component's attributes, including its label text, and the instruction that switched the label back off was being silently dropped. `<vector>`, `<lineSegment>` and `<polyline>` now build their drag handles from one shared helper, so the suppression can no longer go missing from one of them.

- 1eaa039: Fix the German and Russian style descriptions that were inflected for the wrong position, and add Portuguese, Turkish, Polish, Hindi and Amharic catalogs.

    Style descriptions handed adjectives one token, the gender of the noun they describe. That is enough while a phrase is rendered in one place, but three of them are rendered in two — a border's adjectives, the background colour, and the text colour beside it — and a language that inflects for case needs a different form in each. German and Russian had one token to spend, so each fork came out right in one position and wrong in the other:

    - `borderStyleDescription` read `dicken` and `толстой` instead of `dicker` and `толстая`
    - `textStyleDescription` read `roter auf gelber Hintergrund` instead of `rot auf gelbem Hintergrund`, and `красный на жёлтый фоне` instead of `красный на жёлтом фоне`

    Descriptions now carry the syntactic position alongside the gender, so a catalog can select on both. A language with no case ignores the new argument, so English, Spanish, French, Italian, Dutch, Chinese, Japanese, Korean, Vietnamese, Indonesian, Somali and Hmong Njua are byte-identical.

    Five catalogs join, each covering all four namespaces. Portuguese is Brazilian, which is what a bare `pt` means; `pt-AO` and `pt-MZ` reach it too, and a European `pt-PT` could be added later without disturbing it. Its border is feminine where Spanish's is masculine, so the border clause reads `com uma borda grossa`. Turkish inflects none of this — its suffixes attach to the noun rather than to the adjectives in front of it — and a noun counted by a numeral stays singular.

    Polish and Hindi are the two that needed the new argument. Polish style words land in three different cases, so from one set of words it now renders `grube`, `z grubym obramowaniem` and `czerwony na żółtym tle`. Hindi's marked adjectives — the ones ending in -ा — take the oblique before a postposition, so a border reads `मोटा` alone and `मोटे किनारे के साथ` in the clause, while unmarked ones like लाल never change.

    Amharic is written in the Ge'ez script, which runs left to right, so it needs none of the right-to-left support DoenetML lacks. It leaves the element and anion names untranslated, as Somali and Hmong Njua do and for the same reason — there is no settled Amharic chemical nomenclature to seed from — so those names fall back to English and `lint:i18n` reports the gap.

    Like the others, every one of the five is an **unreviewed machine-generated seed** and says so in every file's header.

- 817ae69: Added a way for host applications to look up the available style palettes, so they can present readers a palette picker with swatches. `@doenet/doenetml` exports `getStylePalettes()` and `getStylePalette(name)`, returning each palette's name, description, and per-style resolved colors (light and dark), line/marker settings, and color words. The standalone bundle exposes the same functions as `window.getDoenetStylePalettes` / `window.getDoenetStylePalette` for pages that load it from a CDN. In `@doenet/doenetml-iframe`, `<DoenetViewer>` and `<DoenetEditor>` accept an `onStylePalettes` callback that reports the palettes of the standalone bundle actually booted in the iframe (`null` when that version is too old to provide them).
- bfe075d: Added style palettes: named, coordinated sets of style definitions selectable with the new `<stylePalette>` component. The six standard styles are now the `default` palette, joined by eight more — the colorblind-friendly `okabeIto` (Okabe-Ito), `tolBright`, `tolMuted`, and `tolHighContrast` (Paul Tol), and `ibm` (IBM Design Library); a pure-luminance `grayscale` for readers who distinguish styles by lightness alone; and `categorical` (ten maximally varied hues) and `grumpyNarwhal` (six saturated hues that go neon in dark mode) for documents that need many obviously different styles. Every palette is WCAG-checked in light and dark mode, varies marker shapes and line widths alongside colors, and carries curated style-description color words.

    A palette selection scopes to its containing section and resets that subtree's base styles; `<styleDefinition>` overrides still apply on top, and style numbers beyond the palette's size cycle through the palette. Every palette has at least four styles, and the documentation now advises reserving style numbers 1-4 for the most important distinctions. Style number 1 always renders text in the ordinary document text color, so selecting a palette never recolors prose that specifies no style number. Palette names autocomplete in the editor, and the context-help panel resolves styles against the active palette.

- 04a0dba: Punctuate a table's title and a figure's caption from the document's language.

    `<table>` and `<figure>` already named themselves in the document's language, but the `": "` joining that name to the authored title or caption was written into the renderer, so a Spanish activity read **`Figura 2`: pie de foto** — the name from one language and the punctuation from another. The separator is part of the name the catalog composes now, so a language that joins the two differently can say so.

    The English text is unchanged. The separator is emphasized along with the name it belongs to, so `<strong>Figure 2</strong>: caption` becomes `<strong>Figure 2: </strong>caption`.

- d42f6dd: Write the words a `<table>`, a `<figure>`, and a `<paginatorControls>` name themselves with in the document's language.

    "Table 2" and "Figure 3" are one message each rather than a word with a number stuck on the end, so a language that orders or punctuates them differently can say so.

    The paginator's "Page 3 of 5" is now composed as a whole sentence in the document's language. It used to be half worker and half renderer — the word came from the document, the "of" joining the counts was English written into the viewer and unreachable — so a translated activity read "Página 3 of 5".

    `previousLabel`, `nextLabel`, and `pageLabel` follow the document when the author leaves them unset, and pass through untouched when the author writes them — including when what they wrote is the English default.

    A document that declares no language reads exactly as it did before.

- 96b2e21: Viewer: don't stay permanently blank when the browser reports the not-yet-rendered viewer as off-page.

    The viewer starts hidden and unhides once an IntersectionObserver sees its
    wrapper on the page (a guard that keeps JSXGraph from initializing while
    actually hidden). But while hidden the viewer renders nothing, so the observed
    wrapper has zero height — and some browsers (observed in branded Chrome 149,
    with activities embedded in a same-origin iframe as in PreTeXt books) report a
    zero-area target as non-intersecting even with the observer's huge rootMargin.
    The viewer then deadlocked as a silent blank box: hidden ⇒ zero height ⇒
    reported off-page ⇒ stays hidden.

    A zero-area element that still generates a layout box cannot meaningfully be
    off the page, so it now counts as on-page; `display: none` — the state the
    guard exists to detect — generates no layout boxes and still keeps the viewer
    hidden.

- f068c6b: `<updateValue>` can now set a property that holds a whole list of coordinates, such as a vector's `tail`, `head`, or `displacement`.

    Targeting one of these did nothing before: `<updateValue target="$v.tail" newValue="(7,8)" />` left the vector where it was, and the only way through was to update `tail.x` and `tail.y` separately from a `<triggerSet>`. The new value's components are now spread across the property's entries, so a single `<updateValue>` moves the tail, head, or displacement.

    Setting a property this way makes the same change as dragging a point that extends it — `<point extend="$v.tail" />` — rather than the same change as dragging the vector's own tail handle, which additionally holds the head in place.

    The same applies to other one-dimensional coordinate properties, including a `<point>`'s `xs` and a `<circle>`'s `center`. Properties holding a list of points, such as a `<polygon>`'s `vertices`, are unchanged.

    Closes #1529.

- c14705f: Style-contrast accessibility alerts can now be translated, as can the warning
  that a section selected more than one `<stylePalette>`.

    The contrast alerts named the colors they compared — "text color against
    background color", " (dark mode)" — by building the sentence out of English
    fragments, so no translation could reposition or reword them. The pair and the
    mode are now data the message renders, and the dark-mode advice is a variant of
    the message rather than a second sentence appended to it.

    Translating them gives the style utilities a runtime dependency on the message
    catalogs, and the DoenetML language server — embedded in the code editor as
    well as in the VS Code extension — imports those utilities for something
    unrelated. That would have added 20 KB gzipped of catalog text to it with none
    of the code that reads it. The catalogs are declared side-effect-free instead,
    so the language server is unchanged byte for byte, and a new build check fails
    if they ever arrive.

- 8157928: Always label the rendered activity with the language it was rendered in.

    The container the viewer renders carries a `lang` attribute even when nobody declared a language — no `<document lang>`, no `documentLocale` from the host. Such an activity is labeled `en`, the language the core computes its prose in. Were the container left unlabeled, its subtree would inherit the embedding page's language instead, so a Spanish page could wrap an English "Check Work" and an English "thick red line" in a subtree the DOM called Spanish, and a screen reader would read them with a Spanish voice.

    An author who wrote in another language and never said so should declare it — `<document lang="es">` — the same fix that already gets them Spanish style descriptions and Spanish chrome.

## 0.7.21

### Patch Changes

- c470948: Support `addChildren`/`deleteChildren` on more parent components.

    The `addChildren` (and `deleteChildren`) actions, previously available only on `<graph>`, now also work on `<stickyGroup>` and all sectioning components — `<section>`, `<subsection>`, `<subsubsection>`, `<paragraphs>`, `<part>`, `<task>`, `<aside>`, `<objectives>`, `<problem>`, `<exercise>`, `<question>`, `<activity>`, `<example>`, `<definition>`, `<note>`, `<theorem>`, `<proof>`, `<problems>`, and `<exercises>`. For example, a `<callAction actionName="addChildren">` can now add a `<point>` to a `<stickyGroup>` inside a `<graph>`, or add a `<graph>` to a `<section>` or `<problem>`.

    The underlying mechanism (a `<_dynamicChildren>` internal child appended during normalization, plus shared worker actions that delegate to it) has been generalized so additional parent components can opt in with minimal changes.

    The `<callAction>` schema now accepts arbitrary children, since the children of a `<callAction actionName="addChildren">` are the (serialized) components to be added and can be any component type.

    Closes #1361.

- b2ad13e: Align list-item section numbers consistently.

    Section numbers for list-rendered sections (for example `<problem>`s inside `<problems>`, including through a `<cascade>`) now line up at the decimal regardless of how the content wraps, the container width, or whether an item starts with text or with an element. Previously a number could drift horizontally as its content wrapped, as the viewport narrowed, or when the item's first child was a plain string.

- 728cadf: Editor: Fix autocomplete when typing a tag immediately before another tag.

    When typing an element name directly in front of an existing tag (e.g.
    `<nu|<text>` or `<text><nu|</text>`), error recovery parsed the half-typed tag as a complete element, so the editor suggested a bogus close-tag completion (`/nu>`) and the completion menu would not open. The cursor is now recognized as still typing the open tag name, so element-name completions are offered and the menu opens — whether reached by typing or by invoking completion explicitly (Ctrl+Space) at that position, and including when `<` is typed just before another tag. In unclosed containers, the normal parent close-tag option is preserved and inserts a complete close tag even when completion is invoked before typing `<`.

    Element/tag-name suggestions now match the typed text as a substring and rank prefix matches first, so you don't have to remember how a tag name begins — typing `<num` offers `number` and `numberList` first, then `isNumber` and other tags containing `num`. The suggestions are also consistent however the menu is reached (typing, Ctrl+Space, or deleting back to a shorter prefix), where previously the visible set depended on what was cached when the menu first opened.

    Invoking completion in the body of an unclosed element (e.g. `<text><math>|</text>`) now offers that element's child components alongside its closing tag, and accepting the closing tag inserts it at the cursor instead of overwriting the end of the opening tag.

    Closes #1328.

- 27bd3db: Update the bundled MathJax from 4.1.0 to 4.1.3.

    Doenet now loads MathJax `4.1.3` (from 4.1.0) for the copy it injects when a
    page provides none, and the VS Code preview's Content-Security-Policy allowlist
    is bumped to match. The `4.1.x` line is bug-fix only: 4.1.3 notably fixes
    infinite-loop crashes in the semantic-enrichment/speech code, a Safari rendering
    bug for math in `overflow: auto` containers, and assorted TeX edge cases; 4.1.1
    and 4.1.2 improved dark-mode contrast and accessibility. This also aligns the
    version Doenet injects with what host pages that ship a floating `mathjax@4`
    tag (e.g. PreTeXt books) now load, so typesetting is consistent whether Doenet
    loads MathJax itself or reuses a host-provided engine.

    Note: MathJax 4.1.2 corrected the LaTeX size macros (`\large`, `\tiny`, etc.) to
    use standard LaTeX sizes.

- 16f0ba8: Clicking the math in a button's label now activates the button. Previously, when a button's label contained math (e.g. a `<callAction>` with a `<label>` holding an `<m>`), MathJax intercepted clicks on the math and the button did nothing.
- 40e3ff5: Answer: fix the check-work button getting stuck on "Checking..." for a choice answer with inline math inside a repeat in a `<cascade>`.

    A `<choice>` computes its `text` from its inline children's `hiddenIgnoreParent` so that it ignores the visibility it inherits from ancestors (a choice's text feeds an answer's credit-achieved dependencies, and inside a `<cascade>` ancestor visibility changes after a submission). However, `hiddenIgnoreParent` still climbed up to ancestor sections through its source composite's `hidden` — so a choice with an `<m>` placed inside a `<repeat>`/`<repeatForSequence>` within a `<cascade>` still depended on the cascade's credit-based visibility. Submitting such an answer changed its own credit-achieved dependencies, which immediately reset `justSubmitted` to `false`, leaving the "Check Work" button spinning indefinitely. `hiddenIgnoreParent` now recurses through the source composite's and adapter source's `hiddenIgnoreParent` instead of `hidden`, so it no longer depends on ancestor-section visibility.

- 0bbad39: Fix circular dependency when referencing `choice.selected` inside the same `<choice>`.

    `$c1.selected` (or a `<conditionalContent>` whose condition references `$c1.selected`) inside `<choice name="c1">` previously threw a "Circular dependency detected" error. The root cause was that `choiceInput.indicesMatchedByBoundValue` always declared a dependency on `choiceChildren.text` even when `bindValueTo` is absent — a dependency that is never used in that case. This created a resolver-blocker cycle:

    `allSelectedIndices` → `indicesMatchedByBoundValue` → `c1.text` → composite expansion of `$c1.selected` → `c1.selected` → `childIndicesSelected` → `selectedIndices` → `allSelectedIndices`

    The fix makes `indicesMatchedByBoundValue` only declare the `choiceChildren.text` dependency when `bindValueTo` is actually set, breaking the cycle.

    Closes #1399.

- 45e18eb: Choice inputs no longer hide embedded text inputs, redirect nested interactive input clicks to the outer choice, or show the outer choice focus ring while those embedded controls are focused.

    Closes #1398.

- 52d3488: Editor: Add `initialOpenTab` attribute to `<codeEditor>` to control which diagnostics/responses tab opens initially.

    The new attribute accepts: `none` (panel closed), `first` (first available tab, default), `errors`, `warnings`, `info`, `accessibility`, `responses`, or `help`.

- 27bd3db: Viewer: coexist with a MathJax that the host page already provides.

    `DoenetViewer` / `DoenetEditor` previously wrapped content in
    `better-react-mathjax`'s `MathJaxContext`, which unconditionally assigned
    `window.MathJax = config` and appended its own MathJax `<script>` — with no
    check for a MathJax the host page had already loaded. When a Doenet activity was
    embedded in a page that loads its own MathJax (e.g. PreTeXt books), this clobbered
    the host's live engine with a plain config object and/or raced a second engine,
    causing intermittent, load-order-dependent failures to render.

    Doenet now loads MathJax through a coexisting loader: if a live MathJax engine
    is already present it is reused and `window.MathJax` is never overwritten; if a
    MathJax `<script>` is already on the page (including a deferred one) Doenet waits
    for it instead of injecting a second copy; only when no MathJax is present does
    Doenet load its own. This also removes the duplicate engine (and its extra
    worker) that was previously loaded per embedded activity.

    Two new controls are exposed on `DoenetViewer` / `DoenetEditor` (and, for the
    standalone build, as `data-doenet-mathjax-url` / `data-doenet-use-existing-mathjax`
    attributes and `renderDoenet*ToContainer` config keys):

    - `mathjaxUrl` — the MathJax script URL to load when the page provides none.
    - `useExistingMathjax` — force reuse of a host-provided MathJax even when it is
      not yet detectable (e.g. the host loads it after Doenet mounts).

    Reusing a host engine means the host's MathJax version governs typesetting;
    MathJax 3.x–4.x are supported for reuse.

    Closes #1433.

- d9de421: feat: add `collapsible` and `startOpen` attributes to all sectioning components.

    Previously, `collapsible` was hardcoded to `false` in the base sectioning component and only `<aside>` and `<proof>` exposed it as a user-settable attribute (defaulting to `true`). All other sectioning components (`<section>`, `<example>`, `<theorem>`, etc.) could not be made collapsible by the author.

    `collapsible` is now declared on the base `SectioningComponent` with a default of `false`, so every sectioning component inherits the attribute. The shared `startOpen` attribute is now available on every sectioning component and controls the initial state only when `collapsible` is enabled: it defaults to `true` in the base class, while `<aside>` and `<proof>` continue to default to `collapsible="true"` plus `startOpen="false"` — no behavior change for existing documents.

    Closes #1393.

- 9728e26: New `colorInputsSeparately` attribute on `<answer>`: when set, each input is
  colored based on the awards that reference it rather than all inputs sharing the
  same overall credit color. Works with `<fractionInput>` (coloring numerator and
  denominator boxes independently) and with multiple `<mathInput>`s connected via
  `forAnswer`. Requires `numAwardsCredited` ≥ 2 for meaningful results.

    Also renames `forceIndividualAnswerColoring` → `colorAnswersSeparately` on
    sectioning components (section, exercise, problem, etc.) for naming consistency.
    The old name is deprecated and rewritten at parse time with a warning.

    Closes #1389.

- affed83: Editor: Fix context-sensitive help when the cursor sits on a tag boundary.

    When the cursor is immediately before a tag (e.g. `|<text/>`, including after whitespace or indentation), the help panel now reports the surrounding context — the parent element, or the document top level — instead of claiming the cursor is inside the element and suggesting its children. The same now holds when the cursor sits between a closed child and its parent's close tag (e.g. `<p><math>x</math>|</p>` or `<p><math/>|</p>`), where the panel reports the parent (`p`) rather than the just-closed child (`math`). When the cursor is inside a self-closing tag's `/>` (e.g. `<text/|>`), the panel now shows element-level help rather than the element's children.

    Closes #1327.

- ab57ea2: Dark mode: make it actually work and meet WCAG AA.

    - The viewer/editor now own the theme: the `darkMode` prop accepts
      `"light" | "dark" | "system"` (system tracks `prefers-color-scheme` live) and
      the resolved theme is written to a `data-theme` attribute on the viewer/editor
      root and the viewer paints its own `--canvas` background, so standalone
      embeds do not rely on the host page for the dark canvas/text/JSXGraph-axis
      CSS variables to take effect. Stray `.dark` selectors, description surfaces,
      hint/solution/feedback reveal buttons, and portaled popovers were unified
      onto `[data-theme]`. The `darkMode` prop now defaults to `"system"`
      (previously `"light"`), so an embedded `DoenetViewer`/`DoenetEditor` follows
      the user's OS/browser theme preference unless the host pins a theme.
    - Style definitions now derive a dark-mode color (and color word) from an
      author's light-mode color instead of mirroring it. Graphic/marker/line colors
      are lightened until they clear WCAG AA against the dark canvas where possible
      at their rendered opacity. A
      `textColor`/`backgroundColor` is adapted by inverting each color's lightness
      independently (so e.g. white-on-black becomes black-on-white). Because each
      color is derived from itself alone, the result is independent of the order in
      which the colors were authored and of whether they were split across
      parent/child style blocks, and it preserves the author's figure/ground
      relationship without "fixing" an intentionally low-contrast pairing. When an
      otherwise-accessible light-mode text color (or text/background pair) happens
      to invert to an inaccessible dark-mode value, an accessibility diagnostic is
      emitted (with a suggested `textColorDarkMode`/`backgroundColorDarkMode` value,
      targeting the attribute the diagnostic is anchored to, that restores
      sufficient contrast).
      Author-supplied contributors to the rendered contrast (including backgrounds,
      opacity, and `*ColorDarkMode` values) that fail AA likewise emit a diagnostic,
      mirroring the existing light-mode check.
    - The six built-in style presets had their dark-mode colors recomputed to meet
      WCAG AA.
    - Fixed renderer pieces that went invisible (or low-contrast) on the dark
      canvas: math notation lines (fraction bars / square-root vincula in
      `<mathInput>`), the `<mathInput>` insertion caret (#397), the JSXGraph
      keyboard-focus outline (#396), editable `<curve>` through/control-point
      handles, draggable polygon/polyline vertex highlights, the
      `<summaryStatistics>` table border, the `<orbitalDiagram>` and
      `<subsetOfRealsInput>` number-line graphics, the on-canvas (unchecked)
      graph-control toggle buttons, and the inline `<choiceInput>` dropdown (control
      and the portaled menu, which is given an elevated dark surface) — all now
      track the theme via `--canvasText` / `--canvas` (or doc-level dark mode for
      the portaled menu).
    - The editor's diagnostic hover tooltip (including the accessibility-contrast
      warnings) used CodeMirror's light default surface, so its text rendered
      white-on-white in dark mode; it now uses an elevated dark surface with
      recolored, AA-legible heading/code accents.
    - The PreFigure renderer (`<graph renderer="prefigure">`) is now dark-mode
      aware: the generated diagram XML depends on the document theme, so line,
      marker, and fill colors use their derived dark-mode values, and the axes/ticks
      (which PreFigure draws black by default, invisible on the dark canvas) get a
      light stroke matching the JSXGraph axes. Tick labels are MathJax
      `currentColor` and already follow `--canvasText`.
    - Added dark-mode accessibility (cypress-axe) coverage across renderer
      categories, plus computed-style regression tests for the caret, focus outline,
      and fraction bar.

    Closes #966 (complete dark mode), #396, #397. Contributes dark-mode contrast
    coverage toward #1324.

- 6412d89: Editor dark mode: theme the CodeMirror code area, syntax highlighting, autocomplete icons, diagnostics/responses/help panels, viewer controls bar, and resizable handles for WCAG AA contrast in dark mode.

    Adds cypress-axe color-contrast coverage for representative editor authoring surfaces in dark mode.

    Closes #1366.

- dcf1019: Dark mode: keep viewer, editor, and iframe error states and graph UI legible.

    Error banners, renderer-load failures, and editor footer menus now use theme-aware colors, graph drag handles now follow live dark-mode changes, and smart labels use dark-mode-aware colors on JSXGraph canvases. This also adds dark-mode accessibility coverage for disabled check-work buttons.

- e0254ea: fix: convert remaining hardcoded light-mode colors in renderers to dark-mode-aware CSS variables

    Fixes all remaining DoenetML renderer elements that displayed poorly or fell below WCAG AA contrast in dark mode after PR #1381. Replaces hardcoded colors with new theme variables (`--errorText`, `--indicatorHoverBlue`, `--buttonHoverBlue`, `--doenetTagColor`) and dark-mode values for the existing `--lightBlue/Green/Red/Orange` hover variables.

- fa58c22: Dark mode: theme the virtual keyboard.

    With `darkMode="dark"` the virtual keyboard now renders in dark mode in the viewer, editor, and iframe wrappers: the tray, key faces, special keys, focus-ring offset, and tab indicator all switch to dark-surface colors. The tray receives `data-theme` directly on its `#virtual-keyboard-tray` element so the theme is applied even though the tray portals to `document.body` outside the viewer's `data-theme` wrapper. When multiple documents share the singleton tray, it follows the active document's resolved theme, routes key events only to the focused owner, and keeps the last active document's theme while focus moves into the tray or temporarily leaves all registered owners. All dark-mode keyboard colors meet WCAG AA contrast.

    Closes #1367.

- 9a7b623: Viewer: reliably render math when embedded in a page that provides its own MathJax 4.

    When a Doenet activity is embedded inline in a page that loads its own MathJax 4
    (e.g. a PreTeXt book), the viewer reuses the host engine instead of loading its
    own. The check that recognizes a live engine required `MathJax.startup` to be a
    plain object, but MathJax 4 exposes `startup` as a function, so the host engine
    was never recognized: the viewer waited until it timed out and every piece of
    math rendered blank (with a couple of spots showing raw LaTeX). A live engine is
    now detected whether `startup` is a function (MathJax 4) or an object
    (MathJax 3).

    As a safety net, if a host-provided MathJax is present but never becomes usable
    within the timeout, the viewer now falls back to loading — and taking over with —
    its own MathJax instead of leaving math blank, and a failed load no longer
    prevents later attempts from retrying.

- f4391f8: Disabled `<textInput>` controls inside `<graph>` now use the same muted disabled styling as other text inputs instead of appearing enabled.

    Closes #1289.

- 172d797: Viewer: stop flashing raw LaTeX while inline math updates (e.g. dragging a point).

    Inline math that references a changing value — like `$P` for a dragged point, or
    a `<number>`/`<line>` bound to it — is rendered with `better-react-mathjax`'s
    `<MathJax dynamic>`, which writes the new raw LaTeX into the DOM and typesets it
    asynchronously. When updates outpaced MathJax (e.g. a point referenced many
    times, dragged), the raw LaTeX (`\left( 3, 4 \right)`) stayed visible during the
    drag, and its update effect could drop the final typeset, leaving one copy stuck
    showing raw LaTeX until the next unrelated re-render.

    These value-display renderers (`<m>`/`<me>`/`<men>`, point, number, line, vector,
    angle, label, answer, and response/label helpers) now render through a new
    double-buffered `DynamicMath` component: it typesets the new LaTeX on an
    off-screen buffer and swaps the result in only once it is ready, keeping the
    previously rendered math on screen meanwhile. Rapid updates are coalesced to the
    latest value (so nothing is left un-typeset) and throttled. The math therefore
    stays rendered throughout a drag — momentarily stale during a fast drag, but
    never showing raw LaTeX and never blanking.

    Math inside inputs and some labels (e.g. `<mathInput>` previews) still uses the
    previous path and is unaffected by this change.

- 9e78216: Editor: Ctrl/Cmd+S now refreshes pending source edits when focus is anywhere in the editor-viewer, including the rendered document, without triggering the viewer's Reset behavior when no code changes are pending. When the button is showing Reset, its tooltip now omits the Ctrl/Cmd+S hint.

    The shortcut follows the platform convention used by the code editor — Cmd+S on macOS, Ctrl+S elsewhere — and ignores AltGr/Alt combinations so AltGr+S still inserts a character.

- e8837f7: `@doenet/standalone`: load the core worker from a co-located file instead of embedding it, cutting per-embed memory.

    The standalone bundle previously embedded the entire ~15 MB core worker as an inline string, so every embedded viewer realm on a page held its own copy. It now ships the worker as a separate `doenetml-worker/` directory alongside `doenet-standalone.js` and loads it from there — using a tiny same-origin `importScripts` bootstrap when the bundle is served cross-origin (e.g. from a CDN, the way PreTeXt and doenet.org load it), so the realm no longer holds the ~15 MB copy. Measured ~70 MB less per embedded instance (a 20-instance textbook page saves well over 1 GB).

    The worker files must be served alongside the bundle. This is automatic when loading from npm/CDN (e.g. jsdelivr serves the whole package) or from a normal `dist/` deploy; a host that serves only `doenet-standalone.js` in isolation must now also serve the `doenetml-worker/` directory next to it. A host that loads the bundle from a blob/data URL (where "next to the bundle" does not exist) gets a fallback to `<origin>/doenetml-worker/index.js` and must serve the worker there. A new `@doenet/doenetml/doenetml-external-worker.js` entry point drives this; the existing `@doenet/doenetml/doenetml-inline-worker.js` entry remains available for fully self-contained embeds.

- 2bd7f0a: Give patterned fills a translucent background instead of a fully transparent one.

    A closed shape with a non-solid `fillStyle` (horizontal, vertical, diagonal, backdiagonal, dots, diamonds) now renders as two layers: a background the color of the graph canvas at `fillOpacity`, and the pattern itself in `fillColor` at `fillPatternOpacity`. Previously the area behind the pattern was fully transparent. A `solid` fill is unchanged — `fillColor` at `fillOpacity`.

- d383c46: Add a `SPLICE.flushState` message so hosts can unmount in-progress viewers losslessly.

    Hosts that unmount off-screen viewers to reclaim memory could already remount with prior work via `initialState`, but state was only reported at (throttled) save events, so work since the last report was silently lost. A host can now post `{ subject: "SPLICE.flushState", message_id }` (to the viewer's window, or to its own window for `@doenet/doenetml-iframe`, which forwards it). The viewer settles in-flight updates and pushes any pending state out through the **normal `SPLICE.reportScoreAndState` message** — so a host that already persists those reports saves the just-flushed state with no extra code, and need not know a flush occurred. It then replies with a stateless acknowledgement `{ subject: "SPLICE.flushState.response", message_id, activity_id, doc_id, success, hadState }`. Once the acknowledgement arrives every saved report is current, so tearing the viewer down loses nothing — remounting later with the last saved state (as `initialState`) restores the document. `hadState: false` means the viewer held no state beyond what it was initialized with (e.g. its core was never created), so unmounting is equally safe.

    This split suits a host topology where the party managing lifecycle (which sends `flushState` and waits for the acknowledgement) is not the party persisting state (which just saves `reportScoreAndState`). Hosts should apply a retry/timeout around the round-trip (the viewer's listener registers on mount, and flushing is idempotent). Enables bounded-window / park-and-restore embedding (Doenet/assignment-viewer#36, #37). Closes #1440.

- 3803d38: `<fractionInput>` now colors its numerator and denominator input box borders by submitted correctness inside an `<answer>`, matching the correctness feedback already shown by `<mathInput>` and `<textInput>`.

    When correctness coloring is enabled, the fraction as a whole also exposes its validation state in accessible text without implying that the numerator and denominator are graded separately.

    Closes #1388.

- b2bdb5a: Fix the `<fractionInput>` fraction bar (vinculum) not rendering on high-DPI displays.

    The bar was drawn as a `border-bottom` on an empty, zero-height table cell inside a `border-collapse: collapse` table. On high-DPI (e.g. Retina) screens the browser snaps that collapsed hairline to the device-pixel grid and rounds it away to nothing, so the vinculum disappeared in Chrome, Safari, and Brave on those displays. It is now painted as a solid 2px-high block (`background-color: currentColor`), which rasterizes reliably at any `devicePixelRatio`.

- c0db375: Add a `<fractionInput>` component.

    `<fractionInput>` renders a numerator input box above a denominator input box, separated by a fraction bar; each box accepts a math value like a `<mathInput>`. It exposes `numerator`, `denominator`, and `value` (the numerator divided by the denominator) properties, supports `prefillNumerator`/`prefillDenominator` attributes, links two-way to a math child or `bindValueTo` target, and works as the input inside an `<answer>` (with check-work integration).

    This also clarifies the `value`/`immediateValue` help-text descriptions for the math inputs (`mathInput`, `matrixInput`, `fractionInput`): `value` is described simply as the input's value, and `immediateValue` as the value reflecting the user's in-progress edits.

    Closes #1342.

- 32a7054: Graphing: add `lineStyle` and `lineWidth` attributes to `<function>`.

    When a function is graphed, it now accepts the same per-component line style overrides as the equivalent wrapped `<curve>`. The generated schema also recognizes these attributes in editor diagnostics.

    Closes #1356.

- 35ae4b0: Graph: revise closed-shape `fillStyle` patterns and add `fillPatternOpacity`.

    Closed shapes in graphs (`polygon`, `circle`, `angle`, `regionBetweenCurves`, and `regionBetweenCurveXAxis`) now support patterned fills via `fillStyle` and separate pattern opacity via `fillPatternOpacity`.

    Available `fillStyle` values are:

    - `solid` (default — existing behavior unchanged)
    - `horizontal` — horizontal line pattern
    - `vertical` — vertical line pattern
    - `diagonal` — diagonal lines (/)
    - `backDiagonal` — back-diagonal lines (\\)
    - `dots` — dots pattern
    - `diamonds` — filled diamonds pattern

    The `dots` and `diamonds` patterns are drawn from the BANA (Braille Authority of North America) Texture Palette for Tiger Embossers, intended for tactile graphics. Pattern fills now use `fillPatternOpacity` (default `1`) instead of the solid-fill `fillOpacity` default (`0.3`).

    The previous `crosshatch` and `diagonalCrosshatch` values are replaced by `dots` and `diamonds`, respectively.

    The JSXGraph interactive renderer supports all patterns. The PreFigure renderer uses the native `fill-pattern` attribute (available from prefig 0.6.7). Filled circles and polygons also include the pattern wording in their text style descriptions (such as `styleDescription` and `fillStyleDescription`).

    Closes #1386.

- 103095a: Graph: rename the `xscale` and `yscale` properties to `xScale` and `yScale`.

    The casing now matches the other graph limit properties (`xMin`, `xMax`, `yMin`, `yMax`). Because DoenetML resolves property references case-insensitively, existing documents that use `xscale`/`yscale` (e.g. `$g.xscale`) continue to work unchanged—the canonical name reported by the schema and autocomplete is now `xScale`/`yScale`. (The unrelated `xscale`/`yscale` attributes of `<function>`, which set interpolation scales, are unaffected.)

- 2aba692: Graph: make `xScale` and `yScale` settable.

    The `xScale` and `yScale` properties of a `<graph>` were previously read-only derived values (`xMax − xMin` and `yMax − yMin`). They now have inverse definitions, so binding to or otherwise setting them adjusts the axis limits: the midpoint of the corresponding limits is held fixed while both ends move symmetrically so that the difference matches the requested scale (e.g. setting `xScale` updates `xMin` and `xMax` around their shared midpoint). Non-finite and non-positive values are rejected (a non-positive scale would make the minimum ≥ the maximum), and the underlying `xMin`/`xMax` (and `yMin`/`yMax`) inverse logic—including the `fixAxes` refusal—is reused.

- 0a58d4d: Image: resolve `source="doenet:<id>"` against a configurable media URL.

    When an `<image>` specifies `source="doenet:abcdefg"`, the image now loads from `doenetImagesUrl + "/" + imageId` (the middle slash is omitted when `doenetImagesUrl` already ends with `/`). The `doenetImagesUrl` is a new optional prop on `<DoenetViewer>` and `<DoenetEditor>` (defaulting to `https://doenet.org/api/media`), mirroring the existing `doenetViewerUrl` prop.

    Only a source that is exactly `doenet:<id>` (an alphanumeric id) is treated as a media reference; any other `doenet:` source (such as a legacy `doenet:cid=<hash>` form) renders the image placeholder rather than requesting an unknown URL.

- 6764722: Image: add open-license attribution to `<image>`.

    `<image>` gains a set of new attributes for crediting open-licensed images. A new `licenseCodes` attribute accepts a fixed set of open-license codes (the Creative Commons licenses, `CC0`, `PDM`, plus `GFDL`, `FAL`, `OGL`, `MIT`, and `APACHE-2.0`); codes are matched case-insensitively and offered in editor autocomplete in their canonical case, and specifying two codes marks the image as dual-licensed. A new `licenseVersion` attribute selects the Creative Commons URL version (default `4.0`; ignored by other licenses). From the codes the worker derives public `licenseNames` and `licenseUrls`. New `licenseName`/`licenseUrl` attributes provide a fallback used only when no `licenseCodes` are given.

    New optional attributes `imageName`, `authorName`, `authorUrl`, and `originalUrl` supply the rest of the attribution. The viewer renders a Creative Commons "TASL"-style credit sentence (e.g. `"Squirrel" by Jane Doe is licensed under a Creative Commons Attribution 4.0 license.`) at the bottom of the image's `<description>` — and shows the same description disclosure UI even when no `<description>` is authored. The license clause is phrased by kind: Creative Commons reads "a <name> <version> license", other licenses read "the <name>", and public-domain dedications read "is in the public domain (<name>)"; dual licenses are joined with "or".

    The recognized license list is exported from `@doenet/doenetml` and `@doenet/doenetml-iframe` (`mediaLicenses`, `getMediaLicenseInfo`, `getMediaLicenseDisplay`, `creativeCommonsVersions`, `defaultCreativeCommonsVersion`, and the `MediaLicenseInfo` / `MediaLicenseKind` / `MediaLicenseDisplay` / `CreativeCommonsVersion` types) so embedding apps can build their own license pickers from the same source of truth.

- 9df6f1e: Apply each option's style text color in an inline `<choiceInput>`, matching the behavior of a block `<choiceInput>`.

    Inline choice inputs render their options through a select dropdown, which previously suppressed the text color from the options' style definitions. The displayed value and the unselected (and focused) menu options now render with their style text colors; the currently selected, dark-highlighted menu option keeps white text for contrast.

    Closes #1352.

- 2b856c8: Set `maskLabel="true"` on a graphical component (or a stand-alone `<label>`) to give its label an opaque background so it stays legible when it overlaps an axis, grid line, or another object. Labels keep their transparent background by default. When masking is enabled, hovering a draggable object outlines its label as a cue that the object can be dragged.
- 4cfd4a5: Fix light-mode WCAG AA contrast for built-in style presets 1, 3, and 6.

    Preset line/marker colors for styles 1 (blue), 3 (orange), and 6 (gray) sat
    below the WCAG AA graphic threshold (3:1) in light mode when composited at
    their 0.7 opacity over the white canvas. The colors are darkened (hue and
    saturation preserved) to just clear 3:1:

    - Style 1: `#648FFF` → `#1f5dff` (2.11 → 3.08)
    - Style 3: `#F19143` → `#a6510c` (1.82 → 3.11)
    - Style 6: `gray` → `#636363` (2.43 → 3.12)

    Dark-mode variants (`*ColorDarkMode`) are unchanged — those were already
    fixed in the dark-mode PR. `fillColor` for each preset is updated to match
    the new line/marker color for visual consistency.

    The updated light-mode blue (`#1f5dff`) and orange (`#a6510c`) are also
    registered with the style-color-word resolver so editor/LSP help continues
    to describe presets 1 and 3 as blue and orange rather than purple/brown.

    The preset palette accessibility test (`presetPaletteAccessibility.test.ts`)
    is extended to assert WCAG AA compliance in light mode too (mirroring the
    existing dark-mode guard), closing the test gap identified in #1364.

    Closes #1364.

- 9b48416: Editor: support enumerated `validValues` on list-valued attributes (e.g. `createComponentOfType: "textList"`).

    When an attribute declares `validValues`, it is now interpreted per-item on a list-valued attribute: every item of the list must be one of the listed values. This flows through schema generation (the attribute is marked as a list of keywords), so editor autocomplete suggests the allowed values, the context-sensitive help panel labels them "Allowed values (one per item)", and the reference docs render the value table with a list type. The schema-violation check validates each whitespace-separated item rather than the whole value, and at runtime invalid items are dropped with a diagnostic. `<sideBySide>`/`<sbsGroup>` `valign`/`valigns` are migrated as the first worked example.

- 4998214: `<mathInput>` can now be placed inside a `<graph>`. Like `<textInput>`, it renders
  at an `anchor` point on the board and honors `positionFromAnchor` for placement
  relative to that anchor. Click inside the field to edit it; grab its label (or the
  grip shown when it has no label) to drag it to a new position. Set
  `draggable="false"` to pin it in place.
- cf8503e: Fix self-referential references in recognized rendering contexts (for example `<label>$a</label>` inside component `a`) so they render a meaningful value instead of a circular dependency error.

    When a component references itself without an explicit prop inside a recognized rendering context, DoenetML now falls back to the component's public `value` state variable rather than showing an error. For `<point>`, that means using its public coordinates value. This applies in contexts such as `<label>`, `<text>`, `<math>`, `<m>`, `<md>`, `<boolean>`, `<number>`, and the corresponding list variants. The existing circular-dependency error is preserved outside those contexts.

    Closes #1333.

- 895b636: PreFigure renderer: use native `fill-pattern` attribute for patterned `fillStyle` values.

    The `@doenet/prefigure` package now vendors `prefig-0.6.7-py3-none-any.whl`, which added native `fill-pattern` support. The PreFigure renderer now uses the `fill-pattern` attribute for patterned `fillStyle` values (`horizontal`, `vertical`, `diagonal`, `backDiagonal`, `dots`, `diamonds`) instead of falling back to a solid fill with a warning. Pattern opacity is controlled by `fillPatternOpacity` (mapped to `fill-opacity` on the patterned element).

- a760eaf: Viewer: prevent stale queued theme updates from overriding the current theme after reinitializing with Ctrl+S.

    This fixes prefigure graphs and other theme-sensitive rendering after switching between light and dark mode without a full page reload.

- 044f318: Problems: preserve list numbering through an intervening `<cascade>`.

    When `<problem>` elements sit inside a `<cascade>` inside `<problems>`, the cascade is now treated as a transparent structural container for `asList` propagation. The problems receive the expected list numbering (`1.`, `2.`, `3.`), and the cascade itself no longer incorrectly renders as list item `1`.

    Closes #1390.

- 1f18803: Viewer: fix boxed and collapsible section heading colors in dark mode.

    Boxed and collapsible section titles now use accessible dark-mode defaults instead of reusing the light-mode gray/green heading backgrounds. Authored concrete light-mode heading colors now derive accessible dark-mode heading colors automatically, while authored CSS-variable colors fall back to the accessible dark-mode defaults unless authors override them explicitly with `completedColorDarkMode`, `inProgressColorDarkMode`, and `notStartedColorDarkMode`. Accessibility diagnostics now also flag authored section heading colors that fall below WCAG AA contrast in either theme, including translucent colors after compositing.

- f920b2f: Answer: stop a partial-credit `<feedback>` from briefly flashing on screen when a section-wide check-work button submits multiple answers at once.

    `submitAllAnswers` submits each enclosed answer with `skipRendererUpdate: true` so the renderer only updates once, on the final `numSubmissions` bump. However, `performUpdate` forced a renderer fan-out whenever the update carried a `recordItemSubmission` instruction (every answer submission does), ignoring `skipRendererUpdate`. That pushed the renderer mid-loop while the section's aggregated `creditAchieved` was at an intermediate partial value, so feedback gated on a partial-credit condition flashed and then disappeared. The renderer fan-out now honors `skipRendererUpdate`; normal single submissions still render via their trailing `triggerChainedActions` flush.

- 49327a0: Section-wide check work: add a `maxNumAttempts` attribute and rename `documentWideCheckWork` to `sectionWideCheckWork`.

    Any container that supports `sectionWideCheckWork` (`<section>`, `<problem>`, `<exercise>`, `<example>`, `<p>`, `<li>`, `<div>`, `<span>`, lists, and the document) now also accepts `maxNumAttempts`. Just like a per-`<answer>` `maxNumAttempts`, each submission counts as one attempt: pressing the section-wide "Check Work" button submits and uses up an attempt, and pressing the button again does nothing until one of the inputs changes (returning the button to "Check Work"). The number of attempts remaining is shown next to the button, and once the attempts are exhausted every `<answer>` inside the container becomes disabled and the button is disabled.

    The document's `documentWideCheckWork` attribute is renamed to `sectionWideCheckWork` so the document shares the same abstraction as other containers. `documentWideCheckWork` continues to work as a deprecated alias (with a deprecation warning).

    Within a `sectionWideCheckWork` container, the attempt count is controlled solely by that container. A `maxNumAttempts` set on an enclosed `<answer>` — or on a nested `sectionWideCheckWork` container — is ignored, and DoenetML emits a warning suggesting that `maxNumAttempts` be set on the (outer) container instead.

    Closes #1308.

- 433fdcf: Opt-in shared core-worker host: multiplex document cores onto shared workers.

    Setting `doenetGlobalConfig.useSharedCoreWorker = true` makes viewers on a page share core workers (up to `sharedCoreWorkerMaxCores` cores per worker, default 12) instead of booting one ~100 MB dedicated worker per document. Each document's core runs independently on its own message channel with the same API as before; tearing down one document releases only its core. Measured on the memory benchmark: 8 viewers drop from ~1455 MB to ~584 MB total (marginal cost per additional viewer ~136 MB → ~12 MB).

    For iframe embedding, `@doenet/doenetml-iframe`'s `DoenetViewer` gains a `useSharedCoreWorker` prop: the parent page owns the shared worker pool and forwards each iframe's core over a `MessagePort`, so the cores of many same-origin iframes — which cannot share workers on their own — multiplex onto parent-owned workers (pools are keyed per standalone version). This works with the default CDN-served bundle (the worker is loaded via a same-origin `importScripts` bootstrap when cross-origin).

    Default off. Trade-off when opted in: a worker-level hang or crash affects every document on that worker (per-core teardown is still individual); the recovery escalation ladder is tracked in #1466.

- 614b4c3: Adopt the shared input helpers across the non-math inputs.

    `textInput`, `codeEditor`, `booleanInput`, and `choiceInput` now reuse the shared input helpers introduced alongside `fractionInput` instead of duplicating the logic: `booleanInput`/`choiceInput`/`textInput` use the shared `submitAnswer` external action, and `textInput`/`codeEditor` use the shared `valueChanged`/`immediateValueChanged` state-variable definitions. Their `value`/`immediateValue` help-text descriptions are also reworded to match the math inputs — `value` is described simply as the input's value, and `immediateValue` as the value reflecting the user's in-progress edits.

- d383c46: Include the README in the published `@doenet/doenetml` and `@doenet/standalone` packages.

    These packages publish their `dist/` directory, and the README was not copied into it, so npm displayed no documentation at all. The build now ships the README (as `@doenet/doenetml-iframe` already did) — including the new host message protocol (SPLICE) documentation.

- 3b2c343: Stop the standalone viewer from collapsing its host iframe during boot.

    When embedded with `data-doenet-send-resize-events="true"`, the viewer used to start reporting its height to the parent page the moment the React element mounted — before the core had rendered anything. Hosts that honor these messages (e.g. PreTeXt) would shrink the iframe to a sliver while the activity was still loading, and leave it collapsed if the render never completed.

    The viewer now waits for the document's first render before reporting heights, and never reports collapse-level heights. Host iframes keep their placeholder size until real content appears, then resize to its true height.

- f6ff9ac: Spreadsheet: upgrade `handsontable` to v18.0.0, `@handsontable/react-wrapper` to v18.0.0 (replaces `@handsontable/react`), and `hyperformula` to v3.3.0, while adding dark-mode theming for spreadsheet rendering.

    No changes to `<spreadsheet>` markup or formula syntax — existing content continues to work as-is. Floating-point formula results may differ very slightly (HyperFormula now rounds at 10 significant digits, matching Excel/Google Sheets behavior). The spreadsheet visual appearance is preserved via the Classic theme, and dark mode now uses the matching Classic dark theme. For accessibility, spreadsheets now use native HTML table semantics instead of Handsontable's newer ARIA grid/treegrid tags, so screen readers will navigate them as tables.

    Closes #1391.

- f4a711f: Editor: Fix stale VS Code tag/snippet autocomplete ranges.

    When typing a closing tag in the editor (for example `</te|` inside `<text>`),
    the close-tag completion now stays in sync with the full partially typed prefix
    and accepting it replaces that whole prefix. This avoids VS Code/native-LSP
    flows that could previously duplicate the `/` or leave the already-typed suffix
    behind when completing a close tag.

    The same refresh logic now also keeps `<`-triggered snippet completions in sync
    with the typed prefix, including the prefigure `annotations-skeleton` snippet,
    so accepting those items no longer leaves stale typed characters behind either.

## 0.7.20

## 0.7.19

### Patch Changes

- da57627: Editor: the accessibility report now links to the accessibility documentation.

    A "Learn how Doenet approaches accessibility" link at the top of the report points to `<docsURL>/concepts/accessibility`, where new Concept and Guide pages explain what the WCAG checks do and don't guarantee and how to write accessible activities.

- 2cf122a: Editor: give each autocomplete suggestion a meaningful, color-coded icon in the dropdown's left column.

    CodeMirror renders that icon from each completion's `type` string, and the editor was passing the lowercased LSP `CompletionItemKind` name straight through. That left the column showing accidental glyphs — a box for components, a union sign (`∪`, easily misread as a stray "u") for attributes — and nothing at all for snippets, attribute values, and references, since those `type` names aren't in CodeMirror's built-in icon set.

    Completions are now assigned distinct, intentional types and a small theme defines a colored glyph for each DoenetML category: components (`◈`), attribute names (`@`), attribute values (`▪`), references (`$`), reference properties (`.`), and snippets (`❏`). Components, reference properties, and closing tags share one LSP kind (`Property`) but are split apart for icon purposes using signal the items already carry — no LSP `kind` values change, so the language-server output and its tests are unaffected.

    Also: when the element menu is opened with Ctrl+Space (no `<` typed yet), each component suggestion now displays as a tag — `<math>`, `<answer-label>` — so it's clear they're elements. Filtering and insertion still use the bare name; only the displayed label gains the angle brackets. When a `<` was already typed, the suggestions stay bare as before.

- 818b17c: Adopt the Diátaxis documentation framework: rename the "Document Structure" section to "Concepts".
    - The editor's context-help "Learn about references" link now points to `concepts/references` (was `document_structure/references`), following the documentation folder rename from `document_structure/` to `concepts/`.

- 7d53e42: Improve the editor's context-sensitive help and make Ctrl+Space work between tags.
    - Component help now leads with the component name and its one-line summary on a single line, and the `<tag>` name is a link to the component's reference page (the footer link stays too).
    - Reference help for `$name` and `$name.property` now explains what a reference is and links to a new References page, rather than showing the referenced component's summary and page. The help is identical wherever the cursor sits in a `$a.b` chain — the whole reference is treated as one unit. A cursor on a reference inside an attribute value (e.g. `extend="$m"`) now gets reference help rather than help for the enclosing attribute.
    - An invalid reference like `$bad` (or a failing member chain like `$m.sub` or `$s2.m`) now explains the problem — "No referent found" or "Multiple referents found" when the resolver can say so definitively, and a hedged message when it can't — instead of falling back to the default panel text. The message is reported against the whole reference and is the same wherever the cursor sits in the chain, including inside attribute values like `copy="$s2.m"`.
    - When the cursor is in an element's body or in empty top-level space, the panel now surfaces a short list of components to try (instead of going blank), and points to Ctrl+Space for the full list. The same shared ranking — per-container hand-picks (including ones keyed by an abstract ancestor like `_sectioningComponent`) first, then a global "favorites" tier, then how directly the child is allowed (adapter-only children dropped unless picked), with alphabetical as the tiebreak — also drives the autocomplete dropdown's order, so the two surfaces stay in lockstep. Snippets cluster with their element in the dropdown.
    - Containers that take no children (e.g. `<variantControl>`) or only text now say so plainly instead of inviting Ctrl+Space; containers that accept both text and components note that text is allowed.
    - Pressing Ctrl+Space between tags (or in empty top-level space) now opens the element-completion menu and inserts the leading `<` for you; previously you had to type `<` first. The cursor position right between adjacent open and close tags (e.g. `<mathInput>|</mathInput>`, where the autocompleter parks the cursor after inserting a tag pair) is now recognized as the body rather than as the tag itself.
    - Adds a References page to the documentation covering `$name`, `$name.property`, and referencing repeat iterations.

- 7addd7c: Flow inputs and their labels inline with the surrounding text.

    Inputs (`<mathInput>`, `<textInput>`, `<booleanInput>`, `<matrixInput>`, an inline `<choiceInput>`, and `<answer>`) now lay their label and input out as ordinary inline content. A label long enough to wrap breaks across lines with the input following its end, instead of the input sitting beside the label's first line where it could read as though it belonged in the middle of the label text. Text before and after an input in the same paragraph also wraps together with it. A single tall label, such as one containing tall math, still aligns with the input as before.

- f5406bd: Make the document viewer resilient to a stalled core-worker startup, and stop slow documents from being aborted before they finish loading.
    - If the core worker stalled while starting up (under CPU/timing pressure), the viewer could be left permanently blank — no document and no error. It now watchdogs the worker's brief startup handshake and restarts a worker that fails to come up or hangs; after repeated failures it shows a "could not be started — reload the page" message instead of staying blank.
    - The document-evaluation phase — which can legitimately take seconds to minutes on complex documents — is no longer time-limited, so large documents finish loading instead of being aborted.

## 0.7.18

### Patch Changes

- 3449f8a: Fix two autocomplete papercuts when typing an unquoted attribute value.
    - The wrap-in-quotes / value-completion hint for a bare value past `=` (e.g. `<math name=hello`) now also fires inside a parent element. Previously the parser's error-recovery wrapped the bare run in an `AttributeValue` node when the partial element was followed by `</...>` or another `<`, which masked the bare-value branch. The cursor-position detector now distinguishes a real quoted value (starts with `"`/`'`) from this recovered form.
    - The value popup no longer flickers closed when whitespace follows `=` (e.g. `<math simplify= full`). The CodeMirror gate that decides whether to ask the LSP for completions now treats whitespace immediately following `=` as "still in trigger reach," so typing a space after `=` doesn't close the popup that opened on `=`. Scoped to `=` only — other server triggers (`<`, `/`, `"`, `'`) don't reopen the popup across whitespace, so `<math name="hello" ` behaves like `<math ` and waits for a letter before suggesting attributes.
    - Typing the _closing_ quote of an attribute value (e.g. `<math name="hello"`) no longer pops a popup of attribute names. `"` and `'` are server trigger characters so the opening quote can pop value completions, but the gate now distinguishes openers from closers by counting prior occurrences of the typed quote between the last `<` and the cursor — an even count is an opener, odd is a closer. This correctly classifies `<math name="hello" simplify="` as an opener (two prior `"` chars from `name="hello"`) while still treating the closing `"` of `<math foo="x=y"` as a closer, so closers behave like `<math ` and wait for a letter before suggesting attributes.

- ace8b55: Reword the one-sentence component summaries surfaced by the editor's context-sensitive help and the schema.
    - ~234 per-component summaries (the `static componentDocs.summary` on each component class) were reconciled against the prior reference-docs wording. The worker class is now the single source of truth; the alphabetical and by-type reference indexes are generated from it.
    - Style is uniform across all 245 components: starts with a capital letter; no trailing period.
    - A handful of substantive corrections, most notably `<pretzel>` (which previously described itself as "a figure for visualizing logical compositions of subsets of the reals" — entirely wrong; now describes its actual response-matching behavior) and `<attractToConstraint>` (which had mirrored `<attractTo>`'s description instead of its own).
    - The autocomplete-popup hover text, the in-editor help panel, and any other surface that reads `componentDocs.summary` will all show the new wording.

- b4f39dc: Editor: resolve coordinate-style chains via array `indexAliases`, so autocomplete and the context-help panel both surface `$vector.head.x`, `$line.points[1].x`, `$circle.center.y`, and `$curve.controlVectors[0][2].x` (3D, with two bracket indices on one segment).

    The DoenetML runtime already resolves these chains: each array state variable carries an `indexAliases` table — `Vector.head` has `[["x","y","z"]]`, `Line.points` has `[[], ["x","y","z"]]`, `Circle.center` has `[["x","y","z"]]` — and the runtime treats the trailing segment as an exact-match alias for one dimension. The editor previously dead-ended at the first segment past the array property because the schema didn't carry the alias table.

    This change emits `indexAliases` onto each array `SchemaProperty` from the runtime's existing per-state-var declaration, then wires a small `walkIndexAliases` helper into both the autocomplete and the context-help layers:
    - **Autocomplete** at `$container.arrayProp.` (or `$container.arrayProp[N].`) now offers each alias name for the current dimension as a Reference-kind completion (`x`, `y`, `z` for `$vector.head.`).
    - **Help panel** renders a new `arrayEntry` payload for a fully-consumed chain (`$vector.head.x`, `$line.points[1].x`), showing the array property's description plus the alias path and the entry's leaf type.

    The chase is intentionally exact-match on the alias table — it never looks up properties of the array entry's `type` (e.g. `<point>` for `head`). So `$vector.head.hidden` continues to produce no completion and no help, matching the runtime: `hidden` IS a `<point>` property, but it isn't in `head`'s alias table and the runtime won't resolve it either. This keeps the editor in lockstep with what authors will actually see at runtime instead of inviting them down chains that look plausible but don't work.

    Picks up any array state variable that ships `indexAliases` automatically once the schema is regenerated, with no per-component plumbing.

    Closes #1180.

- a7bb40b: Improve the editor's context-sensitive help panel.
    - The panel now reflects the currently-highlighted autocomplete row. Arrow-key navigation through the popup swaps the help instantly, and closing the popup reverts to cursor-based help. Element, attribute, property (ref-member), `$name` reference, and value rows are all supported.
    - Highlighting a snippet row shows the snippet's description and a preview of the template it would insert.
    - Help no longer disappears mid-attribute when the cursor crosses tricky parser boundaries: `<math simplify=`, `<math simplify="`, `<math simplify=full`, `<math simplify= full` (whitespace after `=`), and similar unquoted-value cases all keep the `simplify` attribute help visible.
    - Unknown attributes fall back to element help instead of blanking. Typing `<math bad`, `<math bad=foo`, or having `"foo"` highlighted in the value popup now keeps the `<math>` description on screen.

- a07d543: Fix the editor's context-sensitive help for `$container.member` access through composite wrappers, when multiple wrapper branches each declare a descendant with the same name.

    Example: a `<select name="s">` with two `<option>` branches each containing `<text name="t">`. The autocomplete dropdown correctly offered `t` at `$s[1].`, but the help panel went blank — `getNamedDescendant` requires a uniquely-addressable name and saw two matches.

    The resolver already includes such names in `visibleDescendantNames` for indexed access through a composite (walking `<case>` / `<else>` / `<option>` wrappers transparently via `collectNamesFromCompositeChildren`). The help-side descendant lookup in `resolveRefMemberDescendantHelp` now mirrors that wrapper walk and returns the first match — but only when every branch resolves the name to the same component type. When branches diverge (e.g. one `<option><math name="t">` and another `<option><text name="t">`), the help layer can't statically tell which branch the runtime will pick, so the panel stays blank rather than guessing.

    Closes #1179.

- 092dfb5: Fix the editor's context-sensitive help panel for property refs whose path has two or more navigation segments (e.g. `$rep[1].point1.x`).

    The editor's help logic used to run against a local `AutoCompleter` with no Rust resolver attached, so multi-segment refs silently fell to a JS-only fallback that only walked the first path segment and could surface misleading help — or, for unindexed traversal through a `takesIndex` composite like `$rep.myMath`, surface help that the runtime would actually error on.

    Help derivation now lives in the LSP worker, which already has the Rust resolver attached for diagnostics and completions. The editor sends a small `doenet/contextHelp` / `doenet/contextHelpForCompletion` request and renders the response. Multi-part chains resolve correctly through the real reference graph; resolver-suppressed cases (`$rep.myMath` without an index) correctly return no help.

    User-visible improvements:
    - `$rep[1].myMath.x` now shows `<math> property x` instead of "Help for multi-part references is not yet supported."
    - `$rep.myMath` (unindexed access through a `takesIndex` composite) no longer surfaces misleading help — the panel correctly blanks, matching what the runtime would error on.
    - `$valueName` / `$indexName` references inside a `<repeat>` / `<repeatForSequence>` now surface the binding in the help panel — matching what the autocomplete dropdown offers. The panel notes which repeat introduced the name and whether it's the value or the index.
    - Editor bundle drops the schema map + `AutoCompleter` + `computeContextHelp*` modules; the LSP worker is now the single source of truth for help derivation.

    During the rust-core boot window (~300–800 ms on first load), ref-resolution positions briefly show no help; element/attribute/snippet help works as soon as the LSP initialises.

- acef508: Resolve CSS variables in the editor's context-sensitive help panel so attribute defaults like `var(--lightGreen)` are shown as their concrete computed value (e.g. `#a6f19f`) instead of an opaque variable reference. Resolution happens at runtime via `getComputedStyle` on `:root`, so `DoenetML.css` remains the single source of truth — any new attribute whose default is a `var(--name)` is handled automatically.
- 9bf3629: `<section name=foo>` and similar unquoted attribute values now produce a single error both in the viewer and in the editor, instead of up to four overlapping diagnostics (an "invalid attribute" from the worker, two duplicate "missing value" parser errors, and a "name=''" normalization error). The unified message names the corrected form (`name="foo"`) and is classified as an error so the viewer renders the orange error block — matching the existing severity for the related shapes `<section name>` and `<section name="4" />`. Authors who write an unquoted value on an unknown attribute (e.g. `<a foo=bar />`) see only the unquoted-value error until the quoting is fixed; the follow-up "unknown attribute" warning surfaces on the next edit.

    Also fixes a pre-existing parser duplication: errors that lived inside the first attribute of an open tag (e.g. the "missing value" warning for `<x name= />`) were emitted twice. They now appear once.

    And fixes a pre-existing LSP severity bug: DoenetML diagnostics with a soft severity (`warning`, `info`) were rendered as red error squiggles in the editor regardless. Deprecation warnings now render with the appropriate yellow/blue squiggle color.

    And fixes a pre-existing duplication in the editor hover: parser-emitted DAST errors were surfaced once by the LSP and again by the worker's runtime diagnostics once the viewer ran, so the hover tooltip showed the same message twice even though only one squiggle was drawn. The duplicate copy is now collapsed before reaching the editor.

- 7aeb62d: Re-parent `<description>` and `<shortDescription>` to appropriate base components, removing irrelevant inherited attributes.

    `<description>` previously extended the scored-section base used by `<div>`, exposing attributes (`aggregateScores`, `weight`, `sectionWideCheckWork`, `showCorrectness`, `colorCorrectness`, `forceIndividualAnswerColoring`, `submitLabel`, `submitLabelNoCorrectness`, `displayDigitsForCreditAchieved`) and properties (`creditAchieved`, `percentCreditAchieved`) that have no meaning for a description. It also appeared as a valid generic block child everywhere in the schema, causing spurious autocompletion. It now extends `BlockComponent` and is schema-valid only where a `description`/`descriptions` child group is declared.

    `<shortDescription>` previously extended `<text>`, exposing graph-placement attributes (`draggable`, `layer`, `anchor`, `positionFromAnchor`) and `isLatex`, along with `math`/`number` adapters — none of which apply, since a `shortDescription` is never visually rendered. It now extends the non-graphical inline base used by `<title>`. Its accessibility diagnostic that warns when a short description contains math is rewritten to inspect the inline children directly.

    The dropped attributes are registered as deprecated-and-ignored in the DAST deprecation registry (#1144), so existing documents that used them produce a warning instead of an "invalid attribute" error.

    Fix `<blockQuote>` rendering of whitespace between inline children. `<blockQuote>` was missing `includeBlankStringChildren`, so a whitespace-only string between two child components was stripped and adjacent texts ran together — `<blockQuote><text>hello</text> <text>there</text></blockQuote>` rendered as `hellothere`. `<blockQuote>` now also sets `canDisplayChildErrors`, matching the other arbitrary-content block containers (`<description>`, `<p>`, `<div>`).

- ca00a1f: Editor now warns when an attribute value is written without quotes (e.g. `<math name=foo>` → `name="foo"`). The yellow squiggle covers the bare token and the hover message names the corrected form, catching the case where the author dismissed the autocomplete hint or never opened the menu.
- 2dcf818: Use schema descriptions in the generated documentation and give schema attributes their own type.

    Each schema attribute now carries a `type` derived from its own declaration: `createComponentOfType`/`createPrimitiveOfType` (with the `string` primitive surfaced as `text`), `keyword` when the attribute enumerates valid values, and `reference` for reference-creating attributes — or `referenceOrText` when such an attribute also sets `allowStrings` (e.g. `<ref to>`, which accepts a URL string in addition to a component reference). Previously an attribute's type was inferred only from a same-named property, so attributes without one (e.g. `<answer>`'s `type`, `showCorrectness`, `colorCorrectness`) had no type.

    The reference documentation now renders the attribute, property, and attribute-value descriptions (and component summaries) that were already used for editor context-help and autocomplete.

    The unused `description` attribute of `<answer>` is excluded from the schema, so it no longer appears in autocomplete or RelaxNG validation.

- 63a0079: Schema cleanup and reference docs additions.
    - Hide non-functional or PreTeXt-compat-only components from the generated schema (and therefore from autocomplete and the auto-generated reference docs): `<markers>` (slider helper currently broken — tracked in #1164), `<topic>` (PreTeXt-compat alias), `<dataFrame>` and `<summaryStatistics>` (experimental, no source mechanism yet).
    - Refresh wording of two `<annotation>` attribute descriptions (`speech`, `sonify`) to match how Prefigure's screen-reader features actually surface to learners.
    - Add 22 new author-facing reference pages covering previously-undocumented components (annotation, annotations, cascade, cascadeMessage, cellBlock, clampFunction, codeEditor, column, displayDoenetML, extractMathOperator, feedbackDefinition, givenAnswer, latex, lcm, note, periodicSet, pluralize, solveEquations, tagc, tage, variantControl, wrapFunctionPeriodic), plus cross-link additions on existing `<option>`, `<select>`, `<feedback>`, `<award>`, `<tag>` pages. Every component now in the generated schema is documented (`check:docs-coverage` reports `0 unresolved` with an empty allow-list).

- f2a5698: Add reference documentation pages for the chemistry components `<electronConfiguration>`, `<ion>`, `<ionicCompound>`, and `<orbitalDiagram>`. Editor context-sensitive help now links to these new pages instead of treating them as undocumented (four `docsSlug` entries in the generated schema flipped from `null` to the new slugs).
- 942b3e3: Add reference documentation pages for `<cobwebPolyline>`, `<eigenDecomposition>`, `<equilibriumCurve>`, `<equilibriumLine>`, `<equilibriumPoint>`, and `<rightHandSide>`. Editor context-sensitive help now links to a reference page for these components instead of treating them as undocumented (six `docsSlug` entries in the generated schema flipped from `null` to the new slugs).
- 5ae7e7c: Add reference documentation for graphical and constraint components that were previously undocumented: `<attractToConstraint>`, `<constrainToInterior>`, `<pegboard>`, `<regionHalfPlane>`, and `<stickyGroup>`. Each component has been removed from `undocumented-components-allowlist.txt` and the existing unlinked entries in the `Alphabetical Component Index` and `Index by Component Type` tables have been linkified, with new rows added for `<attractToConstraint>`, `<constrainToInterior>`, `<regionHalfPlane>`, and `<stickyGroup>`.

    The `<attractToConstraint>` page leads with a callout positioning it for constraints that have no dedicated "attract" form (especially `<constrainToInterior>`) or for combining several constraint types under one threshold via `<constraintUnion>` — the simpler `<attractTo>` and `<attractToGrid>` are recommended when wrapping a single `<constrainTo>` or `<constrainToGrid>`. Its examples wrap `<constrainToInterior>` and a mixed `<constraintUnion>` so they cannot be re-expressed with `<attractTo>` siblings.

    The `<pegboard>` page notes that the pegboard itself only renders dots — making other objects snap to those positions requires pairing it with an `<attractToGrid>` or `<constrainToGrid>` constraint using the same `dx`/`dy`/`xoffset`/`yoffset`.

    Correct misleading attribute descriptions on `<regionHalfPlane>`. The `horizontal` attribute description previously said the half-plane is bounded by a horizontal line, and `boundaryValue` referenced `y = boundaryValue`, but the implementation constrains the x-coordinate when `horizontal` is true (the bounding line is vertical and the half-plane extends horizontally). The descriptions have been rewritten to match the actual behavior.

- 0a0858f: Docs: group attributes and properties on component reference pages into collapsible sections — a curated "Highlighted" group (open by default), functional groups (e.g. number display, labels), an "Other" group, and a "Common to all components" group that surfaces the previously hidden `BaseComponent` attributes. Adds a filter box, an Expand/Collapse-all toggle, and links from each listed attribute/property to its worked example (including examples on other pages of a multi-page reference).

    Drives the grouping with optional, docs-only `groupName`/`highlighted` metadata on attribute definitions and public state variables, threaded into the generated schema.

- 98e3733: Add reference documentation pages for `<asList>`, `<convertSetToList>`, `<pointList>`, `<tupleList>`, and `<vectorList>`. Editor context-sensitive help links to these new pages instead of treating them as undocumented.

    Documentation pass on the rest of `pages/reference/`: every `<*Input>` now has a programmatic label (a `<label>` child, a sibling `<label for="$name">`, or a `<shortDescription>` for inputs that have no natural visible prompt); every `<graph>`, `<image>`, and `<video>` now has a `<shortDescription>` first child; sugared answers (no explicit `<*Input>` child, no `<award><when>`) get their own `<label>`. The accessibility rules behind these changes are written up in `.github/skills/doenetml-docs-authoring/SKILL.md`.

    The List-component docs (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`, `<intervalList>`) gained an explicit note that items are separated by **spaces**, not commas. The `asList` attribute's description was corrected from "each on its own line (false)" to "with no separator (false)" across the 21 List/composite source files that share it.

- 0da78df: Add reference documentation for sectional and block-level components that were previously undocumented: `<activity>`, `<blockQuote>`, `<br>`, `<conclusion>`, `<definition>`, `<exercises>`, `<hr>`, `<introduction>`, `<objectives>`, `<paragraphs>`, `<part>`, `<problems>`, `<span>`, `<statement>`, `<subsection>`, `<subsubsection>`, `<task>`, and `<theorem>`. Each component has been removed from `undocumented-components-allowlist.txt`.

    The new `<problems>`, `<exercises>`, `<introduction>`, and `<conclusion>` pages highlight the `asList=true` child-filtering rule (only the title child, sectional children, `<introduction>`, and `<conclusion>` render; bare strings and `<p>`s are silently dropped), with an instructive before/after example. The `<introduction>` and `<conclusion>` pages lead with the `asList`-parent use case where these components are most needed.

    The new `<subsection>` and `<subsubsection>` pages note that they are equivalent to a `<section>` nested to the same depth (heading level follows nesting), and `<section>` gains a parallel "equivalent nesting" example so the choice between the two forms is visible at a glance.

    All sugared `<answer>`s in the new pages carry a `<label>` (per the `doenetml-docs-authoring` skill's accessibility rule); references to named block components were unwrapped from any enclosing `<p>` to satisfy schema constraints.

    Correct misleading `componentDocs.summary` strings that overstated auto-numbering. Sections (`<section>`, `<subsection>`, `<subsubsection>`, `<paragraphs>`, `<part>`, `<task>`, `<definition>`, `<theorem>`) only render an auto-generated number when no explicit `<title>` is provided (`includeAutoNumber` defaults to `false` and `includeAutoNumberIfNoTitle` defaults to `true`), so summaries no longer assert that they are unconditionally numbered. The `<section>`, `<example>`, `<problem>`, and `<exercise>` reference pages have been reworded similarly. `<statement>`, `<introduction>`, and `<conclusion>` summaries now describe what they group rather than implying sectional auto-numbering.

    Also re-label and link the entries for these components in the `Index by Component Type` and `Alphabetical Component Index` pages, including newly-added rows for `<blockQuote>`, `<br>`, `<hr>`, `<span>`, `<part>`, `<task>`, and `<subsubsection>`. The `<section>` entry in those tables no longer asserts that the rendered block is auto-numbered, and the previously placeholder descriptions of the form "container element included for PreTeXt compatibility" are replaced with a brief author-facing description per component.

- 8fa2e2c: Fix crash when `<description>` is a direct child of `<document>` (including standalone `<description>` at the top level).

    `<document>` declared a `description` child group and a `description` state variable that read `text` from any `<description>` child. `<description>` extends `BlockComponent` and never defined a `text` state variable, so dependency setup threw `Unknown state variable text of <idx>`. The bug was pre-existing — `<description>` previously extended `<div>`, which also lacks `text` — but only surfaced when a `<description>` sat directly under the document.

    The `document.description` state variable was a legacy hook with no consumers in the worker, the renderer, or the surrounding packages. The `description` child group and `description` state variable have been removed from `<document>`; a `<description>` anywhere in a document now resolves cleanly, and the schema no longer lists `<description>` as a direct child of `<document>`.

- e8bf61e: Fix the EditorViewer's context-sensitive help panel intermittently staying on the placeholder text after a programmatic source reset (e.g. when a parent component pushes a new `doenetML` prop and the user immediately interacts). The LSP server's `textDocument/didChange` notification is fire-and-forget, so the editor can send a help RPC before the server has finished populating its `documentInfo` map — the server returns `{kind: "none"}` and the panel never updated. The help handler now retries once after 400 ms when a `none` response lands within 3 s of a source reset; cursor changes, additional source resets, and unmount all invalidate the pending retry.
- cf2b262: Redesign the editor's footer and the diagnostics/responses/help panel.
    - The diagnostics tabstrip and the `Format`/version bar collapse into a single footer row: version on the left, then a `</> Context` help tab, the four diagnostics tabs (errors / warnings / info / accessibility), a submitted-responses tab, and a three-dot menu on the right with `Format as DoenetML` / `Format as XML`.
    - Tabs are now click-to-toggle — click a tab to open the panel on it, click the active tab to close. The close-X is gone.
    - New `showHelp` prop on `DoenetEditor` (default `true`) controls the help tab independently of `showDiagnostics` / `showResponses`.
    - `initialOpenTab` now defaults to opening on the help tab (or the first enabled tab). Pass `initialOpenTab={null}` to mount with the panel closed.
    - The panel opens to ~¼ of the editor height; the virtual keyboard's open-keyboard tab moves to the lower right so it no longer overlaps the footer.

- e8bf61e: Fix the EditorViewer Format button silently doing nothing after an undo or whitespace-only edit. The editor was tracking the user's text in a ref but not in the React `value` state passed to CodeMirror, so once the state drifted from the buffer (e.g., after Ctrl+Z reverted a previous format), formatting again to the same output was an `Object.is` no-op and CodeMirror was never told to update. The format handler now flushes a sync state-to-buffer pass before applying the formatted output, guaranteeing the controlled `value` prop dispatches a real change without re-rendering on every keystroke.
- d2a749f: Exclude the ignored `label` and `cols` attributes of `<ol>`/`<ul>` from the schema.

    These two list attributes are accepted by the parser but not acted on — the renderer ignores `cols` entirely and does not yet render `label`. They now set `excludeFromSchema: true`, so they disappear from editor autocomplete, RelaxNG validation, and the docs reference tables while remaining registered. Existing content that sets `label` or `cols` on an `<ol>`/`<ul>` continues to parse silently instead of erroring.

- 73c1af3: Exclude the PreTeXt-compatibility `<h>` and `<idx>` components from the schema.

    The `<idx>` (back-of-the-book index entry) and `<h>` (index heading) elements were added for PreTeXt compatibility but have no DoenetML index infrastructure behind them and no tests. They now set `excludeFromSchema = true`, so they disappear from editor autocomplete and RelaxNG validation while remaining registered — content copied from PreTeXt that contains these tags continues to parse silently instead of erroring. Their `componentDocs.summary` strings have been corrected to describe what they actually are and flag the PreTeXt-compat status.

- f2d8a73: Stop offering plumbing state variables as author-facing properties.

    Editor autocomplete and context-help no longer suggest the renamed-aside or pre-processed state variables that components keep around as runtime scaffolding — `disabledOriginal`, `valuePreRound`, `valuePreOperator`, `valuePrePluralize`, `originalValue`, and `colorCorrectnessPreliminary`. The derived author-facing names (`disabled`, `value`, `colorCorrectness` attribute, …) stay available; only the internal twin is hidden from the schema.

- 5c6191a: Fix auto-completion of closing tags when nesting an element with the same
  tag name as its parent. Previously, typing `<p>` inside an existing
  `<p></p>` would not insert the inner `</p>` (the parser's stack-matching
  "stole" the only `</p>` for the inner element), and typing `</` afterward
  would not suggest the closing tag. The completion logic now walks up the
  contiguous chain of same-name ancestor elements and, if any of them is
  missing a close tag, treats the inner element as still needing one. (#1117)
- a104621: Fix per-component `fillOpacity` (and `lineWidth`/`lineStyle` on `<parabola>`) having no effect.

    A per-component `fillOpacity` on a filled `<circle>` was ignored — the fill stayed at the styleNumber's default opacity regardless of the attribute, so two circles with very different `fillOpacity` values rendered identically. `<circle>` and `<parabola>` borrow their state-variable definitions straight from `GraphicalComponent` (to skip `<curve>`'s parametric-curve variables), but the borrow ran with the wrong `this`, so their style-override categories (`["line", "fill"]` for circle, `["line"]` for parabola) resolved to an empty set and the overrides never reached `selectedStyle`. The borrow now preserves the leaf component as `this`, so `fillOpacity` on a circle and `lineWidth`/`lineStyle` on a parabola take effect.

- e8bf61e: The "Format DoenetML"/"Format XML" buttons (and the LSP format-on-save) now lay out documents like a standard HTML/XML formatter: block-level elements always sit on their own line, inline elements flow with the surrounding text, and unrelated sibling elements never share a line. Each element's content mode (block, inline, pre) is derived from the component's `InlineComponent` / `BlockComponent` inheritance, emitted into the schema as `layoutCategory`. Blank lines between any two block-adjacent siblings (block↔block, text↔block, block↔text) are preserved and capped uniformly at one. `<pre>` content stays verbatim. Inside `<setup>` and `<moduleAttributes>` — definitional containers with no prose flow — every direct element child gets its own line regardless of inline/block classification, while each child's own internals format normally. Re-running the formatter on its own output is a no-op (idempotence enforced by tests). Closes #1116.
- 68bfe0c: Fix iframe-wrapped `<DoenetEditor>` so prop changes no longer reload the iframe and reset editor state. Toggling `readOnly`, `showDiagnostics`, `showResponses`, `width`, and similar serializable props now propagates to the inner editor live via Comlink instead of being baked into a new `srcDoc`. Function-typed props (callbacks) also propagate live: when the parent passes a new closure identity, the iframe is re-pointed at the fresh function. `doenetML` is treated as initial-only after mount — changes are silently ignored so in-progress edits aren't overwritten; consumers wanting to seed a new document should remount via a parent `key=`. In `@doenet/standalone`, `renderDoenetViewerToContainer` and `renderDoenetEditorToContainer` now cache the React root per container so repeat calls re-render in place instead of mounting a competing root.
- fb3ebdf: Fix `<latex>` crashing when one of its children lacks a `latex` state variable. Constructs like `<latex><text>foo</text></latex>`, `<latex>$mathInput.latex</latex>` (where `<mathInput>` does not expose a `.latex` prop), or any reference whose resolved component lacks `latex` previously raised "Unknown state variable latex of `<idx>`" from the worker, which leaked the internal state-variable name to the rendered viewer. The `<latex>` value-dependency now marks `text`/`latex` as optional on its children, matching `<m>`/`<me>`/`<md>`, so children without `latex` fall back to their `text` value.
- 94b7714: Editor: extend `childContextHelp` alias resolution beyond documentation so the LSP validates the alias target's children, attribute set, and per-attribute enumerated values — not just its help text.

    Before, `<row>` and `<column>` inside `<matrix>` were validated against the tabular `<row>` / `<column>` schemas even though the runtime sugars them into `<matrixRow>` / `<matrixColumn>` (a `MathList`). Authoring the docs examples produced spurious diagnostics (`Element <math> is not allowed inside of <row>.`, `<row> doesn't have an attribute called unordered/maxNumber/…`), element and attribute-name completion offered the wrong sets, and the attribute-value dropdown read its enumeration from the canonical entry.

    Now child-element validation, attribute-name validation, attribute-value enumeration, and the corresponding completion branches all consult the alias-aware schema entry when a parent declares a `childContextHelp` redirect, sharing the same `resolveEffectiveSchemaElement` lookup as the documentation popup.

- ee9cb06: `<mathInput>`: customize which identifiers are auto-formatted as built-in function names in the editor.
    - `additionalFunctionNames` — extra names to auto-format (e.g., `"erf"`).
    - `removedFunctionNames` — built-in names to stop auto-formatting (e.g., `"min"` so `kg/min` can be typed as a unit).
    - `resetFunctionNames` — when set, replaces the entire list (defaults plus the other two attributes are ignored). Pass an empty value to disable auto-formatting entirely.

    Defaults are unchanged. All three attributes accept whitespace-separated text lists. Without `resetFunctionNames`, entries appearing in `removedFunctionNames` are dropped from the effective list even if `additionalFunctionNames` re-adds them. Author-supplied names that MathQuill would reject are filtered out instead of crashing the editor; a `warning` diagnostic positioned on the offending attribute lists what was ignored and explains the naming rule.

    The editor's context-help panel surfaces the resolved effective list when the cursor is on any of the three attributes, alongside the deltas (or the reset list) authored on that input. Attributes whose schema default is an empty array no longer render an empty `Default:` row.

- 09152a0: Editor: surface the declared child's component type and default value when describing author-declared attributes on a `<module copy="$x" />` (or `extend=`) site. The attribute-name autocomplete dropdown and the context-help panel now show e.g. "Author-declared module attribute (`<point>`)" instead of the generic placeholder, so authors can see at a glance whether the declared attribute on the target module is a point, number, text, … rather than having to chase down the definition. The help panel's "Default:" row also picks up the declaring element's inner content (e.g. `(3,4)` from `<point name="P">(3,4)</point>`), so authors can see what value the instance would take if they omitted the attribute.
- 2980677: Editor: stop warning on author-declared attributes of `<module copy="$x" />` (or `extend=`) when `$x` resolves to a `<module>` whose `<moduleAttributes>` declares them; surface those declared names in the attribute-name autocomplete dropdown alongside `<module>`'s canonical attributes; and show the same description in the context-help panel when the cursor sits on one.

    For each `<module copy=…>` / `<module extend=…>` site, the editor resolves the reference through the same Rust resolver the runtime uses, so bare names (`$m`), multi-segment paths (`$s.m`), and deeper chains all work. Scope rules match the runtime exactly: an inner `<module copy="$m">` inside `<section name="s1">` resolves to that section's `m`, not to another section's same-named module, and ambiguous references (e.g. `$s2.m` when two sibling sections share the name `s2`) produce no augmentation — the unknown-attribute warning correctly fires.

    When the reference doesn't resolve, points at a non-`<module>`, or targets a `<module>` with no `<moduleAttributes>`, the canonical `<module>` schema decides as before and unknown-attribute warnings remain correct. Bracket-bearing path segments (`copy="$s[0].m"`) are conservatively skipped, and names reserved by the `<module>` class itself (`name`, `hide`, `copy`, `extend`, …) are filtered to match the runtime's silent rejection of such declarations.

    Resolution is precomputed once per source revision and batched across all sites, so back-to-back validation + completion + help calls between edits cost at most one resolver round-trip per `<module copy=…>` site total.

- 374a4c1: Allow per-component overrides for non-color style attributes on graphical components — e.g. `<point markerStyle="square" markerSize="10">`, `<line lineWidth="1" lineStyle="dashed">`, `<polygon fillOpacity="0.5">`. Component-level overrides win over inherited `<styleDefinition>` values; siblings without the attribute still inherit normally.

    Each component opts into the categories its renderer uses via `static styleOverrideCategories`:
    - **marker** (`markerStyle`, `markerSize`, `markerFilled`) — `<point>`; `<endpoint>` and `<equilibriumPoint>` (both minus `markerFilled` — their `open` / `stable` already control fill).
    - **line** (`lineStyle`, `lineWidth`) — `<line>`, `<lineSegment>`, `<ray>`, `<vector>`, `<polyline>`, `<parabola>`, `<bestFitLine>`, `<cobwebPolyline>`; `<equilibriumLine>` (minus `lineStyle` — `stable` determines solid vs. dashed).
    - **line + fill** (line group + `fillOpacity`) — `<polygon>`, `<triangle>`, `<rectangle>`, `<regularPolygon>`, `<curve>`, `<circle>`; `<equilibriumCurve>` (minus `lineStyle`, same reason).

    Cross-category use is a schema error: `<point lineWidth="3">` and `<line markerStyle="square">` are now rejected.

    **New attribute `markerFilled`** (boolean, default `true`) toggles filled vs. open marker rendering on `<point>`; no-op for `markerStyle="cross"` / `"plus"`.

    **Exclusions.** Color attributes (`*Color`, `*ColorDarkMode`, `*ColorWord`) and the contrast-feeding opacities (`lineOpacity`, `markerOpacity`) stay `<styleDefinition>`-only so the per-styleNumber WCAG contrast diagnostics remain authoritative. `fillOpacity` is contrast-irrelevant and overridable. `*Word` descriptors (`markerStyleWord`, `lineStyleWord`, `lineWidthWord`) are derived from the underlying value rather than independently overridable — overriding `lineWidth=2` re-derives `lineWidthWord=""` even when a `<styleDefinition>` shipped a custom `"hairline"`, since a stale descriptor next to a different value would mislead.

    **Schema.** `markerStyle` and `lineStyle` are now keyword/enum attributes with autocomplete (case-insensitive): `markerStyle` ∈ {circle, square, triangle, triangleUp/Down/Left/Right, diamond, cross, plus}; `lineStyle` ∈ {solid, dashed, dotted}. Both the override path and the `<styleDefinition>` path forward the same enum metadata.

- 6ae802f: Add PreFigure rendering support for `<regionBetweenCurves>`. The region is emitted as a PreFigure `<area-between-curves>` element with `<definition>` elements registering each child function in the PreFigure namespace; previously the component rendered blank under the PreFigure renderer.

    Only formula-typed child functions and unflipped axes are supported in this initial pass. `flipFunctions="true"` and non-formula function children (interpolated, bezier, piecewise) emit a warning and are skipped.

    Closes #1203.

- f8015c0: Retry transient dynamic-import failures when loading viewer renderers, and fall back to an inline error placeholder if the import still fails after retries.

    The viewer loads renderer modules via a per-renderer dynamic `import()` in `DocViewer` and `useDoenetRenderer`. Under Cypress component-test runs, Vite's dev server occasionally rejects one of these in-flight chunk fetches with `Failed to fetch dynamically imported module` — most often `section.tsx` or `math.tsx`, the renderers most specs load on demand. Because the existing call sites attached no handler to the per-renderer promise (the loader awaited them serially, so a later promise could reject before any handler was attached), the rejection bubbled to `window` and Cypress failed the spec under its default `uncaught:exception` policy. In production the same rejection on a real network blip would silently leave an empty space where the renderer should be.

    The fix passes loader factories into `renderersLoadComponent` instead of pre-started promises, retries each load up to three times with exponential backoff on the transient error phrasings the browsers emit (`Failed to fetch dynamically imported module`, `Importing a module script failed`, `error loading dynamically imported module`), and — if a renderer ultimately fails to load — substitutes a small `RendererLoadFailed` placeholder so the surrounding document still mounts and no unhandled rejection escapes. See issue #1190.

- 970b92b: Surface state-variable defaults to attributes in the schema, and render math-expression defaults through MathJax.
    - Attributes whose resting value lives on a state variable rather than the attribute declaration (e.g. `padZeros`, `displayDigits`, `displayDecimals`, `displaySmallAsZero`, `avoidScientificNotation`) now carry their effective `defaultValue` in the schema, so the reference documentation and the editor's context-sensitive help panel show it. `BaseComponent.returnStateVariableInfo` surfaces each state def's `hasEssential` + `defaultValue` pair, and `get-schema.ts` falls back to that when an attribute does not declare its own default.
    - Math-expression defaults (e.g. the `<math>` `assumptions` attribute, which defaults to `me.fromAst("＿")`) are encoded as a `{ type: "math", latex }` sentinel instead of the opaque `{ objectType: "math-expression", tree }` JSON dump. The docs reference pages and the editor's context-help panel both render the sentinel through MathJax, so the LaTeX appears typeset rather than as a serialized object.

- 475effb: Editor: surface autocomplete and context-sensitive help for `$s.t` shorthand on the select family when the count attribute is absent or literal `"1"`.

    Before this change the autocomplete dropdown and the help panel both treated `<select>` (and its siblings `selectFromSequence`, `selectRandomNumbers`, `selectPrimeNumbers`, `samplePrimeNumbers`, `sampleRandomNumbers`) as `takesIndex` composites whose descendants are only addressable via `$s[1].t`. The runtime already resolves `$s.t` like `$s[1].t` when the composite produces a single replacement (Select.js wraps each chosen option's serialized contents in a `<group>`, and group children propagate names to the parent's name_map), so authors with `numToSelect="1"` (the default) were correctly typing `$s.t` and getting no editor help despite the runtime accepting it.

    The rule is a strict textual DAST check: the shorthand applies iff the count attribute is absent OR its source text, trimmed, equals exactly `"1"`. `numToSelect="$n"` (dynamic, even when `$n` evaluates to 1), `"01"`, `"1.0"`, `"One"`, and `"2"` deliberately do NOT qualify — authors who need shorthand with dynamic count write `$s[1].t` explicitly. Attribute names are matched case-insensitively to mirror the worker (so `<select NumToSelect="2">` is correctly rejected, not silently treated as "attribute absent" — the worker accepts mixed-case attributes via its lowercase-mapping pass). Element names are not case-insensitive at the worker (`<SELECT>` is rejected as an invalid component type), but the predicate lowercases them too as harmless LSP defensiveness. Both the autocomplete and the context-help layers read from the same resolver-adapter output for a given DAST node, so they cannot diverge on whether to surface the shorthand on a given source.

    Behaviour:
    - `$s.t` (with `numToSelect` absent or `"1"`, possibly whitespace-padded) now offers descendant completions and renders the same `refName` help payload as `$s[1].t`.
    - `$s.numToSelect` (and other composite-own properties) still completes and shows property help — the shorthand commits to descendant resolution only. `$s[1].numToSelect` continues to surface nothing, since with an authored bracket the cursor is on the replacement (which has no `numToSelect` property), matching how the worker resolver behaves.
    - `$s.t` with `numToSelect="2"` / `"$n"` / non-canonical literals continues to surface no descendants and no help, matching today's runtime: the author must write `$s[1].t`.

    Each select-family member reads its real count attribute (`numToSelect` for the four `select*` tags, `numSamples` for the two `sample*` tags) — the shared `SELECT_FAMILY_COUNT_ATTRIBUTE` table is the single source so the predicate stays consistent across layers.

    Closes #1181.

- 2865d08: Make accessibility diagnostics less intrusive in the editor. The squiggle now covers only the opening tag (`<graph`, `<image`, …) instead of the entire multi-line element, so the hover popup no longer follows the cursor across an element's body. The squiggle and tooltip are restyled to a dotted purple to read as advisory rather than as a hard error, and a new "Show accessibility diagnostics in editor" toggle on the accessibility report tab lets authors silence the editor squiggles while still seeing the issues in the report and status button.
- 28244d2: The editor's context-help panel for style attributes — per-component overrides like `<point markerStyle="…">` and attributes inside a `<styleDefinition>` — now surfaces an **Active default** row in addition to the schema's static **Default**. The value is what `selectedStyle` resolves to at the cursor's scope: the in-scope `<styleDefinition>` blocks run through the same merge and per-block derivation passes the worker applies at runtime, including the built-in numbered presets as the seed. Annotated with the styleNumber the value came from.

    Inside a `<styleDefinition>`, the active default excludes the queried attribute from the current block so authors see what their _peers_ (other styleDefinition siblings) and the built-in preset would contribute for that styleNumber. This makes it obvious whether you're starting a new styleNumber from the preset or layering onto an existing definition.

    Resolution is fully static — no worker round-trip, no extra cache invalidation. Dynamic `styleNumber` (e.g. `styleNumber="$n"`) falls back to the styleNumber=1 preset since the LSP doesn't evaluate macros — same trade-off the issue calls out.

- 7b7a521: Editor: the context-help panel now surfaces the full **Resolved style** breakdown for the active styleNumber, building on the per-attribute "Active default" row added in #1200.

    Triggers:
    - Cursor on the `styleNumber` attribute of a graphical component — the breakdown is filtered to the style key prefixes the component declares (marker* for `<point>`, line* for `<line>` / `<vector>` / `<ray>` / `<lineSegment>` / `<polyline>` / `<parabola>`, line* + fill* for `<polygon>` / `<curve>`). Color attributes for each detected prefix come along even though they're `<styleDefinition>`-only (no per-component override), since the issue asks for "style attributes that are relevant for the component" rather than just the override surface.
    - Cursor on any attribute inside a `<styleDefinition>` — the breakdown lists every populated style key for the active styleNumber, since the author is editing the styleDefinition itself.
    - Cursor on a `<styleDefinition>` tag name itself (opening or closing) — the breakdown is shown alongside the element description, so landing on the tag is as useful as landing on any of its attributes.

    The breakdown reflects ancestor `<styleDefinition>` blocks and runtime per-block derivation (`addMissingChildStyleColorFields` / `deriveMissingStyleWords`), so what the panel shows is what the runtime will render. Color values are paired with their derived word and painted in the resolved color, matching the "Active default" row.

    Resolution remains fully static — no worker round-trip. Dynamic `styleNumber` (e.g. `styleNumber="$n"`) falls back to styleNumber=1, same trade-off the existing active-default surface accepts.

    Closes #1204.

- 19905b6: Propagate `styleNumber` from a composite (e.g. `<group>`) to the components it creates, and make the nearest setting win.

    Setting `styleNumber` on a `<group>` previously had no effect on the members inside it — they rendered with the default style — because `styleNumber` only inherited from the rendered parent, and a group's members are reparented out of the group into its container. Members now also fall back to the `styleNumber` of the composite that created them.

    Relatedly, when an attribute can inherit from both a parent and a source composite, the **source composite (the innermost authored wrapper) now wins over the parent**. This makes a `<group styleNumber="4">` behave like the nearest container: in `<graph styleNumber="5"><group styleNumber="4">…</group></graph>` the grouped points are style 4, and a loose point alongside them is style 5 — the same result you get from a `<graph styleNumber="4">` nested in a `<section styleNumber="5">`, so authors don't have to know which components are composites. Extending such a graph (`<graph extend="$g" styleNumber="2" />`) re-resolves each member in its new context: a loose point picks up the new `2`, while grouped points keep the group's `4`.

    An explicit `styleNumber` on a member still wins over everything. The new precedence also applies to the other attributes that already used both fall-backs (`<math>`/`<mathList>` `functionSymbols`, `splitSymbols`, `referencesAreFunctionSymbols`), where a wrapping list composite now likewise takes precedence over a more distant containing element.

- f16dd18: `<subsetOfRealsInput>` improvements:
    - Propagate the input's `variable` through `extend`. Previously, `<subsetOfReals extend="$input" displayMode="inequalities" />` ignored the input's variable and rendered with the `<subsetOfReals>` default `x`. The `subsetValue` shadowing instructions now include the `variable` attribute, matching the pattern `<mathInput>` uses for its number-display attributes.
    - Hide attributes that the renderer currently ignores from the generated schema (`xMin`, `xMax`, `width`, `height`, `dx`, `xlabel`) via `excludeFromSchema: true` so they no longer appear in autocomplete or auto-generated docs. The attributes remain on the class — this is a documentation/schema cleanup, not a behavior change for documents that already set them.
    - Add the long-missing reference page at `packages/docs-nextra/pages/reference/subsetOfRealsInput.mdx`, with a regression test exercising the variable-shadowing fix and an updated alphabetical-index entry.

- 6aa7fdf: Upgrade `math-expressions` to `2.0.0-alpha92`.

    This fixes a bug where `simplify` did not fully simplify an nth root: given positivity assumptions, `nthroot(a^7*b^6*c^28, 5)` failed to pull the `a` and `b` factors out of the fifth root (only `c^5` was extracted). It now simplifies to `a*b*c^5 * nthroot(a^2*b*c^3, 5)`.

- 8cde20e: Upgrade `math-expressions` to `2.0.0-alpha93`.

    This adds support for the plus-minus operator: `\pm` in the LaTeX parser and the `±` symbol in the text parser. For example, `<math format="latex">\pm \sqrt{x}</math>` now parses instead of rendering blank.

- 535c7dd: Surface variant-time validation messages as `info` diagnostics instead of writing them to the browser console. When a document can't compute unique variants (e.g. a `<select>` with `selectWeight` or `selectForVariants`, a `<selectFromSequence>` with non-integer `numToSelect`, or a `requestedVariantIndex` that isn't a finite integer), the explanation now appears in the editor's diagnostics panel and flows through `diagnosticsSummaryCallback` / `setDiagnosticsCallback` like any other info record, rather than being dropped into `console.log` where authors couldn't see it. The `<select>` component's messages also no longer claim to be from `selectFromSequence`.
- 8d5e174: Stop loading the YouTube IFrame API at viewer/editor startup. The `https://www.youtube.com/iframe_api` script is now injected lazily — only when a `<video>` component with a `youtube` attribute actually renders. Documents that contain no YouTube videos make no network request to youtube.com.

## 0.7.17

### Patch Changes

- 25c28ed: Every enumerated attribute value now ships with a description that flows into editor autocomplete and the context-help panel. The `ValidValueEntry` type requires `description`, and bare-string `validValues` entries are no longer accepted. Pure boolean primitives no longer render an "Allowed values" row in the help panel (autocomplete for `true`/`false` is unchanged).
- 87318b9: Support per-value descriptions on enumerated attribute values. Each entry of an attribute's `validValues` can now be declared as `{value, description}` instead of a bare string; the description flows through schema generation into editor autocomplete (as the completion item's documentation tooltip) and into the context-sensitive help panel (as a definition list under "Allowed values"). Both shapes remain accepted so components can migrate gradually. Schema and help surfaces preserve the casing the author wrote — `toLowerCase` continues to govern only runtime case-insensitive matching, not how values are displayed. Migrated `<video>` (`size`, `displayMode`, `horizontalAlign`), `<slider>` (`type`), `<answer>` (`simplifyOnCompare`), and `<award>` (`simplifyOnCompare`) as worked examples.
- c62a1b7: Open attribute-value autocomplete immediately after typing `=`. The completion menu now appears with the canonical quoted form in the dropdown (e.g. `"full"`) while still matching on the bare value — so typing `<math simplify=` and picking `"full"` produces `<math simplify="full"`. Typing a partial value right after `=` without a quote (e.g. `<math simplify=ful`) filters the menu and replaces the typed prefix with the fully quoted value on selection. When the author types `"` first, dropdown items display without surrounding quotes since they are already in the source. For free-text attributes that have no enumerated values (e.g. `name`), typing a bare prefix after `=` (e.g. `<aa name=foo`) now offers a single `"foo"` hint that wraps the typed value in quotes on acceptance — an expert who types `"` first sees no menu.
- 3ae54ac: Show schema descriptions in autocomplete. Component-type, attribute, and property completions now display the same component summaries and attribute/property descriptions used by the context-sensitive help panel. Bare `$name` ref completions show `(<type>, line N)` as detail (matching CodeMirror's gutter) and the referent's component summary as documentation, making it easy to disambiguate names that shadow each other. Alias-aware: a `<row>` inside `<matrix>` pulls its docs from the `matrixRow` aliased entry, mirroring the help panel.

    Schema description text now renders inline markdown in both surfaces. Authors writing `componentDocs.summary` or attribute/property descriptions can use `` `code` `` (e.g. `` `<answer>` ``), `*em*`, and `**strong**`; these render as `<code>`/`<em>`/`<strong>` in the autocomplete info popup and the help panel. Anything else is emitted as literal text. Component summaries that previously contained bare `<tag>` references have been updated to use backtick-quoted form for proper rendering.

- ac1ab81: Extend the editor's context-sensitive help panel to cover ref names. When the cursor is on a bare `$name` or on the segment of a member ref that resolves to a named child element (e.g. `$sec.bi` where `<section name="sec"><booleanInput name="bi"/></section>`), the panel now shows a sentence-form line — `$sec.bi references <booleanInput> on line 1.` — followed by the target component's summary and a link to its reference page. Descendants take precedence over same-named properties, matching runtime ref-resolution rules. AST-only resolution: repeat-introduced names (`valueName`/`indexName`) and multi-part chains beyond two segments still need the Rust resolver and remain tracked in #1086.
- d32a6da: Add a context-sensitive help tab to the editor's diagnostics panel. When the cursor is on a component, attribute, or `$ref.property`, the panel shows the relevant description and a link to the corresponding `/reference/<slug>` docs page. Components can override the slug via `componentDocs.docsSlug` (or set it to `null` to suppress the link), and parents can redirect sugar-rewritten children via `componentDocs.childAliases` so e.g. `<row>` inside `<matrix>` shows `<matrixRow>`'s help. Adds a new `docsURL` prop on `DoenetEditor` (default `https://docs.doenet.org`) so embedding apps can point at staging or local docs builds.
- cddfe34: `diagnosticsSummaryCallback` on `DoenetEditor` and `setDiagnosticsCallback` on `DoenetViewer` now receive a second argument, `doenetML`, containing the source string the viewer was rendering when those diagnostics were produced. Consumers can use this to correlate diagnostics with the document version that triggered them rather than the (potentially newer) editor buffer. Existing single-argument consumers remain valid — passing a callback with fewer parameters than the declared signature is still allowed by TypeScript.
- 44ec6cc: Fix `diagnosticsSummaryCallback` in `DoenetEditor` to fire once per diagnostics update, including when the counts are unchanged. Previously the effect was keyed off a memoized counts object, so a viewer re-run that produced the same counts would silently skip the callback. Inline callbacks are now tracked through a ref so they don't refire the effect on every parent render, and `initialDiagnostics` defaults to a stable reference so unrelated parent re-renders don't refire downstream memos and effects.
- 9650a0f: Replace `isAccessibleCallback` with `diagnosticsSummaryCallback` in `DoenetEditor`. The new callback receives an object with counts for `warningsCount`, `errorsCount`, `infosCount`, `accessibilityLevel1Count`, and `accessibilityLevel2Count` instead of a single boolean. The callback is only invoked after diagnostics have been received from the viewer.
- d3c3e43: Add programmatic control of the `<DoenetEditor>` diagnostics/responses panel:
    - New `initialOpenTab` prop opens the panel on the given tab when the editor mounts. Valid IDs: `"errors" | "warnings" | "info" | "accessibility" | "responses"`.
    - `<DoenetEditor>` now accepts a `ref` exposing a `DoenetEditorHandle` with `openDiagnosticsTab(tabId)` and `closeDiagnosticsPanel()` for runtime control.
    - The iframe wrapper (`@doenet/doenetml-iframe`) supports the same prop and ref handle, with calls made before the iframe finishes loading queued and replayed on ready.

- 0f7357d: Exclude properties derived from `excludeFromSchema` attributes. When an attribute is marked `excludeFromSchema: true` and creates a companion state variable via `createStateVariable`, that state variable is now also excluded from the schema. This stops `collaborateGroups`, `modifyIndirectly`, and `permid` from leaking into autocomplete and context-help despite their backing attributes already being hidden. Tracked in #1089.
- feae758: Improve list-item first-child alignment for section/task/problem-style numbering when content starts with block renderers.

    This update standardizes list-item alignment signals across block components, updates section and sideBySide rendering to top-align numbering with block-first content, and adds Cypress coverage for the new behavior (including answer and choiceInput cases).

- f20f4d0: `DoenetEditorHandle` (the imperative ref handle on `<DoenetEditor>`) now exposes `updateRenderedView()`, the programmatic equivalent of clicking the editor's "Update" button. Consumers can call it before reading diagnostics to flush any pending edits from the editor buffer to the viewer, ensuring the next `diagnosticsSummaryCallback` reflects the current source rather than stale state. The method is a no-op when there is nothing to update (matching the visually-disabled button), and warns when invoked with `showViewer={false}`. The new method is plumbed through `@doenet/standalone`'s `renderDoenetEditorToContainer` handle and across the `@doenet/doenetml-iframe` ComLink boundary, including the same queue-and-replay treatment used for the existing `openDiagnosticsTab` / `closeDiagnosticsPanel` methods.
- 79c7d37: Stabilize `<DoenetEditor>` callback identity. The `doenetmlChangeCallback`, `immediateDoenetmlChangeCallback`, and `documentStructureCallback` props are now routed through ref mirrors, so the editor's internal `useCallback` hooks (and the imperative handle exposed via `ref`) no longer churn when consumers pass inline arrow functions. Also fixes a stale-closure bug where the unmount cleanup could fire the original `doenetmlChangeCallback` instead of the latest one.
- c2248b4: Fix `<video>` with a YouTube source so the player reloads correctly when the YouTube id changes (for example when `youtube` is bound to a `choiceInput` or any reactive value), and so the player initializes once the YouTube IFrame API finishes loading. Previously the new video silently failed to load and stale internal timers could throw against the destroyed player.

## 0.7.16

### Patch Changes

- bbd2c4f: Fix `sort` and `shuffle` sugar handling when type information is missing or invalid, and improve diagnostics for mixed string/component children.
    - Fall back to `math` (with warning diagnostics) when `type` is invalid.
    - When `type` is omitted, do not apply sugar; instead, if a string child exists, emit warnings telling authors to specify a `type` attribute.
    - Ignore string children in mixed-content cases with explicit warning diagnostics.
    - Add test coverage for the fallback and diagnostics behavior.

- 84e3472: Introduce a new `avoidScientificNotation` number-display attribute and ensure
  number-display settings are applied consistently across worker and viewer
  rendering.
    - Add `avoidScientificNotation` support to core number/math formatting behavior in the worker.
    - Apply number-display parameters consistently through related formatted outputs (including line/function/point/vector/angle/piecewise/ODE displays).
    - Wire number-display formatting through graph controls worker payloads and viewer parsing/model logic so display settings are respected end-to-end.
    - Update generated schema output so inherited number-display attributes are available consistently.
    - Add worker and viewer test coverage for the new/updated display behavior.

## 0.7.15

### Patch Changes

- 2c02091: Generalize point slider controls into an `addControls` feature with graph-level modes. Replace the boolean `addSliders` attribute with `addControls` text attribute supporting `all`, `slidersOnly`, `inputsOnly`, and `none`. Rename the per-point `addSliders` attribute to `addControls` while preserving point-level options (`both`, `xOnly`, `yOnly`, `none`).

    New capabilities in `all` mode: sliders are paired with editable inline axis inputs in their labels, allowing users to both drag and type to adjust coordinates.

    New `inputsOnly` mode: pure text input controls where users can enter single values or ordered pairs, validated as math expressions before committing.

    Authors can now choose the control interaction style that best fits their pedagogical goals: traditional sliders, text input boxes, or a hybrid combining both.

- 3efdb48: Fix a graph controls regression that affected consecutive regularPolygon center moves. Dependency change flags are now preserved during inverse-definition argument construction and then consumed afterward to prevent stale flags from affecting follow-up center moves and restore-state flows.
- 6589ddc: Add graph controls for circles, line segments, and vectors. When `addControls` is enabled on a `<graph>`, circles expose controls for center and radius, line segments expose controls for their two endpoints, and vectors expose controls for their tail and displacement (or head).
- 4bfe856: Add collapsible graph control cards to reduce long scrolling in control-heavy graphs. By default, the first two controls are expanded and remaining controls are collapsed, with consistent behavior across default and prefigure renderers. Each card now has an accessible disclosure button with keyboard support and ARIA semantics.
- be4ff47: Improve graph controls ordering across control types. Controls now follow descendant order by default (instead of rendering grouped by type), and graphical controls support a new `controlOrder` attribute to request an earlier or later position in the controls list. `controlOrder` uses 1-indexed slot semantics: the renderer fills slots 1, 2, 3, ... with the lowest matching control order in each slot, uses `controlOrder=0` controls to fill gaps between positive orders, then places remaining higher orders at the end. A value of `0` (default) has no fixed position; such controls are grouped for gap-filling and do not preserve authored order relative to controls with positive `controlOrder` values.
- 86b0356: Make graph point controls renderer-agnostic by moving controls UI/logic out of the Prefigure renderer into `GraphControls`.

    Controls now appear consistently regardless of graph renderer selection, while preserving `addControls` graph/point mode behavior (`all`, `slidersOnly`, `inputsOnly`, `none`; and `both`, `xOnly`, `yOnly`, `none`).

    This also removes duplicated controls code from `prefigure.tsx` and keeps Prefigure focused on prefigure runtime/render concerns.

- 8ab58a5: Add graph controls for polygons, triangles, regular polygons, and rectangles. When `addControls` is enabled on a `<graph>`, polygons and triangles can expose center controls, regular polygons can expose center and radius controls, and rectangles can expose center, width, and height controls based on their `addControls` mode and draggable settings.
- 0d7e316: Add center state-variable support for polylines, polygons and triangles in the worker layer.
    - Polyline now exposes a public renderer-facing center location computed from the average of vertex coordinates, with symbolic math support for derived polygon and triangle components.
    - Polyline now supports a semantic center-move action that polygon center movement delegates to through the shared base implementation.
    - Triangle now supports moveTriangleCenter by delegating to the shared polygon/polyline center movement behavior.
    - Add targeted worker tests covering polygon center computation, symbolic center behavior, center-driven translation, constrained center-driven translation, and triangle center movement.

- ae3d871: Fix PreFigure curve rendering for implicit-multiplication expressions. Functions like `(x-2)(x-5)` or `3x` now render correctly in the PreFigure renderer; previously these produced invalid formula strings that the PreFigure parser dropped silently.
- 665f4b1: Add `sliderPosition` support for PreFigure point sliders. Authors can now place sliders on the `left`, `right`, `top`, or `bottom` of the graph, with `left` as the default. Side placements responsively fall back to `top` or `bottom` on narrow layouts, and keyboard focus now lands on the graph itself before the sliders so PreFigure annotations remain accessible.
- f506092: Suppress implicit PreFigure accessibility annotations when authors do not provide an `<annotations>` block. We now emit an empty `<annotations>` container in generated PreFigure XML and only initialize `diagcess` when authored annotations are present, preventing unintended auto-generated annotation text from appearing.
- 9bfb8c3: Fix responsive styling of input boxes in graph controls. Input boxes now properly shrink to fit available space when the screen width decreases, both for `addControls="all"` and `addControls="inputsOnly"` modes, including scalar controls and point controls.

## 0.7.14

### Patch Changes

- 6efb167: Add a dynamic `annotations-skeleton` autocomplete snippet for prefigure graphs.

    When authoring inside a `<graph renderer="prefigure">`, autocomplete now offers `annotations-skeleton`, which inserts an `<annotations>` tree derived from authored graphical descendants. The generated author-facing annotation text now covers supported prefigure graphical component types (including authored `<function>`), uses explicit coordinate labels where appropriate for accessibility, and includes guidance when a referenced graphical component is unnamed.

    This change also aligns Ray coordinate aliases with generated annotation references by supporting `.endpoint.x/.y/.z` and `.through.x/.y/.z` access patterns in core state variables.

- a0f76aa: Fix PreFigure annotation refs that target functions in graphs. An annotation like `<annotation ref="$f" />` now resolves when `f` is a `<function>` rendered via an adapted `<curve>`, while preserving existing behavior and warnings for invalid or out-of-graph refs.
- 0c67635: Add initial PreFigure rendering support for `<curve>` elements.

    It adds conversion for function, parameterized, and bezier curves, and includes support for piecewise and interpolated function definitions (including piecewise children that are interpolated). It also adds diagnostics for unsupported curve definitions.

- fd1f9ec: Update the default PreFigure runtime pins used by the viewer.

    The published Doenet packages now default to `@doenet/prefigure@0.5.15` and
    `diagcess@1.4.1` for PreFigure rendering, aligning the built-in CDN defaults
    with the latest synchronized PreFigure runtime update.

- 552d4b3: Fix LSP schema validation and autocomplete for enum attributes that also support boolean aliases.

    Attributes like `simplify`, `simplifyOnCompare`, `addSliders`, and `sort` now accept presence form and explicit `"true"`/`"false"` without warnings, while autocomplete continues to prioritize the author-facing enum values.

- 7436aa7: Add Phase 1 PreFigure point sliders with graph- and point-level control.

    When using `<graph renderer="prefigure" addSliders>`, draggable points can now render coordinate sliders below the graph. Authors can control slider behavior per point with a new `<point addSliders="none|both|xOnly|yOnly">` attribute (default `both`). Slider labels follow point display rounding settings, including padded zero formatting, and constrained points snap to valid values on release.

- 90204e9: Fix PreFigure renderer so local WASM readiness cancels slow or failed service fallback.

    When the local WASM runtime is not yet warm, the renderer previously committed exclusively to the remote build service. Two flaws resulted: if the service failed the diagram was never rendered, and if WASM became ready during a slow service call the renderer still waited for the network round-trip.

    Both issues are resolved by racing the service request and the local warmup in parallel. When the WASM runtime becomes ready first, the in-flight service request is aborted and the diagram is compiled locally. When the service responds first its result is used immediately (existing behavior). If the service fails but warmup later succeeds, the diagram is still rendered locally instead of showing an error.

- f4ff6fd: Replace `sortResults` boolean attribute with `sort` text attribute for `selectFromSequence` and `selectPrimeNumbers` components. The new `sort` attribute accepts three values: "unsorted", "increasing", and "decreasing". Backward compatibility is maintained through deprecation shims that automatically convert `sort="true"` to `sort="increasing"` and `sort="false"` to `sort="unsorted"`.

## 0.7.13

### Patch Changes

- 75725e5: Improve DoenetML editor autocomplete for references.

    The editor now suggests in-scope names after `$`, offers descendant names and
    properties after `.` on references, and handles completion reopening more
    reliably while typing, deleting, and accepting completions.

- 66d0ddb: Add isAccessibleCallback feature to EditorViewer
- e604d76: expose schemaSubarrays-derived properties in generated Doenet schema to improve documentation
- 544c619: Add graph attributes to control axis tick visibility.

    Graphs now support `displayXAxisTicks` and `displayYAxisTicks`. Tick labels inherit from the corresponding tick visibility setting unless `displayXAxisTickLabels` or `displayYAxisTickLabels` is explicitly specified.

- b380ebc: Improve reference autocomplete behavior by wiring Rust-backed resolver logic and fixing completion visibility/index handling.

    This includes better scope filtering for names, indexed reference completions for takesIndex components, and repeat synthetic name support in autocomplete flows.

- 9ad3a40: Change `<selectPrimeNumbers>` and `<samplePrimeNumbers>` attributes from `minValue`/`maxValue` to `from`/`to`, and add deprecation shims for the old attributes.
- ec9b81f: connect external labels to inputs and answers with `for` attributes

## 0.7.12

### Patch Changes

- 3834b7f: Add DoenetML graph annotation support for PreFigure-rendered graphs.

    This adds conversion of nested graph annotations to PreFigure XML and improves related diagnostics and annotation handling.
