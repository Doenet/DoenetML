# `<codeEditor>`

What a `<codeEditor>` does: what it holds, what its content gives it, and what its properties are.
This is a tag spec ([README](README.md)): each statement has an id from what it says,
`codeEditor.value`, and under it the cases that check it, run on the JavaScript core and the cells
core. A code editor is an input that holds a text, as a `<textInput>` does, and what every input
shares is stated by the principles; a statement here names the principle:

- an input shows the value it is bound to, by `bindValueTo`, and what the reader enters asks that
  value to change (INTERACTION-1.1); a change travels back to what the author or reader set
  (INTERACTION-1.2);
- what is typed is its `immediateValue`, and becomes its `value` when the reader enters it;
  `valueChanged` and `immediateValueChanged` say whether the reader entered or typed, and an input
  a change is written back to isn't marked (INTERACTION-1.8); an edit not entered is entered at a
  reload (SAVING-2.4);
- a bare reference to it is its value, and `<codeEditor extend="$ce"/>` is the input again
  (REFERENCES-1.3); text inside such an extend is an error (REFERENCES-1.9);
- `disabled` and `fixed` take nothing the reader enters (INHERITANCE-1.4);
- an `<updateValue>` sets it as an input would, `newValue` read as a text (ACTIONS-1.2,
  ACTIONS-1.3); a reload keeps what was entered (SAVING-2.1).

A result reads as the principle cases do. The cases show a code editor's value in a paragraph
and read it there, and a reference check is a reference's exact `value`, a text compared character
by character.

## The value

### codeEditor.value: a code editor holds a text, its `prefill` or its content as written, or the empty text

**Statement.** A `<codeEditor>` bound to nothing holds a text: what the reader entered, starting
from its `prefill` or its content (codeEditor.content), kept as written, spaces included, or from
the empty text with neither. What the reader types is `$ce.immediateValue`, and becomes `$ce` and
`$ce.value` when entered (INTERACTION-1.8). A reload keeps what was entered (SAVING-2.1).

```yaml case
name: a code editor starts from its prefill, or empty, and holds what is entered
doenetML: |
    <codeEditor name="ce"/><codeEditor name="cp" prefill="  two  spaces  "/>
    <p name="p">$ce|$ce.immediateValue|$ce.valueChanged $ce.immediateValueChanged</p>
expect:
    showsOf: [{ name: p, shows: "||false false" }]
    references:
        - { ref: $ce, value: "" }
        - { ref: $cp, value: "  two  spaces  " }
steps:
    - do: editText
      name: ce
      value: Hello
      expect:
          showsOf: [{ name: p, shows: "|Hello|false true" }]
          references:
              - { ref: $ce, value: "" }
    - do: typeText
      name: ce
      value: "Hello\nMore here."
      expect:
          references:
              - { ref: $ce, value: "Hello\nMore here." }
              - { ref: $ce.valueChanged, value: true }
    - do: reload
      expect:
          references:
              - { ref: $ce, value: "Hello\nMore here." }
```

### codeEditor.content: its content is the text it starts from, DoenetML as written and not made

**Statement.** What is written inside a code editor is the text it starts from, as `prefill` is:
the DoenetML as written, which isn't made into components, with the indentation its lines share
taken off and the blank first line dropped. A name written only there names nothing outside it, so a
reference to it is an error at the reference (DIAGNOSTICS-2.7).

```yaml case
name: the content is the text it starts from, its shared indentation taken off
doenetML: |
    <codeEditor name="ce">
        <text name="t1">hello</text> <text>there</text>
        <p name="p1">More</p>
    </codeEditor>
    <codeEditor name="sel">
        <selectFromSequence/>
    </codeEditor>
expect:
    references:
        - { ref: $ce, value: "<text name=\"t1\">hello</text> <text>there</text>\n<p name=\"p1\">More</p>\n" }
        - { ref: $sel, value: "<selectFromSequence/>\n" }
```

```yaml case
name: an attribute a tag doesn't have and an unknown tag in its content are text, with no error
doenetML: |
    <codeEditor name="ce"><math foo="1">x</math><bogus/></codeEditor>
    <p name="p">$ce</p>
expect:
    showsOf: [{ name: p, shows: '<math foo="1">x</math><bogus/>' }]
```

```yaml case
name: a reference that names nothing in its content is text, with no error
doenetML: |
    <codeEditor name="ce">a $nothing b</codeEditor>
    <p name="p">$ce</p>
expect:
    showsOf: [{ name: p, shows: a $nothing b }]
expectedFailures:
    js:
        ref: "#5070"
        reason: "an error at the reference, and an error box beside the code editor"
        fails:
            - 'after the load: unexpected error doenet-e0104 at "$nothing"'
```

