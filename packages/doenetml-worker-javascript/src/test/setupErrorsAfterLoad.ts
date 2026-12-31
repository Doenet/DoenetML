import { afterEach } from "vitest";
import { checkNoErrorsAfterLoad } from "./utils/errorsAfterLoad";
import { installInternalReadTracing } from "./utils/trace-internal-reads";

// A test fails if a document it loaded reported an error after load
// (DIAGNOSTICS-1.1): the end-of-load assertion of `DiagnosticsManager`.
afterEach(() => {
    checkNoErrorsAfterLoad();
});

// Which tests read private state, when `DOENET_TRACE_INTERNAL` is set (the
// check behind the `internal` tag; see `utils/trace-internal-reads.ts`).
installInternalReadTracing();
