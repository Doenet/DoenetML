# References and `extend`

What a bare reference `$x` and an `extend` mean. A `copy` is in [copies.md](copies.md), how a name
is found in [names.md](names.md).

Part of the [DoenetML principles](README.md). `REFERENCES-1.n` are Tier 1, author guarantees;
`REFERENCES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case in [cases/references.json](cases/references.json), run on the JavaScript
core and the cells core, except where Coverage gaps says otherwise. A result reads "shows" for what
the rendered document shows, and `＿` for a blank; an input shows its
value in brackets, `[x]`, and a graph or an answer shows as `[graph]` or `[answer]`. "Type `x` in
`mi`" is a reader entering `x` in the input `mi`; "check `b`" checks the boolean input `b`. A
diagnostic is given by its level and the text it marks; its code and words are today's
(DIAGNOSTICS' Tier 3 note).

## The forms in one picture

| Form | What it is | State | References inside the source |
|---|---|---|---|
| `$x` | x itself, shown again | shared with x | keep the meaning they have in x |
| `<T extend="$x" …/>` | x itself, with the changes written on it | shared with x | keep the meaning they have in x, or name the extend's counterpart (REFERENCES-1.8) |
| `<T copy="$x" …/>` | x's DoenetML written again here: no reader state, its own random choices | its own, starting as written | COPIES-1.4, COPIES-1.6 |
| `<T copyWithState="$x" …/>` | x's DoenetML pasted here, with the reader's current state and x's random choices | its own, starting from x's | COPIES-1.4, COPIES-1.6 |

For the author, one sentence: an `extend` is the same component, with your changes; a reference is
the extend with no changes.

---

## What a reference is

### REFERENCES-1.1: a tag you write makes that tag; while its source is missing, the tag is missing

**Rule.** `<T extend="$x" …>…</T>` makes exactly one T, whatever x holds, so a `<math>` can be read
as a math (`$e + 1`, `$e.value`, an answer that checks `$e`). Whether a T can be made from x is
decided at load, from the DoenetML alone (REFERENCES-2.2); x need not be there.

While x is missing (an index that names nothing now, a value that doesn't convert, no case shown,
a case holding nothing) the tag is missing too, whatever it adds: it shows `＿` inline, isn't drawn
in a graph, and a missing input has no box, so the reader can't type into what a link will later
replace. A name on it reads it as missing, and `hide` still hides it. A missing tag is not `<T/>`:
`<number/>` is `NaN`, a missing `<number>` is `＿`. When x is there again, the tag is made from it
again, with its own attributes and children. Each cause is reported as for the bare reference: an
error at the reference when the DoenetML proves it can never name anything (DIAGNOSTICS-2.7), an
info while a value decides it (DIAGNOSTICS-2.2).

**Examples.**
| Written | Result |
|---|---|
| `<p><math extend="$nothing"/></p><p>a</p>` | shows an error box, then `a`; an error at `$nothing` (today `e0104`) |
| `<list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math extend="$l[$i]"/></p>` | shows `1, 2 [3] ＿`, with an info at the `<math>` (today `i0054`). Type `1` in `i`: `1, 2 [1] 1`, and no info |
| `<list name="l" type="number">1 2</list><mathInput name="i" prefill="3"/><p><number extend="$l[$i]"/></p>` | shows `1, 2 [3] ＿`, with an info at the `<number>` |
| `<repeat name="r" for="1 2" valueName="v"><p>$v</p></repeat><mathInput name="i" prefill="3"/><p extend="$r[$i]">note</p><p>end</p>` | shows `1 2 [3] ＿ end`, with an info at the `<p>`. Type `1` in `i`: `1 2 [1] 1note end` |
| `<repeat name="r" for="1 2"><mathInput name="mi"/></repeat><mathInput name="i" prefill="3"/><p><mathInput extend="$r[$i].mi"/></p>` | shows `[] [] [3] ＿`, with an info at the extend. Type `2` in `i`: `[] [] [2] []` |
| `<mathInput name="mi" prefill="(1,2)"/><graph><point name="P" extend="$mi"/></graph><p>$P.x</p>` | shows `[(1, 2)] [graph] 1`. Type `x` in `mi`: `[x] [graph] ＿`, P not drawn, with an info at the `<point>` (today `i0053`) |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math></case></conditionalContent><p><math extend="$cc"/></p>` | shows `[false] ＿`, with an info at the `<math>` (today `i0055`). Check `b`: `[true] 1 1` |
| `<list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math name="m" extend="$l[$i]"/> $m.value</p>` | shows `1, 2 [3] ＿ ＿`, with an info at the `<math>` |
| `<list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math extend="$l[$i]" hide/>a</p>` | shows `1, 2 [3] a`, with an info at the `<math>` |

**Exceptions.**
- An entry that has no value yet but can be written (`<text extend="$ci.selectedValue"/>` before a
  choice, `<feedback extend="$aw.feedback"/>`) is linked to the entry, so a write reaches it, and is
  not missing; the bare `$ci.selectedValue` is `＿`.
- A `<group>` or list made from what is missing: it holds nothing (VALUES-1.2).
- Which pairs of types are allowed: REFERENCES-2.2.

**Why.** An author who writes `<math>` needs to know it is a math. A value that is sometimes missing
is still of its type, so presence needn't be guaranteed for the type to be.

**Related.** REFERENCES-1.2, REFERENCES-2.2, COPIES-1.8, VALUES-1.2, DIAGNOSTICS-2.2,
DIAGNOSTICS-2.7, CHOICES-1.5.

**Status.** Known violations: #3235 (the JavaScript core's flat document names a missing tag by its
type, with `<T/>`'s value; a missing label reads `""`; a few missing tags made through a `<group>`
or a repeat's iteration lack their info).