```yaml case
name: a name written only in a code editor's content names nothing
principle: DIAGNOSTICS-2.7
doenetML: |
    <codeEditor><text name="t1">hello</text></codeEditor><p name="p">$t1</p>
expect: { showsOf: [{ name: p, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: $t1 }] }
expectedFailures:
    js:
        ref: "#5238"
        reason: "no error at the reference"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$t1"'
```

```yaml case
name: a selection in its content is text, and adds no variants to the document
doenetML: <codeEditor name="c"><selectFromSequence from="1" to="5"/></codeEditor><p name="p">$c.value</p>
expect: { showsOf: [{ name: p, shows: '<selectFromSequence from="1" to="5"/>' }], numVariants: 1 }
```

### codeEditor.bound: bound to a text, it shows it, and what is entered goes back to it

**Statement.** A code editor with `bindValueTo` shows the text it is bound to, and what the reader
enters goes back to it (INTERACTION-1.1, INTERACTION-1.2). An edit not entered in either stays in
that input. A code editor a change is written back to isn't marked changed (INTERACTION-1.8).

```yaml case
name: a code editor bound to a text input follows it, and what is entered goes back
doenetML: |
    <textInput name="ti" prefill="Hello!"/><codeEditor name="ce" bindValueTo="$ti"/>
    <p name="p">$ce|$ce.immediateValue|$ti</p>
expect: { showsOf: [{ name: p, shows: "Hello!|Hello!|Hello!" }] }
steps:
    - { do: editText, name: ti, value: Edit, expect: { showsOf: [{ name: p, shows: "Hello!|Hello!|Hello!" }] } }
    - { do: typeText, name: ti, value: New, expect: { showsOf: [{ name: p, shows: "New|New|New" }] } }
    - { do: editText, name: ce, value: Mine, expect: { showsOf: [{ name: p, shows: "New|Mine|New" }] } }
    - { do: typeText, name: ce, value: Again, expect: { showsOf: [{ name: p, shows: "Again|Again|Again" }] } }
```

```yaml case
principle: INTERACTION-1.8
name: a code editor a change is written back to isn't marked changed
doenetML: |
    <codeEditor name="c1"/><codeEditor name="c3" bindValueTo="$c1"/>
    <codeEditor name="c2" prefill="apple"/><codeEditor name="c4" bindValueTo="$c2.immediateValue"/>
    <p name="p">$c1.valueChanged $c3.valueChanged|$c2.valueChanged $c4.valueChanged|$c1|$c2</p>
expect: { showsOf: [{ name: p, shows: "false false|false false||apple" }] }
steps:
    - do: typeText
      name: c3
      value: x
      expect:
          showsOf: [{ name: p, shows: "false true|false false|x|apple" }]
          references:
              - { ref: $c1.immediateValueChanged, value: false }
    - { do: typeText, name: c4, value: cherry, expect: { showsOf: [{ name: p, shows: "false true|false true|x|cherry" }] } }
expectedFailures:
    js:
        ref: "#3631"
        reason: "a code editor a bound input writes to is marked changed"
        fails:
            - "after step 1 (typeText): p shows"
            - "after step 1 (typeText): $c1.immediateValueChanged is"
            - "after step 2 (typeText): p shows"
```

### codeEditor.read-only: `readOnly` refuses what the reader enters

**Statement.** A code editor with `readOnly` takes nothing the reader enters, whatever it is bound to.
A button or a change to what it is bound to still changes it, as with `disabled` (INHERITANCE-1.4). A
document a host shows read-only is INHERITANCE-1.4's too, not this attribute.

```yaml case
name: a readOnly code editor refuses what the reader enters, and a button or a bound value still changes it
principle: INHERITANCE-1.4
doenetML: |
    <codeEditor name="ce" readOnly prefill="a"/><updateValue name="u" target="$ce" newValue="b" type="text"/>
    <textInput name="ti" prefill="c"/><codeEditor name="cb" readOnly bindValueTo="$ti"/><codeEditor name="free" prefill="d"/>
    <p name="p">$ce $cb $free</p>
expect: { showsOf: [{ name: p, shows: "a c d" }] }
steps:
    - { do: typeText, name: ce, value: x, expect: { showsOf: [{ name: p, shows: "a c d" }] } }
    - { do: typeText, name: cb, value: y, expect: { showsOf: [{ name: p, shows: "a c d" }] } }
    - { do: typeText, name: free, value: z, expect: { showsOf: [{ name: p, shows: "a c z" }] } }
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "b c z" }] } }
    - { do: typeText, name: ti, value: e, expect: { showsOf: [{ name: p, shows: "b e z" }] } }
expectedFailures:
    js:
        ref: "#5237"
        reason: "what the reader enters is taken"
        fails:
            - "after step 1 (typeText): p shows"
            - "after step 2 (typeText): p shows"
            - "after step 3 (typeText): p shows"
            - "after step 4 (click): p shows"
```

