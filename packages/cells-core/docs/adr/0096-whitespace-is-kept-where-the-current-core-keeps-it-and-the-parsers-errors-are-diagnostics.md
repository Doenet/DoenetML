# Whitespace is kept where the current core keeps it, and the parser's errors are diagnostics

Status: proposed 2026-12-02. A user decision from sweep 5 (whitespace with
a newline between inline components is kept, as the current core keeps
it), and sweep 5's diagnostics triage. Follows ADR 0013 (diagnostics are a
product of one build), ADR 0014 (errors depend only on the source) and
ADR 0027 (a failure is boxed where it happens).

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
3. **A parser error stands as an `_error`, and boxes each ancestor that
   cannot show it.** The error node is an `_error` element where the
   parser wrote it. An element holding one, among its children or its
   attributes' children at any depth, is boxed as an `_error` itself
   unless its type shows a child's error where it stands (the current
   core's `canDisplayChildErrors` types, `blank_text.rs`). An element
   that stands as its children (a repeat, a group, a choice and its
   branches) is never boxed for it, nor is anything above it: the
   current core keeps a composite's contents unbuilt until it expands
   them, and then moves an error among them up to the nearest ancestor
   that shows it, boxing nothing. Such a box
   keeps its name, has no children, and reports nothing of its own: the
   error node's diagnostic is the finding. A box whose tag no type has is
   reported as an unknown tag all the same (`<bad>`, which has no closing
   tag). This departs, for the parser's errors only, from ADR 0027's
   "box the innermost failing element": an element whose markup did not
   parse is not one the author finished writing, and the current core
   hides it the same way.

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
- The bridge shows an ancestor boxed for a parser error with no message
  of its own (`error`): its diagnostic is at the error node inside it.
- The current core's `_error` keeps its children and renders them; a
  cells box has none (ADR 0027). So a `<graph>` whose closing tag is
  malformed loses its points here and keeps them there
  (`ray.test.ts`, "ray with no arguments, through/endpoint/direction
  copied", `</grap`).
- Not done: the current core's rule that an `_error` of any cause turns
  each ancestor that cannot show it into one too. The cells core's own
  boxes stay where they fail (ADR 0027).
