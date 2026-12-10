import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputValue,
} from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

// A section's public `weight` is the weight it actually carries in the score
// of the section or document around it: the authored `weight` (default 1)
// when it aggregates its scores and has something to weigh, and 0 otherwise.
// A `weight` written on a section that does not aggregate is ignored, and the
// author is warned.
//
// Each test is tagged with the principles it checks (`principle(…)`, from
// `src/test/principles/`): ANSWERS-1.5 for the weight a section carries, DIAGNOSTICS-2.2 for
// a diagnostic's level, DIAGNOSTICS-2.4 where a test checks the diagnostic's line, and
// NAMES-1.7 for the cycle. `internal` marks the test that reads
// `scoredDescendants`, which is not a public property.
describe("Section weight tags @group4", async () => {
    async function weightsAndWarnings(doenetML: string, names: string[]) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const weights: Record<string, number> = {};
        for (const name of names) {
            weights[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.weight;
        }
        const warnings = getDiagnosticsByType(core).warnings.filter(
            (warning: any) => warning.code === "doenet-w0254",
        );
        return { core, resolvePathToNodeIdx, weights, warnings };
    }

    it(
        "reports the weight a section carries",
        { tags: principle("ANSWERS-1.5") },
        async () => {
            const doenetML = `
  <problem name="weighted" weight="3"><answer>x</answer></problem>
  <problem name="defaulted"><answer>x</answer></problem>
  <problem name="empty" weight="3"><p>No answers.</p></problem>
  <problem name="allZero" weight="3"><answer weight="0">x</answer></problem>
  <problem name="nested" weight="3">
    <section aggregateScores><p>No answers.</p></section>
  </problem>
  <section name="plain"><answer>x</answer></section>
  <section name="aggregating" aggregateScores weight="2"><answer>x</answer></section>
  `;
            const { weights, warnings } = await weightsAndWarnings(doenetML, [
                "weighted",
                "defaulted",
                "empty",
                "allZero",
                "nested",
                "plain",
                "aggregating",
            ]);

            expect(weights).eqls({
                weighted: 3,
                defaulted: 1,
                // nothing to weigh: as though `weight="0"`
                empty: 0,
                allZero: 0,
                nested: 0,
                // does not aggregate, so its answer counts on its own
                plain: 0,
                aggregating: 2,
            });

            // None of these wrote a `weight` that is ignored for not aggregating;
            // nothing to weigh is not warned about.
            expect(warnings).eqls([]);
        },
    );

    it(
        "warns about a weight on a container that does not aggregate",
        { tags: principle("ANSWERS-1.5", "DIAGNOSTICS-2.4") },
        async () => {
            const doenetML = `
  <section name="s" weight="3"><answer>x</answer></section>
  <p name="p" weight="2"><answer>y</answer></p>
  <div name="d" weight="0"><answer>z</answer></div>
  `;
            const { weights, warnings } = await weightsAndWarnings(doenetML, [
                "s",
                "p",
                "d",
            ]);

            expect(weights).eqls({ s: 0, p: 0, d: 0 });

            // Every authored weight is ignored, `weight="0"` included: the answers
            // count individually whatever it says.
            expect(warnings.length).eq(3);
            const lines = warnings
                .map((warning: any) => warning.position.start.line)
                .sort();
            expect(lines).eqls([2, 3, 4]);
            expect(warnings[0].message).contains("`weight` is ignored");
        },
    );

    it(
        "weighs a section by the weight it reports",
        { tags: [...principle("ANSWERS-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <section name="ignored" weight="5"><answer name="a1">1</answer></section>
  <problem name="counted" weight="3"><answer name="a2">2</answer></problem>
  <answer name="a3">3</answer>
  `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const [name, latex] of [
                ["a1", "1"],
                ["a2", "2"],
            ]) {
                const answerIdx = await resolvePathToNodeIdx(name);
                await updateMathInputValue({
                    latex,
                    componentIdx:
                        stateVariables[answerIdx].stateValues.inputChildren[0]
                            .componentIdx,
                    core,
                });
                await submitAnswer({ componentIdx: answerIdx, core });
            }

            stateVariables = await core.returnAllStateVariables(false, true);
            const doc =
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .stateValues;

            // `a1` counts with weight 1, as it would outside the section; the
            // problem counts with weight 3; `a3` (unanswered) with weight 1.
            expect(
                doc.scoredDescendants.map(
                    (part: any) =>
                        `${part.componentType}:${part.stateValues.weight}`,
                ),
            ).eqls(["answer:1", "problem:3", "answer:1"]);
            expect(doc.creditAchieved).closeTo(4 / 5, 1e-12);
        },
    );

    it(
        "a cascade's steps do not aggregate, so a weight on one needs aggregateScores",
        { tags: principle("ANSWERS-1.5", "DIAGNOSTICS-2.4") },
        async () => {
            // A cascade makes its steps track their progress, not aggregate their
            // scores, so a weight on a step is ignored, and warned about, like
            // one on any other section that does not aggregate.
            const doenetML = `
  <section name="outer" aggregateScores>
    <cascade>
      <p name="step1" weight="3"><answer>1</answer></p>
      <p name="step2"><answer>2</answer></p>
      <p name="step3" weight="3" aggregateScores><answer>3</answer></p>
      <p name="prose" weight="2" aggregateScores>Some prose.</p>
    </cascade>
  </section>
  `;
            const { weights, warnings } = await weightsAndWarnings(doenetML, [
                "step1",
                "step2",
                "step3",
                "prose",
            ]);

            expect(weights).eqls({ step1: 0, step2: 0, step3: 3, prose: 0 });
            expect(warnings.length).eq(1);
            expect(warnings[0].position.start.line).eq(4);
        },
    );

    it(
        "the diagnostic follows aggregateScores as it changes, as an info",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            // Whether the section aggregates comes from an input, a value that
            // can change, so an ignored weight is an info, not a warning
            // (DIAGNOSTICS-2.2).
            const doenetML = `
  <booleanInput name="agg" />
  <section name="s" weight="3" aggregateScores="$agg"><answer>x</answer></section>
  `;
            const { core, resolvePathToNodeIdx, weights, warnings } =
                await weightsAndWarnings(doenetML, ["s"]);

            function ignoredWeightInfos() {
                return getDiagnosticsByType(core).infos.filter(
                    (info: any) => info.code === "doenet-w0254",
                );
            }

            expect(weights.s).eq(0);
            expect(warnings).eqls([]);
            expect(ignoredWeightInfos().length).eq(1);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("agg"),
                core,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("s")].stateValues
                    .weight,
            ).eq(3);
            expect(ignoredWeightInfos()).eqls([]);

            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("agg"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("s")].stateValues
                    .weight,
            ).eq(0);
            expect(ignoredWeightInfos().length).eq(1);
            expect(
                getDiagnosticsByType(core).warnings.filter(
                    (warning: any) => warning.code === "doenet-w0254",
                ),
            ).eqls([]);
        },
    );

    it(
        "an aggregateScores that references what cannot change gives a warning",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            // A reference to a value written in the DoenetML is decided by the
            // DoenetML, so the ignored weight is still a warning (DIAGNOSTICS-2.2).
            const doenetML = `
  <boolean name="agg">false</boolean>
  <section name="s" weight="3" aggregateScores="$agg"><answer>x</answer></section>
  `;
            const { core, weights, warnings } = await weightsAndWarnings(
                doenetML,
                ["s"],
            );

            expect(weights.s).eq(0);
            expect(warnings.length).eq(1);
            expect(
                getDiagnosticsByType(core).infos.filter(
                    (info: any) => info.code === "doenet-w0254",
                ),
            ).eqls([]);
        },
    );

    it(
        "the weight follows answers as they appear",
        { tags: principle("ANSWERS-1.5") },
        async () => {
            const doenetML = `
  <booleanInput name="show" />
  <problem name="prob" weight="3">
    <conditionalContent condition="$show">
      <answer>x</answer>
    </conditionalContent>
  </problem>
  `;
            const { core, resolvePathToNodeIdx, weights, warnings } =
                await weightsAndWarnings(doenetML, ["prob"]);

            expect(weights.prob).eq(0);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("show"),
                core,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("prob")].stateValues
                    .weight,
            ).eq(3);
            expect(warnings).eqls([]);
        },
    );

    it(
        "a reference to the weight reads the weight carried",
        { tags: principle("ANSWERS-1.5") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <problem name="prob" weight="3"><answer weight="0">x</answer></problem>
  <section name="sec" weight="2"><answer>y</answer></section>
  <number name="probWeight">$prob.weight</number>
  <number name="secWeight">$sec.weight</number>
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("probWeight")]
                    .stateValues.value,
            ).eq(0);
            expect(
                stateVariables[await resolvePathToNodeIdx("secWeight")]
                    .stateValues.value,
            ).eq(0);
        },
    );

    it(
        "an answer weighted by its own section's weight is circular",
        { tags: principle("NAMES-1.7") },
        async () => {
            const { core } = await createTestCore({
                doenetML: `
  <problem name="prob" weight="3">
    <answer weight="$prob.weight">x</answer>
  </problem>
  `,
            });

            const { errors } = getDiagnosticsByType(core);
            expect(
                errors.some((error: any) =>
                    /circular/i.test(error.message ?? ""),
                ),
            ).eq(true);
        },
    );
});
