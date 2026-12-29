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
brackets, a blank in it included. A ceil with nothing in it is a blank, with no brackets (VALUES-1.2). A value within floating-point roundoff of a whole number counts
as that whole number, as a sequence's count does (CHOICES-2.5): the ceil of `-6999.999999999999`
is -7000. A value further from a whole number than roundoff is not moved: the ceil of
`4.0000000001` is 5. How much error is allowed for where a calculation has magnified it isn't
stated.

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

```yaml case
principle: CHOICES-2.5
name: a value within roundoff of a whole number counts as it, and one further away doesn't
doenetML: <p><ceil>-6999.999999999999</ceil>|<ceil>4.000000000000001</ceil>|<ceil>0.29*100</ceil>|<ceil>4.0000000001</ceil></p>
expect: { shows: "-7000|4|29|5" }
```

```yaml case
principle: VALUES-1.2
name: with nothing in it, it is a blank, and of a blank it is shown with its brackets
doenetML: <p>[<ceil/>] [<ceil><math/></ceil>]</p>
expect: { shows: '[＿] [\lceil ＿ \rceil]' }
expectedFailures:
    js:
        ref: "#5273"
        reason: "shown with its brackets"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5273"
        reason: "shown with its brackets"
        fails:
            - "after the load: shows"
```

