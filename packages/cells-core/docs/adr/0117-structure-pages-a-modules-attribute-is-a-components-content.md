# structure-pages: a module's attribute is a component's content

Status: proposed 2026-12-10. Builds on ADR 0056 (`copy` plans a clone as
its original, naming the clones) and ADR 0034 (an element is planned from
its record).

## Context

`<module>` is a group whose `<moduleAttributes>` child holds components,
each named. An attribute written on the module, or on a `copy` or
`copyWithState` of it, whose name is one of theirs replaces that
component's content: `<module copy="$m" item="plant"/>` shows `plant`
wherever the module's body reads `$item`. The current core does it by
rewriting the serialized children when `<moduleAttributes>` expands
(`ModuleAttributes.js`): the attribute's children become the component's,
its sugar is applied again, and the components are wrapped in a hidden
`<setup>`. An `extend` of a module shows the same module and is given
none. An attribute naming nothing the module declares is `doenet-e0004`.

The cells core has no serialized children to rewrite. A copy's clones
are outlined from the original's rows (ADR 0030), and an unlinked clone
is planned as its original was (ADR 0056).

## Decision

1. **The attribute is the component's content, read where the record is
   parsed.** `Reader::module_attr` names, for an element, the module
   attribute that gives its content: the element is a named child of a
   `<moduleAttributes>` directly in a `<module>` (or a clone of one), and
   the module (as written, or the `copy` that made the clone) writes an
   attribute of its name, matched exactly. Its record's children are
   parsed from the attribute's nodes instead of the element's, with the
   element's own attributes kept; a `<math>`'s text is the attribute's,
   read when outlining settles its type. Its references are resolved
   where it is written, from the parent of the module that writes it:
   `xmin="$xmin"` on a copy finds the `xmin` nearest the copy, never the
   copy's own, and a copy of that copy, wherever it is, finds the same.
   Where a copy of the group or module around that module cloned it, they
   are resolved in that copy (from the clone's parent). Nothing else changes: the
   component is planned by its type's planner from that record, so any
   value type works whose planner reads its content from the record (a
   text, a number, a boolean, a math, a point).
2. **A clone it gives content is planned, not copied.** Such a clone is
   planned as a copy of the element written in the source that it is a
   clone of, with its own record over that element's, instead of as its
   original's plan; the clones around it read it as they read any clone.
   A copy that writes none keeps what its referent was given: a copy of
   a copy keeps the attribute the first copy wrote, as in the current
   core, and so does the clone of a module copy that a copy of the
   group or module around it makes, read in that copy. An `extend` of a
   module copy shows the copy's components, and a copy (or clone) of
   the extend keeps what the copy gave them. Only the module that holds
   the element gives it an attribute: a copy of the module around it
   gives that module's components theirs.
3. **An attribute nothing takes is reported as any unread attribute is**
   (`cells-unsupported-attribute`): one naming no component of the
   `<moduleAttributes>`, one on an `extend` of a module, and one naming a
   container, machinery or an owned component, whose planners read more
   than their content.
4. **`<moduleAttributes>` is not rendered**, as the `<setup>` the current
   core makes of it is not.

## Departures

- An attribute written empty (`m=""`) leaves the default rather than
  blanking it: a blank record falls back to its referent's content.
- What the current core's sugar made of the default's content (a point's
  `xs`) is not removed: a default that gives its value by attribute
  keeps it unless the attribute's content says otherwise.
- `doenet-w0074` (an unnamed component in `<moduleAttributes>`),
  `doenet-w0075` (a name the module already has as an attribute) and
  `doenet-e0055` (an attribute naming its own component) are not given;
  an unknown attribute is `cells-unsupported-attribute`, not
  `doenet-e0004`.
- A module whose copy is in another template (inside a repeat) than its
  referent is not looked through for attributes.
- A copy of a group or module that holds both a module copy and an
  `extend` of it gives the extend's clone the value the copy's clone was
  given, but as its own: changing one (dragging a point) leaves the
  other.
- Where a copy cloned a module whose attribute it keeps from a copy
  elsewhere inside what the copy cloned (not the module's own parent),
  its references are resolved from the clone's parent, as names
  visible from there.
