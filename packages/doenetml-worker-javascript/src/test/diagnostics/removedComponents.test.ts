import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

// `<collaborateGroups>`, `<collaborateGroupSetup>` and `<randomizedTextList>`
// were never moved to the current core, and each stopped the document at
// load. They, and the inputs' `collaborateGroups` attribute, are removed: an
// unknown tag or attribute is an error at its place, and the rest of the
// document renders (DIAGNOSTICS-2.5).
describe(
    "Removed components don't stop the document @group4",
    { tags: principle("DIAGNOSTICS-2.5") },
    async () => {
        async function loadAndCheck(doenetML: string, code: string) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `${doenetML}<p name="after">The rest renders.</p>`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("after")].stateValues
                    .text,
            ).eq("The rest renders.");
            const errors = getDiagnosticsByType(core).errors;
            expect(errors.map((e) => e.code)).eqls([code]);
            return { errors, stateVariables, resolvePathToNodeIdx };
        }

        it("<collaborateGroups> is an unknown tag", async () => {
            await loadAndCheck(
                `<collaborateGroups>1 2</collaborateGroups>`,
                "doenet-e0002",
            );
        });

        it("<collaborateGroupSetup> is an unknown tag", async () => {
            await loadAndCheck(
                `<collaborateGroupSetup>1</collaborateGroupSetup>`,
                "doenet-e0002",
            );
        });

        it("<randomizedTextList> is an unknown tag", async () => {
            await loadAndCheck(
                `<randomizedTextList>a b c</randomizedTextList>`,
                "doenet-e0002",
            );
        });

        it(
            "collaborateGroups on an input is an invalid attribute",
            { tags: principle("DIAGNOSTICS-2.8") },
            async () => {
                const { errors } = await loadAndCheck(
                    `<textInput name="ti" collaborateGroups="1 2" />`,
                    "doenet-e0004",
                );
                expect(errors[0].message).contains("collaborateGroups");

                await loadAndCheck(
                    `<booleanInput name="bi" collaborateGroups="1 2" />`,
                    "doenet-e0004",
                );
            },
        );

        // `<constraints>` was a legacy wrapper whose constraints a point moved
        // into itself. Constraints are written directly in the point.
        it("<constraints> is an unknown tag", async () => {
            const { errors } = await loadAndCheck(
                `<graph><point name="P">(1.2,2.7)<constraints><constrainToGrid/></constraints></point></graph>`,
                "doenet-e0002",
            );
            expect(errors[0].message).contains("<constraints>");
        });
    },
);