### REFERENCES-1.2: `$x` means the `extend` with nothing added

**Rule.** `$x` means `<T extend="$x"/>`, where T is the tag `$x` stands for: x's own tag, or an
input's value type (REFERENCES-1.3). The two show, link and report the same, a missing referent
included. Write the `extend` out only to change the type, or to add a name, attributes or children;
once it has any of these it is no longer the bare form.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">x</math><p>$m</p><p><math extend="$m"/></p>` | shows `x x x` |
| `<p>$nothing</p><p><math extend="$nothing"/></p>` | shows two error boxes; an error at each `$nothing` |
| `<mathInput name="mi" prefill="x"/><p>$mi <math extend="$mi"/></p>` | shows `[x] x x`. Type `y` in `mi`: `[y] y y` |
| `<list name="l">1 2</list><mathInput name="i" prefill="3"/><p>$l[$i]</p>` | shows `1, 2 [3] ＿`, with an info at `$l[$i]`. Type `1` in `i`: `1, 2 [1] 1` |
| `<conditionalContent><case name="c" condition="true">a</case></conditionalContent><p>$c</p>` | shows `a`, then an error box; an error at `$c` (today `e0061`) |

**Exceptions.**
- A `<case>`, `<else>` or `<option>` can't be extended, bare `$c` included: REFERENCES-1.9.
- A name alone already changes the click identity: REFERENCES-2.3.

**Why.** Authors write `$x` all the time; it must mean the one thing they can also write out.

**Related.** REFERENCES-1.1, REFERENCES-1.3, REFERENCES-2.1, REFERENCES-1.9, VALUES-1.5.

**Status.** Known violations: #1499 (a bare index that names nothing now has no info).

### REFERENCES-2.1: `$x` and `<T extend="$x"/>` agree on every property

**Rule.** The two forms are built the same way, so they agree on every property and behave the
same in every container: in a `fixed` one, as an operand (`<math>$m+1</math>`), in a `<text>`, and
before and after the source is hidden.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">x</math><p><math>$m+1</math> <math><math extend="$m"/>+1</math></p>` | shows `x x + 1 x + 1` |
| `<number name="n" displayDigits="2">3.14159</number><p>$n <number extend="$n"/></p>` | shows `3.1 3.1 3.1` |

**Related.** REFERENCES-1.2, INHERITANCE-2.4.

**Status.** Holds.

### REFERENCES-1.3: a reference that names an input is its value; one to what shows content shows it again

**Rule.** One meaning per place:
1. **A reference that names an input is its value, everywhere:** `$mi`, and a path ending at the
   input (`$g.mi`, `$r[1].mi`). `<mathInput extend="$mi"/>` is the input again, a second box tied
   to the first. The same holds for an `<answer>` with one response (its submitted response,
   ANSWERS-1.2), an `<award>` (whether it was awarded) and a `<choice>` (whether it was submitted).
2. **A bare reference to what shows content shows that content again**, its inputs as inputs
   linked to the originals: `$p`, `$g`, `$r[1]`, `$cc`, whatever the count, a group of one
   included. Adding a second component to a group doesn't flip `$g` from a value to an input.
3. **Where a value is read, a wrapper of one stands for its component and an input for its
   value:** in a value tag's content, a list, a sort, an operator or an attribute, `$g` of a group
   holding one `<mathInput>` is the input's value. A wrapper of several, or a container (`$p`), is
   content there: a type mismatch (VALUES-1.4). So no linked input lands where a value is read.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi" prefill="x"/><p>$mi</p><p><mathInput extend="$mi"/></p>` | shows `[x] x [x]`. Type `y` in `mi`: `[y] y [y]` |
| `<textInput name="ti" prefill="hi"/><booleanInput name="bi"/><p>$ti $bi</p>` | shows `[hi] [false] hi false` |
| `<group name="g"><mathInput name="mi" prefill="1"/></group><p>$g.mi</p>` | shows `[1] 1` |
| `<group name="g"><mathInput name="mi" prefill="1"/></group><p>$g</p><p><math>$g + 1</math></p>` | shows `[1] [1] 1 + 1`. Type `2` in `mi`: `[2] [2] 2 + 1` |
| `<p name="p">a <mathInput name="mi" prefill="1"/></p>$p` | shows `a [1] a [1]`. Type `2` in `mi`: `a [2] a [2]` |
| `<group name="g"><mathInput name="mi" prefill="7"/></group><p><text>$g</text></p>` | shows `[7] 7` |
| `<answer name="a"><mathInput name="mi"/><award name="aw"><when>$mi = x</when></award></answer><p>$aw</p>` | shows `[answer] false`. Type `x` in `mi`, submit `a`: `[answer] true` |

**Exceptions.**
- What a bare `$a` gives for an answer with several responses: ANSWERS-1.2, open (#3192).
- Where an input may be written at all: REFERENCES-1.11.
- A hidden input's value is shown: INHERITANCE-2.4.

**Why.** "A reference to an input is the value the reader entered" is a long-standing author idiom;
`extend` with the input's tag is how to show the input twice.

**Related.** REFERENCES-1.2, REFERENCES-1.11, LISTS-2.4, VALUES-1.4, ANSWERS-1.2, ANSWERS-2.2,
INHERITANCE-2.4.

**Status.** Open: #3192. Known violations: #2727 (a `<label>`, `<title>`, `<shortDescription>`,
`<choice>` or `<ref>` shows the linked input for `$g` where it should read its value; a wrapper of
one isn't typed at load as its input's value; a wrapper of several is read, not a mismatch; what a
wrapper holds is counted as the document runs).

### REFERENCES-1.11: an input you write is shown where you write it

