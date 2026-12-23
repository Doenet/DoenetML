/**
 * This module provides re-exported functions and commands for converting DoenetML to PreTeXt XML.
 */

// `renderers` first: it and the components it names import each other
// (through `element.tsx` and `get-component.ts`), and its table reads
// the components when it runs, so the components must have run by then,
// which they have only when `renderers` is entered first.
export * from "./renderers/renderers";
export * from "./renderers/types";
export * from "./renderers/pretext-xml";
export * from "./utils/pretext/render-to-pretext";
export * from "./utils/pretext/ensure-pretext-tag";
export * from "./utils/pretext/normalize-attrs";
export * from "./utils/pretext/extract-images";
export * from "./utils/pretext/xast-reconciler";
