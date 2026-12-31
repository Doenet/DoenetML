---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A graph with the PreFigure renderer draws more functions, and warns only of what PreFigure can't do:

- A function of a variable with a name that is a word of Python's, such as `lambda`, is drawn. It was left out, with a warning.
- A function, a curve, a region or a field of a formula with a symbol that is none of its variables, such as `k x`, still isn't drawn, but no longer has a warning: it has no value, so no renderer draws it.
- A warning that a field's `markLength`, `normalize` or `lineStyle` does nothing or looks different is at the attribute, and there is a new one for a field's `lineOpacity`, which PreFigure ignores. The warning that a curve's label isn't drawn is at the `<label>`.

Closes #5666, closes #5699, closes #5700, closes #5703.
