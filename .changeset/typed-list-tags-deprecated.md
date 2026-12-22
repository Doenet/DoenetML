---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

The typed list tags (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`, `<pointList>`, `<vectorList>`, `<intervalList>`, `<tupleList>`) are deprecated: each is read as the `<list>` of its type (`<mathList>` as `<list type="math">`; `<tupleList>` as `<list type="math">`), with a warning (`doenet-w0267`). One that extends another list is read as `<list extend>` with no `type`, since an extend takes its type from its source; its warning says to write `<list type="math">$g</list>` to make a list from something that isn't a list. A list of points or vectors has no `numDimensions` of its own: `$l.numDimensions` is an error that suggests `$l[1].numDimensions`. They leave the schema, so the editor no longer suggests them; it reports the same warning, checks the tag as a `<list>`, and offers a quick fix that rewrites it. Messages about such a list name `<list>`, and its count is `numItems`. A typed list tag written in another case (`<mathlist>`) is still an unknown tag; its error now suggests the `<list>` to write (`<list type="math">`), not the deprecated tag. The reference pages' attribute and property lists and the editor's help panel show a type that was a typed list as what it is, such as "list of points" for a `<polygon>`'s `vertices`, not `pointList`.

In a `<list>` with `type`, a reference written inside an entry's brackets (`($mi, 5)` in a list of intervals, `⟨$x, 1⟩` in a list of vectors) is part of that entry, not an entry of its own.

Part of #2678.
