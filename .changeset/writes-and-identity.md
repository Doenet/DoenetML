---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

Writes and identity: a write to `fixed` through a property or a list entry is refused, a drag that writes one value twice keeps the first write, and an unnamed answer keeps its `rootName` across a reload.

- **A write to `fixed` through a reference to a property is refused** (D65 decision 1, #2235). An input bound to the `fixed` of `<math extend="$m.value" name="r"/>`, `<math extend="$P.x" name="r"/>` or `<mathList extend="$P.xs" name="r"/>` fixed `m` or `P`, and one bound to that of `<number extend="$m.value" name="r"/>` or `<number extend="$ml[1]" name="r"/>` fixed `r`; each now snaps back and nothing changes, as one through `<math extend="$ml[1]"/>` already did. An `extend` made of another type (`<number extend="$m"/>`) fixed only itself; it now shares its source's `fixed` as any `extend` does. The rest is as before and now pinned by a test: an `extend` (and a component inside an extend of a container) shares its source's `fixed`, so the write goes to the source and can be undone; a `copy`, or a reference with `fixed` written on it, changes only itself; a `<sequence>`'s entries can't be unfixed.
- **A drag that writes one value twice keeps the first write, during the drag and on release** (D65 decision 2, #2257, #1510). For a point that is the first coordinate's, as it already was for a point that is not in a list. A point in a `<repeat>` or `<repeatForSequence>` made a list kept the last write instead: dragging `<point>($x, $x)</point>` to (3, 4) set `x` to 4, and now sets it to 3, as when the repeat is not a list. A `<rectangle width="$l" height="$l"/>` whose corner is dragged flashed between the two sizes and jumped on release; it now follows the width, so it is the same on every frame and on release. A rectangle whose height reads its width (`height="$R.width"`), dragged off the diagonal by its far corner, is now as wide as the drag, where it was as tall.
- **An answer with no name path is reported by its state id** (D65 decision 3, D30, #2365). The `rootName` on an `<answer>`'s or `<pretzel>`'s `submitted` event was `_id_` and the component's index for an unnamed answer, or one in an unnamed copy, and that index can change when a page is loaded again with saved work, splitting the answer's submissions between two ids. It is now the answer's state id (such as `/~a/4` or `/6|3`), the same on every load. Unnamed answers' event ids change from `_id_` and the index to the state id; named answers are unchanged. The viewer's answer response button now asks for responses by the same `rootName` (the DOM id of an unnamed answer is still `_id_` and its index).

Closes #2235, #2257, #2365.
