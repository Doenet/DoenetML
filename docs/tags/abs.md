# `<abs>`

What an `<abs>` makes: the absolute value of its content. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with the other operators on one value is the principles': given a list, it applies
to each entry (LISTS-1.9); a blank is kept as a part of a math (VALUES-2.3); an input bound to it
writes back the value it shows (INTERACTION-2.3). What it writes back when asked for a negative
value, or for an expression with no numerical value, is not stated yet.

## The value

### abs.value: the absolute value, or the expression when it has no numerical value

**Statement.** An abs of a number is its absolute value. A math with no numerical value stays an
expression, shown with the absolute value's bars.

```yaml case
name: the absolute value, or an expression
doenetML: <p><abs>-5.3</abs> <abs>-x</abs></p>
expect: { shows: "5.3 |-x|" }
```
