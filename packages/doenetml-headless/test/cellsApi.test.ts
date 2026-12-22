/**
 * Headless grading on the cells core through the core API (exit criterion
 * 3: each consumer loads a real document through the API). The cells
 * core's `HeadlessCoreFactory` over the API (`@doenet/doenetml-core`'s
 * `createCellsApiHeadlessCoreFactory`) runs an activity: inputs are set and
 * answers submitted as a host would, and `check` and `gradeState` read it.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import type { HeadlessCoreFactory } from "@doenet/utils";
import { createCellsApiHeadlessCoreFactory } from "../../doenetml-worker/src/cells/headless";
import {
    check,
    createHeadlessCore,
    gradeState,
    setValue,
    submit,
} from "../src";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg/cells_wasm_bg.wasm", import.meta.url),
);

/** An activity with a math answer, a text answer and a choice answer. */
const ACTIVITY = `
<title>Lines</title>
<p>The line through the origin with slope 2 is
<m>y = </m><answer name="slope"><mathInput name="mi"/><award>2x</award></answer>.</p>
<p>Its name: <answer name="word"><textInput name="ti"/><award>line</award></answer></p>
<p>Is it a function?
<answer name="fn">
  <choiceInput name="ci">
    <choice credit="1">yes</choice>
    <choice>no</choice>
  </choiceInput>
</answer></p>
`;

let coreFactory: HeadlessCoreFactory;
beforeAll(async () => {
    coreFactory = await createCellsApiHeadlessCoreFactory({
        wasm: fs.readFileSync(WASM),
    });
});

describe("headless grading through the core API", () => {
    it("checks the activity: its answers, their keys and inputs", async () => {
        const result = await check(ACTIVITY, { coreFactory });
        expect(result.answers.map((a) => a.stableKey)).toEqual([
            "slope",
            "word",
            "fn",
        ]);
        expect(
            result.answers.map((a) => a.inputs.map((i) => i.componentType)),
        ).toEqual([["mathInput"], ["textInput"], ["choiceInput"]]);
        expect(result.answersWithoutStableKey).toEqual([]);
    });

    it("grades what a student entered and submitted, and grades it again from the saved state", async () => {
        const core = await createHeadlessCore({
            doenetML: ACTIVITY,
            coreFactory,
        });
        let state;
        try {
            await setValue(core, "mi", "2x");
            await setValue(core, "ti", "line");
            // Entered, not submitted: it would get full credit, and has none.
            const before = await core.getAnswers();
            expect(before.map((a) => a.creditAchievedIfSubmit)).toEqual([
                1, 1, 0,
            ]);
            expect(before.map((a) => a.stored.creditAchieved)).toEqual([
                0, 0, 0,
            ]);
            await submit(core, "slope");
            await submit(core, "word");
            const after = await core.getAnswers();
            expect(after.map((a) => a.stored)).toEqual([
                { creditAchieved: 1, numSubmissions: 1 },
                { creditAchieved: 1, numSubmissions: 1 },
                { creditAchieved: 0, numSubmissions: 0 },
            ]);
            const credit = await core.getDocumentCredit();
            expect(credit.stored.creditAchieved).toBeCloseTo(2 / 3);
            state = await core.serializeState();
        } finally {
            await core.terminate();
        }

        const graded = await gradeState(ACTIVITY, 1, state, { coreFactory });
        expect(
            graded.answers.map((a) => [a.stableKey, a.credit, a.stored]),
        ).toEqual([
            ["slope", 1, { creditAchieved: 1, numSubmissions: 1 }],
            ["word", 1, { creditAchieved: 1, numSubmissions: 1 }],
            ["fn", 0, { creditAchieved: 0, numSubmissions: 0 }],
        ]);
        expect(graded.document.stored.creditAchieved).toBeCloseTo(2 / 3);
    });
});
