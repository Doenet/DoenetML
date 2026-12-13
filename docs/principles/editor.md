# The editor: autocomplete, help and diagnostics while editing

What the editor offers as an author types: autocomplete, context-sensitive help, and the
diagnostics it shows before the viewer updates. Decided December 2026 (D91); tracked in #2836.

Part of the [DoenetML principles](README.md). Every principle here is Tier 2, `EDITOR-2.n`.

`lsp-tools` = `packages/lsp-tools/src/`.

**The three sources of what the editor shows.** The rules below depend on where each piece of
information comes from:
1. **The parser, the schema and the Rust name resolver:** tag and attribute names, what a name
   reaches, a repeat's names. These already follow each edit.
2. **What the core decides at load:** the `…AtLoad` checks, each property's type (TYPES-1.1), an
   answer's response fields (ANSWERS-1.2), a module's declared attributes, and every error (DIAGNOSTICS-1.1).
   These run in `convertNormalizedDast`, after the Rust normalizing and before any component is
   created.
3. **What depends on values:** the value-driven infos (DIAGNOSTICS-2.2), and anything a drag or an input
   changes. These need the document to run.

---

### EDITOR-2.1: autocomplete offers what the DoenetML accepts there, no more and no less
- **Sound:** every name offered resolves without a diagnostic where it is offered.
- **Complete:** every name that would resolve there, and that the DoenetML decides at load, is
  offered: a property, a named descendant, a repeat's `valueName`/`indexName`, a module's
  declared attributes, an answer's response fields (ANSWERS-1.2), a name every branch of a choice
  declares (CHOICES-1.5).
- Each is spelled as the core spells it (NAMES-1.1).
- What only a running document decides (a list's length, a value) isn't offered.

Known violations: an answer's response fields are not offered after `.submittedResponses.` or
`.currentResponses.`, and `$a.submittedResponse` (singular) is offered for an answer with
several responses, where it is `e0102` (#2839); a name after an index into a list (`$ml[1].a`, LISTS-2.3's known
violations); the open autocomplete issues #574, #2013, #1996 and #1301, to be checked against
this by #2841.

### EDITOR-2.2: one source: the editor reads the core's resolution
Autocomplete, help and the load checks read the same load-time resolution, as TYPES-2.1 already
says for property types. The editor never keeps its own copy of a rule. When the editor and the
core disagree, the editor is wrong.

Known violations: `lsp-tools` reads the schema and the Rust resolver, and keeps its own
module-attribute allowlist (#1154) and alias tables; it doesn't read the load-time checks
(`propertyTypesAtLoad.ts`, the ANSWERS-1.2 fields). #2838.

### EDITOR-2.3: help covers everything autocomplete offers, at every depth of a chain
- On a name that resolves, help says what it reaches: the component (its tag and line), or the
  property (its type and description), or the field (the input it comes from).
- On a name that resolves to nothing, help gives the reason the diagnostic gives.
- "Not supported" is never the answer for valid DoenetML.
- On a list (a list tag, `<sort>`, `<shuffle>`, `<collect>`, a `<repeat>`'s items), help names
  its item type, written or inferred: "a list of points". There is no property for it: the type
  is literal and fixed at load (TYPES-2.5, LISTS-2.8), so it isn't a value DoenetML reads (decided
  December 2026).

Known violations: a chain of more than two parts the resolver can't walk, such as one through a
property whose value has members (`$a.submittedResponses.x`), says "Help for multi-part
references like $a.b.c is not yet supported" (#2840, #2839); help on a list doesn't name its
item type (#2840).

### EDITOR-2.4: help on something with members lists them
- `.submittedResponses` and `.currentResponses` list the answer's fields, each with the input it
  comes from and its type (#2839).
- The tag of `<module copy="$myModule">` lists the attributes `myModule` declares, with their
  defaults (#2840).
- A `<repeat>` lists its `valueName` and `indexName`.

### EDITOR-2.5: editor text uses the author-facing words
The language server's text names what the author wrote, in the words authors use, as the
docs and diagnostics do ("Words kept out of author-facing text", in `decisions.md`; DIAGNOSTICS-2.3).

### EDITOR-2.6: the editor follows the text, not the viewer's last update
- Information from sources 1 and 2 updates as the document is edited, without the viewer. If
  running the load phase after each pause in typing is too slow, this waits for the cells core;
  #2838 measures it first.
- Information from source 3 comes from the viewer's last run, until the cells core makes running
  fast.
- While a new answer is being worked out, the editor keeps the last answer for parts of the
  document the edit didn't change. It never falls back to a generic answer that is wrong (DIAGNOSTICS-2.7:
  a false error is worse than a missed one).
- **Text that is invalid only while being typed** (#2842):
  - a diagnostic for the unfinished tag or reference at the cursor waits until typing pauses or
    the cursor leaves it; diagnostics elsewhere aren't held back;
  - an unfinished tag doesn't take over the rest of the document: when a new parse fails only
    near the cursor, names, autocomplete and help for the rest come from the last parse without
    errors there, until the text parses again.

  These rules are the editor's only. The viewer, when it updates, shows every error as an error box
  (DIAGNOSTICS-1.2).

Known violations: a module copy's declared attribute is flagged after every edit until the viewer
updates (#2786); help and autocomplete read only sources 1 and the viewer's last run (#2838).
