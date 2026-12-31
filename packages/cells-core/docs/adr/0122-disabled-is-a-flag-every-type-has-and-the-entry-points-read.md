# `disabled` is a flag every type has, and the entry points read it

Status: implemented 2026-12-15 (`compile/stages/plan/fix.rs`,
`document/interactive.rs`, `document/act.rs`). Amends ADR 0087 (the flags
every type ends its table with: now three) and ADR 0097 (an answer's
`disabled`). Takes up what ADR 0022 left: "`disabled` needs a cell inputs
refuse on and the renderer shows". Issues #2982 (the `disabled` half) and
#3212.

## Context

INHERITANCE-1.4 says a disabled input takes nothing the reader enters, a
disabled button does nothing when clicked and ignores its triggers, and a
disabled answer takes no submission; a disabled input's value still
changes from elsewhere, and it shows that value. `disabled` is an
attribute only of inputs, buttons, answers, the interactive widgets and
containers, which pass it to what is inside (INHERITANCE-1.5); on any other
tag it is an attribute the tag doesn't have (DIAGNOSTICS-2.8). A reference
takes its source's own `disabled`, not what the source's containers give
it (INHERITANCE-2.4). An answer that takes no more submissions, its
attempts used up or, with `disableAfterCorrect`, a correct submission made,
disables the inputs inside it (INHERITANCE-1.10).

The cells core read `disabled` nowhere: every tag refused it as an
unread attribute (ADR 0021), and an answer had a `disabled` of its own,
`numAttemptsLeft < 1`, that only its submit read. `fixed` (ADR 0087) is
inherited the same way `disabled` is, but it is a hold: it refuses every
request on the element's cells, from anywhere. A disabled input's value
must still change from elsewhere, so `disabled` cannot be a hold.

## Decision

1. **`disabled` is a third flag the types that take it end their table
   with** (`HOLD_PROPS`, `PropFrom::Hold`): what a reader works (`flags:
   [worked]`) and containers (`ComponentDef::has_disabled`). It is planned
   by `plan_hold` as `fixed` is:
   the element's own attribute, else the nearest container's, else the
   referent's of a copy, else 0 (a value a request may set where the
   source names `disabled` in a reference). It holds nothing
   (`HoldAttr::holds` is no type).
