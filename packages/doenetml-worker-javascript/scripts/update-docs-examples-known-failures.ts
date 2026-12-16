/**
 * Rewrite the docs examples' known failures (`src/test/docsExamples/
 * knownFailures/js.ts` and `cells.ts`) from a run's report.
 *
 *     rm -f /tmp/docs-examples.jsonl
 *     DOCS_EXAMPLES_REPORT=/tmp/docs-examples.jsonl npx vitest run src/test/docsExamples/
 *     npx vite-node scripts/update-docs-examples-known-failures.ts /tmp/docs-examples.jsonl
 *     npx prettier --write src/test/docsExamples/knownFailures
 *
 * For each core the report has results for, the list becomes the examples
 * that fail in the report, expected or not:
 *
 * - an entry of an example still failing keeps its `ref` and `reason`;
 * - a new failure gets the `ref` that `REFS` gives its first failure, or the
 *   core's catch-all, and its first failure, in one line, as its `reason`;
 * - an entry of an example that passes, or that the report doesn't have (no
 *   longer in the docs, or edited), is dropped.
 *
 * Entries are sorted by group (`DocsExampleFailure.group`), with each group's
 * name and count as a comment, then by key. A core with no results in the
 * report is left as it is, so one core's run updates only its list.
 */
import fs from "node:fs";
import path from "node:path";
import type { KnownFailure } from "../src/test/docsExamples/knownFailures/knownFailure";
import { JS_KNOWN_FAILURES } from "../src/test/docsExamples/knownFailures/js";
import { CELLS_KNOWN_FAILURES } from "../src/test/docsExamples/knownFailures/cells";

type CoreName = "js" | "cells";

type Result = {
    core: CoreName;
    key: string;
    name: string;
    result: "pass" | "fail" | "expected fail" | "unexpected pass";
    group?: string;
    detail?: string;
};

const LISTS: Record<
    CoreName,
    { file: string; constName: string; current: Record<string, KnownFailure> }
> = {
    js: {
        file: "js.ts",
        constName: "JS_KNOWN_FAILURES",
        current: JS_KNOWN_FAILURES,
    },
    cells: {
        file: "cells.ts",
        constName: "CELLS_KNOWN_FAILURES",
        current: CELLS_KNOWN_FAILURES,
    },
};

/**
 * The issue a new failure is given, by the core and its first failure: the
 * first `[pattern, ref]` whose pattern matches `group: detail`, or else the
 * core's catch-all (`CATCH_ALL`). Add a pattern when a group has an issue of
 * its own.
 */
const REFS: Record<CoreName, [RegExp, string][]> = {
    js: [],
    cells: [
        // Tags the cells core doesn't have yet, by the issue that adds them.
        [
            /<(mathList|numberList|textList|booleanList|pointList|vectorList|intervalList|tupleList)>/,
            "#2678",
        ],
        [/tag <(lorem|split|delete|insert|displayDoenetML)>/, "#2968"],
        [/tag <chart>/, "#2960"],
        [/tag <(atom|ion|ionicCompound|electronConfiguration)>/, "#2973"],
        [/tag <orbitalDiagram(Input)?>/, "#2974"],
        [
            /tag <(odeSystem|rightHandSide|cobwebPolyline|discreteSimulationResultPolyline)>/,
            "#2961",
        ],
        [/tag <animateFromSequence>/, "#2977"],
        [/tag <(parsons|block|anyOrder)>/, "#2971"],
        [/tag <(annotations|annotation|pegboard)>/, "#2963"],
        [/tag <column>/, "#2958"],
        [/tag <(substitute|convertSetToList|solveEquations)>/, "#2964"],
        [/tag <codeEditor>/, "#2975"],
        [/tag <eigenDecomposition>/, "#2965"],
        [
            /tag <(description|givenAnswer|paginator|paginatorControls)>/,
            "#2969",
        ],
        [/tag <pretzel>/, "#2972"],
        [
            /tag <(regionBetweenCurveXAxis|regionBetweenCurves|regionHalfPlane)>/,
            "#2959",
        ],
        [
            /tag <(constraintUnion|attractToConstraint|attractSegmentTo|attractToAngles|constrainToAngles|edgeConstraints|vertexConstraints)>/,
            "#2962",
        ],
        [/tag <periodicSet>/, "#2967"],
        [/tag <(hasSameFactoring|matchesPattern)>/, "#2966"],
        [/tag <subsetOfRealsInput>/, "#2976"],
        [/tag <module>/, "#2978"],
        [/tag <(spreadsheet|cellBlock)>/, "#2970"],
        [/tag <feedbackDefinitions?>/, "#2993"],
        // Attributes the cells core doesn't read yet.
        [/attribute '\w+' is not supported on <(spreadsheet|cell)>/, "#2970"],
        [/attribute 'feedback(Text|Codes)'/, "#2993"],
        [
            /attribute '(applyStyleToLabel|maskLabel|showCoordsWhenDragging|addControls|controlOrder|hideOffGraphIndicator)'/,
            "#2985",
        ],
        [/attribute '(hide|disabled|isResponse)'/, "#2982"],
        // Placing an input in a graph, which the inputs' own issue (#2995)
        // doesn't cover.
        [
            /attribute '(draggable|anchor|positionFromAnchor)' is not supported on <(textInput|choiceInput|booleanInput)>/,
            "#2985",
        ],
        [/attribute '\w+' is not supported on <(answer|award)>/, "#2991"],
        [
            /attribute '\w+' is not supported on <(textInput|choiceInput|booleanInput|choice)>/,
            "#2995",
        ],
        [
            /attribute '\w+' is not supported on <(mathInput|matrixInput|fractionInput)>/,
            "#2996",
        ],
        [/attribute '\w+' is not supported on <slider>/, "#2997"],
        [/attribute '\w+' is not supported on <(image|video)>/, "#3002"],
        [/attribute '\w+' is not supported on <graph>/, "#3000"],
        [
            /attribute '\w+' is not supported on <(curve|bezierControls|controlVectors)>/,
            "#2999",
        ],
        [
            /attribute '\w+' is not supported on <(function|derivative)>/,
            "#2998",
        ],
        [
            /attribute '\w+' is not supported on <(label|ref|sideBySide|table|figure)>/,
            "#3001",
        ],
        // Props the cells core doesn't have yet.
        [
            /has no prop '(styleNumber|styleDescription|styleDescriptionWithNoun)'/,
            "#2983",
        ],
        [/has no prop '(hide|hidden|disabled|doenetML)'/, "#2982"],
        // References and comparisons the cells core refuses.
        [/cells-uncopyable-type|copying a whole/, "#3015"],
        [/caseInsensitiveMatch/, "#2990"],
    ],
};

