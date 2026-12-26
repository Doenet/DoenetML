# An attribute is read back as a prop of its name

Status: implemented 2026-12-17 (`components/define.rs` `echo`,
`echo_choice`; `compile/stages/plan/display.rs`). Amends ADR 0021
(attributes) and ADR 0089 (presentation settings).

## Context

The current core answers `$m.simplify`, `$p.hidden`, `$g.showNavigation`
and hundreds of others: almost every attribute an author writes is also a
property of its name, read back as the current core shows it. The cells
core planned a prop only where its planner acts on the attribute, so a
reference to any other attribute was an unknown prop (`doenet-e0106`),
and an author's document that read one did not load as written (#2866).
The property probe (#2981) lists 612 such props on 81 types.

Planning each one in its type's planner would read the attribute, and a
read attribute is one the type acts on (ADR 0021): an attribute the type
ignores would no longer be refused.

## Decision

1. **An echo is a prop source.** `echo(default)` declares a prop of the
   attribute's name whose value is what the element writes, read as the
   prop's declared type says, else `default`, written as an author would
   write the attribute (`"true"`, `"3"`, `"text"`). A default of `"true"`
   or `"false"` makes it a flag. `echo_choice(choices)` is a keyword
   attribute, read among `choices` as a presentation setting is (ADR 0089):
   trimmed, lower-cased, `written=value`, else the first.
2. **A literal is read as the current core reads it.** A boolean is on
   when written bare or `true` in any case. A number is the number the
   trimmed text writes, else NaN. A text is as written. Any other type is
   no echo, and the type tests hold every echo to these three.
3. **A reference is a value.** One reference is the value it names, a
   boolean one fitted to a boolean, a text one to the text `true` or
   `false` shows. A number or a boolean written as an expression is the
   value it computes. Anything else is refused.
4. **An echo peeks.** It reads the attribute with `attr_peek`, which does
   not mark it read, so an attribute the type does not act on is still
   refused where ADR 0021 refuses it. An echo is planned after the planner
   (`plan_display`), only where the planner left the prop absent.
5. **An extend's echo is its referent's.** Where nothing is written, an
   echo aliases the referent's port of the same name, when the referent has
   that prop and the extends do not loop. Otherwise it is its own default.
6. **An echo is no renderer input.** The renderer reads an attribute as
   written, as it did before echoes, so a lookup of a prop by name for the
   viewer does not see an echo: the core's `view::read::prop_cell`, and
   the bridge's `table.cell`, whose index leaves out the names
   `Core::type_echoes` lists. Neither side reads an echo's cell, and an
   echo needs no `rendered` mark (ADR 0019). The exception is decision 8.
7. **An echo costs what a constant costs.** Unwritten, it is a pooled
   constant. Unread, it is elided (ADR 0123).
8. **A setting written with a reference is drawn as its echo holds it**
   (added 2026-12-25). `boxed="$b"` has no literal for the renderer to
   read, and was drawn as not written, with no diagnostic.
   `derived::given_settings` lists the attributes a document writes with a
   reference that a prop of their type holds (an echo, or a check-work
   button's `submitLabel`). Each is planned as if a reference read it, a
   pruned load keeps it on every drawn component, and
   `Document::attr_through` answers it where the nearest writer wrote a
   reference, so a copy follows its source's. A document that writes no
   setting so pays nothing. A name the current core has no property of
   (a list's `marker`, a choice input's `placeHolder`, a `<cascade>`'s
   `boxAll`), or that the type computes a prop of its own for (a
   spreadsheet's `hiddenRows`), is held by an echo no reference can name
   (`Echo::drawn`); a text one takes text and references together
   (`placeHolder="Pick $t"`). A copy has no such echo: it reads its
   referent's, which a pruned load keeps, drawn or not. A setting with no
   prop (`derived::drawn_as_written`) is an error at the attribute (`doenet-e0090`), and the element
   is drawn as if it were not written; one that decides how the element is
   made (`components::read_as_written`) is an error in the element's place,
   as in the current core.

## Consequences

- `$x.attr` answers for the attributes the probe lists. A cobweb at its
  18-vertex cap echoes only 4 of them (#3404).
- An echo is planned for every element of its type, read or not, so it
  adds to the plan's peak even where the build elides its slot. That is
  most of what this change costs at load.
