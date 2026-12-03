---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

When a viewer's saved work cannot be loaded, the viewer no longer saves over it. Previously, if the host answered `SPLICE.getState` with an error, or returned saved state written by an earlier version of Doenet, the document started fresh and the first automatic save replaced the reader's stored work with that fresh document.

Now, while such a document is on screen, the viewer sends no `SPLICE.reportScoreAndState` (or `reportScoreAndStateCallback`) reports at all — neither state nor score — including on `SPLICE.flushState` and when the page is hidden. The notice that the saved work could not be loaded tells the reader that nothing they do is being saved, and offers a **Replace saved work with this** button. Pressing it saves the document on screen at once, replacing the stored work, and saving resumes as usual. A later `SPLICE.getState` answer that does restore the saved work also ends the hold. A host error without a string `message`, or one using an LTI platform code such as `unsupported_subject`, still shows no notice and does not start the hold.

For hosts that tear viewers down: during the hold a `SPLICE.flushState` is still acknowledged (`success: true`), but nothing has been saved, so a viewer unmounted or parked by the standalone coordinator or a windowed `doenetml-iframe` loses the work done since the failure, as the notice warns.

Closes #2759.
