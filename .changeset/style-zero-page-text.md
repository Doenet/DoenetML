---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Style 0 is the page's text. This is a breaking change in what authors see:

- **Labels on unstyled objects take style 1's text color.** A `<label>` on a point, curve, line, polygon or other graphical object with no `styleNumber` is drawn in style 1's text color (blue in the default palette, `#2963FF`, and `#92B4FF` in dark mode), not black. A label takes its object's style, written or default; a `styleNumber` written on the `<label>` wins.
- **`styleNumber="1"` written on text now colors it** in style 1's text color.
- **A graphical object drawn as text is in the text color around it.** Outside a graph, a `<point>`'s coordinates, a `<vector>`, a `<line>`'s equation, an `<angle>` or a `<function>`'s formula (also `$f`, `<derivative>`, `<piecewiseFunction>` and the other function operators) is shown in the text color of its container's style, as a `<text>` there would be, and its own `styleNumber` doesn't color it. So are the entries of a list of points or vectors. Before, `<p><point styleNumber="3"/></p>` was style 3's color; now it is the page's text color, with an info (`doenet-i0067`) that says to wrap it in `<text styleNumber="3">` to color it. A reference `$P` in prose to a styled point in a graph is likewise the container's text color (a `<p>`'s, or a `<group>`'s around it), not the point's, and gets no info. In a graph nothing changes: the object and its label are in the object's style. A graphical object's `styleNumber` is still 1 by default, in a graph or in prose.
- **`styleNumber="0"` on a graphical object is an error** (`doenet-e0108`): style 0 draws no graphics, and the object is drawn in style 1. A `styleNumber="0"` set around a graphical object stops there: `<section styleNumber="0"><graph><point/></graph></section>` draws the point in style 1. A 0 that reaches a graphical object through a reference (`<point styleNumber="$n"/>`) is read as if `styleNumber` weren't written, with an info (`doenet-i0048`) at it while the value is 0, or a warning when the DoenetML decides the 0.
- **Unstyled text is unchanged.** Text, math and every other component that isn't a graphical object, with no `styleNumber` written on it or around it, is style 0, the page's text: black, and white in dark mode, in prose and in a graph alike. `$t.styleNumber` of unstyled text is now `0` (it was `1`). `styleNumber="0"` returns a component inside a styled container to the page's text. Graphical objects, functions, charts and buttons still default to style 1, wherever they are. A style that states no text color of its own, such as one a `<styleDefinition>` adds beyond the palette with only a line color, shows the page's text color.
- **A palette restyles styles 1 and up.** Style 0 isn't part of any palette, so `<stylePalette>` and a reader's palette change graphs and text written with a style number, never unstyled text. An author can't redefine style 0: `<styleDefinition styleNumber="0">` is an error (`doenet-e0107`); before, it was read as style 1.
- **The editor's style hints follow the same defaults.** The help for a style attribute and the style breakdown of `styleNumber` read text, math and other non-graphical tags as style 0, graphical objects, functions, charts and buttons as style 1, a 0 around a graphical object as stopping there, and a `<label>` as its object's style.

Part of #2695.
