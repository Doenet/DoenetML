# A collect takes hide and maxNumber, a count counts items, and index operators compare by type

Status: proposed 2026-12-09. From the sweep-7 triage of the repeats,
lists, selects and samplers parity files. Adds attributes and readings
the current core has, under the upstream principles LISTS-1.1, LISTS-1.3 and
CHOICES-1.2; no new principle.

## Context

Of the 361 failing tests in these files, 106 write a retired typed list
tag (`<numberList>`, `<mathList>`, `<textList>`, `<booleanList>`), which
stay retired. Of the rest, most fail for reasons decided elsewhere
(draws are constants, ADR 0037; resample is skipped; a sampler's
`numToSelect` from another selection, ADR 0009) or for a missing
feature larger than a sweep (a copy or extend of a repeat). A few had
small, clear causes:

- `<collect hide>` and `<collect maxNumber>` were refused as unknown
  attributes. In the current core a collect's copies are hidden as their
  originals are unless the collect writes `hide`, and `maxNumber` caps how
  many it gathers.
- A hidden item of a list or a collect was still in its text, where the
  current core leaves it out (LISTS-1.1: a hidden component shows nothing).
- `<count>$r</count>` of a repeat or a collect counted it as one, where
  LISTS-1.3 has a repeat be "many things", which a count counts.
- `<argMin>`, `<argMax>`, `<indexOf>` and `<searchSorted>` refused texts
  and had no `type`, where the current core reads bare text as `<sort>`
  does and compares texts as text and booleans false before true.

## Decision

1. **A collect's `hide` decides its copies'.** Not written, each copy is
   hidden as its original is; written (a literal or one reference), it
   hides or shows them all (`Document::hidden_value`, and the bridge's
   `hiddenByHide`).
2. **A collect gathers at most `maxNumber`.** A literal number only, as how
   many it gathers is the document's structure; a reference is refused
   with a diagnostic. Where none of what it finds lies in a repeat, the
   graph's stand-ins are cut to it too; where some do, every iteration's
   are kept, and each build cuts its own (`ComponentType::gathered`).
3. **A hidden item is left out of a list's text** (LISTS-1.1, ADR 0071).
4. **A count of a repeat or a collect counts its items** (LISTS-1.3): each
   such operand of `<count>` adds its `count` prop
   (`PlanCtx::items_count`), the rest one each.
5. **Index operators compare by type.** They take `type`, and read bare
   text as `<sort>` does (`type`, else numbers when every piece is one).
   When any operand is a text they compare as text in the tick (ADR 0053),
   one new text instruction (`SymKind::TextFind`), the target read as a
   text; under `type="boolean"` as booleans, false before true. A
   `<searchSorted>`'s literal values are judged sorted by the comparison
   it will use, so `2 10` read as text is out of order and warned of.

## Consequences

- A collect inside a repeat whose `maxNumber` is smaller than what it
  finds keeps a stand-in per found component in the graph; only builds
  are cut.
- A list of several targets for `<indexOf>` or `<searchSorted>` stays
  refused, as does a target that is math under text comparison.
- Not done, and reported with the sweep: a copy or extend of a repeat or
  `<repeatForSequence>`, a repeat inside a copied container, a collect of
  containers (`componentType="p"`), and a sampler or selection whose
  `numToSelect` comes from another selection (upstream CHOICES-1.1 allows it,
  departing from ADR 0009).

2026-12-24 (#3848, CHOICES-1.3): a collect gathers what a case of a
`<conditionalContent>` holds only while the case is shown. Each case it
gathers through is a gate (`build::structure::Gate`): the build reads
whether it is open as it reads a repeat's count, and a tick that changes
one builds again. The template graph gathers from every case, and the
collect's count reads each gate. A case whose condition reads what is
gathered from it is a cycle at load. Tested by
`tests/collect_through_cases.rs`.
