---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

Add `<cardSort>`, an open card sort: the reader sorts a shuffled pool of `<card>`s into piles of their own making, and is graded against the piles the author wrote.

```xml
<cardSort>
  <label>Put together the expressions that are equal</label>
  <pile><card><m>2(x+3)</m></card><card><m>2x+6</m></card></pile>
  <pile><card><m>(x+1)^2</m></card><card><m>x^2+2x+1</m></card></pile>
  <card><m>x^2+1</m></card>
</cardSort>
```

A `<pile>` groups the cards that belong together; a `<card>` outside any pile belongs alone. Credit is the share of cards that would not have to move, and is all-or-nothing unless `matchPartial` is set. Cards are shuffled per variant (`shuffleOrder`), and `showNumPiles` tells the reader how many piles to make. `<cardSort>` is the open counterpart of the closed sort `<matching>`; a PreTeXt or Runestone "cardsort" with labeled buckets corresponds to `<matching>`.

New on both `<cardSort>` and `<matching>`: `showItemFeedback` marks the items that need another look after Check Work, without saying where they go. Any move clears the marks.
