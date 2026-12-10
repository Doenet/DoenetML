# Types

Every value a reference reaches has one type, decided from the DoenetML.

Part of the [DoenetML principles](README.md). `TYPES-1.n` are Tier 1, author guarantees;
`TYPES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### TYPES-1.1: every value a reference reaches has one type, decided from the DoenetML
> **Every value a reference reaches has one type, decided from the DoenetML.** What the reader
> enters, and saved state, never change a type.

So whether `<math extend="$a.currentResponses[2]"/>` is allowed, and what `$x.p` gives in a
`<math>`, is known before anyone reads the document, the same in every variant.

### TYPES-2.1: a property's type is fixed by its tag, or worked out at load
A property's type is fixed by its component, or worked out at load from the written primitive attributes (`type`) and the tags of what is written, typed as REFERENCES-2.2 types
parts (a bare `$y` is y's tag, a list's item its entry type, branches by CHOICES-1.5's every-branch
rule). Never from values.

### TYPES-2.2: entries may differ in type, each decided at load
An answer's responses are a math and a text when its inputs are a `<mathInput>` and a `<textInput>`. A literal index
has its entry's type. An index that can reach several entries is typed only if they share one
type, the every-branch rule of CHOICES-1.5.

### TYPES-2.3: a type that can't be decided is an error at load
A type that can't be decided is an error at load, at the component or the reference that needs it, **`doenet-e0091`** (done by #2642). This replaces REFERENCES-2.2's `e0067`
for properties.

- **Literal text** in a list is typed at load: by `type` when written; otherwise, in the
  operators that compare or count (`<sort>`, `<shuffle>`, `<tally>`, …), numbers if every piece
  reads as one and texts otherwise, and elsewhere (`<repeat for>`, `<select>`'s sugar) math
  (D45 decision 7). In an `<answer>`'s awards it is the answer's type, which its input decides
  (ANSWERS-1.3, D55), and math only when nothing decides it.

### TYPES-2.4: saved state never decides a type
A type is the DoenetML's, so a reload gives the type the DoenetML gives (SAVING-2.3).

### TYPES-2.5: a type, tag or property named in an attribute is written literally
An attribute that says what type a component's values are (`type` on `<select>`, `<sequence>`,
`<repeat>`, `<sort>`, `<answer>`, `<updateValue>`, …), which tag to take
(`<collect componentType>`), or which property to read (`<sort sortByProp>`) is read when the
document loads, before any reference. A reference there is **`doenet-e0090`** at the
attribute: `type="$t"` and `componentType="$t"` are errors alike. So every type is in what is
written (TYPES-2.1), and an author meets one rule wherever a type is named.

```xml
<select type="text">a b</select>                     <!-- the values are texts -->
<select type="$t">a b</select>                       <!-- e0090 -->
<collect componentType="$t" from="$g"/>              <!-- e0090 (D63; allowed today, #2647) -->
```

Every `type` that says what type the values are, and `sortByProp`, already gives `e0090` (checked
on 15 tags after #2641). **Known violations** (#2647): `<collect componentType>` and
`<dataFrame columnTypes>` take a reference. Three attributes named `type` choose a kind of
something, not a type, and take a reference: `<chart type>` (`bar`, …), a sampler's
distribution (`<sampleRandomNumbers type="uniform">`), and `<extractMath type>`. They stay
keywords that may take a reference, like `simplify` (D63 decision 3), so they are not under
TYPES-2.5. A type named in an attribute is a tag name, matched exactly: `type="Math"` gets
`w0197` for the fallback release, as `componentType="Math"` does (D63 decision 4).

---

## Done, and known violations

**Done by #2602 and #2603** (#2568). Every property whose component doesn't declare its type
is typed from the DoenetML when the document loads. A tag made from one is checked at load, also
in a case not shown (DIAGNOSTICS-1.1):
- `<slider>`'s `value` and `items`, `<animateFromSequence>`'s `value`, and a selectable type's
  `value`/`values` are typed by their `type`;
- `<choiceInput>`'s `selectedValues` is a math when every choice holds one math, else a text,
  also when a `<repeat>` makes the choices;
- `<tally>`'s `categories` are typed by `categories` when written, else number when every value
  is a `<number>` by its tag, else text. A `<math>`'s category is now a text: by tag, not value;
- `<markers>` is text if any marker is a `<text>`, else number;
- a `<number>` beside a `<text>` in a `<tally>` or `<markers>` is `doenet-e0076` (D45 decision 6);
- an `<answer>`'s responses each have their own type (TYPES-2.2): `$a.currentResponses[2]` with a
  `<mathInput>` and a `<textInput>` is a text. A response from a `<conditionalContent>` follows
  CHOICES-1.5 by place: a response of one type in one case and another type in another is
  **`doenet-e0082`**, shown in place of the `<conditionalContent>`;
- `submittedResponses` takes the types the DoenetML gives, not the saved ones (TYPES-2.4);
- `$g.grid` is no longer a property (D45 decision 4);
- `<select type="banana">` with text to read is `doenet-w0145`, as in the list operators.

```xml
<answer name="a">
  <mathInput name="mi"/> <textInput name="ti"/>
  <award><when>$mi = x and $ti = hi</when></award>
</answer>
<point extend="$a.currentResponses[2]"/>  <!-- error at load: a text can't make a point -->
```

**Done by #2642** (closing #2606; D52). No type is worked out as the document runs:
`hasVariableComponentType` and the saved `submittedResponsesComponentType` are gone, and saved
state carries no type (TYPES-2.4).
- **TYPES-2.3's error is `doenet-e0091`,** in place of a reference that reads a property whose type
  the DoenetML doesn't decide: in practice an `<answer>`'s responses of more than one type in
  places known only as the document runs (beside a list whose length can change, made by a
  `<select>` or `<repeat>` in an award, cases holding different numbers of responses). It covers
  `$ans`, `$ans.currentResponses`, `$ans.submittedResponse2`, bare, as a tag or in an
  expression, and advises reading the input instead. The answer still grades.
- a missing response has its entry's type (D52 decision 1): a text `＿`, a math `＿`, a number
  `NaN`, a boolean `false`. A reference that names nothing is a blank math, decided at load;
- a property made into points or vectors (`$c.center`, `$pl.vertices[2]`, `$v.displacement`)
  has the type that wraps it (D52 decision 2), so `<text extend="$c.center"/>` is `e0065`;
- the answer cases #2603 left are typed at load: the sugar's skipped input, a function, an
  `<award copy>`, `<collect isResponse>`, a list of a length known at load, an answer made
  with `copy` that writes children, choices in a `<sort>` or holding a `<lorem>`;
- an answer's responses of one type are one list (PROPERTIES-1.1): `$ans` of two `<mathInput>`s is one
  `<mathList>`;
- a `<group>` in a `<tally>` or `<markers>` counts each component, so a number beside a text is
  `e0076`.

**Known violations** (#2646). Some `e0091`s are for types the DoenetML does decide, so TYPES-2.2
asks for them to be typed:
- several inputs written `forAnswer` an answer, of different types: their order is their
  order in the document, but the run time orders them as it registers them;
- a response reached by a path through an index or an extend (`$r[1].q.x`);
- an extended list (`<textList extend="$tl0"/>`) beside a response of another type;
- a literal index into responses only partly known (index 1 of `[text, math × any number]`).

Also: a reference to an undecided type that only the run time finds makes nothing, with no
diagnostic; `e0067` is still reachable for a composite holding such a reference;
`<text extend="$pl.vertices"/>` (all the vertices) is an empty text with no error; a missing
list response is typed `_missing`, not its entry type.
