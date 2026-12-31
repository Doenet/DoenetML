// @vitest-environment jsdom
/**
 * The validation state an input shows (#3879): an input in an answer from
 * the answer around it, one outside the answer it names with `forAnswer`
 * from its own `answerJustSubmitted`, and one no answer is for none.
 */
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import {
    AnswerJustSubmittedContext,
    useInputValidationState,
} from "../src/renderers/doenet/_input-credit";

function stateOf(
    credit: number | undefined,
    answerJustSubmitted: boolean | undefined,
    around?: boolean,
) {
    let state: string | undefined = "not rendered";
    function Probe() {
        state = useInputValidationState(credit, answerJustSubmitted);
        return null;
    }
    renderToStaticMarkup(
        around === undefined ? (
            <Probe />
        ) : (
            <AnswerJustSubmittedContext.Provider value={around}>
                <Probe />
            </AnswerJustSubmittedContext.Provider>
        ),
    );
    return state;
}

describe("an input's validation state", () => {
    it("of a forAnswer input follows its answer's submission", () => {
        expect(stateOf(0, false)).toBe("unvalidated");
        expect(stateOf(1, true)).toBe("correct");
        expect(stateOf(0.5, true)).toBe("partialcorrect");
        expect(stateOf(0, true)).toBe("incorrect");
    });

    it("of an input no answer is for is none", () => {
        expect(stateOf(undefined, undefined)).toBeUndefined();
    });

    it("of an input in an answer follows the answer around it", () => {
        expect(stateOf(1, undefined, true)).toBe("correct");
        expect(stateOf(1, undefined, false)).toBe("unvalidated");
    });
});
