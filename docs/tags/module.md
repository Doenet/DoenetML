# `<module>`

What a `<module>` does: it is a group of content written once and used again by copying it, with
attributes of its own, declared in its `<moduleAttributes>`, that each copy may set. This is a tag
spec ([README](README.md)): each statement has an id from what it says, `module.attributes`,
`module.types` or `module.undeclared`, and under it the cases that check it, run on the JavaScript
core and the cells core. An input shows as its value in brackets (`[2]`), as do the module's own
paragraphs in these cases, which print their attributes as `[$n $b]`.

What a module shares with other tags is stated by the principles, and their cases are not repeated
here:
- a `<module>`'s declared attributes are parameters: a copy sets them, and an extend can't, which
  is an error (PLACEMENT-1.3, COPIES-1.12);
- a supplied value replaces the default's whole value and keeps the default's other attributes, a
  reference in a supplied value resolves where the copy is written, a boolean written with no value
  or empty is true, a number written empty is a warning, and each copy makes its own random choices
  where `copyWithState` keeps the source's (PLACEMENT-1.3);
- a module attribute that names itself is an error (NAMES-1.5).

## Attributes

### module.attributes: each copy shows the module with its own attributes, the defaults where it sets none

**Statement.** A `<module>` shows its content where it is written, with each declared attribute it
writes, and the declared default for the rest; one written in a `<setup>` shows nothing there. Each
`<module copy>` shows the content again, with each declared attribute it writes, literally or as a
reference, and its source's value for the rest: the default, the value written on the definition,
or, for a copy of a copy, the earlier copy's. A value given by a reference changes as what it names
changes. Copies are independent of each other: an input in one copy is not the input in another.
`$c.n` reads a copy's attribute `n`, and `$c` shows the copy again, as a reference to any group does
(REFERENCES-1.2, REFERENCES-1.3). A component declared with the name of one of `<module>`'s own
attributes (such as `disabled`, `asList`, `isResponse`) is a warning at the declaration: the
built-in attribute wins, and the declared component keeps its default whatever a copy writes; the
warning is given whether or not anything writes the name.

```yaml case
name: a copy shows the defaults, or the values it sets
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><module copy="$m"/><module copy="$m" n="3" b="true"/>
expect: { shows: "[1 false] [3 true]" }
```

```yaml case
name: a value given by a reference changes with it
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><mathInput name="mi" prefill="2"/><module copy="$m" n="$mi"/>
expect: { shows: "[2] [2 false]" }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { shows: "[7] [7 false]" } }
```

```yaml case
name: copies are independent of each other
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><mathInput name="mi" prefill="$n"/><p>[$mi]</p></module></setup><module name="c1" copy="$m"/><module name="c2" copy="$m" n="2"/>
expect: { shows: "[1] [1] [2] [2]" }
steps:
    - { do: typeMath, name: c1.mi, value: "9", expect: { shows: "[9] [9] [2] [2]" } }
```

```yaml case
name: an attribute written on the definition replaces the default, for its copies too
doenetML: <module name="g" xmin="5"><moduleAttributes><number name="xmin">-10</number></moduleAttributes><p>[$xmin]</p></module><module copy="$g"/>
expect: { shows: "[5] [5]" }
```

```yaml case
name: a copy of a copy keeps the earlier copy's attributes
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><number name="k">2</number></moduleAttributes><p>[$n $k]</p></module></setup><module name="c" copy="$m" n="3"/><module copy="$c" k="4"/>
expect: { shows: "[3 2] [3 4]" }
```

```yaml case
name: a copy's attributes are read through its name
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><module name="c" copy="$m" n="4"/><p>{$c.n} {$c.b}</p>
expect: { shows: "[4 false] {4} {false}" }
```

```yaml case
name: a declared disabled is a warning, and keeps its default
doenetML: <module name="m"><moduleAttributes><boolean name="disabled">true</boolean></moduleAttributes><p>[$disabled]</p></module><module copy="$m" disabled="false"/>
expect:
    shows: "[true] [true]"
    diagnostics:
        - { level: warning, marks: <boolean name="disabled">true</boolean> }
expectedFailures:
    cells:
        ref: "#4226"
        reason: "no warning, and the copy sets the declared component"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<boolean name=\"disabled\">true</boolean>"'
```

