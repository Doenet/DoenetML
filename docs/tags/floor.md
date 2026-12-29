# `<floor>`

What a `<floor>` makes: the largest whole number not above it. This is a tag spec ([README](README.md)): each statement has an
id from what it says, and under it the cases that check it, run on the JavaScript core and the
cells core.

What it shares with the other operators on one value is the principles': given a list, it applies
to each entry (LISTS-1.9); a blank is kept as a part of a math (VALUES-2.3).

## The value

### floor.value: the largest whole number not above it, or the expression when it has no numerical value

**Statement.** A floor of a value with a numerical value is the largest whole number not above it, an exact number or not
(`sqrt(2)`, `pi`). A math with no numerical value stays an expression, shown with the floor's
brackets, a blank in it included. A floor with nothing in it is a blank, with no brackets (VALUES-1.2). A value within floating-point roundoff of a whole number counts
as that whole number, as a sequence's count does (CHOICES-2.5): `0.29*100`, 28.999999999999996 in
floating point, has the floor 29. A value further from a whole number than roundoff is not moved:
the floor of `3.9999999999` is 3. How much error is allowed for where a calculation has magnified
it isn't stated.

```yaml case
name: the largest whole number not above it
doenetML: <p><floor>2.9</floor> <floor>-2.1</floor> <floor>5</floor> <floor>pi</floor> <floor>sqrt(2)</floor></p>
expect: { shows: "2 -3 5 3 1" }
```

```yaml case
name: a math with no numerical value stays an expression
doenetML: <p><floor>2x</floor> <floor><math/></floor></p>
expect: { shows: "\\lfloor 2 x \\rfloor \\lfloor ＿ \\rfloor" }
```

```yaml case
name: the floor of a quotient of a floor and a ceil, and an extend
doenetML: <setup><floor name="f1">55.3252326</floor><ceil name="c1">log(31)</ceil></setup><p>$f1 $c1 <floor name="f2">$f1/$c1</floor> <floor extend="$f2"/> <floor>2.1x</floor></p>
expect: { shows: "55 4 13 13 \\lfloor 2.1 x \\rfloor" }
```

```yaml case
principle: CHOICES-2.5
name: a value within roundoff of a whole number counts as it, and one further away doesn't
doenetML: <p><floor>0.29*100</floor>|<floor>3.999999999999999</floor>|<floor>3.9999999999</floor></p>
expect: { shows: "29|4|3" }
```

```yaml case
principle: VALUES-1.2
name: with nothing in it, it is a blank, and of a blank it is shown with its brackets
doenetML: <p>[<floor/>] [<floor><math/></floor>]</p>
expect: { shows: '[＿] [\lfloor ＿ \rfloor]' }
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

