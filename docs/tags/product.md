# `<product>`

What a `<product>` makes: the product of its items' values. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, a list among them is its entries, and a wrapper of several is one item it can't
use, an error at load at the tag (LISTS-2.5); whether it is a number or an expression, and what
`forceSymbolic`, `simplify` and `forceNumeric` do on it (VALUES-2.11).

## The value

### product.value: the product of the items, as a number or an expression

**Statement.** A product multiplies its items' values. Numbers give a number; items with no
numerical value give an expression of the product, as written (`x x+y` is `x (x + y)`). With
`expand`, the product is expanded, as a `<math>`'s `expand` does. No items is `1`, the
empty product: a warning at the product when the DoenetML shows it has no items (DIAGNOSTICS-2.2),
and nothing when a value leaves it none, since `1` is a product.

```yaml case
principle: [LISTS-1.6, LISTS-2.5, REFERENCES-2.4, VALUES-2.11]
name: numbers written as text, references side by side, a list or a product among them, and an extend
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number><math name="m">3</math></setup>
    <p><product name="t">3 17 1</product>|<product name="pn"><number>3</number><number>17</number><number>5-4</number></product>|<product>$a$b$c</product>|<product>$a $b $c</product>|<product>$m$b$c</product>|<product><list type="number">3 17 5-4</list></product>|<product name="w"><math>3</math><product><number>17</number><number>5-4</number></product></product>|<product name="en" extend="$pn"/></p>
expect:
    shows: "51|51|51|51|51|51|51|51"
    references:
        - { ref: $t.isNumber, value: true }
        - { ref: $pn.isNumber, value: true }
        - { ref: $w.isNumber, value: true }
        - { ref: $en.isNumber, value: true }
```

```yaml case
principle: [REFERENCES-2.4, VALUES-2.11]
name: items with no numerical value give an expression, in an extend too
doenetML: <p><product name="pv">x x+y x+y+z</product>|<product><math>x</math><math>x+y</math><math>x+y+z</math></product>|<product><list type="math">x x+y x+y+z</list></product>|<product name="ev" extend="$pv"/></p>
expect:
    shows: "x (x + y) (x + y + z)|x (x + y) (x + y + z)|x (x + y) (x + y + z)|x (x + y) (x + y + z)"
    references:
        - { ref: $pv.isNumber, value: false }
        - { ref: $ev.isNumber, value: false }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is 1, with a warning
doenetML: <p>a<product/>b|<product forceNumeric/>|<product forceSymbolic/></p>
expect:
    shows: "a1b|1|1"
    diagnostics:
        - { level: warning, marks: <product/> }
        - { level: warning, marks: <product forceNumeric/> }
        - { level: warning, marks: <product forceSymbolic/> }
expectedFailures:
    cells:
        ref: "#4235"
        reason: "a blank, not 1"
        fails:
            - "after the load: shows"
```

```yaml case
principle: VALUES-2.11
name: expand expands the product
doenetML: <p><product name="pe" expand>x x+y x+y+z</product>|<product expand><math>x</math><math>x+y</math><math>x+y+z</math></product>|<product expand><list type="math">x x+y x+y+z</list></product></p>
expect:
    shows: "x^{3} + 2 x^{2} y + x^{2} z + x y^{2} + x y z|x^{3} + 2 x^{2} y + x^{2} z + x y^{2} + x y z|x^{3} + 2 x^{2} y + x^{2} z + x y^{2} + x y z"
    references:
        - { ref: $pe.isNumber, value: false }
```
