# The editor: autocomplete, help and diagnostics while editing

This document covers what the editor offers as an author types: autocomplete, context-sensitive
help, and the diagnostics it shows before the viewer updates.

Part of the [DoenetML principles](README.md). Every principle here is Tier 2, `EDITOR-2.n`: they
govern authoring, not what a document computes. Tier 3 behavior has no id.

These principles are about the editor, which the principle cases (run on the cores) can't
check, so its principles have no **Cases.** Every example is a test in
`packages/lsp-tools/test/editor-principles.test.ts`, run through the language server's tools with
the Rust name resolver, as the editor runs them. In an example, `‸` marks the cursor. Where the
editor differs from a principle today, its test is an expected failure that names the issue.

---

### EDITOR-2.1: autocomplete offers what the DoenetML accepts there, no more and no less

**Rule.** Autocomplete is sound and complete for what the DoenetML decides.
- **Sound:** every name offered resolves without a diagnostic where it is offered.
- **Complete:** every name that resolves there, and that the DoenetML decides at load, is
  offered: a property, a named descendant, a repeat's `valueName` and `indexName`, a module's
  declared attributes on its copy, an answer's response fields (ANSWERS-1.2), and a name every
  branch of a choice declares (CHOICES-1.5).
- Each name is spelled exactly as it must be written (NAMES-1.1).

**Examples.**
| Written | The editor offers |
|---|---|
| `<point name="P"/><p>$P.‸</p>` | the point's properties, among them `x`, `y` and `coords` |
| `<repeat for="1 2" valueName="v" indexName="i"><p>$‸</p></repeat>` | `v` and `i` |
| `<setup><module name="m"><moduleAttributes><point name="Center">(0,0)</point></moduleAttributes></module></setup><module copy="$m" ‸/>` | `Center` beside the attributes of every `<module>`; not `center` |
| `<select name="s"><option><math name="m">1</math></option><option><math name="m">2</math></option></select><p>$s.‸</p>` | `m`. With `<text name="t">` in the second option instead, neither `m` nor `t` |
| `<list name="l">x y</list><p>$l.‸</p>` | the list's own properties, `numItems` among them; not `text` (LISTS-2.3) |
| `<list name="l"><point name="P">(1,2)</point><point>(3,4)</point></list><p>$l.‸</p>` | `P` among them |
| `<list name="l" type="point">(1,2) (3,4)</list><p>$l[1].‸</p>` | an item's properties: `x`, `y`, … |
| `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi=1 and $ti="x"</when></award></answer><p>$a.submittedResponses.‸</p>` | `mi` and `ti` |
| the same answer, `<p>$a.sub‸</p>` | `submittedResponses` but not `submittedResponse`, which is an error for an answer with several responses. With only the `<mathInput>`, both |

**Exceptions.** What only a running document decides, such as a list's length or a value, isn't
offered: an error is decided at load from the DoenetML alone (DIAGNOSTICS-1.1).

**Related.** EDITOR-2.2, EDITOR-2.3, NAMES-1.1, LISTS-2.3, CHOICES-1.5, ANSWERS-1.2.

**Status.** Known violations: #2839 (an answer's response fields, and the singular offered for
several responses), #3239 (after a list: `$l[1].` and a name inside it). Open autocomplete issues
to check against it: #574, #2013, #1996, #1301 (#2841).

### EDITOR-2.2: the editor reads the core's resolution

**Rule.** Autocomplete, help and the editor's diagnostics read the same resolution the core makes
when a document loads: what a name reaches, each property's type (TYPES-2.1), an answer's
response fields (ANSWERS-1.2) and a module's declared attributes. The editor never keeps its own
copy of a rule. When the editor and the core disagree, the editor is wrong.

**Examples.**
| Written | The editor shows |
|---|---|
| `<choiceInput name="c"><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput><p>$c.‸selectedValue</p>` | help: `selectedValue` of a `<choiceInput>`, a math, as the core types it at load |
| `<setup><module name="m"><moduleAttributes><point name="center">(0,0)</point></moduleAttributes></module></setup><module copy="$m" center="(-5,0)"/>` | no diagnostic, as the core accepts `center`. An attribute the module doesn't declare is a warning at it |

