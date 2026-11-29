---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<list>` tag for every list, and lists that always merge a math holding a list. These are breaking changes for documents that relied on the old behavior:

- **`<list>` is the one tag for a list.** Its entry type is decided when the document loads: from `type` (`math`, `number`, `text`, `boolean`, `point`, `vector` or `interval`, written exactly), else from the components in it (`<list>$P $Q</list>` of points is a list of points, with text beside them read as points), else math for text alone (`<list>1, 2, 3</list>`). A `<list>` made with `extend` or `copy` takes the type of what it is made from: `<list extend="$P.xs"/>` is a list of maths and `<list extend="$poly.vertices"/>` a list of points. It then behaves as the typed list of that type (`<mathList>`, `<pointList>`, …): its index, `unordered`, `maxNumber`, writing back, the math parsing attributes (`splitSymbols`, `functionSymbols`, …) of a math list, the number display attributes, and dragging an entry of a list of points or vectors. The typed tags still work.
- **Errors at load for a `<list>`:** items of more than one type (a `<point>` and a `<text>`, or a `<math>` in a `<list type="text">`) are `doenet-e0076`; an attribute its type doesn't take (`displayDigits` on a list of texts, `splitSymbols` on a list of numbers) is `doenet-e0004`. A `<list>` counts its entries only with `numItems`: `$l.numComponents`, `$l.numValues` and `$l.numPoints` are errors suggesting `$l.numItems`, as is a property it doesn't have (`$l.xs` of a list of maths); the typed tags keep `numComponents` and `numValues`. A `type` naming no type of list is ignored with a warning, and an `<li>` written directly in a `<list>` is left out with a warning suggesting `<ul>` or `<ol>` (`doenet-w0212`).
- **`<tupleList>` is a math list,** whose text is split into tuples as a math list's is, and an `<orbitalDiagram>` reads its text as a math list.
- **Messages name `<list>`.** A message about a property of several values (`$P.xs`) names `<list extend="$P.xs"/>`, and one about a `<repeat>` made from a reference through a `<conditionalContent>` (`<repeat extend="$cc.r"/>`, `doenet-e0071`) suggests `<list extend="$cc.r"/>`.
- **A math whose value is a list is always merged into a list of maths or numbers,** and `mergeMathLists` is removed: `<mathList>a <math>b,c,d</math></mathList>` has four entries, as `<mathList>a b,c,d</mathList>` does; it had two unless `mergeMathLists` was written or the math was the only child. A tuple (`(1, 2)`) is still one entry. An entry whose value becomes a list as the reader types (a `<mathInput>` holding `1,2`) adds entries.
- **An entry is placed by the counts of the children before it, not their values,** so an entry can read an earlier entry of its own list beside a `<sequence>` or another list: `<mathList name="l"><math>3</math><math simplify>$l[1]+1</math></mathList>` is `3, 4`. A child after an entry whose count follows its value (a `<mathInput>`) and reads that entry is a circular-dependency error (`doenet-e0005`) where it is written.
- **An entry of a `<pointList>` or `<vectorList>` reads only its own child,** so a `<point>` in a `<pointList>` holding a `<math>` that reads `$pl[1].x` works; it was `doenet-e0005`.
