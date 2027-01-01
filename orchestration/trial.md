# Trial of a cheaper model: four tasks each

2026-12-31 to 2027-01-01. Two fresh sessions got the same prompt and the same (medium) effort, and four different small tasks each: an issue with a spec case that fails today. A third session, on the current model, reviewed all eight fixes without knowing who wrote them or that a trial was running.

**In short:** the cheaper model's fixes cost about a fifth less once review, repairs and redoing its failed fix are counted, not half. Both models made mistakes that only the review found. Eight tasks can't show which one makes more.

## Cost

In units of the current model (1 unit = the price of 1,000 of its input tokens). The cheaper model's list price is half in every category.

| | Cheaper model | Current model |
|---|---|---|
| Four fixes, to the report | 961 | 1,806 |
| Repairs | 576 | 1,208 |
| of which writing the context again after the pause for review | about 350 | about 415 |
| Review (943 for all eight, split evenly) | 472 | 472 |
| Landing by another stream | 240 | 631 |
| **Total** | **2,248** | **4,116** |
| Fixes that landed | 3 of 4 | 4 of 4 |
| Cost per fix that landed | 750 | 1029 |
| Cost per task, with the failed fix redone by the current model (estimate) | 819 | 1029 |
| The same, without the pause | 706 | 925 |
| Time: fixes, then repairs | 67 and 63 min | 40 and 81 min |

Landing the current model's fixes cost more partly by chance: the branch moved by over 40 commits meanwhile, and the landing stream's context was compacted during it (about 145 units). That doesn't change the order. The full checks after landing are not counted. The review took a further 83 minutes, for both.

## What was wrong at first

| | Cheaper model | Current model |
|---|---|---|
| Good as it was | #4825 | #5459, #5841 |
| Small repair | #5534 with #5589 (a cost record not updated), #5870 (a native guard test red) | #5465 (a new wrong equation, a missing info, a name lost) |
| To redo | #5472 (wrong level in some documents, silent in seven plain forms, a test that fixes a miss as correct) | half of #5869 (false infos, silent in three forms) |

- The cheaper model's two small faults were red native tests. It had said that it hadn't run those in full, so a rule to run them would have caught both.
- The larger fault was the same in both: comparing the written text instead of the values. Each author's own tests passed.

## Recommendation

Don't move a quarter of the work yet. Give the cheaper model small tasks that have a failing spec case and touch one or two files, in the small-start environment; have it run the whole native suite before it reports; and have every fix reviewed by the current model before it lands. Do that for about 12 more tasks, and compare repairs and redone fixes again. If no more than about one in six has to be redone, widen it; otherwise stop.

The review found a serious fault in a fix of each model. So reviewing the current model's diagnostic fixes too is worth considering, at about 120 units each.

**How sure:** fairly sure that it costs less, because the price gap is large. Not sure that the quality is good enough: with four tasks each, one failure more or less is chance, and the tasks were not the same.