**Related.** EDITOR-2.1, EDITOR-2.3, TYPES-2.1.

**Status.** Known violations: #2838 (the editor reads the schema and the Rust resolver, and keeps
its own alias tables, not the core's load-time checks: help on `$c.selectedValue` gives no type
and calls the values texts).

### EDITOR-2.3: help covers everything autocomplete offers, at every depth of a chain

**Rule.** Help answers for every name autocomplete offers, however long the chain.
- On a name that resolves, help says what it reaches: a component (its tag and line), a property
  (its tag, its type and description), a field (the input it comes from), or a declared
  attribute (its type and default).
- On a name that resolves to nothing, help gives the reason the diagnostic gives.
- "Not supported" is never the answer for valid DoenetML.
- On a list (a `<list>`, `<sort>`, `<shuffle>`, `<collect>`, or a `<repeat>`'s items), help names
  its item type, written or inferred: "a list of points". There is no property for it: the type
  is literal and fixed at load (TYPES-2.5, LISTS-1.8), so no DoenetML reads it as a value.

**Examples.**
| Written | Help shows |
|---|---|
| `<point name="P"/><p>$P.‸x</p>` | `x`, a property of the `<point>` on line 1: a math, "The first coordinate (x) of the point." |
| `<p name="p1"><math name="inner">x</math></p>` (newline) `<p>$p1.‸inner</p>` | `inner`: the `<math>` on line 1 |
| `<repeat for="1 2" valueName="v"><p>$‸v</p></repeat>` | `v`: the `valueName` of the `<repeat>` on line 1 |
| `<point name="P"/><p>$‸Q</p>` | `Q` names nothing: not found |
| `<setup><module name="m"><moduleAttributes><point name="center">(0,0)</point></moduleAttributes></module></setup><module copy="$m" cen‸ter="(1,1)"/>` | `center`, an attribute `m` declares: a `<point>`, default `(0,0)` |
| `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi=1 and $ti="x"</when></award></answer><p>$a.submittedResponses.m‸i</p>` | `mi`: the response from the `<mathInput>` `mi`, a math |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi=1</when></award></answer><p>$a.‸submittedResponse</p>` | `submittedResponse`, a math |
| `<list name="l" type="point">(1,2) (3,4)</list><p>$‸l</p>` | `l`: a list of points |

**Exceptions.** What help says of a name in error is the diagnostic's reason, worded as the
diagnostic is (DIAGNOSTICS-2.3).

**Related.** EDITOR-2.1, EDITOR-2.4, TYPES-2.5, LISTS-1.8, DIAGNOSTICS-2.3.

**Status.** Known violations: #2840 (a chain the resolver can't walk, such as
`$a.submittedResponses.mi`, says "Help for multi-part references like $a.b.c is not yet
supported"; help on a list doesn't name its item type), #2839 (an answer's responses have no
type in help).

### EDITOR-2.4: help on something with members lists them

**Rule.** Where a name or tag has members an author can reach or write, help lists them.
- `.submittedResponses` and `.currentResponses` list the answer's fields, each with the input it
  comes from and its type.
- The tag of a `<module copy="$m">` lists the attributes `m` declares, with their defaults.
- A `<repeat>`'s tag lists its `valueName` and `indexName`.

**Examples.**
| Written | Help shows |
|---|---|
| `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi=1 and $ti="x"</when></award></answer><p>$a.‸submittedResponses</p>` | the fields `mi` (from a `<mathInput>`, a math) and `ti` (from a `<textInput>`, a text) |
| `<setup><module name="m"><moduleAttributes><point name="center">(0,0)</point></moduleAttributes></module></setup><mod‸ule copy="$m"/>` | the declared attribute `center`, a `<point>`, default `(0,0)` |
| `<re‸peat for="1 2" valueName="myValue" indexName="myIndex"><p/></repeat>` | `myValue` and `myIndex` |

**Related.** EDITOR-2.3, ANSWERS-1.2, PLACEMENT-1.3.

**Status.** Known violations: #2839 (an answer's fields), #2840 (a module copy's tag, a repeat's
tag).

### EDITOR-2.5: editor text uses the author-facing words

**Rule.** Everything the editor writes (completions, help, and the tag and attribute
descriptions it shows from the schema) names what the author wrote, in the words authors use.
A word passes if authors meet it in what they write: a tag or attribute name, or its plain
English sense. A word the core uses for how it is built stays out:
- **composite** (for `<group>`, `<repeat>`, `<select>`, …): name the tags, or say what they do
  ("a tag that holds others", "a choice");
- **template** for what is written inside a `<repeat>`: say "what is written inside the repeat".
  Where authors write a `<template>`, or in its plain sense (an editor snippet), it is fine;
- **wrapper** (a group, iteration, pick or case holding several components): say what holds them;
- **state variable** and **prop**: say "property";
- **replacement**, **shadow**, **sugar**, **essential** and **adapter** in their implementation
  senses;
- internal ids and names, such as `componentIdx`, `_error`, `_copy` and other tags starting with
  `_`, also as the type of an attribute or property (`_componentWithSelectableType`): name what
  the author writes instead ("number, math, text or letters, by `type`").

**Examples.**
| Written | Help shows |
|---|---|
| `<re‸peat for="1 2" valueName="v"><p>$v</p></repeat>` | a summary of `<repeat>` that says what it does without "template", for instance "Shows what is written inside it once for each item of `for`" |

**Exceptions.** The words of a diagnostic: DIAGNOSTICS-2.3.

**Related.** DIAGNOSTICS-2.3, PLACEMENT-1.1.

**Status.** Known violations: #2588 (the schema's descriptions still say "template", "composite"
and "state variable": help on `<repeat>` says "Repeats template content for each item in a
source").

### EDITOR-2.6: the editor follows the text, not the viewer's last update

**Rule.** What the editor shows comes from three sources:
1. **The text:** the parser, the schema and the name resolver give tag and attribute names, what
   a name reaches, and a repeat's names.
2. **What the DoenetML decides at load:** each property's type (TYPES-2.1), an answer's response
   fields (ANSWERS-1.2), a module's declared attributes, and every error (DIAGNOSTICS-1.1).
3. **What depends on values:** the value-driven infos (DIAGNOSTICS-2.2), and anything a drag or
   an input changes.

Information from the first two sources follows each edit, without the viewer. Information from
the third comes from the viewer's last run. While a new answer is being worked out, the editor
keeps the last one for the parts of the document the edit didn't change. It never falls back to
a generic answer that is wrong: a false error is worse than a missed one (DIAGNOSTICS-2.7).

**Text that is invalid only while being typed:**
- a diagnostic for the unfinished tag or reference at the cursor waits until typing pauses or
  the cursor leaves it; diagnostics elsewhere aren't held back;
- an unfinished tag doesn't take over the rest of the document: when a new parse fails only near
  the cursor, names, autocomplete, help and diagnostics for the rest come from the last parse
  without errors there, until the text parses again.

**Examples.**
| Written | The editor shows |
|---|---|
| `<setup><module name="m"><moduleAttributes><number name="a">1</number></moduleAttributes></module></setup><module copy="$m" a="2"/>`, then any edit | no diagnostic at `a`, before and after the resolver answers again, and before the viewer updates |
| `<point name="P"/>` (newline) `<p>$P.x</p>`, then `<p` typed at the end of the first line | no diagnostic in the second line; autocomplete after `$P.` still offers `x` and `y`, and help on `x` is the point's property |

**Exceptions.** The viewer, when it updates, shows every error as an error box: DIAGNOSTICS-1.2.

**Related.** EDITOR-2.2, DIAGNOSTICS-1.1, DIAGNOSTICS-1.2, DIAGNOSTICS-2.7.

**Status.** Known violations: #2786 (before the resolver first answers, a module copy's declared
attribute is flagged as unknown), #2838 (help and autocomplete read only the text and the viewer's
last run, not the load-time checks; whether that can rerun after each pause in typing is measured
there first), #2842 (an unfinished `<p` makes the `<p>` after it a diagnostic; a diagnostic at the
cursor isn't held).
