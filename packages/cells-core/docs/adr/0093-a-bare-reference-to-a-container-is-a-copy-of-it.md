# A bare reference to a container is a copy of it

Status: proposed 2026-11-30. Sweep 5's extend-references triage. Follows
ADR 0024 (a reference presents as its referent), ADR 0025 (a bare
reference to an input is its value) and ADR 0030 (outlining makes every
element and name); takes up REFERENCES-1.2 of `docs/principles-alignment.md`
(§4.1, item 13: "bare `$p`, `$g` through the container copy path").

## Context

A `$ref` child is built as a copy of what it names when that type is
copyable (a value, an input's value, an image), and refused as
`cells-uncopyable-type` otherwise. So a bare `$p` of a `<p>`, `$s` of a
`<section>` or `$g` of a `<graph>` was refused, while `<p
extend="$p"/>`, a container copy, worked: outlining gives it clones of
the referent's children. The current core makes the two the same: a
reference to a component is a copy of it.

Names under copies had two faults the parity tests found
(`extend_references`, `group`). A copy of a container that holds a
container copy (`<group extend="$grp1"/>` of a group holding `<graph
extend="$g"/>`) made every clone visible up to the outer copy, so
`grp2.P` was ambiguous between the clone of `g`'s `P` and the clone of
`g2`'s clone of it. The path resolver the tests and the bridge use
treated every component made from no element as inside a copy, so the
same `grp2.P` found nothing there either; and `r[2].sq` found no `sq`
inside an iteration that is a group holding it.

## Decision

1. **A bare reference to a container element is a container copy of
   it.** A `$ref` child whose path names, without a prop or an index, an
   element of its own template whose type is a container that is not
   copyable, not a composite (a group, a repeat, a collect, a choice:
   any type with a structure or a machinery) and not an error box, becomes,
   once outlining has every name, an element of the referent's type
   standing where the reference stood, extending it: its children are
   clones of the referent's, made as a container copy's are, and it is
   planned as a clone, every prop aliasing the referent's. It has no
   name, so no name reaches its clones; the test adapter and renderers
   reach them by where they stand. A reference to a composite where a
   value is needed stays refused (the user's sweep 5 decision), and so
   does one across templates (`$p` inside a repeat naming a `<p>`
   outside it), which a clone cannot cross.
2. **A clone is visible as far as its original is.** A clone of an
   element a copy inside the copied container made is visible up to
   that copy's clone, as its original is up to that copy; any other
   clone up to the copy being made (as before).
3. **The path resolver follows the same rule.** A component found by
   name is inside a copy when it is made from no element and is no
   clone, or when it stands, through a clone, under a copy: an element
   written as an extend, a copy a bare reference makes, or a clone of
   either. A clone of an original that is no copy is where its original
   is, and so is a child written inside a copy. After `r[k]`, a name is
   one of the iteration's components or the one inside them; under a
   collect, a name no component holds is the collect's copy of the
   component so named (`c.A`), as the current core names a collect's
   replacements.

## Considered options

- Building the copy at the build, as a value copy is (`copy_into`).
  Rejected: a container's children are elements outlining makes and
  names; a copy made at the build would have no clones to show, and
  the clones of a container copy are already outlining's (ADR 0030).
- Rewriting the DAST before compiling (`$p` to `<p extend="$p"/>`).
  Rejected: what `$p` names is known only once outlining has every name;
  a rewrite before would guess at scopes.

## Consequences

- `Outlining::make_container_refs` runs after the walk and before the
  container copies expand; the copy is pushed with the reference plan
  as its `extend`, marked `cloned`, and recorded in `ref_copies`, so
  `is_container_copy` expands it, also as a child of a copied container.
- `Outlining::clone_stops` records each clone's visibility; a nested
  copy's clone takes its stop from the originals being cloned.
- `Built::resolve_path` (`document/paths.rs`) reads copies through the
  `referent` column; `tests/extend.rs` and `tests/repeat.rs` hold the
  cases.
- `<graph name="g"/>$g` loads now; `tests/build.rs` checks the refusal
  on a group instead.

## Migration

- *2026-11-30*: landed with this ADR (sweep 5).
