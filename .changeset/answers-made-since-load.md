---
"@doenet/doenetml-headless": patch
---

In a document that changed after it was loaded, each answer's credit if submitted is its own, and its stable key follows what shows. Once a repeat had grown, `creditAchievedIfSubmit` could be 0 for an answered answer, or be given to another iteration's; and an answer in a case newly shown had no stable key until the state was loaded again. `gradeState`, which grades a state it has just loaded, was not affected.
