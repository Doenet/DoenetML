# @doenet/doenetml-core

The one API every consumer of a DoenetML core uses, as ADR 0120 decides it
(`packages/cells-core/docs/adr/0120-one-core-api-a-synchronous-call-returns-its-diff.md`).
Those consumers are viewers, headless grading, tests, PreTeXt export,
printing and the language server.

A consumer loads a document and changes it only by calls. Every call is
synchronous, in the consumer's own thread, and returns a `CallResult`: the
flat-DAST diff it caused, plus the host requests, changed credit, changed
diagnostics and refused changes it produced. Nothing in a document changes
except in response to a call. A web worker, when one is wanted, is the
consumer's own wrapper around this API.

## Where the types come from

The API's data types are declared in Rust, in the cells core's `api` module
(`packages/cells-core/crates/cells-core/src/api.rs`). `tsify-next` generates
their TypeScript into the core's WebAssembly binding
(`@doenet/cells-core/pkg/cells_wasm.d.ts`), and `src/index.ts` re-exports
them. Change a type in Rust, never here, so the two cannot drift.

`src/index.ts` also declares the API's calls (`DoenetCore`, `DoenetDocument`,
`DocumentAnalysis`) over that data. When migration step 3 implements them,
the binding's generated signatures take their place.

## Status

This is migration step 1: the types, with no implementation. The package is
internal (private, not published); it is built, published and used when the
API is ready, at the cut-over (ADR 0120, Migration). Nothing imports it yet.
