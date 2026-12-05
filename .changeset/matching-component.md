---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Add `<matching>`, a matching problem: the reader matches each `<premise>` to one or more `<response>`s.

```xml
<matching>
  <label>Match each event with its year</label>
  <match><premise>Louisiana Purchase</premise><response>1803</response></match>
  <match><response>1776</response></match>
  <premise>The Moon landing</premise>
</matching>
```

A `<match>` groups premises with the response they match (one-to-one or many-to-one). A premise's `matches` attribute names its correct responses directly, and with `allowMultipleMatches` a premise can have several (many-to-many). A response nobody matches is a distractor, and so is a premise with no match. Premises and responses are shuffled per variant (`shuffleOrder`, on by default). The page knows them only by displayed position, and unnamed ones get random ids, so the pairs cannot be read from the page's markup.

The reader drags a premise onto a response, or uses the list (or checkboxes) on each premise card. Placed premises can be removed, **Reset** clears everything, and every change is announced to a screen reader. Each premise earns an equal share of the credit by default; `matchPartial="false"` makes it all-or-nothing. A `<matching>` with no `<label>` or `<shortDescription>` is reported as an accessibility violation.
