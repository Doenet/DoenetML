---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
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

The reader drags a premise onto a response, or, with no dragging at all, picks a response in the list on the premise card and presses its **Match** button (with `allowMultipleMatches`, ticks checkboxes instead); the list alone changes nothing, so arrow keys never move an item by accident, and **Check Work** waits, saying so, while a choice is not applied. In one-match mode a matched premise is used up: it leaves the premises column and appears under its response, where a **Move** list and button move it and another button removes it. **Reset** clears everything, focus follows each change, and every change is announced to a screen reader.

Each premise earns an equal share of the credit by default; `matchPartial="false"` makes it all-or-nothing. A submission with nothing matched earns no credit; once anything is matched, a distractor premise left unmatched earns its share. An item made inside a `<match>` by a `<repeat>`, `<group>`, `<conditionalContent>` or a reference belongs to that match. A submission records each premise's responses as their indices in the order written (so it can be graded again), with their text alongside. A `<matching>` with no `<label>` or `<shortDescription>` is reported as an accessibility violation. `@doenet/doenetml-headless` lists a `<matching>` among a document's answers and grades it as a whole, like a `<pretzel>`.

A PreTeXt or Runestone "cardsort" with labeled buckets corresponds to a `<matching>`: the buckets are responses and the cards premises.
