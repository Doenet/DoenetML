/**
 * The name of an error that says a file the core needs could not be loaded,
 * which the viewer shows as that (`isMissingFileError` in
 * `packages/doenetml/src/state/boot.ts`, a literal of the same value, as for
 * `./documentBuildError.ts`). A name, because it is what Comlink passes on
 * of an error besides its message.
 */
export const MISSING_FILE_ERROR_NAME = "DoenetMissingFileError";

/** What loading a file threw, as such an error. */
export function missingFileError(cause: unknown): Error {
    const error = new Error(
        cause instanceof Error ? cause.message : String(cause),
    );
    error.name = MISSING_FILE_ERROR_NAME;
    return error;
}
