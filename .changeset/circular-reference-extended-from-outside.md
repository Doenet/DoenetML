---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

Two components that extend or reference each other no longer stop the document from ever loading when something else extends one of them. In `<p name="p">a $q</p><p name="q">b $p</p>$p`, the circular references are reported as errors and the rest of the document renders, as they were without the last `$p`.
