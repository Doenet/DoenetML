# Whitespace is kept where the current core keeps it, and the parser's errors are diagnostics

Status: proposed 2026-12-02. A user decision from sweep 5 (whitespace with
a newline between inline components is kept, as the current core keeps
it), and sweep 5's diagnostics triage. Follows ADR 0013 (diagnostics are a
product of one build), ADR 0014 (errors depend only on the source) and
ADR 0027 (a failure is error-boxed where it happens). Amended 2026-12-02 by a
later user decision: an error box made for a parser error keeps its children and
shows them (decision 3).

## Context

**Whitespace.** Outlining dropped every whitespace-only text child that
held a newline, and any one before an element's first child, as layout
that would only become a DOM node; a space between inline items stayed.
The current core keeps a whitespace-only string among the children of a
type whose class sets `includeBlankStringChildren` (`<p>`, `<text>`, the
sections, `<document>`, `<group>`, `<li>`, `<label>`, ...), as written,
and drops it among any other type's (`removeBlankStringChildren`). A type
that also sets `removeBlankStringChildrenPostSugar` (the lists, `<answer>`,
`<award>`, `<select>`, `<row>`) reads them for its sugar and drops them
after. So `<p>$a\n$b</p>` has the text `a\nb` there and `ab` here, and
`<p>\n<numberList>1 2 3</numberList>\n</p>` has `\n1, 2, 3\n` there. A
browser shows each run of it as one space, which is what the author
sees.

