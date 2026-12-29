import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * An attribute a component does not have, written on it with `copy`,
 * `copyWithState` or `extend`, is the error `doenet-e0004`, as written on the
 * component without one (DIAGNOSTICS-2.8, DIAGNOSTICS-2.1; it was the warning `doenet-w0187`
 * before #2675). It is marked at the attribute, and the rest of the tag is
 * made as written (DIAGNOSTICS-2.5): the component is still shown, as what it copies.
 * It is the same for every kind of component, a list included.
 */
async function shownAndReported(doenetML: string) {
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML,
    });
    const stateVariables = await core.returnAllStateVariables(false, true);
    const text =
        stateVariables[await resolvePathToNodeIdx("p")].stateValues.text;
    const { errors, infos, ...all } = getDiagnosticsByType(core);
    // the deprecation of each typed list tag written is checked apart
    const warnings = besideTypedListTagDeprecations(all.warnings, doenetML);
    return { text, warnings, errors, infos };
}

describe("An attribute a copy or extend does not have @group4", async () => {
    it(
        "is an error at the attribute, the same for every kind of component",
        {
            tags: principle(
                "DIAGNOSTICS-2.1",
                "DIAGNOSTICS-2.4",
                "DIAGNOSTICS-2.5",
                "DIAGNOSTICS-2.8",
            ),
        },
        async () => {
            const cases: {
                doenetML: string;
                text: string;
                componentType: string;
                attribute?: string;
            }[] = [
                {
                    doenetML: `<math name="m">x</math><math name="a" extend="$m" blink="true"/><p name="p">$a</p>`,
                    text: "x",
                    componentType: "math",
                },
                {
                    doenetML: `<math name="m">x</math><math name="a" copy="$m" blink="true"/><p name="p">$a</p>`,
                    text: "x",
                    componentType: "math",
                },
                {
                    doenetML: `<math name="m">x</math><math name="a" copyWithState="$m" blink="true"/><p name="p">$a</p>`,
                    text: "x",
                    componentType: "math",
                },
                {
                    doenetML: `<point name="P">(1,2)</point><point name="a" extend="$P" blink="true"/><p name="p">$a</p>`,
                    text: "(1, 2)",
                    componentType: "point",
                },
                {
                    // a property
                    doenetML: `<point name="P">(1,2)</point><math name="a" extend="$P.x" blink="true"/><p name="p">$a</p>`,
                    text: "1",
                    componentType: "math",
                },
                {
                    doenetML: `<section name="s"><title>hi</title></section><section name="a" extend="$s" blink="true"/><p name="p">$a.title</p>`,
                    text: "hi",
                    componentType: "section",
                },
                {
                    doenetML: `<group name="g"><text>hi</text></group><p name="p"><group extend="$g" blink="true"/></p>`,
                    text: "hi",
                    componentType: "group",
                },
                {
                    // a list, which keeps the attributes on the list itself
                    doenetML: `<mathList name="ml">x y</mathList><mathList name="a" extend="$ml" blink="true"/><p name="p">$a</p>`,
                    text: "x, y",
                    componentType: "list",
                },
                {
                    doenetML: `<mathList name="ml">x y</mathList><mathList name="a" copy="$ml" blink="true"/><p name="p">$a</p>`,
                    text: "x, y",
                    componentType: "list",
                },
                {
                    // a v0.6 idiom: `link` is not an attribute (#2329)
                    doenetML: `<point name="P">(1,2)</point><point name="a" extend="$P" link="false"/><p name="p">$a</p>`,
                    text: "(1, 2)",
                    componentType: "point",
                    attribute: "link",
                },
                {
                    // in the case the author wrote it
                    doenetML: `<math name="m">x</math><math name="a" extend="$m" Blink="true"/><p name="p">$a</p>`,
                    text: "x",
                    componentType: "math",
                    attribute: "Blink",
                },
            ];

            for (const {
                doenetML,
                text,
                componentType,
                attribute = "blink",
            } of cases) {
                const shown = await shownAndReported(doenetML);
                expect(shown.text, doenetML).eq(text);
                expect(shown.warnings, doenetML).eqls([]);
                expect(shown.infos, doenetML).eqls([]);
                expect(shown.errors.length, doenetML).eq(1);
                const [error] = shown.errors;
                expect(error.code, doenetML).eq("doenet-e0004");
                expect(error.args, doenetML).eqls({
                    attribute,
                    componentType,
                    suggestion: "",
                    hasSuggestion: "false",
                });
                expect(error.message, doenetML).eq(
                    `Invalid attribute "${attribute}" for a component of type \`<${componentType}>\`.`,
                );
                const { start, end } = error.position!;
                expect(
                    doenetML.substring(start.offset!, end.offset!),
                    doenetML,
                ).eq(
                    `${attribute}="${attribute === "link" ? "false" : "true"}"`,
                );
            }
        },
    );

    it("an attribute the component or the copy has is not reported", async () => {
        for (const doenetML of [
            `<math name="m">x+x</math><math name="a" extend="$m" simplify="full"/><p name="p">$a</p>`,
            `<mathList name="ml">x y</mathList><mathList name="a" extend="$ml" asList="false"/><p name="p">$a</p>`,
            `<math name="m">x</math><math name="a" extend="$m" hide/><p name="p">$a</p>`,
        ]) {
            const shown = await shownAndReported(doenetML);
            expect(shown.errors, doenetML).eqls([]);
            expect(shown.warnings, doenetML).eqls([]);
            expect(shown.infos, doenetML).eqls([]);
        }
    });

    it(
        "on a component without copy or extend, it is still an error",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.8") },
        async () => {
            const { errors, warnings } = await shownAndReported(
                `<math name="a" blink="true">x</math><p name="p">$a</p>`,
            );
            expect(warnings).eqls([]);
            expect(errors.length).eq(1);
            expect(errors[0].code).eq("doenet-e0004");
        },
    );

    it(
        "is an error on a module, plainly, copied or extended, unless its <moduleAttributes> declare it",
        {
            tags: principle(
                "DIAGNOSTICS-2.1",
                "DIAGNOSTICS-2.4",
                "DIAGNOSTICS-2.5",
                "DIAGNOSTICS-2.8",
            ),
        },
        async () => {
            const source = `<module name="mo"><moduleAttributes><text name="t">a</text></moduleAttributes><text>$t</text></module>`;
            for (const [doenetML, text] of [
                [
                    `${source}<p name="p"><module name="a" extend="$mo" blink="true"/></p>`,
                    "a",
                ],
                [
                    `${source}<p name="p"><module name="a" copy="$mo" blink="true" t="b"/></p>`,
                    "b",
                ],
                [
                    `<p name="p"><module blink="true"><moduleAttributes><text name="t">a</text></moduleAttributes><text>$t</text></module></p>`,
                    "a",
                ],
                [
                    `<p name="p"><module blink="true"><text>c</text></module></p>`,
                    "c",
                ],
            ]) {
                const shown = await shownAndReported(doenetML);
                expect(shown.text, doenetML).eq(text);
                expect(shown.warnings, doenetML).eqls([]);
                expect(
                    shown.errors.map((e: any) => [e.code, e.message]),
                    doenetML,
                ).eqls([
                    [
                        "doenet-e0004",
                        'Invalid attribute "blink" for a component of type `<module>`.',
                    ],
                ]);
                // marked at the attribute (DIAGNOSTICS-2.4, DIAGNOSTICS-2.8)
                const { start, end } = shown.errors[0].position!;
                expect(
                    doenetML.substring(start.offset!, end.offset!),
                    doenetML,
                ).eq(`blink="true"`);
            }
        },
    );

    it("a module attribute its <moduleAttributes> declare is not reported", async () => {
        const doenetML = `<module name="mo"><moduleAttributes><text name="t">a</text></moduleAttributes><text>$t</text></module>
<p name="p"><module copy="$mo" t="b"/><module t="c"><moduleAttributes><text name="t">a</text></moduleAttributes><text>$t</text></module></p>`;
        const shown = await shownAndReported(doenetML);
        expect(shown.errors).eqls([]);
        expect(shown.warnings).eqls([]);
    });
});

