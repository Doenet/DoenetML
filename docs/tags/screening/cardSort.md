# Screening: the cardSort tests

Where each of the JavaScript core's tests of `<cardSort>` went, by the line it starts on, sorted
into the categories of the [README](../README.md#the-categories): a case in a tag spec or under a
principle; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`cardSort.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/cardSort.test.ts)
- [`utils/cardSort.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/cardSort.test.ts),
  the tests of the function that grades a card sort, called directly

The last column is the tags each test carries: `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"), here mostly the key
(`correctMatches`) or what the renderer is sent. Tags written on a `describe` aren't read. The suite
is frozen, so a test's tags don't follow its category here. A test tagged `internal` that also
checks something public (the credit, the piles, a warning) is sorted by that.

The tests are screened against the [`<cardSort>`](../cardSort.md) spec. Most move cards, which no
step does yet (`a step for <cardSort>`): the cases check what holds before the reader moves
anything, and those rows name the statement that states the rest. The key a card sort is written
with shows only in the credit, so the rows that read it wait on the step too. The card marks of
`showItemFeedback` wait on `a renders field` as well, and the random ids of the cards in the page's
markup on `an element's id in the page's markup`.

## [`cardSort.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/cardSort.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 120 | is drawn by <matching>'s renderer | JavaScript internals |  | A card sort's class names the matching's renderer: which renderer draws it is the JavaScript core's. |  |
| 128 | keeps one positive whole pile number per card, else the pool | open: needs a format feature | `a step for <cardSort>`, `cardSort.saving`, #4528 | The function that reads a saved state back, called directly: a state a reader saves is restored to each card's pile, as cardSort.saving states, which a case reaches only after moves. Entries that aren't one positive whole number go to the pool, a state no reader saves; and a state of another length puts every card there, a state saved before an edit of the document, which is #4528's (SAVING's Tier 3 note). As at `980: restore rules: bad entries go to the pool; another number of cards puts all in the pool`. |  |
| 147 | structure: <pile> and <card> unwrap through <match> and <premise>; the key | open: needs a format feature | `a step for <cardSort>`, `cardSort.key`, `cardSort.properties: the properties of a card sort, written and by default` | The defaults (`matchPartial` false, `Cards`, `Piles`), every card in the pool, no pile made and no warning: the case. The key (`correctMatches`, the number of key piles) and what the renderer isn't told are read from state that isn't public; the key shows only in the credit, which needs a step. | internal |
| 218 | cards a composite makes inside a <pile> belong to that pile | open: needs a format feature | `a step for <cardSort>`, `cardSort.key`, `cardSort.diagnostics: a pile inside a pile is a pile of its own, with a warning at the inner one` | Cards a `<repeat>`, a `<group>`, a `<conditionalContent>` or a reference makes inside a pile belong to it, and sorting them so earns 1. The key shows only in the credit, which needs a step. The test also expects a warning for a pile inside a pile, which `cardSort.diagnostics` states, and its case checks (#5243). | internal |
| 304 | a card copied out of a <pile> is a pile of its own | open: needs a format feature | `a step for <cardSort>`, `cardSort.key` | A card written outside every pile, extending one in a pile, belongs alone. The key shows only in the credit, which needs a step. | internal |
| 328 | setMatch in open mode: new piles take the smallest free number, nothing renumbers | open: needs a format feature | `a step for <cardSort>`, `cardSort.reader` | Moves into new and existing piles, back to the pool, and the numbers: a pile with no card is gone, the rest keep theirs, and a new pile takes the smallest free one. Moves the core ignores (a pile no card is in, a card named by its place in the order written) are between the core and its renderer. Every part moves cards. | internal |
| 427 | "new" on a card already alone in its pile changes nothing | open: needs a format feature | `a step for <cardSort>`, `cardSort.reader` | A card alone in its pile, moved to a new pile, stays in its pile, though a smaller number is free. |  |
| 450 | setMatchWith: join the card's pile, or make a new pile of both | open: needs a format feature | `a step for <cardSort>`, `cardSort.reader` | A card dropped onto a card in a pile joins it, and onto a card in the pool makes a new pile of the two. |  |
| 504 | Reset puts every card in the pool | open: needs a format feature | `a step for <cardSort>`, `cardSort.reader` | Reset puts every card in the pool, and the next new pile is 1. | internal |
| 528 | disabled and fixed: no action changes the piles | open: needs a format feature | `a step for <cardSort>`, `cardSort.reader` | A card sort made `disabled` or `fixed` by an input takes no move, not even Reset. |  |
| 564 | submit records each card's pile number; all-or-nothing by default | open: needs a format feature | `a step for <cardSort>`, `cardSort.credit: every card in the pool earns no credit, with matchPartial too, and the record holds the pool's 0` | A submission records each card's pile, `0` for the pool, and earns 1 only when the piles are the key's, whatever their numbers. The case checks a submission with every card in the pool; the rest moves cards. |  |
| 610 | the record pairs each pile number with the card's text | open: needs a format feature | `a step for <cardSort>`, `the "submitted" event` | The record a host receives at a submission gives each card's pile and text. A case can't read it, and the piles need a step. | internal |
| 641 | poolLabel and pilesLabel set the two column headings | tag spec case | `cardSort.properties: the properties of a card sort, written and by default` | `poolLabel` and `pilesLabel` as written. The test also reads `premisesLabel` and `responsesLabel`, which a card sort shares with a matching for its renderer. |  |
| 653 | matchPartial: the share of cards that would not have to move | open: needs a format feature | `a step for <cardSort>`, `cardSort.credit` | With `matchPartial`, the share of cards in place: a loose card in the pool or in a pile of three costs its share, and two cards that belong together, each alone, earn nothing. |  |
| 687 | showNumPiles tells the renderer the number of piles in the key | open: needs a format feature | `a renders field`, `cardSort.feedback` | With `showNumPiles` the renderer is sent the number of piles in the key, which it tells the reader; no `renders` field describes a card sort. | internal |
| 701 | hidden cards take no part; a pile with only hidden cards keeps its number | open: needs a format feature | `a step for <cardSort>`, `cardSort.key` | A card hidden by an input is out of its pile, the key and the credit, can't be moved, and is back in its pile when shown. Every part moves cards. | internal |
| 771 | diagnostics | tag spec case | `cardSort.diagnostics: a pile of two cards, one hidden, is no pile of two, and nor are cards all hidden, or an info where an input hides one`, `cardSort.diagnostics: no card, no pile of two cards, and look-alike cards in different piles are warnings at the card sort`, `cardSort.diagnostics: a pile with no card is a warning at the pile`, `DIAGNOSTICS-1.3: a matching and a card sort with no short description and no label are reported; a short description or a label names them`, `cardSort.diagnostics: a pile inside a pile is a pile of its own, with a warning at the inner one`, `cardSort.diagnostics: something other than a card in a pile is one warning at it` | No card, no pile of two shown cards, look-alike cards in different piles (white space collapsed; not within one pile), an empty pile, a card sort with no label, a pile inside a pile and something else in a pile. A pile whose second card is hidden, and every card hidden, leave no pile of two shown: the first case. | internal |
| 903 | variants: the cards are shuffled per variant, and the saved piles survive another shuffle | open: needs a format feature | `a step for <cardSort>`, `cardSort.order: the order is drawn from the variant, the same at a reload`, `cardSort.saving` | The cards are shown in an order drawn from the variant, the case; piles saved in one variant are restored to the same cards in another, which needs a step. | internal |
| 980 | restore rules: bad entries go to the pool; another number of cards puts all in the pool | open: pending a decision | #4528 | A saved state edited by hand, which no reader makes, and one restored into a document with another number of cards. Whether saved state survives an edit of the document is a decision not yet made (#4528, SAVING's Tier 3 note). |  |
| 1065 | the markup and the slot values do not depend on the order the cards were written in | open: needs a format feature | `a step for <cardSort>`, `an element's id in the page's markup`, `a renders field` | The same key written in two orders draws the same at each place and gets random ids in the markup, after the same moves. The ids and what each place draws are read by no check, and the moves need a step. | internal |
| 1128 | a stray list child does not move the cards out of their slots | open: needs a format feature | `a step for <cardSort>`, `a renders field`, `cardSort.reader` | With a list written among the cards, each place draws the card the core has there, and a move by place moves the card drawn there. What each place draws is sent to the renderer, which no `renders` field describes for a card sort, and the move needs a step. | internal |
| 1178 | extend and copy keep the key, and it works inside select and repeat | open: needs a format feature | `a step for <cardSort>`, `cardSort.key` | An extend, a copy, a card sort in a select's option and one in each iteration of a repeat load with no error and have the key; an extend shares its source's piles, and each iteration has its own. The key and the piles need a step. | internal |
| 1275 | marks the placed cards that would have to move, by display slot; any move clears them | open: needs a format feature | `a step for <cardSort>`, `a renders field`, `cardSort.feedback` | With `showItemFeedback`, a submission marks the cards in piles that would have to move, not one in the pool; any move clears the marks. The marks are sent to the renderer, which no `renders` field describes, after moves, which need a step. | internal |
| 1316 | marks are in display slots under a shuffle | open: needs a format feature | `a step for <cardSort>`, `a renders field`, `cardSort.feedback` | A mark names the place the card is shown at under a shuffle. As at 1275. | internal |
| 1341 | no marks unless showItemFeedback, showCorrectness and not handGraded | open: needs a format feature | `a step for <cardSort>`, `a renders field`, `cardSort.feedback` | No marks without `showItemFeedback`, with `showCorrectness="false"` or with `handGraded`. As at 1275. | internal |
| 1364 | comes from the submitted piles, and a card hidden at submission is not marked | open: needs a format feature | `a step for <cardSort>`, `a renders field`, `cardSort.feedback` | A card hidden at the submission is recorded in pile 0 and not marked, and showing it again clears the marks. As at 1275. | internal |

## [`utils/cardSort.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/cardSort.test.ts)

