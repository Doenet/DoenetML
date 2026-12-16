export {
    createHeadlessCore,
    type CreateHeadlessCoreOptions,
} from "./createHeadlessCore";
export {
    gradeState,
    type GradeStateOptions,
    type GradeStateResult,
    type GradedAnswer,
} from "./gradeState";
export {
    check,
    type CheckOptions,
    type CheckResult,
    type CheckedAnswer,
} from "./check";
export {
    setValue,
    submit,
    SETTABLE_COMPONENT_TYPES,
    type ValueTarget,
    type ValueToSet,
} from "./setValue";
export { HeadlessError, type HeadlessErrorCode } from "./errors";
export { defaultCoreFactory } from "./defaultCore";
export { RESOLVER_WASM_ENV } from "./resolverWasm";
export type {
    HeadlessAction,
    HeadlessActionResult,
    HeadlessAnswer,
    HeadlessComponent,
    HeadlessCore,
    HeadlessCoreCapabilities,
    HeadlessCoreFactory,
    HeadlessCoreOptions,
    HeadlessDocumentCredit,
    HeadlessPathResolution,
    HeadlessReferenceDiagnostic,
    HeadlessReferenceShown,
    HeadlessReferenceSite,
    HeadlessReferenceValue,
    HeadlessSavedState,
    DiagnosticRecord,
} from "@doenet/utils";
