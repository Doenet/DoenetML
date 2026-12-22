/**
 * This package's own instance of `@doenet/i18n`, which its viewer reads
 * (`index.ts` explains why there can be more than one in a bundle). A
 * library drawn on the same page that needs the catalogs, the translators
 * or the locale resolution, the prototype viewer among them, imports them
 * from here (`@doenet/doenetml/i18n.js`) so the page holds one copy, as
 * `npm run check:i18n-instances` requires.
 */
export * from "@doenet/i18n";
