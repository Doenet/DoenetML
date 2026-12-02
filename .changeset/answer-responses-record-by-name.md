---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

An `<answer>`'s responses are a record, reached by name. **Breaking:** positional responses are retired.

- **A field is the path from the answer to the response's source**, written after `currentResponses` or `submittedResponses`: `$a.submittedResponses.mi` for `<mathInput name="mi"/>` (or a `$mi` in an award). The path is resolved from the answer as a reference written there would be, so where two inputs share a name the path that reaches one is written (`$a.submittedResponses.sec1.m`), and an input a `<repeat>` makes, when it is one of the answer's responses (through `<considerAsResponses>`), is reached through its iteration (`$a.submittedResponses.r[2].mi`). A field naming nothing, more than one component, a component that isn't one of the answer's responses, or an entry of a response holding one value (`.ci[2]` of a `<choiceInput>` selecting one), or with an index that is no position (`.ci[0]`, `.ci[1.5]`), is the new error `doenet-e0101` at load. An answer made with `extend` or `copy` has the same fields, each reading its own response (`$a2.submittedResponses.mi`).
- **A component with several values is one response holding a list:** a `<choiceInput selectMultiple>` (`$a.submittedResponses.ci` is the list, `.ci[2]` its second item), a `<mathInput list>`, now a `<list type="math">` rather than a math holding a list, also through `<considerAsResponses>$mi</considerAsResponses>`, and a list marked a response. `numResponses` counts them once.
- **No index right after the record:** `$a.currentResponses[2]` is an error at load (`doenet-w0188`, now an error there). Name the input and write its name instead.
- **`submittedResponse` and `currentResponse` (singular) name the one response** of an answer that has one; with several, the singular is the new error `doenet-e0102` at load, suggesting the record and a name. The positional `submittedResponse2`, `currentResponse1`, … are retired with the same error.
- `<list extend="$a.submittedResponses"/>` gives a list of responses that share one type.
- **The `submitted` event** keeps its ordered list of responses and adds `responseSources`, the path of each response's source from the answer (`mi`, `sec1.m`, `r[2].mi`), or `null` for one with no name or no source (a property such as `$P.x` read in an award). The editor's responses tab shows it.
- **A host reading the `submitted` event sees a new shape for a component with several values:** it is one entry of `response` holding the list of its values, with the list type in `componentTypes` and its values joined by commas in `responseText`. A `<choiceInput selectMultiple>` with `p` and `q` selected was `response: ["p", "q"]`, `componentTypes: ["text", "text"]`, and is now `[["p", "q"]]`, `["textList"]`, `responseText: ["p, q"]`; a `<mathInput list>` was one math holding a list (`[["list", "x", "y"]]`, `["math"]`) and is now `[["x", "y"]]`, `["mathList"]`. Single-valued responses are unchanged.
- A state saved before this change loads: a saved response that a component with several values now gives as a list is read as a list.

Closes #2721.
