---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

A `<tabular>` or a `<spreadsheet>` with a width in pixels no longer runs off a narrow page: it shrinks to the page, and where its content needs more room it scrolls in place, with the scroll bar right at it. The text of one cell no longer runs into the next: where it would, the columns are as wide as what they hold, and the widths the author gave are kept wherever the text fits (#5907).
