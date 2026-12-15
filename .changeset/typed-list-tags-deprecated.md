---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/v06-to-v07": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

The typed list tags (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`, `<pointList>`, `<vectorList>`, `<intervalList>`, `<tupleList>`) are deprecated: each is read as the `<list>` of its type (`<mathList>` as `<list type="math">`; `<tupleList>` as `<list type="math">`), with a warning (`doenet-w0267`). One that extends another list is read as `<list extend>` with no `type`, since an extend takes its type from its source; its warning says to write `<list type="math">$g</list>` to make a list from something that isn't a list. A list of points or vectors has no `numDimensions` of its own: `$l.numDimensions` is an error that suggests `$l[1].numDimensions`. They leave the schema, so the editor no longer suggests them; it reports the same warning, checks the tag as a `<list>`, and offers a quick fix that rewrites it. Messages about such a list name `<list>`, and its count is `numItems`.

The v0.6-to-v0.7 converter writes `<list type="…">` (or `<list extend>`) wherever it wrote a typed list tag, and writes a `<collect prop>` as a `<list>` of the prop's type holding a `<repeat>` over what is collected.

Part of #2678.
