# A definition may list several tags, each with its planner's argument

Status: accepted 2026-12-03. Replaces the `variant` of a component
definition (`DEFINITION.variant(&["tag"], &v)`).

## Context

Several component types share everything but what their planner computes:
`<abs>`, `<sign>`, `<floor>` and `<ceil>`; the folds (`<sum>`,
`<product>`, ...); the scans; the connectives. Each was one `component!`
block for its first tag and a `const` per other tag,
`DEFINITION.variant(&["sign"], &OneInput(..))`: a copy of the definition
under the tag, carrying a value of any type that the planner fetched back
with `ctx.component_type().variant::<OneInput>()`, panicking when the type
was wrong. A builder call after it could change any other field
(`.with_entries_less(1)` for `<differences>`, `.settle(..)` for
`<coords>`).

What such a type shares, and what it does not, was spread across the file:
the block, the consts after it, the planner's read. And "variant" already
names a document's variant (ADR 0085).

## Decision

1. **A block may give `tags { .. }`, one row per tag, in place of
   `tags: [..]`.** Each row is a component type. Everything the block
   declares is shared; a row gives its tag and the argument the planner
   takes:

   ```rust
   tags {
       "abs"   => OneInput(OpSpec::Abs, Post::Abs),
       "sign"  => OneInput(OpSpec::Sign, Post::Sign),
       ..
   }
   ```

2. **The planner takes the argument as a parameter**,
   `fn plan(ctx, &OneInput(op, post): &OneInput)`, so it tells the types
   apart without matching on one. Rows of different types, or a planner
   taking another, fail to compile.
3. **A row after the first may change a field the block declares**, by
   the builder of that name, written on the row:
   `"differences" => Scan::Differences => .with_entries_less(1)`. What
   differs about a type is on its row.
4. **The block makes `DEFINITION`, its first row's, and `TAGS`**, by which
   the type list names each row's type: `Sign => operators::abs::TAGS["sign"]`.
   A tag the table lacks fails to compile. A row's spec may be named after
   its tag (`operators/sign.spec.rs`).

A type that differs in what it declares, not in its planner's argument,
is not a row: the sequence of letters, which swaps its item for a `<text>`,
stays a copy of the sequence's definition with that item.

## Considered options

- *Rename `variant` and keep the consts.* Clearer word, same scatter: what
  a type shares would still be read across the file.
- *Match on the component type in the planner.* Ties a planner to type
  names, which roles and definitions avoid (ADR 0038).
- *One block per tag, sharing a planner and helpers.* Repeats every prop
  and attribute per tag, the overlap this removes.

## Consequences

- `ComponentDef::variant` is `planner_argument`, written only by a table,
  and `ComponentType::planner_argument` is read only by the planner the
  table wraps.
- Copies under another tag with no planner argument (`markup`'s
  `<alert>`, `<q>`, ..., `layout`'s `<asList>`, `<derivative>`) are left
  as `with_tags` copies for now.
