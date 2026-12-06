---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

A section's `weight` property reports the weight the section actually carries, and a `weight` that is ignored is warned about.

A section, paragraph, list or other container counts as one part of the score around it, weighed by its `weight`, only when it aggregates its scores (`aggregateScores`, on by default for `<problem>` and the other problem-flavored sections, and for the steps of a `<cascade>`). One that does not is looked through: its answers count individually, so a `weight` written on it has no effect. That used to happen silently, and `$section.weight` still reported the authored value. Now such a `weight` gives a warning (`doenet-w0254`) suggesting `aggregateScores`, and the warning goes away if the section comes to aggregate.

The `weight` property now reads the weight carried: the authored `weight` (default 1) when the section aggregates and has something to weigh, and 0 when it does not aggregate, or holds no answers, or only answers with `weight="0"`. It follows the document as it changes, such as answers appearing in a `<conditionalContent>`. Scores are unchanged: they already weighed sections this way.

An answer whose `weight` refers to the weight of a section containing it, such as `<answer weight="$prob.weight">` inside `prob`, is now a circular reference, since that section's weight depends on its answers' weights.
