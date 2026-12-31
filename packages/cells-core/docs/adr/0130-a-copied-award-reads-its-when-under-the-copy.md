# A copied award reads its when under the copy

Status: implemented 2026-12-22 (`compile/ir/settled.rs` `WhenRef`,
`compile/read/answer.rs` `AwardForm::when_macros`,
`compile/stages/plan/answer.rs` `plan_award`). Builds on ADR 0077 (an
award extending another) and ADR 0098 (the values an answer records).
Fixes the copies of #3705.

## Context

A `$mi` in an answer's `<when>` stands for the answer's submitted copy of
`mi`, its `response`, so the credit changes only on submit. Outlining
settled that as a map from the reference's macro node to the response
(`Settled::submitted`, and with it `when_refs`, `value_reads` and
`text_reads`).

An award copied into another answer (`<award copy="$aw1"/>`, or one
written in a `<setup>` and copied into several, ANSWERS-2.2) is read from
its source's DoenetML, as an extend of an award is (ADR 0077): its
`<when>` is the source's, the same macro nodes. Keyed by node, the two
answers' responses for the same `$mi` were one entry, and the copy was
refused (`<award extend> of an award with a <when>`).

## Decision

1. **A reference in a when is keyed where it is read.** The maps key a
   reference by its template, the scope it resolves from and its macro
   node (`WhenRef`), as the reference walks are already cached
   (`plan_ref_naming`). A written when's references are read under the
   when, as before.

2. **A copied award reads its source's when under the copy.** Its
   references resolve from the copy (`AwardForm::when_macros`), so the
   answer holding it maps each `$mi` to a response of its own, and its
   condition is planned in the copy's own wiring, not at the source's
   `<when>`, which its source plans for itself. This is the copy's rename
   map, one scope wide: the reference is the source's, what it stands for
   the copy's answer's.

3. **What the scope can't rename is refused.** A copied when holding an
   element written as a value (`<when><number>$n</number> = 3</when>`,
   ADR 0113) reads that element's references under the element, the
   source's, so it is refused (`cells-unsupported`), not read against the
   wrong answer.

   *Amended (#3705):* a plain `<math>` there, with no attribute but
   `simplify` and an `extend` naming one reference, is read as its
   content in parentheses (`<math>$n</math> = 3` as `($n) = 3`), its
   references under the copy, as the when's own are
   (`SourceReader::copied_when_macros`, `Arenas::copied_when`). Its
   `simplify` changes nothing an equality by value compares; under
   `symbolicEquality`, where it would, it is refused.

## Consequences

- A copied award with a `<when>` gives credit from its own answer's
  submission (COPIES-1.1), takes the attributes written on it, and an
  award in a `<setup>` is each copying answer's own.
- The names in a copied when resolve from where the copy stands, as a
  copied award's content does.
- An `extend` or a `copyWithState` of an award stays an error
  (ANSWERS-2.2, `doenet-e0078`).
