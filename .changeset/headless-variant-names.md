---
"@doenet/doenetml-headless": patch
---

A headless core has a new `variantNames`: the names of the document's variants in order, so that variant `i` is the entry at `i - 1`. Both cores provide it. A core implementing `HeadlessCore` outside this repository now needs this member.
