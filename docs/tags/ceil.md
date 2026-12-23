# `<ceil>`

What a `<ceil>` makes: the smallest whole number not below it. This is a tag spec ([README](README.md)): each statement has an
id from what it says, and under it the cases that check it, run on the JavaScript core and the
cells core.

What it shares with the other operators on one value is the principles': given a list, it applies
to each entry (LISTS-1.9); a blank is kept as a part of a math (VALUES-2.3).

## The value

### ceil.value: the smallest whole number not below it, or the expression when it has no numerical value

**Statement.** A ceil of a value with a numerical value is the smallest whole number not below it, an exact number or not
(`sqrt(2)`, `pi`). A math with no numerical value stays an expression, shown with the ceil's
brackets, a blank in it included.

```yaml case
name: the smallest whole number not below it
doenetML: <p><ceil>2.1</ceil> <ceil>-2.1</ceil> <ceil>5</ceil> <ceil>sqrt(2)</ceil> <ceil>pi</ceil></p>
expect: { shows: "3 -2 5 2 4" }
```

```yaml case
name: a math with no numerical value stays an expression
doenetML: <p><ceil>x</ceil> <ceil><math/></ceil></p>
expect: { shows: "\\lceil x \\rceil \\lceil ＿ \\rceil" }
```

```yaml case
name: the ceil of a quotient of a ceil and a floor, and an extend
doenetML: <setup><floor name="f1">55.3252326</floor><ceil name="c1">log(31)</ceil></setup><p><ceil name="c2">$c1/$f1</ceil> <ceil extend="$c2"/> <ceil>-3.2y</ceil></p>
expect: { shows: "1 1 \\lceil -3.2 y \\rceil" }
```
