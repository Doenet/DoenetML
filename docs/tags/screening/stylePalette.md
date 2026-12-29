# Screening: the `<stylePalette>` tests

Where each of the JavaScript core's `<stylePalette>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`stylePalette.md`](../stylePalette.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`stylePalette.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/stylePalette.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests read the JavaScript core's `selectedStyle`, the resolved style it sends the renderer;
the cases read the same styles through what a graph draws (`renders`), and a text's through its
`textColor` property, a color word.

## [`stylePalette.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/stylePalette.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 27 | selects a palette for the document | tag spec case | `stylePalette.palettes: each built-in palette restyles styles 1 and 2`, `stylePalette.palettes: a palette gives each part its colors in both themes, its line width and its fill` | okabeIto's style 1 marker color and line width, and style 2's color and square marker, read from `selectedStyle`; the cases read the same through `renders`. | internal |
| 57 | palette graphics reach the renderer at the opacity they were verified at | tag spec case | `stylePalette.palettes: each built-in palette restyles styles 1 and 2`, `stylePalette.palettes: a palette gives each part its colors in both themes, its line width and its fill`, `INHERITANCE-1.11: a point is drawn in style 1 by default` | A palette's lines and markers are opaque, the default palette's at 0.7 outside its section, as the principle case draws a point with no palette. | internal |
| 94 | selects a palette from inside setup | tag spec case | `stylePalette.scope: a palette in a setup, a problem and an aside` | A palette in the document's setup. | internal |
| 116 | palette scopes to its section; outside is unaffected | tag spec case | `stylePalette.scope: a palette styles its division, before or after it, and the divisions in it; not outside` | A section's palette styles its points, and not a sibling section's. | internal |
| 143 | palette selection resets ancestor styleDefinition overrides | tag spec case | `stylePalette.resets: a palette in a division leaves out the definitions around it; those in it and in its divisions apply over it, before or after` | A definition written directly in the document doesn't reach a section that selects a palette, and does reach a sibling section: the case's `s1.H` and `s2.D` (style 5, written so), and its style 1 in a setup. | internal |
| 173 | local styleDefinition applies on top of the palette | tag spec case | `stylePalette.resets: a palette in a division leaves out the definitions around it; those in it and in its divisions apply over it, before or after` | A definition in the palette's section changes one attribute; the rest is the palette's. | internal |
| 198 | subsection can select a different palette | tag spec case | `stylePalette.scope: a subsection's palette replaces its section's` | A subsection's palette replaces its section's. | internal |
| 231 | style numbers beyond the palette size cycle through the palette | tag spec case | `stylePalette.cycle: a style number past the palette's last style takes the style as many places back as the palette has styles` | okabeIto's style 10 is its style 2. | internal |
| 253 | cycling also applies inside a section that inherits the palette | tag spec case | `stylePalette.cycle: a style number past the palette's last style takes the style as many places back as the palette has styles` | The case's `s.R` is in a section that inherits the palette. | internal |
| 279 | without a palette, style numbers beyond the defaults keep the historical fallback | tag spec case | `stylePalette.default: <stylePalette/> selects the default palette; it leaves out the definitions around it, and cycles`, `INHERITANCE-1.11: a style number no style is defined for is drawn in the default style` | Style 10 with no palette is drawn in the default style, style 1's blue; the cases' `B` (style 8) and `P` (style 7). | internal |
| 298 | a styleDefinition for an out-of-range number seeds from the cycled palette entry | tag spec case | `stylePalette.cycle: a definition of a style past the palette's last starts from the style it cycles to` | A definition of okabeIto's style 10 starts from its style 2. | internal |
| 321 | an unknown palette name falls back to the default palette with a diagnostic | tag spec case | `stylePalette.name: an unknown palette is an error, and the default palette is selected` | The default palette is selected, with a diagnostic. The test checks today's info; the case expects the error DIAGNOSTICS-2.8 makes it, which both cores fail (#3072). | internal |
| 350 | palette names match case-insensitively | tag spec case | `stylePalette.name: a palette's name is read without case` | A name in other letter case selects the palette. | internal |
| 370 | a bare <stylePalette/> selects the default palette explicitly, so it still resets and cycles | tag spec case | `stylePalette.default: <stylePalette/> selects the default palette; it leaves out the definitions around it, and cycles` | `<stylePalette/>` leaves out a definition around it, written directly in the document as the test's is (the case's `s.E` and `F`, style 2), and a style past 6 cycles (the test's style 10 to 4, the case's 8 to 2). | internal |
| 399 | palette marker styles reach the renderer in JSXGraph's spelling | tag spec case | `stylePalette.palettes: a palette's styles draw markers in the palette's own shapes` | categorical's styles 5 to 7 are drawn as triangles pointing down, left and right, lowercased as `renders` reads them. | internal |
| 437 | unstyled text and math keep the canvas text color under any palette | open: needs a format feature | `the style of a value outside a graph`, `stylePalette.page-text: under a palette, unstyled text keeps the page's text color; text written in a style takes the palette's` | Unstyled text and math keep the page's color under a palette, and text in style 2, or in style 11 that cycles to 1, takes the palette's: the case reads each `textColor` property, a color word (`black`, `orange`), the `<m>` too. The test reads the text color drawn, `#b95b07`, categorical's text color for style 2, which is not its marker color, `#e7730c`, though both are `orange` in words: no case reads the color a text outside a graph is drawn in. It also reads the texts' line colors, which are sent but draw nothing in a text. | internal |
| 484 | a styleDefinition can still paint style 1's text on top of a palette | tag spec case | `stylePalette.page-text: under a palette, unstyled text keeps the page's text color; text written in a style takes the palette's` | A definition's text color over a palette reaches text written in that style, not unstyled text (the case uses style 3). | internal |
| 515 | style descriptions reflect the palette colors | principle case | `INHERITANCE-1.14: a palette's colors are described in words` | okabeIto's style 1, `#0072b2`, is described `blue`; the case also checks its style 2, `orange` where the default's is `red`, since style 1's word is `blue` with no palette too. |  |
| 533 | with multiple stylePalettes in a section, the last wins and the others warn | tag spec case | `stylePalette.one: of two palettes in a division, the last is selected, and the first is a warning` | The last palette is selected, and a warning marks the other. | internal |
| 560 | last-wins ordering follows document order across the setup boundary | tag spec case | `stylePalette.one: the order is the document's, a setup's palette among the others, before or after` | A palette in a setup, before one written directly, is the one ignored. | internal |
