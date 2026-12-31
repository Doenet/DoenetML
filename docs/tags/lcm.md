# `<lcm>`

What a `<lcm>` makes: the least common multiple of its items. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that check
it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are (LISTS-2.5).

## The value

### lcm.value: the least common multiple of whole numbers, never negative

**Statement.** An lcm of whole numbers other than 0 is their least common multiple, a positive
number whatever their signs. An item with no numerical value gives `lcm(…)` of the items as written.

```yaml case
name: the least common multiple of two or three numbers, or an expression
doenetML: <p><lcm><number>135</number><number>81</number></lcm>|<lcm>135 81 63</lcm>|<lcm>x y z</lcm></p>
expect: { shows: "405|2835|\\operatorname{lcm}( x, y, z )" }
```

```yaml case
name: negative items give the same least common multiple
doenetML: <p><lcm><number>-135</number><number>81</number></lcm>|<lcm><number>135</number><number>-81</number></lcm>|<lcm><number>-135</number><number>-81</number></lcm>|<lcm>-135 81 63</lcm>|<lcm>135 -81 63</lcm>|<lcm>135 81 -63</lcm>|<lcm>-135 81 -63</lcm>|<lcm>-135 -81 -63</lcm></p>
expect: { shows: "405|405|405|2835|2835|2835|2835|2835" }
```
