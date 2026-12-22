# The parity harness's CI lock

The `Viewer parity lock` job in CI runs the parity harness on the fixed
documents of `documents/` and fails when the two viewers differ in a way that
`known.json` doesn't record, or when a recorded difference is gone. So a change
can't make the prototype viewer drift further from the JavaScript viewer
unnoticed, and a fix must take its record out, as a self-checking known
failure.

```bash
# build the host, then run and check (about a minute locally)
npm run build -w @doenet/test-cypress
npm run parity:lock -w @doenet/test-cypress

# after a fix (or an accepted change): rewrite known.json from the run,
# keeping each record's issue, and review its diff before committing
npm run parity:lock -w @doenet/test-cypress -- --record
```

## The documents

About 60 documents copied from the docs examples, the spec cases and the
Cypress specs (none random, so both cores draw the same values), each file's
first line naming where it came from. They are copies so an edit to the docs or
a spec doesn't change the set; add one from a harness run with
`node parity/lock.mjs --add <key> --from parity/out`, then `--record`.

## What is recorded

For each document, `known.json` lists its differences as signatures, each with
the issue that tracks it (by default the renderer's, from `owners.mjs`; edit it
when another issue is the right one, and `--record` keeps your edit):

| signature                    | meaning                                                               |
| ---------------------------- | --------------------------------------------------------------------- |
| `pixels`                     | more than 0.1% of pixels differ, with the page frame aligned          |
| `dom:<component>`            | an element that renderer draws is missing, extra or different         |
| `style:<component>:<prop>`   | a computed style differs on an element the DOM diff matched           |
| `failed:<viewer>`            | that viewer didn't render the document                                |

A difference inside a component that already differs the same way (another
missing element of a `p` already recorded as `dom:p`) isn't caught: the lock
is coarse on purpose, so it is stable across runners. The full harness report
(`npm run parity -w @doenet/test-cypress`) is the detailed view.
