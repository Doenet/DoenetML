# `<intComma>`

What an `<intComma>` makes: its number with the digits before the point grouped in threes, separated
by commas. This is a tag spec ([README](README.md)): each statement has an id from what it says, and
under it the cases that check it, run on the JavaScript core and the cells core.

## The value

### intComma.groups: the whole part's digits grouped in threes with commas

**Statement.** In a document in English, an intComma shows its number with a comma between each
group of three digits of its whole part, counted from the point: `1234567` is `1,234,567`. The digits after the point are kept
as written, and a minus sign stays in front (`-1234.5` is `-1,234.5`). A number below a thousand is
unchanged, and a blank stays a blank. Around another tag or a reference, it groups the number that
gives, as that tag rounds it (`<intComma><round>1234.567</round></intComma>` is `1,235`).

```yaml case
name: the whole part's digits grouped in threes
doenetML: <p><intComma>1234567</intComma> <intComma>12345678901</intComma> <intComma>999</intComma> <intComma>0</intComma></p>
expect: { shows: "1,234,567 12,345,678,901 999 0" }
```

```yaml case
name: the digits after the point are kept, and a minus sign stays in front
doenetML: <p><intComma>1234.5678</intComma> <intComma>-1000</intComma> <intComma>-1234.5</intComma> <intComma><math/></intComma></p>
expect: { shows: "1,234.5678 -1,000 -1,234.5 ＿" }
```

```yaml case
name: it follows its number
doenetML: <mathInput name="mi" prefill="1000"/><p><intComma>$mi</intComma></p>
expect: { shows: "[1000] 1,000" }
steps:
    - do: typeMath
      name: mi
      value: "2500000"
      expect: { shows: "[2500000] 2,500,000" }
```

```yaml case
name: around another tag or a reference, the number it gives
doenetML: <number name="n">1234567</number><p><intComma>$n</intComma> <intComma><round>1234.567</round></intComma> <intComma><sum>1000 234</sum></intComma> <intComma><round numDecimals="2">12345.678</round></intComma></p>
expect: { shows: "1234567 1,234,567 1,235 1,234 12,345.68" }
```

### intComma.language: the grouping follows the document's language

**Statement.** The grouping and the point follow the language the document is written in: with
`lang="es"` on the `<document>`, `25236501.35` is `25.236.501,35`, and with `lang="hi"` the digits
before the last three are grouped in twos, `2,52,36,501.35`.

```yaml case
name: a document in Spanish groups with points and a decimal comma
doenetML: <document lang="es"><p><intComma>25236501.35</intComma></p></document>
expect: { shows: "25.236.501,35" }
expectedFailures:
    cells:
        ref: "#3005"
        reason: "English grouping only, and lang on <document> is unsupported, an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<document lang=\"es\"><p><intComma>25236501.35</intComma></p></document>"'
```

```yaml case
name: a document in Hindi groups in twos before the last three digits
doenetML: <document lang="hi"><p><intComma>25236501.35</intComma></p></document>
expect: { shows: "2,52,36,501.35" }
expectedFailures:
    cells:
        ref: "#3005"
        reason: "English grouping only, and lang on <document> is unsupported, an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<document lang=\"hi\"><p><intComma>25236501.35</intComma></p></document>"'
```

