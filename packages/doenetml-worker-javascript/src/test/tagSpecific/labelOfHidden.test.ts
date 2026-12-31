import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import { updateBooleanInputValue } from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * An object's label is its `<label>` child (INHERITANCE-1.9), whether or not the
 * object is hidden. The label child is hidden with the object, as any child
 * is, but that is not a `hide` of the label's own, so the object's `label`
 * is still the child's value. Only a `<label hide>` leaves the object
 * unlabeled. A reference to the object, or a copy that unhides it, shows the
 * label (#571), and reading `label` never asks where the object is drawn, so
 * it can't make a cycle with a container still placing its children (#1463).
 */
describe(
    "The label of a hidden object @group2",
    { tags: principle("INHERITANCE-1.9") },
    async () => {
        it("a hidden point keeps its label, for a property and for a copy or extend that shows it", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
  <point name="P" hide><label>A</label>(1,2)</point>
  <point name="Pc" copy="$P" hide="false" />
  <point name="Pe" extend="$P" hide="false" />
</graph>
<p name="p">$P.label</p>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const label = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .label;
            expect(await label("P")).eq("A");
            expect(await label("Pc")).eq("A");
            expect(await label("Pe")).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .hidden,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("Pc")].stateValues
                    .hidden,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("Pe")].stateValues
                    .hidden,
            ).eq(false);
        });

        it("a label stays when the object, or its container, is hidden and shown again", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<booleanInput name="h" prefill="true" />
<section name="s" hide="$h">
  <graph>
    <point name="P"><label>A</label>(1,2)</point>
  </graph>
</section>
<graph>
  <point name="Q" hide="$h"><label>B</label>(3,4)</point>
</graph>
<p name="p">$P.label $Q.label</p>
`,
            });

            async function check() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .label,
                ).eq("A");
                expect(
                    stateVariables[await resolvePathToNodeIdx("Q")].stateValues
                        .label,
                ).eq("B");
                expect(
                    stateVariables[await resolvePathToNodeIdx("p")].stateValues
                        .text,
                ).eq("A B");
            }

            await check();
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            await check();
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            await check();
        });

        it(
            "a label made of components keeps them when the object is hidden",
            { tags: principle("PROPERTIES-1.1") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<graph>
  <point name="P" hide><label><text>A</text> and <m>x^2</m><text hide>gone</text></label>(1,2)</point>
  <point name="Pc" copy="$P" hide="false" />
</graph>
<p name="p">$P.label</p>
<p hide><label name="l">Hi <text>there</text></label></p>
<p name="pl">$l.text</p>
`,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                // a property has no `hide` (PROPERTIES-1.1)
                expect(
                    stateVariables[await resolvePathToNodeIdx("pl")].stateValues
                        .text,
                ).eq("Hi there");
                for (const name of ["P", "Pc"]) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.label,
                    ).eq("A and \\(x^2\\)");
                }
                expect(
                    stateVariables[await resolvePathToNodeIdx("p")].stateValues
                        .text,
                ).eq("A and x²");
            },
        );

        it("a reference in the label of a hidden object is kept, unless its referent is hidden", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
  <point name="P">(1,2)</point>
  <point name="H" hide>(3,4)</point>
  <point name="Q" hide><label>a $P b $H c</label>(5,6)</point>
</graph>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("Q")].stateValues
                    .label,
            ).eq("a \\(\\left( 1, 2 \\right)\\) b  c");
        });

        it(
            "a label with its own hide leaves the object unlabeled",
            { tags: principle("PROPERTIES-1.1") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<graph>
  <point name="P"><label hide>A</label>(1,2)</point>
  <point name="Q" hide><label hide>B</label>(3,4)</point>
  <point name="Qc" copy="$Q" hide="false" />
</graph>
<label name="lh" hide>Hi <text>there</text></label>
<p name="plh">$lh.text</p>
`,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (const name of ["P", "Q", "Qc"]) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.label,
                    ).eq("");
                }
                // the hidden label's own value still holds its children (PROPERTIES-1.1)
                expect(
                    stateVariables[await resolvePathToNodeIdx("plh")]
                        .stateValues.text,
                ).eq("Hi there");
            },
        );

        it(
            "a reference to a label in loose text of a section makes no cycle",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<boolean name="flag">false</boolean>
<section name="sec">
Click the $toggle.label button.
<triggerSet name="toggle">
  <label>Toggle the flag</label>
  <updateValue target="$flag" newValue="!$flag" type="boolean" />
</triggerSet>
</section>
<section name="sec2">
See $P.label.
<p><mathInput name="P"><label>the input</label></mathInput></p>
</section>
`,
                });

                const diagnostics = getDiagnosticsByType(core);
                expect(diagnostics.errors).toHaveLength(0);
                expect(diagnostics.warnings.map((w: any) => w.message)).eqls(
                    [],
                );

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                // the loose text of a section, with the label a reference copies
                async function looseText(name: string) {
                    const sec =
                        stateVariables[await resolvePathToNodeIdx(name)];
                    return sec.activeChildren
                        .map((child: any) =>
                            typeof child === "string"
                                ? child
                                : child.componentType === "label"
                                  ? stateVariables[child.componentIdx]
                                        .stateValues.text
                                  : "",
                        )
                        .join("")
                        .trim();
                }
                expect(await looseText("sec")).eq(
                    "Click the Toggle the flag button.",
                );
                expect(await looseText("sec2")).eq("See the input.");
                expect(
                    stateVariables[await resolvePathToNodeIdx("toggle")]
                        .stateValues.label,
                ).eq("Toggle the flag");
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .label,
                ).eq("the input");
            },
        );
    },
);