2. **Only some types take it** (`ComponentType::takes_disabled`): what a
   reader works, which its definition says (`flags: [worked]`: an input,
   an input another type makes, ADR 0045, a button, an answer, a Parsons
   problem, a pretzel, a paginator's controls), and a container (`<ref>`
   and `<solution>` among them), but not a `<choice>`, whose own
   `disabled` is not modelled. Any other type has no `disabled`: the
   attribute is not read, so the unread check refuses it (ADR 0021). The types that had a `disabled`
   of their own (the Parsons problem, the pretzel and its boxes, the
   paginator's controls) now have this one; what else stops them is
   their `closed`, below. An input another type plans (a pretzel's box, a
   fraction input's) has its flags planned when its owner plans it.
3. **A copy takes its referent's own `disabled`**, not its referent's
   containers' (`static_flag` reads no container for it), unless it writes
   its own.
4. **A type's `disabled` is set too while it is `closed`**, a 0/1 prop a
   type may declare: an answer's when it has no attempt left, or
   `disableAfterCorrect` (a literal) is on and a submission earned full
   credit; a pretzel's when it has no attempt left; a circuit's first box,
   always. The computed `disabled` each had becomes `closed`. **An input inside an answer** (the input it makes included)
   is disabled too while that answer is: its flag is the larger of its own
   and a reference to the answer's.
5. **The entry points read it.** A reader's request made of a component
   (`Document::request_from`, the bridge's typing) is refused while that
   component is disabled: two inputs may show one cell (both bound to
   `$n`), so the cell does not say whose entry it is. A request with no
   component (`Document::request`) is refused when every input the cell
   belongs to is disabled. An action (`run_action`) of a disabled
   component is refused when a reader does it (depth 0, a follow-up's
   press included) and, at any depth, when it is a button's or an
   answer's; an input's part in its answer's submit is the answer's act.
6. **A renderer draws it** on what a reader works (`draws_disabled`):
   there it is rendered, and read by an action, so a pruned document
   keeps it live; a container's is what it passes on, which nothing draws.
7. **A reader asks nothing of an input disabled for good**: the load-time
   refuse analysis (`refuse_warnings`) skips an input whose `disabled` is
   the constant 1, as it skips a held one.

Alongside, as INHERITANCE-1.4 has it: **`fixed` on a button holds only
where it is drawn** (its anchor). A button has no value to protect, so a
fixed button, or one in a fixed section, still acts.

## Considered options

- **`disabled` as a hold that spares writes from elsewhere.** Rejected: a
  hold refuses at inversion, where a request no longer says who made it.
- **The bridge refusing a disabled input's actions.** Rejected: what a
  reader may do is the core's to decide (ADR 0020); a host without the
  bridge would let it through.
- **A request carrying its component always.** Deferred: `request` is the
  core's API for every test and the benchmark; `request_from` adds the
  component where a reader's entry has one.

## Consequences

- **Why only these types have the slot.** A first version gave every type
  the flag, as `fixed`. Even as a pooled constant, a slot costs every
  element a plan port, a graph node and a prop-cell entry through the
  compile: the performance gate's shapes, mostly numbers and points, kept
  about 30 B more per element (depth-10000 +15.5%), and their peak heap
  rose 3–6%, refs-10000 +28.6% (its copies and aliases each carry the
  slot). With the slot only on what a reader works and on containers,
  the shapes' peak heap is within 0.3% of before and the kept bytes 36 B
  per document. A container's slot cost the long session's load of `sir.doenet` 12
  pages (216 against 204) while the build's slot table grew by doubling;
  with the table in chunks (#3323) the session is within its slack (125
  pages against 124).
- A flag the source decides is a pooled constant (ADR 0028): most cost
  snapshots do not change. A fraction
  input in an answer has a cell more, its boxes' reference to the
  answer's `disabled`; a pretzel two cells and two instructions more; a
  `<conditionalContent>` whose cases hold an input one, the stand-in
  choosing among the cases' `disabled`. A choice's interface
  stand-in chooses among its cases' flags as among every port:
  `choices.doenet`'s three have 3 more instructions, all dead.
- `<p disabled>` and `<section disabled>` now load; `<point disabled>` is
  still refused.

## Left

- `<choice disabled>`, which the current core passes over when a choice
  is selected.
- `disableAfterCorrect` and `maxNumAttempts` on a container, passed to the
  answers in it (#3221).
- An extend with an attribute of its own does not share its source's
  entry (`<mathInput extend="$mi" disabled="false"/>`), a copy rule, not
  this ADR's.

## Addendum (2026-12-29): a graphical's `disabled` is a held flag

`tags/graph.md` binds an input to an image's `disabled`
(`<booleanInput bindValueTo="$u.disabled"/>`) and expects the image's
`fixed` to hold it, with no warning that the write lands nowhere (#4253).
A graphical had no flag, so `$u.disabled` read its containers' (ADR 0133)
and a write to it reached nothing.

- **A graphical (`flags: [located]`) ends its table with the `disabled`
  flag too** (`ComponentDef::has_disabled`), but **takes no `disabled`
  attribute** (`ComponentType::takes_disabled`): `<point disabled>` is
  still refused (INHERITANCE-1.4, DIAGNOSTICS-2.8).
- **It is a value of its own** (`ComponentType::disabled_holds_nothing`,
  `plan_holds`): 0 to start, which a request sets where a reference names
  `disabled` (else the constant 0). It takes no container's `disabled`
  and no referent's.
- **`fixed` holds it** as it holds every cell of the graphical.
- **It stops nothing.** No action reads it (`stopped_by`), and no renderer
  draws it (`draws_disabled`, and a graphical's rendered hold flags are
  still `fixed` and `fixLocation`). A disabled point is still dragged, as
  INHERITANCE-1.4 says a graphical ignores `disabled`.
