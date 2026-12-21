# A value shows rounded by its display settings, and hides by its own `hide`

Status: proposed 2026-11-24. From the sweep-3 triage of the wrong values
in the copying, `<math>`, `<mathInput>` and `<answer>` tests. Follows ADR
0058 (display settings are props; its open item on a setting taken from a
sole child), ADR 0024 (a reference presents as its referent) and ADR
0046 (missing shows as the blank).

## Context

The largest single cause of a wrong value in those files was rounding.
The current core writes a `<number>`'s and a `<math>`'s `text`, and its
`valueForDisplay`, rounded by the number-display settings
(`utils/numberDisplay.js`: 3 significant digits and at least 2 decimals by
default), and a paragraph's text is its children's texts, so `<p>$n</p>`
shows `5.12` for `5.123456`. The cells core rounded only a math's LaTeX
(the bridge's `mathLatex`, ADR 0058): its own text (`rendered_text`, what
a container's `text` reads) printed every number to ten significant
digits, the bridge drew a `<number>` the same way unless it had
`displayDecimals`, and the parity adapter read `valueForDisplay` as the
value. ADR 0058 left a setting taken from a sole child open
(`<number>$n</number>` shows as `n` does).

The second cause was `hide` on a value: `<math name="xy" hide>x+y</math>`
(or an `<m>`),
the answer key the answer tests write, was refused as an attribute
nothing reads, so the `<math>` became an error and the answer compared
against the missing value; `<text hide>` likewise.

## Decision

1. **The core's text rounds.** A type that declares the display settings
   (`<number>`, `<math>`) shows its value in text rounded and written by
   them, as the current core's `text` (`sym::Display::text`,
   `number_text`). The settings are resolved by ADR 0058's rule, the
   nearest of the component and its referents writing each, digits and
   decimals together, now also in the core (`Document::display_settings`,
   `document/display.rs`), since the text the core composes for a
   container needs them; the bridge keeps its own walk for LaTeX
   (`contracts.ts`, `displaySettings`), the same rule. The core exports
   the settings, the rounded text and the rounded value
   (`display_settings`, `display_text`, `display_ast`,
   `number_display_text`, `number_display_value`); the bridge draws a
   `<number>` with the rounded text (`Reads.numberText`), and the parity
   adapter reads `text`, `valueForDisplay` and the settings through them.
2. **A sole child's settings.** An element that writes a setting neither
   itself nor through its coupled one (digits with decimals) and whose
   children are one bare reference (`<number>$n</number>`: no text beside
   it, no index, no prop) to a component whose type has the setting takes
   that setting by reference (`plan_display`, `sole_child_setting`), as
   the current core's `childGroupsIfSingleMatch`. An operand is no sole
   child: `<number>$n+1</number>` and `<number>2$n</number>` take the
   defaults.
3. **A value's `hide` is a presentation setting.** `<number>`, `<math>`,
   `<text>`, and the containers `<p>`, `<m>` and `<md>`/`<me>`, declare `hide`, planned as a display setting is
   (`PropFrom::Display`): written bare or `true` on, `false` off, or a
   reference a tick may change, and not given (NaN) without the
   attribute. A reader takes it from the nearest of the component and its
   referents that gives it (`hiddenByHide` in the bridge,
   `Document::hidden_value` in the core), so an extend of a hidden value
   is hidden unless it says `hide="false"`, and a bare reference, which
   aliases its referent's cells, is hidden with it, as the current core's
   copies are. A hidden value is not drawn and is not in its parent's
   text; its own text is unchanged.

## Consequences

- `text`, `valueForDisplay` and the drawn `<number>` agree with the
  current core's rounding (`document/display.rs` tests, the bridge
  test). A number in a container's text is rounded as it is drawn.
- Each `<number>`, `<math>`, `<text>`, `<p>`, `<m>` and `<md>` has one
  more prop, `hide`,
  a constant NaN cell unless written; the spec cost snapshots of the
  types that hold numbers count it.
- The core resolves the display settings twice over, once in Rust for
  its text and once in the bridge for LaTeX, by one rule.

## Not done, and why

- **A lowered `<math>` reads as its number.** `<math>$n+1</math>` with `n`
  a number is lowered to a numeric chain (ADR 0005), so its value is `6`
  where the current core's is the expression `5 + 1`, unsimplified
  (`$a/4` is `-0.75`, not `-3/4`). Showing the expression would mean
  instantiating it on every change (ADR 0046 decision 6 does so only
  while the value is missing). A question for the maintainers: keep the
  number, or keep the expression for a math that is not simplified.
