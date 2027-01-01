/**
 * What a viewer shares with the editor drawn around it, for the viewer to
 * import rather than keep a second copy of: some of it is state a page must
 * hold once (the chrome's language context, `DynamicMath`'s typeset queue).
 * `@doenet/doenetml-legacy`'s viewer does; `@doenet/doenetml`'s takes
 * `utils/lazyChunk`, for its lazy editors, and `utils/mathWasm`.
 */
export * from "./utils/diagnostics";
export * from "./utils/DynamicMath";
export * from "./utils/i18n";
export * from "./utils/lazyChunk";
export { initMathEngine } from "./utils/mathWasm";
export * from "./utils/theme";
export * from "./utils/variants";
export * from "./utils/visibility";