```yaml case
name: a declared isResponse is a warning too, and keeps its default
doenetML: <module name="m"><moduleAttributes><text name="isResponse">d</text></moduleAttributes><p>[$isResponse]</p></module><module copy="$m" isResponse="x"/>
expect:
    shows: "[d] [d]"
    diagnostics:
        - { level: warning, marks: <text name="isResponse">d</text> }
expectedFailures:
    cells:
        ref: "#4226"
        reason: "no warning, and the copy sets the declared component"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<text name=\"isResponse\">d</text>"'
```

```yaml case
name: a declared built-in name is a warning even when nothing writes it
doenetML: <module name="m"><moduleAttributes><boolean name="disabled">true</boolean></moduleAttributes><p>[$disabled]</p></module><module copy="$m"/>
expect:
    shows: "[true] [true]"
    diagnostics:
        - { level: warning, marks: <boolean name="disabled">true</boolean> }
expectedFailures:
    js:
        ref: "#4256"
        reason: "no warning when nothing writes the name"
        fails:
            - 'after the load: no warning at "<boolean name=\"disabled\">true</boolean>"'
    cells:
        ref: "#4226"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<boolean name=\"disabled\">true</boolean>"'
```

```yaml case
name: a copy written in a setup is shown by a reference, and its attribute read
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>[$n]</p></module><module name="c" copy="$m" n="3"/></setup><p>{$c.n}</p>$c
expect: { shows: "{3} [3]" }
expectedFailures:
    cells:
        ref: "#4257"
        reason: "a bare reference to a module is an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$c"'
```

```yaml case
name: a copy inside a module passes its own attribute on
doenetML: <setup><module name="inner"><moduleAttributes><number name="x">0</number></moduleAttributes><p>[$x]</p></module><module name="outer"><moduleAttributes><number name="u">1</number></moduleAttributes><p>[$u]</p><module copy="$inner" x="$u+1"/></module></setup><module copy="$outer" u="5"/>
expect: { shows: "[5] [6]" }
```

## Types

### module.types: a supplied value is read as the declared attribute's type

**Statement.** A value a copy supplies is read as a built-in attribute of the declared component's
type (PLACEMENT-1.3, ATTRIBUTES-1.1):
- a `<boolean>` is `true` or `false`, written with no value or empty (`b=""`) `true` (PLACEMENT-1.3,
  which has the cases), or given by a reference;
- a `<number>` is a number, or an expression that reads as one (`n="$a+1"`); text that isn't one is
  an error at the attribute, with an error box, and the module is made as if the attribute weren't
  written (DIAGNOSTICS-2.8, DIAGNOSTICS-1.2); written empty (`n=""`) it is read as not written, with
  a warning at the attribute (PLACEMENT-1.3, which has the case);
- a `<text>` is the text written, and written empty (`t=""`) is the empty text, with no diagnostic,
  since an empty text is a value (VALUES-2.4);
- a list, `<list>`, `<list type="number">` or the deprecated `<numberList>` (a warning where it is
  declared), is the list written, which replaces the default, and written empty is the empty list,
  with no diagnostic, since the module can't know whether its content has a use for one;
- a `<label>` is the label's text.

Any other type that takes one value (a `<math>`, a `<point>`) written empty is read as not written,
with a warning, as a number is (PLACEMENT-1.3); no case checks one. What a `<label>` written empty
gives is open: it is text-like, but no decision covers it.

```yaml case
name: a boolean is as written, or from a reference
doenetML: <setup><module name="m"><moduleAttributes><boolean name="b">false</boolean></moduleAttributes><p>[$b]</p></module></setup><booleanInput name="bi"/><module copy="$m" b="true"/><module copy="$m" b="$bi"/>
expect: { shows: "[false] [true] [false]" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] [true] [true]" } }
```