describe("An attribute a copy or extend of nothing does not have @group4", async () => {
    // The reference can never name anything (DIAGNOSTICS-2.7): an error at the
    // reference. The tag is made missing, as before, and shown as the error
    // in a paragraph (DIAGNOSTICS-2.5); an attribute it doesn't have is an error of
    // its own, a second cause (DIAGNOSTICS-2.8).
    it(
        "is an error, the same for every kind of component, beside the error of the reference (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.1",
                    "DIAGNOSTICS-2.5",
                    "DIAGNOSTICS-2.7",
                    "DIAGNOSTICS-2.8",
                ),
                "changed",
            ],
        },
        async () => {
            for (const [doenetML, componentType] of [
                [
                    `<math name="a" extend="$nothing" blink="true"/><p name="p">$a</p>`,
                    "math",
                ],
                [
                    `<math name="a" copy="$nothing" blink="true"/><p name="p">$a</p>`,
                    "math",
                ],
                [
                    `<mathList name="a" extend="$nothing" blink="true"/><p name="p">$a</p>`,
                    "list",
                ],
                [
                    `<group name="a" extend="$nothing" blink="true"/><p name="p">$a</p>`,
                    "group",
                ],
            ]) {
                const { text, errors, warnings, infos } =
                    await shownAndReported(doenetML);
                expect(text, doenetML).eq("＿");
                expect(infos, doenetML).eqls([]);
                expect(warnings, doenetML).eqls([]);
                expect(
                    errors.map((e: any) => [
                        e.code,
                        doenetML.substring(
                            e.position!.start.offset,
                            e.position!.end.offset,
                        ),
                    ]),
                    doenetML,
                ).eqls([
                    ["doenet-e0104", "$nothing"],
                    ["doenet-e0004", `blink="true"`],
                ]);
                expect(errors[1].args?.componentType, doenetML).eq(
                    componentType,
                );
            }
        },
    );

    it(
        "an attribute of the reference itself is not an error (DIAGNOSTICS-2.1)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.7"),
                "changed",
            ],
        },
        async () => {
            const { text, errors, warnings } = await shownAndReported(
                `<math name="a" extend="$nothing" asList hide="false"/><p name="p">$a</p>`,
            );
            expect(text).eq("＿");
            expect(errors.map((e: any) => e.code)).eqls(["doenet-e0104"]);
            expect(warnings).eqls([]);
        },
    );
});
