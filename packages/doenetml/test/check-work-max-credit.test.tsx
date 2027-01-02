// @vitest-environment jsdom
/**
 * An answer whose credit falls with each incorrect submission
 * (`creditByAttempt`) says after its check-work button how much credit is
 * left, as `DoenetViewer`'s `checkWork.tsx` says it (CORE-REQUESTS row
 * 252): all of it before an incorrect submission, then the factor its
 * credit was given with once it has some, else the next one, joined with
 * the attempts left by "; ".
 */
import "../src/index";
import React from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import {
    CheckWorkButton,
    maxCreditPercent,
} from "../src/renderers/doenet/_check-work";

describe("the most credit left", () => {
    it("is all of it before an incorrect submission", () => {
        const credit = {
            creditIsReducedByAttempt: true,
            numIncorrectSubmissions: 0,
            creditFactorUsed: 1,
            nextCreditFactor: 1,
        };
        expect(maxCreditPercent(credit, 0)).toBe(100);
        expect(maxCreditPercent(credit, 1)).toBe(100);
    });

    it("is the next factor while the answer has no credit", () => {
        expect(
            maxCreditPercent(
                {
                    creditIsReducedByAttempt: true,
                    numIncorrectSubmissions: 1,
                    creditFactorUsed: 1,
                    nextCreditFactor: 0.6,
                },
                0,
            ),
        ).toBe(60);
    });

    it("is the factor its credit was given with once it has some", () => {
        expect(
            maxCreditPercent(
                {
                    creditIsReducedByAttempt: true,
                    numIncorrectSubmissions: 2,
                    creditFactorUsed: 0.6,
                    nextCreditFactor: 0.4,
                },
                0.6,
            ),
        ).toBe(60);
    });

    it("is not said of an answer whose credit doesn't fall by attempt", () => {
        expect(maxCreditPercent(undefined, 0)).toBeNull();
        expect(
            maxCreditPercent({ creditIsReducedByAttempt: false }, 0),
        ).toBeNull();
    });
});

describe("a check-work button of an answer whose credit falls by attempt", () => {
    const draw = (
        numAttemptsLeft: number | null,
        showCorrectness?: boolean,
    ) => {
        const host = document.createElement("div");
        host.innerHTML = renderToString(
            <CheckWorkButton
                state="incorrect"
                creditAchieved={0}
                showCorrectness={showCorrectness}
                label="Check Work"
                showText={true}
                numAttemptsLeft={numAttemptsLeft}
                creditByAttempt={{
                    creditIsReducedByAttempt: true,
                    numIncorrectSubmissions: 1,
                    creditFactorUsed: 1,
                    nextCreditFactor: 0.6,
                }}
                pending={false}
                onSubmit={() => {}}
            />,
        );
        return host.textContent ?? "";
    };

    it("says the credit left after it", () => {
        expect(draw(null)).toContain("(Max credit available: 60%)");
    });

    it("joins it with the attempts left", () => {
        expect(draw(2)).toContain(
            "(Max credit available: 60%; 2 attempts remaining)",
        );
    });

    it("isn't said where correctness is hidden: it falls only with an incorrect submission (#5846)", () => {
        const said = draw(2, false);
        expect(said).toContain("Response Saved");
        expect(said).toContain("(2 attempts remaining)");
        expect(said).not.toContain("credit");
    });

    it("says its partial credit as credit, not as correctness", () => {
        const host = document.createElement("div");
        host.innerHTML = renderToString(
            <CheckWorkButton
                state="partialcorrect"
                creditAchieved={0.6}
                label="Check Work"
                showText={true}
                numAttemptsLeft={null}
                creditByAttempt={{
                    creditIsReducedByAttempt: true,
                    numIncorrectSubmissions: 1,
                    creditFactorUsed: 0.6,
                    nextCreditFactor: 0.4,
                }}
                pending={false}
                onSubmit={() => {}}
            />,
        );
        expect(host.textContent).toContain("60% Credit");
        expect(host.textContent).not.toContain("60% Correct");
    });
});
