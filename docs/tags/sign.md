# `<sign>`

What a `<sign>` makes: the sign of its content. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript
core and the cells core.

What it shares with the other operators on one value is the principles': given a list, it applies
to each entry (LISTS-1.9).

## The value

### sign.value: `-1`, `0` or `1`

**Statement.** A sign of a negative number is `-1`, of a positive number `1`, and of `0` it is `0`.

```yaml case
name: the sign of a negative number, a positive one and 0
doenetML: <p><sign>-5.3</sign> <sign>63</sign> <sign>0</sign></p>
expect: { shows: "-1 1 0" }
```
