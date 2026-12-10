# markup-text: placeholder text is drawn in the tick, and shown source is written back

Status: proposed 2026-12-10. Builds on ADR 0004 (a structural count is a
rebuild), ADR 0037 (draws are scope constants), ADR 0040 (a repeat's
declared item), ADR 0053 (text operators intern strings in the tick),
ADR 0059 (a copy shares a draw) and ADR 0091 (derived items).

## Context

The markup-text group brings nine tags to the cells core. Seven are
containers or flags the existing machinery already expresses
(`<delete>`, `<insert>`, `<givenAnswer>`, `<description>`,
`<annotations>`, `<annotation>`, `<cellBlock>`). Two need something new:

- `<lorem generateParagraphs|generateSentences|generateWords="n">` makes
  `n` random paragraphs, sentences or words. The current core's `Lorem`
  is a composite whose replacements are `<p>`s (paragraphs) or strings
  (sentences, words) drawn with the `lorem-ipsum` package from the
  component's variant RNG; `n` follows any value (`$mathInput`,
  `$s.sectionNumber`) and a change of `n` makes the text again.
- `<displayDoenetML>` shows its children's DoenetML source as a text
  (`requestComponentDoenetML`, trimmed and dedented). The cells core never
  sees the source string: it reads the normalized DAST.

## Decision

1. **`<lorem>` is a repeat of `<text>`s whose texts are drawn in the
   tick.** Its count is a structural cell (ADR 0004), the first of
   paragraphs, sentences and words given, read as a `<number>` reads a
   reference (a text the number it writes, a math its value), and none
   unless it is a whole number from 1 (`Number.isInteger(n) && n > 0`).
   Each item's value is one text operator, `SymKind::Lorem`, over the
   element's draw (ADR 0037, depending on nothing written, so an `extend`
   shares it, ADR 0059), the item's index, the unit (0 word, 1 sentence,
   2 paragraph) and the four bounds (defaults 4 to 8 sentences a
   paragraph, 4 to 8 words a sentence). It interns the string it makes, as
   every text operator does (ADR 0053), from a SplitMix64 stream seeded by
   the draw and the index (`program/lorem.rs`), over the `lorem-ipsum`
   package's 62 words, capitalized and with a period as that package
   does. So an item's text depends only on the variant, its place and the
   bounds: a rebuild for a new count keeps the items it had, as the
   current core's text "is kept until a parameter changes" when the value
   entered is the same.
2. **The items are derived (ADR 0091), and a bare copy is refused.** An
   `extend` and a clone in a copied container have the same text; `$l[2]`
   is the second item. A bare `$l` is `cells-uncopyable-type`, as a copy
   of every other repeat is: a copy aliases a table and makes no items.
3. **`<displayDoenetML>`'s value is its children written back from the
   DAST** (`compile/read/doenetml.rs`), then trimmed and dedented as
   `requestComponentDoenetML` does: a leading line break dropped, the last
   line break and the spaces after it dropped, the fewest leading spaces of
   the lines after the first (those with more than one other character)
   taken off. Elements the normalizer made (a tag starting with `_`) are
   left out; what the normalizer changed is written as it left it, and
   comments are gone. Its children are never made: a new type flag,
   `shows_source`, keeps the lint (`doenet-a0001`, ...) and the
   unread-attribute check out of them.
4. **`<description>` is a presentation child**, as `<label>` and
   `<shortDescription>` are (`is_presentation_child`): an input or a graph
   that holds one binds nothing to it, and its content computes as
   anywhere else.

## Consequences

- The text differs from the current core's for the same variant: the RNG
  and the draw are the cells core's, not `lorem-ipsum` over the variant
  RNG. A document that compares a lorem's text with a literal string
  holds only in one core.
- A paragraph is a `<text>` item (unit 2), not a `<p>`: the renderer
  draws each as a paragraph (the bridge sends `paragraphs`).
- `<displayDoenetML>` shows the normalized source: an attribute sugar
  expanded, a comment dropped, a self-closing tag written `<tag />`.
- `<annotation>`'s `text` and `speech` are literal; its `ref` is accepted
  but read by nothing, since the cells bridge draws no
  annotations.
