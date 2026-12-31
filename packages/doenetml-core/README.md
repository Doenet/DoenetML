# @doenet/doenetml-core

The one API every consumer of a DoenetML core uses, as ADR 0120 decides it
(`packages/cells-core/docs/adr/0120-one-core-api-a-synchronous-call-returns-its-diff.md`).
Those consumers are viewers, headless grading, tests, PreTeXt export,
printing and the language server.

A consumer loads a document and changes it only by calls. Every call is
synchronous, in the consumer's own thread, and returns an `Update`: the
tree changes it caused, plus the host's questions, the credit, what it
refused, and, from a call that compiles, the diagnostics. Nothing in a document changes
except in response to a call. A web worker, when one is wanted, is the
consumer's own wrapper around this API.

[`docs/api.md`](docs/api.md) explains the API as a consumer uses it.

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

Migration step 3 is under way. The cells core implements the API in
`src/cells/`: loading a core (`loadCore`), a document's load, its reads, its
state and the host's calls. The verbs, credit and property requests come
next, then time. The cells bridge, the loader and their helpers are in
`src/cells/bridge/`; the cells worker (`packages/doenetml-worker/src/cells`)
is a consumer of this package.

The package is internal (private, not published). It is published when the
API is ready, at the cut-over (ADR 0120, Migration).

## Tests

`npm test -w @doenet/doenetml-core` runs the document through the API alone,
on the cells core's test build (`pkg-test/`, which it builds first).
