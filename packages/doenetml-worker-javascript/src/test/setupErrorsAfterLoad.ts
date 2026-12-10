import { afterEach } from "vitest";
import { checkNoErrorsAfterLoad } from "./utils/errorsAfterLoad";

// A test fails if a document it loaded reported an error after load
// (DIAGNOSTICS-1.1): the end-of-load assertion of `DiagnosticsManager`.
afterEach(() => {
    checkNoErrorsAfterLoad();
});
