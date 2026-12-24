---
"@doenet/doenetml-iframe": patch
---

The page's virtual keyboard loads MathJax for its keys only when the embedded viewer needs them. A viewer whose bundle speaks the new keyboard keys protocol (the cells prototype's standalone) has the keys drawn once its document has a math input, or when the reader opens the tray; on a document without one, the page then loads no MathJax at all, about 30 MB less. Any other bundle has the keys drawn as soon as it has loaded, before its document renders, as before. Nothing waits forever: the keys are drawn after 15 s without word from the iframe, or at once on the tray's first opening, and an opened tray slides in only once its keys are typeset.