- **A setting given by an expression** (`displayDigits="2+2"`) is not
  evaluated, and a setting written but not a number
  (`displayDigits="bad"`, or `$n` holding `x`) is not given, so the
  referent's or the default applies, where the current core shows all
  digits (ADR 0058's rule that a NaN cell writes nothing).
- **The settings of a point, an operator and a `<mathInput>`**, still not
  props: `<math extend="$P.x"/>` does not take the point's digits, and a
  `<math>$mi</math>` not the input's.
- `hide` on the other types (the lists, the inputs, the other
  containers).

## Migration

- *Done 2026-11-24:* decisions 1 to 3; ADR 0058's open item on a setting
  taken from a sole child (its first part: a reference child; a setting
  of a point or an operator is still open).
- *Sweep 5, 2026-11-30 (repeats and lists triage):* a list's entries in
  the core's text round by their display settings, resolved through the
  entry's row and its referents and then the list it is an entry of, so
  a list's settings fill in what an authored entry does not write
  (`Document::entry_list`, the bridge's `settingsChain`); a math value
  (a row, `$P.x`) shows rounded as the bridge draws it. The value lists
  declare `hide` as a display setting (decision 3). Left: a reference
  among a list's children (`<numberList>$s[1]</numberList>`) and a
  sorted entry do not take their source's settings, since a made row
  keeps no record of its source; an authored `<math>` in a
  `<mathList>` is no row (its type is not the row's), so its own
  settings are not read.
- *Sweep 6, 2026-12-03:* a `<repeat>`'s `hide` may be one reference a
  tick changes (`hide="$h"`), as well as a literal, and a
  `<repeatForSequence>` declares `hide` as a display setting: hidden,
  either shows nothing of what it holds. Any other `hide` is still not
  read (ADR 0021).
- *Sweep 7, 2026-12-09:* a copy of a prop and a reference to one in text
  show by the prop's owner's settings after their own, and a point's and
  a vector's text round (ADR 0107). The settings of an operator and a
  `<mathInput>` are still open.
- *2026-12-16:* the inputs (`<mathInput>`, `<textInput>`,
  `<booleanInput>`, `<choiceInput>`, `<numberInput>`, `<slider>`,
  `<fractionInput>`, `<matrixInput>`) declare `hide` as a display
  setting. A component made from its referent's value or a prop of it,
  of another type (`$mi` of an input read as a math, a tag made from
  `$t.value`), takes no `hide` from it: a value copy does not alias it,
  and the walk through referents stops there (`Document::hidden_value`,
  the bridge's `hiddenByHide`), so it shows wherever it is
  (INHERITANCE-1.5); an extend, of the referent's type, keeps it. `hide`
  is a boolean prop (`$t.hide` shows `true`). Where the source names
  `hide` in a reference (`bindValueTo="$p.hide"`), a literal or unwritten
  `hide` is a value a request may set (a given leaf, not given to start),
  as `fixed` is (ADR 0087): a change through a bound input lands on the
  element that writes it, or on the referent an extend that writes none
  aliases (ATTRIBUTES-2.3, ATTRIBUTES-2.4).
- *2026-12-17:* **every type a tag makes has `hide`** (#2982, the `hide`
  half; INHERITANCE-1.5, INHERITANCE-2.4). A type that declares no `hide`
  of its own gets one from `component!`: a display setting
  (`define::AUTO_HIDE`), after its declared props and before the flags
  that hold it (ADR 0087), planned like any declared one. Before this,
  `hide` was an unread attribute (ADR 0021) on 229 types, among them
  `<graph>`, `<group>`, `<answer>`, the shapes and the inline markup, so
  `<line hide>` was an error. Left out: the document, which the schema
  gives no `hide`, a type the builder makes, and a part its owner plans
  (a `<case>`, an `<award>`, a constraint), whose ports are the owner's.
  **An unwritten `hide` takes no slot.** It is not given (NaN), which the
  dead cell holds too, so a renderer reading it is no reason to keep it:
  the live walks (`define::live_nodes`, the build's `live_roots`) do not
  root a rendered `hide` whose plan is a plain NaN constant, and it is
  then elided (ADR 0123) unless something else reads it. Nor is it an
  output (`output_bits`). This holds for the types that declare `hide`
  too. Without it the slot cost the long session 3 pages over the 100
  loads of `sir.doenet`; with it the session is as before, and one
  snapshot (`check_work`) keeps a constant less. The `hidden` prop,
  which ORs the containers' `hide`, is still open.