## Properties

### codeEditor.properties: `value`, `immediateValue` and `text` are texts, and its attributes are what is written

**Statement.** `$ce.value`, `$ce.immediateValue` and `$ce.text` are texts (codeEditor.value).
`$ce.prefill` is its `prefill` (PROPERTIES-2.1). `$ce.showResults`, `$ce.readOnly` and
`$ce.showFormatter` are booleans, `false` where not written; `$ce.resultsLocation` is `bottom`
where not written. `width` and `height` are attributes only, not properties.

```yaml case
name: the properties of a code editor
doenetML: |
    <codeEditor name="ce" prefill="apple"/><codeEditor name="r" readOnly showResults resultsLocation="end"/>
    <p name="p">$ce.text|$ce.prefill|$ce.showResults $ce.readOnly $ce.showFormatter $ce.resultsLocation|$r.showResults $r.readOnly $r.resultsLocation</p>
expect: { showsOf: [{ name: p, shows: "apple|apple|false false false bottom|true true end" }] }
```

```yaml case
name: a code editor's width and height aren't properties
principle: DIAGNOSTICS-2.7
doenetML: |
    <codeEditor name="ce" width="300px" height="200px"/><p name="p">[$ce.width] [$ce.height]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }], diagnostics: [{ level: error, marks: $ce.width }, { level: error, marks: $ce.height }] }
expectedFailures:
    js:
        ref: "#5238"
        reason: "no error at the reference"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$ce.width"'
            - 'after the load: no error at "$ce.height"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a height that can't be read is an error at it
doenetML: <codeEditor height="abc"/>
expect:
    diagnostics: [{ level: error, marks: 'height="abc"' }]
expectedFailures:
    js:
        ref: "#4020"
        reason: "a warning, not an error"
        fails:
            - 'after the load: no error at "height=\"abc\""'
            - 'after the load: unexpected warning doenet-w0218 at "height=\"abc\""'
    cells:
        ref: "#4020"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "height=\"abc\""'
```

### codeEditor.initial-open-tab: `initialOpenTab` names the tab first shown, `first` by default, in any letter case

**Statement.** `initialOpenTab` is one of `first` (the default), `none`, `errors`, `warnings`,
`info`, `accessibility`, `responses` and `help`, read in any letter case (ATTRIBUTES-1.1), and
`$ce.initialOpenTab` is the one used, in lowercase (PROPERTIES-2.1). Another value is an error at
`initialOpenTab`, which is read as not written (ATTRIBUTES-1.1).

```yaml case
name: initialOpenTab in any letter case, first by default
doenetML: |
    <codeEditor name="a"/><codeEditor name="b" initialOpenTab="NONE"/><codeEditor name="c" initialOpenTab="Warnings"/><codeEditor name="d" initialOpenTab="help"/>
    <codeEditor name="e" initialOpenTab="ERRORS"/><codeEditor name="f" initialOpenTab="First"/><codeEditor name="g" initialOpenTab="info"/><codeEditor name="h" initialOpenTab="accessibility"/><codeEditor name="i" initialOpenTab="responses"/>
    <p name="p">$a.initialOpenTab $b.initialOpenTab $c.initialOpenTab $d.initialOpenTab $e.initialOpenTab $f.initialOpenTab $g.initialOpenTab $h.initialOpenTab $i.initialOpenTab</p>
expect: { showsOf: [{ name: p, shows: "first none warnings help errors first info accessibility responses" }] }
```

```yaml case
principle: ATTRIBUTES-1.1
name: an initialOpenTab that isn't one is an error at it, and is read as not written
doenetML: |
    <codeEditor name="d" initialOpenTab="bogus"/>
    <p name="p">$d.initialOpenTab</p>
expect:
    showsOf: [{ name: p, shows: "first" }]
    diagnostics:
        - { level: error, marks: initialOpenTab="bogus" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an invalid keyword is an info at the whole tag, not an error at the attribute"
        fails:
            - 'after the load: no error at "initialOpenTab=\"bogus\""'
            - 'after the load: unexpected info doenet-i0048 at "<codeEditor name=\"d\" initialOpenTab=\"bogus\"/>"'
```

## Open items

- **The results panel** (`showResults`, `resultsLocation`) and what it renders: not checked;
  `renders` doesn't describe a code editor.
- **The variants of its content**: not stated. A `<selectFromSequence>` in its content adds no
  variants to the document on the JavaScript core.
- **A newline after content written on one line**: not stated.
  `<codeEditor><selectFromSequence/></codeEditor>` holds `<selectFromSequence/>` and a newline on
  both cores, though no newline is written.
