---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

Sections are numbered among themselves, and titled blocks share a counter of their own within their section (D66 decision 16, as PreTeXt does).

Every numbered sectional component used to share one counter, so an `<aside>`, a `<section>`, an `<aside>` and a `<section>` were Aside 1, Section 2, Aside 3 and Section 4. Now:

- **Sections** — `<section>`, `<subsection>`, `<subsubsection>`, `<paragraphs>` and `<problems>`/`<exercises>` — are numbered among themselves: the example above gives Section 1 and Section 2.
- **Titled blocks** — `<aside>`, `<definition>`, `<example>`, `<note>`, `<theorem>`, `<objectives>`, `<problem>`, `<exercise>`, `<question>`, `<activity>` — share a second counter within their section: Aside 1 and Aside 2. A block with `includeParentNumber` is numbered among the blocks of its section (Example 2.1, Example 2.2, whatever subsections are between them).

`sectionNumber`, `ownNumber`, the default titles and the link text of a `<ref>` follow. Numbering through a `<div>`, `<cascade>` or `<page>`, a list's numbering of its items (a `<problem>` in a `<problems>`, a `<part>`), and the unnumbered `<proof>` are unchanged. An `initializeCounters` entry from the hosting page starts the counter of the type it names: `section` the sections', and `problem` (or any block type) the blocks'.

This is a breaking change for content that numbered sections and blocks together, for example an activity with a `<section>` or an `<aside>` before its first `<problem>`: the numbers shown change.

Closes #1490.
