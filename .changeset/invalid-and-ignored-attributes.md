---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

An attribute that can do nothing is an error, one that does nothing as written is a warning, and a tag placed where nothing uses it is reported.

- An attribute a tag doesn't have is the error `doenet-e0004` on a `copy`, `copyWithState` or `extend` too, as written plainly; it was the warning `doenet-w0187`, now retired. It is marked at the attribute, and the copy is still made. On a `<module>`, plainly, copied or extended, an attribute its `<moduleAttributes>` don't declare is `e0004` too (it was `doenet-w0168` on an extend, and nothing otherwise).
- An attribute the tag has that its mode doesn't read is a warning at the attribute, saying which modes read it (`doenet-w0217`): a sampler's `mean` with `type="uniform"`, `from` and `to` with `type="gaussian"`, a `<chart>`'s `bins` on a chart that isn't a histogram, `markers` on one that isn't a line chart, …
- `<proof>` no longer has `includeAutoNumber` and `includeAutoNumberIfNoTitle`, which did nothing on it: written, either is `e0004`.
- A `<row>` or `<column>` outside a `<matrix>` no longer takes `functionSymbols`, `referencesAreFunctionSymbols`, `splitSymbols` or `parseScientificNotation`, which it ignored: written, each is `e0004`. In a `<matrix>` they work as before.
- A size (`width`, `height`) written as something it can't read is warned of at the attribute: a unit it doesn't know (`300 furlongs`, which was read as pixels), a value that doesn't begin with a number (`wide`, which gave no size at all) and a negative size are ignored, with `doenet-w0218`, and the default size is used; a percentage past 100% is read as 100%, with `doenet-w0220`; and `em`, read as a multiple of 100% rather than of the font size, gets `doenet-w0219`. A unit is read in any case: `1 In` is an inch (it was read as 1 pixel). A size from a reference (`width="$w px"`, `width="$t"` with a `<text>`) is read by the same rules, as its value changes too, with no warning: one past 100% is 100%, and one it can't read gives the default size (a negative size was used as is, and `$w furlongs` gave no size, with an error). A `<text>` referenced as a size is read as the size it says (`5px`).
- A tag that only some parents use, placed where it is taken only as any content (a `<series>` in a `<section>`, also through a `<group>` or a `<repeat>`; an `<award>` or a `<legend>` outside an answer or a graph), is an invalid child (`doenet-w0107`), as it was already in a `<p>`. One referenced elsewhere is a definition and isn't reported: `<award name="aw">` at the top level used as `<award copy="$aw"/>` in an answer, or a `<group name="g">` of `<when>`s used as `<award>$g</award>`.
- **Breaking:** the `<constraints>` wrapper is removed. Write a point's constraints directly in it (`<point><constrainToGrid/></point>`). `<constraints>` is now an unknown tag (`doenet-e0002`): the point holding it is shown as that error (in a `<graph>`, the graph is), and the rest of the document loads.
- The overspecified-vector and -ray warnings (`doenet-w0007`, `doenet-w0005`) name the ignored attribute and what decides the value instead.
