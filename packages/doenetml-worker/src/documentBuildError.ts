/**
 * The `name` given to an error that came from building this document, as
 * opposed to the worker being unwell.
 *
 * The distinction decides whether a retry can possibly help. A worker that died
 * mid-handshake is worth another attempt; a document that cannot be built fails
 * the same way every time, so retrying spends the reader's one retry -- and the
 * handshake's attempts before it -- on something that cannot succeed, then
 * advises a reload that cannot either (#1920).
 *
 * Carried in `name` rather than in a property because that is what survives the
 * worker boundary: Comlink serializes a thrown `Error` as its `message`, `name`
 * and `stack`, and rebuilds it with `Object.assign`, so an extra own property is
 * dropped. (The main-thread-only flag in `coreWorkerBoot`'s `isHandshakeTimeout`
 * does not have this problem, which is why it can use a property.)
 *
 * In a module of its own so the cells worker, which carries neither the
 * JavaScript nor the Rust core, marks its failures with the same name.
 */
export const DOCUMENT_BUILD_ERROR_NAME = "DoenetDocumentBuildError";