**Rule.** An input written as a tag is an input, shown where it is written, never a value. So it may
be written only where its parent, and every tag around that up to a `<setup>`, shows its children:
a container (`<p>`, a section, a `<graph>`, an `<answer>`, a `<caption>`, a `<description>`, …), or
what shows what it holds (a `<group>`, a case, an option, what is written inside a repeat, a
`<shuffle>` or a `<list>` of content). Anywhere else it is an error at load at the input, which
suggests writing the input outside with a name and `$name` where its value is wanted:
- in a tag that reads its children rather than showing them: a value tag (`<math>`, `<boolean>`,
  …), an operator, a `<when>`, a list of values, `<sort>`, `<collect>`, a list operator (`<tally>`,
  `<sortIndices>`, …), a graphical object, or an input that reads its children as its value
  (`<mathInput>`, `<textInput>`, `<matrixInput>`), its own label and descriptions aside;
- in a `<label>`, `<title>` or `<shortDescription>`, which name something in a few words, and in a
  `<ref>`, whose children are the text of one link; a reference there is the input's value;
- in a `<choice>` of an inline `<choiceInput>` or `<answer>`, a dropdown. A choice input that is not
  inline shows its choices' content and may hold an input. `inline` is written literally, decided at
  load: `inline="$b"` is an error at the attribute.

Under a tag that shows its items, only an input written as an item, or as a wrapper's one component,
is the error, since it would stand for a value; a wrapper of several is content and is shown. A
`<setup>` shows nothing: an input there is shown wherever `<mathInput extend="$mi"/>` is written,
and `$mi` is its value. A `<callAction>`'s children are what it adds, and may be any tag. A `copy`
pastes an input (COPIES-1.1): it is a new input where the copy is written, under the same rule.

**Examples.**
| Written | Result |
|---|---|
| `<math><mathInput/></math><p>a</p>` | shows an error box, then `a`; an error at `<mathInput/>` (today `e0100`) |
| `<tally><group><mathInput/> <math>4</math></group></tally>` | shows an error box, then `1`; an error at `<mathInput/>` |
| `<shuffle><group><mathInput/> text</group></shuffle>` | shows `[] text` |
| `<choiceInput inline><choice><textInput prefill="alpha"/></choice><choice>dog</choice></choiceInput>` | an error at `<textInput prefill="alpha"/>` |
| `<boolean name="b">true</boolean><choiceInput inline="$b"><choice>a</choice><choice>b</choice></choiceInput>` | an error at `inline="$b"` (today `e0090`) |
| `<mathInput name="mi" prefill="1"/><ref to="$mi">go to $mi</ref>` | shows `[1] go to 1` |
| `<setup><mathInput name="mi" prefill="2"/></setup><p>$mi</p><p><mathInput extend="$mi"/><mathInput extend="$mi"/></p>` | shows `2 [2] [2]`. Type `3` in `mi`: `3 [3] [3]` |
| `<mathInput name="mi" prefill="1"/><math><mathInput copy="$mi"/></math><p>a</p>` | shows `[1]`, an error box, then `a`; an error at `<mathInput copy="$mi"/>` |

**Why.** An input written inside something that only reads a value would be a box nobody sees, or
an input read as a number; the error says where it belongs.

**Related.** REFERENCES-1.3, LISTS-2.5, COPIES-1.1, DIAGNOSTICS-1.1, TYPES-2.5.

**Status.** Holds.

### REFERENCES-1.4: a reference is linked in both directions

**Rule.** `$x` and `<T extend="$x"/>` show x's current state, and a change made through the reference
(typing, a drag, an `<updateValue>`) changes x. Across a type change the link runs backward where the
conversion can (REFERENCES-2.2).

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><p>$P</p>` | shows `[graph] (1, 2)`. Drag `Q` to (3, 4): `[graph] (3, 4)` |
| `<graph><vector name="v" head="(1,2)"/><point name="pv" extend="$v"/></graph><p>$v.head</p>` | shows `[graph] (1, 2)`. Drag `pv` to (3, 4): `[graph] (3, 4)` |
| `<number name="n">1</number><number name="e" extend="$n"/><updateValue name="u" target="$e" newValue="2$e" type="number"/>` | shows `1 1`. Click `u`: `2 2` |

**Exceptions.** A write the source refuses (`fixed`, `disabled`): INHERITANCE-1.6, INHERITANCE-2.4.
Whether a write lands and what the reader sees when it can't: INTERACTION-1.1.

**Related.** REFERENCES-1.2, REFERENCES-2.2, REFERENCES-2.3, INTERACTION-1.1, INHERITANCE-1.6.

**Status.** Holds.

---

## What an extend may change

### REFERENCES-1.5: an attribute written on an extend replaces the source's; the rest come from the source

**Rule.** An attribute written on an extend replaces the source's; every other attribute is the
source's, with references in it keeping their meaning. Along a chain of extends, each link's own
attribute wins. An extend that makes another tag (REFERENCES-2.2) takes the source's attributes
that its own tag has, a list's and a single value's alike.

An extend never takes the source's `name`, and a reference that names a `<label>` never takes its
`for`: `$l`, `<label extend="$l"/>` and `$ti.label` show the label again without becoming a second
label of its input. A `for` written on the reference applies. A label inside what a reference names
(`$g` of a group holding it) keeps its `for` (REFERENCES-1.8).

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" displayDigits="2">1.2345</math><p><math extend="$m" displayDigits="4"/></p>` | shows `1.2 1.235` |
| `<booleanInput name="h" prefill="true"/><math name="m" hide="$h">1</math><p><math extend="$m"/><math extend="$m" hide="false"/></p>` | shows `[true] 1`. Uncheck `h`: `[false] 1 1 1` |
| `<math name="m" displayDigits="2">1.2345</math><math name="a" extend="$m" displayDigits="3"/><math name="b" extend="$a" displayDigits="4"/><math extend="$b"/>` | shows `1.2 1.23 1.235 1.235` |
| `<math name="m" displayDigits="2">1.2345</math><p><number extend="$m"/></p>` | shows `1.2 1.2` |
| `<textInput name="ti" prefill="a"><label name="l">T</label></textInput><p>$l</p><p>$ti.label</p>` | shows `[a] T T` |

