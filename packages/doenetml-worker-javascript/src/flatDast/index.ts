/**
 * The JavaScript core's renderer instructions as flat DAST: what the worker
 * (`@doenet/doenetml-worker`) sends `doenetml-prototype`'s renderers, and
 * what the headless core's `getFlatDast` returns.
 */
export {
    flatDastFromJS,
    applyElementJsToRustFixups,
    childInstructionToContent,
    type ComponentInstruction,
    type UpdateInstruction,
    type RendererStateToUpdate,
} from "./flatDastFromJS";
export {
    flatDastUpdateFromJS,
    collectInstructionMaps,
    seedInstructionMaps,
    type FlatDastElementUpdateFromJS,
} from "./flatDastUpdateFromJS";
export {
    applyCompositeListWrapping,
    type ChildContent,
    type CompositeReplacementRange,
} from "./compositeListWrapping";
export type {
    DastError,
    FlatDastElement,
    FlatDastElementContent,
    FlatDastRootWithErrors,
} from "./types";
