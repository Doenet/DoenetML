/**
 * The cells bridge's elements carry their props as `data.props`, which the
 * Rust core's `ElementData` type does not name; the worker declares it for
 * itself (`doenetml-worker/src/elementDataProps.ts`), and this package, which
 * type-checks the bridge it imports, declares it the same way.
 */
export {};

declare module "@doenet/doenetml-worker-rust" {
    interface ElementData {
        props?: Record<string, unknown>;
    }
}
