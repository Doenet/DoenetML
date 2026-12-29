---
"@doenet/doenetml-headless": patch
---

`gradeState` reads the variant of a state the cells core saved (`coreInfo.variantIndex`), beside the JavaScript core's `generatedVariantString`, so a state saved through the core API is graded instead of refused.