**Exceptions.** Two spellings of one attribute: REFERENCES-2.5. What an extend can't change at all:
REFERENCES-1.9. What a reference takes from where its source sits: INHERITANCE-2.4. `labelIsName`:
INHERITANCE-1.9. On a copy: COPIES-1.9.

**Why.** `name` and `for` say what a component is, not what it shows.

**Related.** REFERENCES-2.5, REFERENCES-1.9, COPIES-1.9, INHERITANCE-1.9, INHERITANCE-2.4.

**Status.** Holds.

### REFERENCES-2.5: writing either spelling of an attribute that has two replaces both of the source's

**Rule.** When an attribute has another spelling (`displayDigits`/`displayDecimals`,
`variable`/`variables`, `derivVariable`/`derivVariables`), writing either one on an extend replaces
both of the source's.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" displayDecimals="1">1.23456</math><p><math extend="$m" displayDigits="3"/></p>` | shows `1.2 1.23`, the extend by `displayDigits` alone |

**Related.** REFERENCES-1.5, COPIES-2.3.

**Status.** Holds.

### REFERENCES-1.6: children written inside an extend come after the source's

**Rule.** Children written inside the extend of a container (REFERENCES-1.9) come after the
source's, and are the extend's own; a name among them is reached through the extend's name. A child
is read as it would be written inside the tag on its own.

**Examples.**
| Written | Result |
|---|---|
| `<p name="p">a<text name="t">x</text></p><p name="pe" extend="$p">b</p><p>$pe.t</p>` | shows `ax axb x` |
| `<group name="g"><text>a</text></group><p><group extend="$g"><text>b</text></group></p>` | shows `a ab` |
| `<list name="l">1 2</list><p><list name="e" extend="$l">3 4</list></p><p>$l.numItems $e.numItems</p>` | shows `1, 2 1, 2, 3, 4 2 4` |

**Exceptions.** A child a tag takes only one of, such as a `<label>` or `<title>`: REFERENCES-1.7.
Children inside the extend of a value or an object: REFERENCES-1.9. On a copy: COPIES-1.10.

**Related.** REFERENCES-1.7, REFERENCES-1.9, REFERENCES-1.10, COPIES-1.10, PLACEMENT-1.2.

**Status.** Known violations: #2594 (a `<function>`'s formula written as a reference to a `<group>`
isn't recognized as its formula).

### REFERENCES-1.7: of a child a tag uses only one of, the last written wins