```yaml case
name: a number may be an expression that reads as one, and follows its references
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>[$n]</p></module></setup><mathInput name="a" prefill="2"/><module copy="$m" n="$a+1"/>
expect: { shows: "[2] [3]" }
steps:
    - { do: typeMath, name: a, value: "5", expect: { shows: "[5] [6]" } }
```

```yaml case
name: a text written empty is the empty text
doenetML: <setup><module name="m"><moduleAttributes><text name="t">d</text></moduleAttributes><p>[$t]</p></module></setup><module copy="$m" t=""/>
expect: { shows: "[]" }
expectedFailures:
    cells:
        ref: "#4214"
        reason: "an error at the whole tag, with a box, and the default kept"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0072 at "<module copy=\"$m\" t=\"\"/>"'
```

```yaml case
name: a number that isn't one is an error, and the default is kept
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><module copy="$m" n="abc"/>
expect:
    shows: "[1 false] ⟦⟧"
    diagnostics:
        - { level: error, marks: n="abc" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the number is NaN, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "n=\"abc\""'
    cells:
        ref: "#4208"
        reason: "the number is NaN, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "n=\"abc\""'
```

```yaml case
name: a list replaces the default, and is read through the copy
doenetML: <setup><module name="m"><moduleAttributes><list type="number" name="vals">1 2</list></moduleAttributes><p>[$vals]</p></module></setup><module name="c" copy="$m" vals="3 4 5"/><p>{$c.vals} {$c.vals[2]}</p>
expect: { shows: "[3, 4, 5] {3, 4, 5} {4}" }
expectedFailures:
    cells:
        ref: "#4206"
        reason: "the supplied list is appended to the default"
        fails:
            - 'after the load: shows'
```

```yaml case
name: a list written empty is the empty list
doenetML: <setup><module name="m"><moduleAttributes><list type="number" name="vals">1 2</list></moduleAttributes><p>[$vals]</p></module></setup><module copy="$m" vals=""/>
expect: { shows: "[]" }
expectedFailures:
    cells:
        ref: "#4206"
        reason: "an empty list is refused, with an error at the module, and the default is kept"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0072 at "<module copy=\"$m\" vals=\"\"/>"'
```

```yaml case
name: a text list and a numberList replace their defaults too
doenetML: <setup><module name="m"><moduleAttributes><numberList name="nl">1 2</numberList><list name="l">a b</list></moduleAttributes><p>[$nl] [$l]</p></module></setup><module copy="$m" nl="7" l="z"/>
expect:
    shows: "[7] [z]"
    diagnostics:
        - { level: warning, marks: <numberList name="nl">1 2</numberList> }
expectedFailures:
    cells:
        ref: "#4206"
        reason: "the supplied list is appended to the default"
        fails:
            - 'after the load: shows'
```

```yaml case
name: a label is the label's text, and is read through the copy
doenetML: <setup><module name="m"><moduleAttributes><label name="lab">Default</label></moduleAttributes><p>[$lab]</p></module></setup><module copy="$m"/><module name="c" copy="$m" lab="New one"/><p>{$c.lab}</p>
expect: { shows: "[Default] [New one] {New one}" }
expectedFailures:
    cells:
        ref: "#4207"
        reason: "the label attribute is refused, and the default is kept"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<module name=\"c\" copy=\"$m\" lab=\"New one\"/>"'
```

## Undeclared attributes

### module.undeclared: an attribute the module doesn't declare is an error

**Statement.** An attribute a `<module>` copy writes that the module doesn't declare is an error at
the attribute, and the copy is made as if it weren't written, with an error box after it
(DIAGNOSTICS-2.8, DIAGNOSTICS-1.2).

```yaml case
name: an undeclared attribute is an error at the attribute
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><module copy="$m" bogus="1"/>
expect:
    shows: "[1 false] ⟦e0004⟧"
    diagnostics:
        - { level: error, marks: bogus="1", code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box"
        fails:
            - 'after the load: shows'
    cells:
        ref: "#3075"
        reason: "the error marks the whole tag"
        fails:
            - 'after the load: no error at "bogus=\"1\""'
            - 'after the load: unexpected error doenet-e0004 at "<module copy=\"$m\" bogus=\"1\"/>"'
```
