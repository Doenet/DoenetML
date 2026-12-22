---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

Viewer: `@doenet/doenetml/i18n.js` exports the viewer's localization runtime, so a page that also runs another Doenet viewer shares one copy of it, and the click-to-navigate choices and the viewer's base styles are modules of their own. Nothing changes for a page with one viewer.