Every test here calls the grading function directly and is tagged `internal` on its `describe`,
which isn't read. A test that checks what a reader earns or sees is sorted by that; inputs no
document can give are the JavaScript core's internals.

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 220 | row.name | open: needs a format feature | `a step for <cardSort>`, `cardSort.credit`, `cardSort.credit: every card in the pool earns no credit, with matchPartial too, and the record holds the pool's 0` | The table of piles and the credit each earns with `matchPartial`: the share of cards in place, by the best pairing of the reader's piles with the key's. The rows with every card in the pool earn 0, as the case submits; the others need cards moved. |  |
| 233 | row.name | open: needs a format feature | `a step for <cardSort>`, `cardSort.credit` | The same table without `matchPartial`: 1 only when the piles are the key's. Each row needs cards moved. |  |
| 244 | matchPartial defaults to false | open: needs a format feature | `a step for <cardSort>`, `cardSort.properties: the properties of a card sort, written and by default` | Without `matchPartial`, piles half right earn 0. The case states the default; a credit below 1 needs cards moved. |  |
| 257 | tie row gives the same marks on every run | open: needs a format feature | `a step for <cardSort>`, `a renders field`, `cardSort.feedback` | Where two pairings earn the same, which cards are marked to move is the same every time. The marks need moves and a renders field. |  |
| 273 | tie rule follows the first card, not the order key piles are given | open: needs a format feature | `a step for <cardSort>`, `a renders field`, `cardSort.feedback` | The same tie rule: the marks follow the cards, not the order the piles are written in. |  |
| 287 | an earlier student pile takes the earliest key pile among ties | open: needs a format feature | `a step for <cardSort>`, `a renders field`, `cardSort.feedback` | The same tie rule, for the reader's piles. |  |
| 304 | itemsToMove includes pool cards and is sorted | JavaScript internals |  | The list of cards to mark, as the function hands it to the core: its order is the function's. |  |
| 323 | no cards: credit 0 and a warning | tag spec case | `cardSort.credit: a card sort with no card earns no credit, with matchPartial or without`, `cardSort.diagnostics: no card, no pile of two cards, and look-alike cards in different piles are warnings at the card sort` | A card sort with no card earns 0 with `matchPartial`, as the case submits through a section; the warning for it is the diagnostics case. The function's `noCards` flag is internal. |  |
| 338 | bad numCards counts as no cards | JavaScript internals |  | A count of cards no document can give (negative, fractional, missing), passed to the function directly. |  |
| 351 | empty student piles array: everything in the pool | tag spec case | `cardSort.credit: every card in the pool earns no credit, with matchPartial too, and the record holds the pool's 0` | Every card in the pool earns 0 with `matchPartial`, as the case submits. |  |
| 362 | empty student piles are ignored | JavaScript internals |  | An empty pile handed to the function: a reader's pile with no card is gone (`cardSort.reader`), so no document gives one. |  |
| 372 | a card in two student piles counts only in the first | JavaScript internals |  | A card in two piles at once, which no reader's moves can make. |  |
| 387 | a card repeated in one pile counts once | JavaScript internals |  | A card twice in one pile, which no reader's moves can make. |  |
| 398 | out-of-range and non-integer indices are ignored | JavaScript internals |  | Card numbers no document gives, passed to the function directly. |  |
| 412 | a card in no key pile is treated as loose | JavaScript internals |  | A key that leaves a card out, which the core never builds: a card outside every pile is a pile of its own (`cardSort.key`). |  |
| 428 | many key piles are still graded exactly, with no warning | open: needs a format feature | `a step for <cardSort>`, `cardSort.credit` | The best pairing is found however many piles the key has. Needs cards moved. |  |
| 643 | agrees with the earlier bitmask solver on 200 cases of 20 to 30 key piles | open: needs a format feature | `a step for <cardSort>`, `cardSort.credit` | The credit is the best pairing's, checked against an exhaustive search. Needs cards moved. |  |
| 709 | agrees with the earlier bitmask solver, marks included, on the small cases | open: needs a format feature | `a step for <cardSort>`, `a renders field`, `cardSort.credit`, `cardSort.feedback` | The same, with the marks. |  |
| 740 | matches on 400 seeded random cases | open: needs a format feature | `a step for <cardSort>`, `cardSort.credit` | The same, on random piles. |  |
