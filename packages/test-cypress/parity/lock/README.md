# The parity harness's CI lock

The `Viewer parity lock` job in CI runs the parity harness on the fixed
documents of `documents/` and fails when the two viewers differ in a way that
`known.json` doesn't record. So a change can't make the prototype viewer drift
further from the JavaScript viewer unnoticed.

A recorded difference that is gone is, for now, a warning (an annotation on the
run listing what to retire), not a failure: with many streams pushing to
`claude/cells-exit`, a lock that failed on fixes would have every stream
re-record this one shared file. Stream L re-records `known.json` with each
3-hourly re-ranking, in its own commit. **When the streams settle, and before
#4042 merges, make fixes fail too** (`--strict`, or `PARITY_LOCK_STRICT=1` in
the job), so each record is a self-checking known failure.

```bash
# build the host, then run and check (about a minute locally)
npm run build -w @doenet/test-cypress
npm run parity:lock -w @doenet/test-cypress

# rewrite known.json from the run, keeping each record's issue; review its
# diff before committing (stream L does this every 3 hours)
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