**Rule.** A component uses only one `<label>`, `<title>` or `<shortDescription>` (a `<table>`'s
and a `<document>`'s `<title>` included), a `<figure>` one `<caption>`, an `<award>` one `<when>`.
When more than one is written, the last is used. A `<matrix>` uses its last `<math>` too, and warns
that the others are unused. Children written inside an `extend` come after the source's
(REFERENCES-1.6), so one written there replaces the source's: the same rule an author meets writing
two directly, not an exception. A `<legend>` takes one `<label>` per item, and is not such a child.

**Examples.**
| Written | Result |
|---|---|
| `<point name="P"><label>A</label><label>B</label>(1,2)</point><p>$P.label</p>` | shows `(1, 2) B` |
| `<graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"><label>B</label></point></graph><p>$P.label $Q.label</p>` | shows `[graph] A B` |
| `<hint name="h"><title>A</title><title>B</title><p>x</p></hint><p>$h.title</p>` | shows `B x B` |
| `<graph name="g"><shortDescription>A</shortDescription><shortDescription>B</shortDescription></graph><p>$g.shortDescription</p>` | shows `[graph] B` |
| `<section name="s"><title>Old</title><p>x</p></section><section name="s2" extend="$s"><title>New</title></section><p>$s.title $s2.title</p>` | shows `x x Old New` |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when><when>$mi = y</when></award></answer><p>$a.creditAchieved</p>` | type `y` in `mi`, submit `a`: `[answer] 1` |
| `<table name="t"><title>A</title><title>B</title><tabular><row><cell>1</cell></row></tabular></table><p>$t.title</p>` | shows `B 1 B` |
| `<table name="t"><title>Old</title><tabular><row><cell>1</cell></row></tabular></table><table name="t2" extend="$t"><title>New</title></table><p>$t.title $t2.title</p>` | shows `Old 1 New 1 Old New` |
| `<figure name="f"><caption>A</caption><caption>B</caption><p>x</p></figure><p>$f.caption</p>` | shows `B x B` |
| `<matrix name="M"><math format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math format="latex">\begin{bmatrix}5 & 6\\7 & 8\end{bmatrix}</math></matrix>` | shows the matrix `[[5, 6], [7, 8]]`, with a warning at the `<matrix>` (today `w0194`) |

**Related.** REFERENCES-1.6, COPIES-1.10, COPIES-1.11.

**Status.** Known violations: #2580 (an `<award>` uses its first `<when>`), #3245 (a `<table>`,
`<figure>` and `<document>` take their first `<title>`/`<caption>`).

### REFERENCES-1.9: an extend is the same thing again; it can't change what a tag makes

**Rule.** An `extend` shares its source's content and state. It can have its own name and look
different, but it can't change what the component makes or what its state can hold. Trying to is an
error at load at the extend, which shows the error box in place of its content; the rest renders, and a
reference to the extend in error is a blank (DIAGNOSTICS-2.5). The message names the tag, what it
makes, why an extend can't change it, and what to write instead.
- **Allowed on any extend:** a name, the attributes that change only how it looks (`hide`,
  `styleNumber`, display settings, `disabled`, `fixed`), and a `<label>`, `<shortDescription>` or
  `<description>` inside a tag that takes one.
- **A value or an object is what it holds** (a `<math>`, `<number>`, `<text>`, `<boolean>`, an input,
  a `<point>`, `<line>`, `<matrix>`, `<function>`, `<answer>`, `<m>`, …): children written inside
  its extend are an error, which suggests a new tag holding the reference (`<math>$m+1</math>`) or a
  `copy`.
- **A container presents what it holds** (a `<section>`, `<p>`, `<graph>`, `<group>`, `<module>`,
  a `<tabular>` and its `<row>`, `<feedback>`, `<hint>`, …): its extend shows the same content again,
  still linked, and may add to it (REFERENCES-1.6); a `<title>` written inside replaces the title.
  Its properties that describe how it presents itself (`.title`, `.text`, its credit over what it
  holds) are the extend's own, as `hide` is. A `<list>` and a `<spreadsheet>` add in the same way:
  the source's entries or rows, shared, then the extend's own. A `<list>` made from any collection
  adds too. A `<matrix>`'s `<row>` is part of one value, and can't. A `<list>`'s `type` decides how
  its entries are read and held, so `type` on its extend is an error at the attribute, whatever its
  value, even the source's; the message suggests writing `type` on the source, or a `copy`. Its
  added children are read with its source's type (LISTS-2.8).
- **A tag that makes its own content** (a repeat, a selection or sampler, `<shuffle>`, `<sort>`,
  `<sortIndices>`, `<collect>`, `<sequence>`, `<conditionalContent>`, `<intersection>`,
  `<substitute>`, `<split>`, `<lorem>`, `<idx>`, `<pretzel>`): an attribute that decides the content
  (`for`, `numToSelect`, `condition`, `from`, …) and children written inside are errors; its extend
  is made only from a reference that always names the same written tag of its kind (COPIES-2.4).
- **A `<module>`:** an attribute it declares in `<moduleAttributes>` is an error (PLACEMENT-1.3).
- **A `<choiceInput>`:** choices written inside, and `shuffleOrder`, are errors.
- **An `<answer>`:** an attribute that decides what it records or how it grades (`type`, `weight`,
  `maxNumAttempts`, the comparison attributes, …), and anything written inside but a label or
  description, are errors; an appearance attribute (`showCorrectness`) is allowed.
- **A `<case>`, `<else>` or `<option>`** can't be extended at all, bare `$c` included: a branch means
  something only inside the tag that chooses it.

The same errors apply through a `<conditionalContent>` or a one-pick selection that holds the tag
in every branch.

**Examples.**
| Written | Result |
|---|---|
| `<p><repeat name="r" for="1 2" valueName="v">$v</repeat></p><p><repeat extend="$r" for="3"/></p>` | shows `1, 2`, then an error box; an error at the extend (today `e0056`) |
| `<number name="n">2</number><number extend="$n">5</number>` | shows `2`, then an error box; an error at the extend (today `e0057`) |
| `<number name="n">2</number><number name="e" extend="$n">5</number><p>$e</p>` | shows `2`, an error box, then `＿`; one error, at the extend |
| `<m name="e">x</m><m extend="$e">+1</m>` | shows `x`, then an error box; an error at the extend |
| `<math name="m" displayDigits="2">1.2345</math><p><math extend="$m" displayDigits="4"/></p>` | shows `1.2 1.235` |
| `<section name="s"><title>A</title><p>hi</p></section><section name="e" extend="$s"><title>B</title><p>more</p></section><p>$s.title $e.title</p>` | shows `hi hi more A B` |
| `<p name="p">a</p><p extend="$p">b</p>` | shows `a ab` |
| `<tabular><row name="r"><cell>1</cell></row><row extend="$r"><cell>2</cell></row></tabular>` | shows `1 1 2` |
| `<p><sequence name="s" from="1" to="3"/></p><p><sequence extend="$s">7</sequence></p>` | shows `1, 2, 3`, then an error box; an error at the extend |
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m" item="banana"/>` | shows `I like apple.`, then an error box; an error at the extend (today `e0060`) |
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci"><choice>c</choice></choiceInput>` | shows `[]`, then an error box; an error at the extend (today `e0058`) |
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci" shuffleOrder/>` | shows `[]`, then an error box; an error at the extend (today `e0059`) |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a" weight="2"/>` | shows `[answer]`, then an error box; an error at the extend (today `e0083`) |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a"><award><when>$mi = y</when></award></answer>` | shows `[answer]`, then an error box; an error at the extend (today `e0084`) |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a" showCorrectness="false"/>` | shows `[answer] [answer]` |
| `<conditionalContent><case name="c" condition="true">a</case></conditionalContent><case extend="$c"/>` | shows `a`, then an error box; an error at the extend (today `e0061`) |
| `<list name="ml" type="math"><math>1</math></list><list name="e" extend="$ml" type="math">3</list><p>$e</p>` | shows `1`, an error box, then `＿`; an error at `type="math"` (today `e0056`) |

**Exceptions.** What a copy may change instead: COPIES-1.12. An attribute no tag has: DIAGNOSTICS-2.8.

**Why.** A value has a written form that adds to it (`<math>$m+1</math>`); a container doesn't
(`<section>$s</section>` nests a section), so an extend is the only way to present a linked container
differently. A tag that makes its content would make other content, and then it is not the same
thing again: that is a `copy`.

**Related.** REFERENCES-1.2, REFERENCES-1.6, REFERENCES-1.7, COPIES-1.12, COPIES-2.4, PLACEMENT-1.2,
PLACEMENT-1.3, ANSWERS-2.2, DIAGNOSTICS-2.5.

**Status.** Known violations: #2764 (`list="false"` on an extend), #2686 (an extend of a tag that
makes its content, through a copy or an index into what a case shows), #3075 (the cells core: `type`
on a `<list>`'s extend is no error).

