# structure-pages: a module's attribute is a component's content

Status: proposed 2026-12-10; amended 2026-12-16 to follow the principles'
cases, where four departures and decision 3 gave way. Builds on ADR 0056
(`copy` plans a clone as its original, naming the clones) and ADR 0034 (an
element is planned from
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

## Amendment: the principles' cases, 2026-12-16

The cross-core cases in `docs/principles` (PLACEMENT-1.3, COPIES-1.5,
NAMES-1.5, NAMES-1.7, REFERENCES-1.9, DIAGNOSTICS-2.8) are the
specification (the exit criteria's gate, #2865). Where this ADR departed
from them, it now follows them:

- **An attribute written empty.** A declared boolean written bare (`b`)
  is true, as any boolean attribute written bare is. Any other declared
  attribute written empty (`n=""`) is `doenet-e0072` at the module, and
  the component keeps its default. (Was: an empty attribute leaves the
  default, whatever the type.)
- **The default's value attributes.** A supplied value is the whole
  value: what else gives the default its value (a point's `xs`) is not
  taken, and the default's other attributes (`displayDigits`) are. A type
  names those attributes in `value_attributes { .. }` of its definition;
  a point's are `coords`, `xs`, `x` and `y`. (Was: the default's sugar
  kept, unless the attribute's content said otherwise.)
- **Decision 3, an attribute nothing takes.** One naming nothing the
  module declares is `doenet-e0004`, as an attribute a tag doesn't have
  is (DIAGNOSTICS-2.8). One an `extend` writes that the module declares
  is `doenet-e0060`, and the extend is boxed: it shows the same module,
  so it can't change it (REFERENCES-1.9). One declared on a component
  that reads more than its content (a container) is still
  `cells-unsupported-attribute`. (Was: all three unsupported.)
- **An attribute that reads itself.** One whose reference is its own
  name (`xmin="$xmin"`) is `doenet-e0055`, and it is ignored: the
  component keeps its default. One that reaches the component it gives
  content to by a longer path (`xmin="$m4.xmin"` on the copy `m4`) is a
  cycle, `doenet-e0005`, and the copy is boxed; the rest of the document
  loads (NAMES-1.7). (Was: neither reported, and the second stopped the
  load.) Both are found where the attribute is read
  (`Reader::attr_reads_itself`).
- **A copy of an attribute's component** (a `<number name="x" copy="$x0"/>`
  inside the module) pastes what the module copy was given (COPIES-1.5): a clone of such a copy is planned as a copy of the
  module copy's own `x0`, not as its original's plan, which read the
  default. A change to it writes to what the module copy passed.

These errors are marked at the module's tag, not at the attribute or
reference they are about; that is the cells core's general marking
(ADR 0021, #3075), and the cases' expected failures say so.

Still open: a count read from a module attribute (`numToSelect="$k"`),
which a literal attribute refuses since it is read before any value is
computed (`cells-banned`), and with it `doenet-w0186` and `doenet-i0023`
(COPIES-1.3). That is a decision about literal attributes, not about
modules, and is taken up separately.

## Amendment: a list attribute is a capped list, 2026-12-24

A list declared as a module's attribute (`<numberList name="values"/>`
in `<moduleAttributes>`) took its entry count from the module's own
default when the module was planned. Everything inside a copy is a
clone of that plan, so every list operator in a copy read the default's
count of entries, whatever the copy wrote: with a default of `2 4` and
a copy's `values="1 5 3"`, `<count>` was 2, `<sum>` 6 (its first two
entries) and `<max>` 5; with no default, 0, 0 and the blank. Nothing
warned. A scalar attribute was right; only the static splicing of a
list's entries was the default's.

- **Decision 4, a list attribute is capped.** A typed list a module
  declares as an attribute settles as the capped list of its type (ADR
  0129, amended), as a list holding a collection whose count is a cell
  does. Its entries are what is written, then the missing value up to
  the cap a collection's has (32), so the original and every copy hold
  the same cells; its live length counts the written entries. Static
  splicing counts no entries for it (`list_len`), so what reads it
  reads one capped list, resolved in each copy to that copy's list:
  a fold or a variance reduces inside its live value, a `<count>` reads
  its live length, and a text joins its live entries (below). More than
  32 entries is refused (`cells-unsupported`).
- **A text of a capped list** joins its live entries, each past the
  live length left out (`text_of`'s `capped_text`), where it read one
  cell of many: a load error for a module's list (`cells-arity-mismatch`)
  and a silent blank for any other capped list (a typed list of a repeat
  whose count is a cell). Both now show their entries.

Still open: a `<math>` of a capped list shows the blank (it was the
default's count of entries for a module's list, and the blank for other
capped lists). The cost is the cap's entries: a list attribute holds
32 entry cells and rows in the module and in each copy (`list.cost`'s
module case, 13 to 109 cells and 18 to 140 components, two lists).
