---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Loading a document with many unique variants no longer briefly takes hundreds of megabytes of memory.

Choosing which unique variants a document offers built an array of every one of them, only to shuffle about the first hundred. A shuffled `<choiceInput>` of ten choices has 3,628,800 unique variants, so each load allocated over 120 MB that it dropped at once, and over 350 MB with a `<select>` of two beside it, which a browser worker on a device with little memory can ill afford. Now only the shuffled entries are kept. The variants chosen are the same as before for every document and variant index.