### REFERENCES-1.10: what an extend holds is reached through the extend's own name; a reference with no name makes no names

**Rule.** With `<p name="e" extend="$p"/>`, `$e.t` reaches e's own counterpart of p's `t`, linked to
it; the same holds for a list's extend and an extend of an extend. A reference with no name of its
own adds no names to the document, also when the path goes through an ancestor, whose name doesn't
help: name the reference to reach into it.

**Examples.**
| Written | Result |
|---|---|
| `<p name="p"><text name="t">hi</text></p><p name="e" extend="$p"/><p>$e.t</p>` | shows `hi hi hi` |
| `<list name="l"><math name="h">x</math> 2</list><list name="e" extend="$l"/><p>$e.h</p>` | shows `x, 2 x, 2 x` |
| `<p name="p"><text name="t">hi</text></p><section name="sec1">$p</section><p>$sec1.t</p>` | shows `hi hi`, then an error box; an error at `$sec1.t` |

**Exceptions.** An index into an extend of a `<group>`: LISTS-2.4. Names inside a copy:
COPIES-1.13. How a name is found: NAMES-1.4.

**Related.** NAMES-1.4, COPIES-1.13, REFERENCES-1.6.

**Status.** Known violations: #2674 (a path through a reference with no name is a blank, with no
error).

---

## Making another tag

### REFERENCES-2.2: a different tag is allowed only between related types; any other pair is an error

**Rule.** `<T extend="$x"/>` with T other than x's tag asks for a T made from x. The same table
decides `copy` and `copyWithState` (COPIES-2.2). It is decided at load, from the DoenetML; only a
value conversion is checked as values change, and while it fails the tag is missing, with an info
(REFERENCES-1.1). The allowed pairs:
- **between value types:** math, number and text among each other, and a text from a boolean (shown
  as the word); point, vector and coords among each other; a math from a point, vector or coords, as
  the tuple of its coordinates; a point, vector or coords from a math whose value is a tuple; a list
  from the matching single value or list;
- **from an input,** what its value allows: `<number extend="$mi"/>` and `<point extend="$mi"/>` of a
  `<mathInput>`;
- **into what a component stands in as, and no further:** a line's equation as a `<math>`, an ion's
  name or a label's text as a `<text>`, an `<m>`'s math or text. A further conversion is an error
  naming the property meant (`$l.slope`, `<text>$l.equation</text>`). In a value tag's content
  the same reading is a blank, with a warning naming the property (`<text>$l</text>`), as a type
  mix is (VALUES-1.4);
- **an `<angle>`** is a math: read as math's pairs allow, and made only from a math, number or text
  (a text as math); from a math that is not a measure it is missing;
- **from a composite the DoenetML guarantees stands for one component, of one type:** a
  `<conditionalContent>` each of whose cases and `<else>` holds at most one, all of one type; a
  selection with `numToSelect` left out or written `1`; a `<group>`, `<sort>` or `<shuffle>` holding
  at most one. A part's type is its tag (TYPES-2.1); a `<number>` beside a `<math>` is one type, the
  math. While it holds none, the tag is missing (REFERENCES-1.1);
- **a list from what holds any number of components** whose type matches its entries: a `<group>`, a
  `<collect>`, a selection of several, a `<conditionalContent>` with no `<else>`.

Any other pair is an error at load at the tag, whose message gives the clearer form:
- **a boolean is not a number or a math**, and a number or a text is not a boolean: the error
  suggests `<number convertBoolean>$b</number>`, `<boolean>$n != 0</boolean>` or
  `<boolean>$t = true</boolean>` (VALUES-1.4);
- **an input from a value:** "to edit `$m`, write `<mathInput bindValueTo="$m"/>`; to start from its
  value, `prefill="$m"`";
- **a container as another tag:** "use `$p.text`";
- **a composite that can hold several components, or a type the branches decide differently,** as a
  single tag: "use `$x[1]`", or "wrap it: `<math>$cc</math>`";
- **a `<group>` from anything but a composite:** from a collection (a list, a repeat, a
  `<collect>`, a selection of several), which keeps its kind (LISTS-1.3): "write `<group>$r</group>`,
  or `<repeat extend="$r"/>`"; from one component that isn't a composite (a value, an input, an
  object, a container): "write `<group>$m</group>`, or `<math extend="$m"/>`";
- **a `<label>` from a value:** "write `<label>$m</label>`";
- **a tag that makes its own content from anything but the very same tag** (`<repeat extend="$n"/>`,
  a property, an entry, a branch that can name different written tags): REFERENCES-1.9;
- **any other pair.**

