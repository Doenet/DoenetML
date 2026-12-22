/**
 * The flat DAST the JavaScript core's renderer instructions are converted
 * to: the shape the Rust core produces and `doenetml-prototype`'s renderers
 * draw, with each element's renderer state values as its `props`.
 */
import type {
    DastError,
    ElementData,
    FlatDastElement as RustFlatDastElement,
    FlatDastElementContent,
    FlatDastRoot,
} from "lib-doenetml-worker";

export type { DastError, FlatDastElementContent };

/** An element, with the state values its renderer draws as `props`. */
export type FlatDastElement = Omit<RustFlatDastElement, "data"> & {
    data: ElementData & {
        props?: Record<string, any>;
        /**
         * The component this element draws for, when that is not the element
         * itself: a component adapted from another (a `<function>` in a graph
         * is drawn by a `<curve>` adapted from it) records the `componentIdx`
         * of the component it was adapted from (the JavaScript core's
         * `effectiveIdx`). Absent for a component drawn as itself. Only the
         * JavaScript core sets it.
         */
        adapted_from?: number;
    };
};

/** A flat DAST whose elements may be errors as well as elements. */
export interface FlatDastRootWithErrors extends Omit<FlatDastRoot, "elements"> {
    elements: (DastError | FlatDastElement)[];
}
