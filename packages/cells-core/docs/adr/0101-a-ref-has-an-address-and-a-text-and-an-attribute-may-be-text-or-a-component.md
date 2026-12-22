# A ref has an address and a text, and an attribute may be text or a component

Status: proposed 2026-12-03. Sweep 6, content and display. Follows ADR
0040 (an attribute that names a component), ADR 0053 (text a join makes)
and ADR 0075 (a label's children joined). The current core's rules are
`Ref.js`.

## Context

The parity tests read a `<ref>`'s `url` and `linkText` (`$r.url`, a
cross-reference's text in a cascade) and, for a `doenet:` address, its
`activityId` and `activityUrlPostfix`. The cells core had `<ref>` as a
container with `to` passed to the renderer as written and no props, so
every such read was a missing prop. `to` is either an address as text
(`https://doenet.org`, `doenet:abc?x`) or one reference to a component
(`$sec`), and no attribute kind held either one.

## Decision

1. **An attribute may be text or one reference to a component**
   (`AttrKind::Link`, `LinkAttr`): one bare reference with no prop is
   planned as `AttrKind::Component`'s is (an error when it names a prop);
   anything else is its literal text. A planner reads which.
2. **A `<ref>` has an address and a text, settled when compiled**, as
   given text values (no student's action writes them):
   - `url` is `#` and the name the reference spells for a component,
     else `to` as written, else `#`;
   - `activityId` and `activityUrlPostfix` split a `doenet:` address
     after its activity (`doenet:abc?x` is `abc` and `?x`), else empty;
   - `linkText` is its children's text joined (as a label's, ADR 0075),
     else the title of the component it names (its `title` prop, read by
     reference), else its address; `???` when that leaves nothing, as the
     current core's.
   It shows in text as `linkText`, and has no default prop: a bare
   reference to it copies the link.

## Considered options

- *Keep `to` a presentation attribute and compute the address in the
  bridge.* The text is read by DoenetML (`$r.linkText`) and the tests
  read the address as state, so it belongs in the core.
- *A component attribute only.* An address as text would then be an
  error, and most `<ref>`s are written so.

## Consequences

- The renderer still draws the link from `to` as written (the bridge's
  contract is unchanged).
- A ref to an equation shows `???`, where the current core's shows its
  tag (`(1)`): equation numbers are not cells here (ADR 0044), which is
  left open. Children whose text is empty count as no children (the
  current core's shows `???` for them).

## Migration

- *Done 2026-12-03:* `AttrKind::Link`, `<ref>`'s four props
  (`components/containers/reference.rs`), the parity adapter's readers;
  tested by `tests/named_gaps_content.rs`.
