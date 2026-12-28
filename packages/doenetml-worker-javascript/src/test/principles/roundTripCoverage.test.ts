/**
 * Every input and every component a reader changes is saved and reloaded
 * somewhere (exit criterion 4). The case runner saves and reloads every
 * case at its end on the cells core, comparing what is drawn and saving
 * again (`roundTrip` in `./runCase.ts`), so a type is covered by a case
 * that has no cells marker and a step that acts on a component of that
 * type. The inputs no step acts on are covered by a test of the cells
 * core's saved state (`tests/state.rs`), named here. No core is loaded:
 * the cases are read from the spec files.
 */
import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { doenetSchema } from "@doenet/static-assets/schema";
import { readCaseFiles } from "./specCases";

/** The inputs (`_input`, the scored blocks), and the other components a
 * reader changes: a slider, the editors, an answer's submission, what
 * opens, and the shapes a drag moves. */
const extra = [
    "slider",
    "subsetOfRealsInput",
    "codeEditor",
    "spreadsheet",
    "answer",
    "hint",
    "solution",
    "point",
    "vector",
    "line",
    "lineSegment",
    "circle",
    "polygon",
    "polyline",
    "triangle",
    "rectangle",
    "regularPolygon",
];
const changed: string[] = [
    ...(
        doenetSchema as {
            elements: { name: string; abstractAncestors: string[] }[];
        }
    ).elements
        .filter((e) =>
            e.abstractAncestors.some(
                (a) => a === "_input" || a === "_blockScoredComponent",
            ),
        )
        .map((e) => e.name),
    ...extra,
];

/** The inputs no step of the case runner acts on, by the test of
 * `tests/state.rs` that saves and reloads one. */
const BY_STATE_TEST: Record<string, string> = {
    fractionInput: "a_fraction_input_round_trips",
    matrixInput: "a_matrix_input_round_trips",
    parsons: "a_parsons_round_trips",
    matching: "a_matching_round_trips",
    cardSort: "a_card_sort_round_trips",
    pretzel: "a_pretzel_round_trips",
    subsetOfRealsInput: "a_subset_of_reals_input_round_trips",
};

/** The types covered by neither, each with why. A listed type that is
 * covered fails the test, so the entry is removed. */
const UNCOVERED: Record<string, string> = {
    regularPolygon:
        "no case drags one, and the core has no move of its own for it to test",
};

const stateTests = fs.readFileSync(
    path.resolve(
        import.meta.dirname,
        "../../../../cells-core/crates/cells-core/tests/state.rs",
    ),
    "utf8",
);

/** The tag of the component named `name` in `doenetML`, if written. */
function tagNamed(doenetML: string, name: string): string | undefined {
    const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    return new RegExp(`<(\\w+)\\b[^>]*\\bname="${escaped}"`).exec(
        doenetML,
    )?.[1];
}

describe("saved state", () => {
    it("covers every input and every component a reader changes", () => {
        const byCase = new Map<string, string>();
        for (const { file, cases } of readCaseFiles()) {
            for (const c of cases) {
                if (c.expectedFailures?.cells) continue;
                let doenetML = c.doenetML;
                for (const step of c.steps ?? []) {
                    if (step.do === "load") {
                        doenetML = step.doenetML ?? doenetML;
                        continue;
                    }
                    const name = (step as { name?: unknown }).name;
                    if (typeof name !== "string") continue;
                    const tag = tagNamed(doenetML, name);
                    if (tag && !byCase.has(tag)) {
                        byCase.set(tag, `${file}: ${c.name}`);
                    }
                }
            }
        }
        const covered = (type: string) =>
            byCase.has(type) ||
            (type in BY_STATE_TEST &&
                stateTests.includes(`fn ${BY_STATE_TEST[type]}()`));
        expect(
            changed.filter((t) => !covered(t) && !(t in UNCOVERED)),
            "types no reloaded case or saved-state test covers",
        ).toEqual([]);
        expect(
            Object.keys(UNCOVERED).filter(covered),
            "listed types now covered: take them off",
        ).toEqual([]);
        expect(
            Object.entries(BY_STATE_TEST)
                .filter(([, test]) => !stateTests.includes(`fn ${test}()`))
                .map(([type, test]) => `${type}: ${test}`),
            "saved-state tests named here that tests/state.rs lacks",
        ).toEqual([]);
    });
});
