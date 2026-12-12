/**
 * The flat DAST the worker sends `doenetml-prototype` carries each element's
 * renderer state as `data.props` (`flatDastFromJS` in
 * `@doenet/doenetml-worker-javascript`, and the cells bridge's contracts),
 * which the Rust core's `ElementData` type does not name.
 */
export {};

declare module "./CoreWorker" {
    interface ElementData {
        props?: Record<string, unknown>;
    }
}
