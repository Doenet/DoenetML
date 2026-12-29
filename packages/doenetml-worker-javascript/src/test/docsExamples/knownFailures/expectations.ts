// The expectations of docs examples that a core is known to fail, by
// `exampleKey`, one JSON file per docs page under `./expectations/<core>/`
// (`./load.ts`): a docs example's `yaml expect` block, run as a case
// (`../docsExamples.ts`). Each entry names the issue that tracks the core's
// gap, says in one line how the expectation fails, and lists in `fails` what
// fails: substrings of the failure lines the runner reports
// (`../../principles/namedFailures.ts`). A listed expectation must fail as
// `fails` names: one that passes, fails in a way `fails` doesn't name, or no
// longer fails in a way it names, fails its test. Remove an entry of `fails`
// when its failure is fixed, and the whole entry when nothing fails.
//
// A `ref` may name more than one issue, when the expectation fails for more
// than one reason: the entry goes once all of them are fixed.
//
// This list is kept by hand: unlike `js.ts` and `cells.ts`, it isn't
// generated, since each entry needs the issue of the gap it shows. The key
// is the example's file and the hash of its source, as in those lists, so
// editing the example's source changes its key, and editing the expectation
// or the rest of the page doesn't.
import path from "node:path";
import type { CoreName } from "../../utils/headless-cores";
import type { NamedFailure } from "../../principles/namedFailures";
import { loadPages } from "./load";

const DIR = path.join(import.meta.dirname, "expectations");

export const EXPECTATION_KNOWN_FAILURES: Record<
    CoreName,
    Record<string, NamedFailure>
> = {
    js: loadPages<NamedFailure>(path.join(DIR, "js")),
    cells: loadPages<NamedFailure>(path.join(DIR, "cells")),
};