**Parser errors.** The parser writes what it could not read (a tag with
no closing tag, a mismatched closing tag, an unquoted attribute value, a
name that is no name) as a DAST node of type `error`, and what it read
but wants to note (a deprecated attribute it renamed) as one with
`error_type: "warning"` or `"info"`, each with its English sentence and,
mostly, a registry code and the values of its blanks. The current core
reports each as a diagnostic at the node's position. An error stands in
the document as an `_error` component; and every ancestor of it that
cannot show a child's error where it stands (a type without
`canDisplayChildErrors`: a `<math>`, a `<graph>`, an `<answer>`; not a
`<p>`, a section or `<document>`) becomes an `_error` itself, its contents
gone (`ComponentBuilder`'s `lastErrorMessage`). The cells core's JSON
loader read every such node as an anonymous node and dropped it: the
document loaded as if the markup were fine.

## Decision

1. **Whitespace among an element's children is kept as written where the
   current core keeps it.** An element whose type (its tag in the current
   core: a `<division>`'s `type`) keeps blank strings keeps every
   whitespace-only text child, newlines and all, before its first child
   and after its last too (`outline/blank_text.rs`). Among any other
   type's children the old rule stands: whitespace with a newline goes,
   and so does whitespace before the first child; a space between two
   items stays, as before.
   - A type that stands as its children (the current core's composites:
     `<group>`, `<repeat>`, `<repeatForSequence>`, a choice and its
     branches) keeps blank text only where the element it stands in
     keeps it, as the current core filters a composite's replacements
     by its parent's class. A `<group>` in a `<p>` keeps it; one in a
     `<graph>` does not.
   - A repeat's template drops the blank text it starts and ends with,
     as the current core trims its serialized children.
   - The value holds the whitespace as written; it is not collapsed to
     one space. That is what the current core's text values hold, and
     the parity tests read it (`compositeCommas.test.tsx`: `\n1, 2, 3\n`).
     A renderer shows it as HTML does, one space per run, which is the
     "kept, collapsed to a single space" the user decision asks for.
2. **The parser's error nodes are diagnostics, found by lint.** The JSON
   loader keeps what each says beside the tree (`dast/parse_errors.rs`):
   its severity, code, sentence and the values of its blanks; the node
   stays in the tree, where the parser wrote it, as an anonymous node. The
   binary wire format carries none. Lint (ADR 0013: every finding that is
   a fact of the DAST alone) reports each at its node, of its severity:
   an error, a warning or an info, with the parser's sentence, its code
   where it is one of the registry's (`doenet-` and a letter and four
   digits), else `cells-parse-error`, and its blanks.
   - A code and a blank's name are held as `&'static str`, as every
     diagnostic's are: each distinct one is kept once for the life of the
     process, and only what has the registry's form is taken, up to a
     fixed number, so a document cannot grow the set.
3. **A parser error stands as an `_error`, and error-boxes each ancestor that
   cannot show it.** The error node is an `_error` element where the
   parser wrote it. An element holding one, among its children or its
   attributes' children at any depth, is error-boxed as an `_error` itself
   unless its type shows a child's error where it stands (the current
   core's `canDisplayChildErrors` types, `blank_text.rs`). An element
   that stands as its children (a repeat, a group, a choice and its
   branches) is never error-boxed for it, nor is anything above it: the
   current core keeps a composite's contents unbuilt until it expands
   them, and then moves an error among them up to the nearest ancestor
   that shows it, error-boxing nothing. Such an error box keeps its name and reports
   nothing of its own: the error node's diagnostic is the finding. An error box
   whose tag no type has is reported as an unknown tag all the same
   (`<bad>`, which has no closing tag). This departs, for the parser's
   errors only, from ADR 0027's "error-box the innermost failing element": an
   element whose markup did not parse is not one the author finished
   writing, and the current core turns it into an `_error` the same way.
   - **The error box keeps its children** (amended, the user's decision), as
     the current core's `_error` keeps the children of what it replaced
     and renders them. Outlining makes the error box (`push_parse_box`) and
     outlines the element's children under it as any element's: under
     its name, keeping the blank text the element's own type keeps; an
     error node among them stands as an `_error`, and an element among
     them that holds one and cannot show it is an error box of the same kind.
     The error box's row holds them (`BoxState::Boxed { keeps: true }`,
     `Boxes::make_box_keeping_children`), so they are planned, linked
     and built as usual, and the `$ref` children among them are planned
     (`Tables::hides_contents` is false for it). The error box itself has no
     props, no body and no attributes, as the current core's `_error`
     drops the attributes: a reference to it still reads as undefined.
     The bridge sends it as the `error` node with those children
     (`children`); the cells viewer and the prototype show them after
     its message, and an error box with no error of its own shows no message,
     as the current core's `showMessage` is false when a child error
     says the same.

4. **A blank `<shortDescription>` or `<label>` counts for nothing in the
   accessibility lint**, as the current core reads the text of the last
   one, trimmed: a child holding only whitespace (or elements holding
   only whitespace, `<label><m> </m></label>`) is no description. A
   reference in one is not blank, whatever it names: lint cannot read
   what it makes. `labelIsName` labels an input only with a name the
   author wrote (the normalizer's own start with `_`), unless written
   `false`.

## Consequences

- The diagnostics tests that read the parser's errors and deprecations
  run on the cells core (`errors.test.ts`, `warningsInfos.test.ts`,
  `diagnosticCodes.test.ts`, the deprecation and parse-error cases of
  `extend_references.test.ts` and `cascade.test.ts`).
- Text values hold newlines the old rule dropped. The bridge sends them
  as text nodes; a renderer shows them as spaces.
- The bridge shows an ancestor error-boxed for a parser error with no message
  of its own (`error`): its diagnostic is at the error node inside it.
- An error box made for a parser error keeps its children (amended): a
  `<graph>` whose closing tag is malformed keeps its points, which a
  student drags as before (`ray.test.ts`, "ray with no arguments,
  through/endpoint/direction copied", `</grap`, passes), and a `<math>`
  with no closing tag shows its text.
- Every other error box keeps ADR 0027's rule: nothing under it is built. The
  current core keeps the children of an `_error` of any cause made from
  the source (`expandUnflattenedToSerializedComponents` recurses into the
  children whatever the conversion): an unknown tag's (`doenet-e0002`)
  and an invalid attribute's (`doenet-e0004`, which the cells core
  reports as `cells-unsupported-attribute` and error-boxes while planning). So
  `errors.test.ts`' "More parsing errors" still fails: its `<p h="abc"`
  is error-boxed for the attribute `h`, and the section inside it is lost. That
  change is left to a decision.
- Not done: the current core's rule that an `_error` of any cause turns
  each ancestor that cannot show it into one too. The cells core's own
  error boxes stay where they fail (ADR 0027).