/** The issue of a failure no pattern in `REFS` matches. The JavaScript core
 * has none: a JavaScript failure gets an issue of its own, so its `ref` is
 * left for a person to fill in. */
const CATCH_ALL: Record<CoreName, string> = {
    js: "#TODO",
    cells: "#3163",
};

const listsDir = path.resolve(
    import.meta.dirname,
    "../src/test/docsExamples/knownFailures",
);

function main() {
    const reportFile = process.argv[2];
    if (!reportFile) {
        throw Error(
            "Usage: vite-node scripts/update-docs-examples-known-failures.ts <report.jsonl>",
        );
    }
    const results = fs
        .readFileSync(reportFile, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Result);

    for (const core of Object.keys(LISTS) as CoreName[]) {
        const ofCore = results.filter((r) => r.core === core);
        if (ofCore.length === 0) continue;
        const { file, constName, current } = LISTS[core];

        const entries = new Map<
            string,
            { group: string; entry: KnownFailure }
        >();
        for (const r of ofCore) {
            if (r.result !== "fail" && r.result !== "expected fail") continue;
            const group = r.group ?? "throws";
            const detail = (r.detail ?? "").slice(0, 200);
            const ref =
                REFS[core].find(([pattern]) =>
                    pattern.test(`${group}: ${detail}`),
                )?.[1] ?? CATCH_ALL[core];
            entries.set(r.key, {
                group,
                entry: current[r.key] ?? { ref, reason: detail || group },
            });
        }

        const byGroup = new Map<string, [string, KnownFailure][]>();
        for (const [key, { group, entry }] of entries) {
            if (!byGroup.has(group)) byGroup.set(group, []);
            byGroup.get(group)!.push([key, entry]);
        }
        const groups = [...byGroup.entries()].sort(
            ([a, x], [b, y]) => y.length - x.length || (a < b ? -1 : 1),
        );

        const lines = [
            `// The docs examples the ${core === "js" ? "JavaScript" : "cells"} core is known to fail, by \`exampleKey\`.`,
            "// Generated by `scripts/update-docs-examples-known-failures.ts`; see",
            "// `./knownFailure.ts` for the format and how to update it.",
            'import type { KnownFailure } from "./knownFailure";',
            "",
            `export const ${constName}: Record<string, KnownFailure> = {`,
        ];
        for (const [group, list] of groups) {
            lines.push(`    // ${group} (${list.length})`);
            for (const [key, entry] of list.sort(([a], [b]) =>
                a < b ? -1 : 1,
            )) {
                lines.push(
                    `    ${JSON.stringify(key)}: { ref: ${JSON.stringify(entry.ref)}, reason: ${JSON.stringify(entry.reason)} },`,
                );
            }
        }
        lines.push("};", "");
        fs.writeFileSync(path.join(listsDir, file), lines.join("\n"));
        console.log(
            `${core}: ${entries.size} known failures in ${groups.length} groups (${ofCore.length} results)`,
        );
    }
}

main();