The tag made is linked both ways where the conversion can run backward (REFERENCES-1.4).

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><p><text extend="$n"/></p>` | shows `3 3` |
| `<boolean name="b">true</boolean><p><text extend="$b"/></p>` | shows `true true` |
| `<point name="P">(1,2)</point><p><math extend="$P"/></p>` | shows `(1, 2) (1, 2)` |
| `<mathInput name="mi" prefill="3"/><p><number extend="$mi"/></p>` | shows `[3] 3`. Type `5` in `mi`: `[5] 5` |
| `<line name="l" through="(0,0) (1,1)"/><p><math extend="$l"/></p>` | shows `0 = -x + y` |
| `<text name="t">x</text><p><angle extend="$t"/></p>` | shows `x x` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math></case><else><math>2</math></else></conditionalContent><p><math extend="$cc"/></p>` | shows `[false] 2 2`. Check `b`: `[true] 1 1` |
| `<group name="g"><math>x</math></group><p><math extend="$g"/></p>` | shows `x x` |
| `<group name="g"><math>1</math><math>x</math></group><p><list extend="$g"/></p>` | shows `1 x 1, x` |
| `<text name="t">hello</text><p><number extend="$t"/></p>` | shows `hello ＿`, with an info at the `<number>` (today `i0053`) |
| `<text name="t">true</text><p><boolean extend="$t"/></p>` | shows `true`, then an error box; an error at the `<boolean>` (today `e0065`) |
| `<boolean name="b">true</boolean><p><math extend="$b"/></p>` | shows `true`, then an error box; an error at the `<math>` |
| `<number name="n">1</number><p><boolean extend="$n"/></p>` | shows `1`, then an error box; an error at the `<boolean>` |
| `<textInput name="ti" prefill="true"/><boolean extend="$ti"/>` | shows `[true]`, then an error box; an error at the `<boolean>` |
| `<math name="m">x</math><mathInput extend="$m"/>` | shows `x`, then an error box; an error at the `<mathInput>` (today `e0062`) |
| `<p name="p">hi</p><text extend="$p"/>` | shows `hi`, then an error box; an error at the `<text>` (today `e0063`) |
| `<group name="g"><math>1</math><math>2</math></group><p><math extend="$g"/></p>` | shows `1 2`, then an error box; an error at the `<math>` (today `e0064`) |
| `<select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select><math extend="$s"/>` | shows `1 2`, then an error box; an error at the `<math>` |
| `<line name="l1" through="(0,0) (1,1)"/><line name="l2" through="(0,1) (1,0)"/><intersection name="i">$l1 $l2</intersection><point extend="$i"/>` | shows `(0.5, 0.5)`, then an error box; an error at the `<point>` |
| `<line name="l" through="(0,0) (1,1)"/><p><text>$l</text></p>` | shows `＿`, with a warning at `$l` (today `w0203`) |
| `<line name="l" through="(0,0) (1,1)"/><number extend="$l"/>` | shows an error box; an error at the `<number>` |
| `<point name="P">(1,2)</point><angle extend="$P"/>` | shows `(1, 2)`, then an error box; an error at the `<angle>` |
| `<math name="m">x</math><label extend="$m"/>` | shows `x`, then an error box; an error at the `<label>` |
| `<math name="m">x</math><group extend="$m"/>` | shows `x`, then an error box; an error at the `<group>` |
| `<list name="l">1 2</list><group extend="$l"/>` | shows `1, 2`, then an error box; an error at the `<group>` |
| `<p><repeat name="r" for="1 2" valueName="v">$v</repeat></p><group extend="$r"/>` | shows `1, 2`, then an error box; an error at the `<group>` |
| `<number name="n">3</number><repeat extend="$n"/>` | shows `3`, then an error box; an error at the `<repeat>` (today `e0071`) |
| `<conditionalContent name="cc" condition="true"><repeat name="r" for="1 2" valueName="v">$v</repeat></conditionalContent><p><repeat extend="$cc.r"/></p>` | shows `1, 2`, then an error box; an error at the `<repeat>` |

**Exceptions.**
- Reading a value of another type inside a value tag (`<math>$b</math>`): VALUES-1.4.
- An index after a reference to a `<group>`'s extend passes to its one component: LISTS-2.4.
- Making a list from a list of another type, and lists of points and vectors: LISTS-2.5,
  LISTS-2.10.

**Why.** `<T extend="$x"/>` says "a T that behaves like x"; a default T made from an unrelated x
behaves like nothing. What the DoenetML can decide, it decides at load, so the type never changes
as the reader works.

**Related.** REFERENCES-1.1, REFERENCES-1.4, REFERENCES-1.9, COPIES-2.2, COPIES-2.4, TYPES-1.1,
TYPES-2.1, VALUES-1.4, LISTS-1.3, CHOICES-1.5.

**Status.** Known violations: #2727 (a wrapper of one input is typed at load as the input, not its
value), #2646 (a composite holding a reference whose type the DoenetML doesn't decide still gets
`e0067`, not the error at the reference), #2854 (a composite written in place in a value tag isn't
judged).

---

## References inside an extend

### REFERENCES-1.8: a reference inside an extend means what it means in the source, or its counterpart in the extend

**Rule.** An extend is the same component again. A reference inside the extended content:
- **to something outside it** means what it means in the source, through any number of chained
  extends and copies;
- **to something inside it** means its counterpart in the extend, as in a copy (COPIES-1.4).

