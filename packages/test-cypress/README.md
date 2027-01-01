# Test Cypress

The pages the end-to-end Cypress specs visit, and the specs of `@doenet/doenetml`'s viewer and
`@doenet/standalone`. `npm run build` builds what the pages need first.

| Page                  | What it draws with                                                                       |
| --------------------- | ---------------------------------------------------------------------------------------- |
| `/`                   | `@doenet/doenetml`, on the cells core                                                    |
| `/legacy.html`        | the 0.7 viewer (`@doenet/doenetml-legacy`), on the JavaScript core                       |
| `/inline-worker.html` | `@doenet/doenetml`'s single-file build                                                   |
| `public/*.html`       | `@doenet/standalone`'s bundle, as a PreTeXt page loads it                                |

The 0.7 viewer's specs are in `packages/doenetml-legacy/test/cypress/e2e` and run against `/legacy.html`.

## Running

Run

```bash
npm run preview
```

to start a server that the cypress tests will point to. Then, in another terminal, run a command such as

```bash
npm run test-cypress
npm run test-cypress-all
```

to run the cypress tests.
