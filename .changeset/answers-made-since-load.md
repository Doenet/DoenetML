---
"@doenet/doenetml-headless": patch
---

In a document that changed after it was loaded, each answer's credit if submitted is its own, and its stable key follows what shows. Once a repeat had grown, `creditAchievedIfSubmit` could be 0 for an answered answer, or be given to another iteration's; and an answer in a case newly shown had no stable key until the state was loaded again. An answer whose credit cannot be computed, as where what the document shows hangs on the attempts left, now says so in `error`, and `gradeState` gives its stored credit.