For values the two readings agree, since the counterpart is the same component again. They differ
where identity matters, or where the extend changes its own root: a `<label for>`, a legend label's
`forObject` and an input's `forAnswer` inside the content point to the extend's own input, object
or answer (one pointing outside is dropped, as REFERENCES-1.5 drops a label's `for`); a reference to
the root's own part sees what the extend gives it: an attribute written on it, a replaced title, an
added child.

**Examples.**
| Written | Result |
|---|---|
| `<section name="A"><number name="n">1</number><group name="g"><p name="p">$n</p></group></section><section name="T"><number name="n">2</number><group extend="$A.g" name="ge"/></section>` | shows `1 1 2 1` |
| `<section name="s"><title>Old</title><p>This section: $s.title</p></section><section extend="$s"><title>New</title></section>` | shows `This section: Old This section: New` |
| `<section name="A"><number name="n">1</number><group name="g"><p>n is $n</p></group></section><section name="B"><number name="n">2</number><group name="gB" extend="$A.g"/></section><section name="C"><number name="n">3</number><group name="gC" extend="$B.gB"/></section><section name="D"><number name="n">4</number><group name="gD" copy="$C.gC"/></section><section name="E"><number name="n">6</number><group name="gE" extend="$D.gD"/></section>` | shows `1 n is 1 2 n is 1 3 n is 1 4 n is 1 6 n is 1` |

**Exceptions.** References inside a copy: COPIES-1.4, COPIES-1.6. Where a reference written on an
extend resolves: NAMES-1.5.

**Why.** Extend and copy then follow one rule for references, and differ only in whether they share
state.

**Related.** COPIES-1.4, COPIES-1.6, NAMES-1.5, REFERENCES-1.5, REFERENCES-1.7, INHERITANCE-1.9.

**Status.** Known violations: #3236 (the JavaScript core keeps every reference inside an extend bound
to the source; with #2537, #376, #2063).

---

## Consistency

### REFERENCES-2.3: an extend shares state, not identity

**Rule.** A bare `$P` stands for P as a click target. A named extend or a copy is a component of its
own: a trigger on `$P` fires only for clicks on P, one on `$Q`, where Q extends P, only for clicks
on Q, and a click on a copy fires neither.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><number name="n">0</number><updateValue target="$n" newValue="$n+1" type="number" triggerWhenObjectsClicked="$P"/>` | shows `[graph] 0`. Click `Q`: the same. Click `P`: `[graph] 1` |
| `<graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><number name="n">0</number><updateValue target="$n" newValue="$n+1" type="number" triggerWhenObjectsClicked="$Q"/>` | shows `[graph] 0`. Click `P`: the same. Click `Q`: `[graph] 1` |

**Related.** REFERENCES-1.2, ACTIONS-1.1, SAVING-2.5.

**Status.** Holds.

### REFERENCES-2.4: an extend follows the source's definition; an extend of a property takes its value

**Rule.** An extend reads the source's content again with its own attributes: those that control
how the content is read (`simplify`, `splitSymbols`, …) apply to the extend's reading of the same
content. An extend of a property is the property's value.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" simplify>x+x</math><p><math extend="$m" simplify="none"/> <math extend="$m.value" simplify="none"/></p>` | shows `2x x + x 2x` |

**Why.** An extend means "the same definition, my attributes"; a property means "that value".

**Related.** REFERENCES-1.5, PROPERTIES-1.1.

**Status.** Holds.

---

## Tier 3

- **How the JavaScript core builds a reference.** Both forms become a `_copy` and, for a value, a
  `_ref` value reference (`ref_expand.rs` turns bare into extend; `unadornedExtendType` in
  `utils/dast/valueReferences.ts` plans both the same way); a test that asserts which internal kind a
  reference becomes pins this. Linking is shadowing (`StateVariableDefinitionFactory.ts`), and
  writes reach the source through `EssentialValueWriter.ts`. A bare reference reads a value for the
  classes with a `variableForImplicitProp`. Which attributes an extend applies is
  `attributesAnExtendApplies` and `extendChangesContentErrors` in `components/abstract/Copy.js`; the
  type table is `typeChangeRule` in `utils/typeChange.js`, decided at load by
  `utils/dast/typeChangeAtLoad.ts`. An attribute's two spellings are handled twice
  (`replacesOnReference` for copies, hand-written dependency lists for extends).
- **Cost.** A linked extend that follows content made as the document runs keeps watching the
  composite (`typeChangeContent`), though that no longer decides anything; it is about twice as slow
  as before the load-time check.
- **A missing tag** is a component of its type with `valueMissing` true, drawn by the shared `_blank`
  renderer; a group or list whose source is missing is a `_missing`, one blank.
- **One child of each kind** is picked per class today (`utils/label.ts` for a `<label>`, each class
  for its `<title>`); in the cells core it should be one mechanism, each component declaring which
  child groups take one child.
- **The typed list tags** (`<mathList>`, `<numberList>`, …), being phased out, name their type in
  the tag, so they are not `<list type="…">` under `extend`, where `type` is an error. A typed
  list extending a list of another kind is not checked at load on the JavaScript core today
  (`<mathList extend="$tl"/>` shows the texts, with no diagnostic). Their deprecation rewrite to
  `<list>` drops the type for a tag with `extend` (`<mathList extend="$ml">` becomes `<list
  extend="$ml">`). `type` on a `<list>`'s extend is `e0056`, decided at load in
  `listTypesAtLoad.ts`.
- **Incidental behavior that tests pin**: a load-without-crashing check of an internal naming quirk
  in a copy of an extend (`essentialVarName` of a vector's `tail2`), two internal representations of
  expression attributes compared, module attributes named `constructor` or `toString`, and the
  `w0168`/`w0169` exemptions for `_copy`'s own attributes.
- **Diagnostic codes** today: `e0056`–`e0061`, `e0083`, `e0084` (what an extend can't change),
  `e0062`–`e0067`, `e0071` (a tag that can't be made from its source), `e0100` (an input written
  where it isn't shown), `e0090` (`inline` not literal), `i0053` (a value that doesn't convert),
  `i0054` (an index that names nothing now), `i0055` (a composite holding nothing now), `w0194` (a
  second `<math>` in a matrix).

## Coverage gaps

- REFERENCES-1.8's other examples need the cells core: a `<label for>`, a legend label's `forObject`
  and an input's `forAnswer` inside an extended group or graph, and a `<label for>` inside an
  iteration reached by `$r[1]`. The case runner can't yet read which input a label labels.
- Live references at depth three through extends, and modules nested three deep, are not tested.
- [testing-principles.md](testing-principles.md) §4 describes a sweep running every component
  through extend and copy at depths 1–3.
