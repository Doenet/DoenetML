# `<gcd>`

What a `<gcd>` makes: the greatest common divisor of its items. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that check
it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are (LISTS-2.5).

## The value

### gcd.value: the greatest common divisor of whole numbers, never negative

**Statement.** A gcd of whole numbers is their greatest common divisor, a positive number whatever
their signs. An item with no numerical value gives `gcd(…)` of the items as written.

```yaml case
name: the greatest common divisor of two or three numbers, or an expression
doenetML: <p><gcd><number>135</number><number>81</number></gcd>|<gcd>135 81 63</gcd>|<gcd>x y z</gcd></p>
expect: { shows: "27|9|\\operatorname{gcd}( x, y, z )" }
```

```yaml case
name: negative items give the same greatest common divisor
doenetML: <p><gcd><number>-135</number><number>81</number></gcd>|<gcd><number>135</number><number>-81</number></gcd>|<gcd><number>-135</number><number>-81</number></gcd>|<gcd>-135 81 63</gcd>|<gcd>135 -81 63</gcd>|<gcd>135 81 -63</gcd>|<gcd>-135 81 -63</gcd>|<gcd>-135 -81 -63</gcd></p>
expect: { shows: "27|27|27|9|9|9|9|9" }
```
