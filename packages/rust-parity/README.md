# @doenet/rust-parity

A dashboard of how far the Rust DoenetML core (`packages/doenetml-worker-rust`)
is from parity with the JavaScript core it is replacing.

```
npm run parity -w @doenet/rust-parity
```

writes `out/parity-dashboard.html`, a self-contained page showing:

- which components, attributes and properties of the JavaScript core the Rust
  core implements, ranked by how often the tests use them;
- how the JavaScript worker's test suite does when run on the Rust core, with
  each failure classified by what it ran into first (a missing state variable,
  action, core API, test option, or a wrong value).
- by principle and tier: for each principle of `docs/principles/`, how many of
  the tests tagged with it (`principle("VALUES-1.2")`, see the worker's
  `src/test/principles/registry.ts`) hold on the Rust core, by tier, with the
  untagged tests as "unclassified" and the `internal` ones counted apart.

The data behind the page is in `out/parity-report.json`.

The same table for the JavaScript core, which shows its known violations (the
`it.fails` tests tagged with a principle), comes from a normal run of the
suite:

```
npm run parity:js-tests -w @doenet/rust-parity
npm run parity:report -w @doenet/rust-parity
```

`parity:js-tests` writes `out/principles-javascript.json`; the page shows its
table whenever that file is there, with the time it was run.

The test run takes 5 to 20 minutes, depending on the machine and its load.
Wireit caches it, so `npm run parity` reruns the tests only when the worker's
sources, its tests or the Rust core have changed. To rebuild the page from the
last test run without rerunning anything, use `npm run parity:report`.

## Inputs

- **JavaScript core:** `@doenet/static-assets`' generated schema
  (`src/generated/doenet-schema.json`). Regenerate it with
  `npm run build:schema -w packages/static-assets` after changing components.
- **Rust core:** `cargo run -p doenetml-core --example component_inventory`,
  which lists every Rust component's attributes, props and actions.
- **Tests:** the worker's Vitest suite run with `DOENET_TEST_CORE=rust`, which
  makes `createTestCore` run documents on the Rust core alone (see
  `packages/doenetml-worker-javascript/src/test/utils/test-core-rust.ts`). To run
  some tests that way yourself:

  ```
  npm run test:rust-core -w @doenet/doenetml-worker-javascript -- --run src/test/tagSpecific/math.test.ts
  ```

- **By principle:** `principles-reporter.ts`, a Vitest reporter both runs use,
  records each test's tags and whether it is an `it.fails` (Vitest's JSON
  report has the tags but not that), in `out/principles-rust.json` and
  `out/principles-javascript.json`. A test Vitest skips because its
  `describe`'s `beforeAll` threw is recorded as failed, with that error.

The dashboard's "How this is measured" section explains how each number is
computed and what it does not capture.
