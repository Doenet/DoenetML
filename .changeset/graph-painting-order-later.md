---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

What a graph draws in one layer is painted in the order written, also where some of it appears later, a polygon gets another number of vertices or an object's `layer` changes: it was painted over everything in its layer. Of two objects under the pointer, the one painted over the other is the one dragged, unless a reader has dragged one already (#5750).
