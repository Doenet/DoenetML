/**
 * The fields of a drawn component read on their own (`./drawnFields.ts`):
 * what each core sends for them is read alike, a check of one says what is
 * drawn, and a value of the wrong form is refused before a case runs.
 */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { CORES, headlessFactory, type CoreName } from "../utils/headless-cores";
import * as viewer from "../../../../doenetml-legacy/src/Viewer/renderers/graphControls/model";
import { runCase, takeStep } from "./runCase";
import { caseProblems } from "./specCases";
import {
    FILL_PATTERNS,
    controlsDrawn,
    drawnFieldsFailures,
    drawnFieldsProblems,
    splitDrawnFields,
} from "./drawnFields";

/** The failures of each check of `checks`, by name, in `doenetML`. */
async function failuresOf(
    coreName: CoreName,
    doenetML: string,
    checks: Record<string, Record<string, unknown>>,
    flags?: Record<string, unknown>,
): Promise<Record<string, string[]>> {
    const factory = await headlessFactory(coreName);
    const core = await factory.create({ doenetML, flags } as any);
    try {
        const flatDast = await core.getFlatDast();
        const failures: Record<string, string[]> = {};
        for (const [name, drawn] of Object.entries(checks)) {
            const resolved = await core.resolvePath(name);
            if (resolved.status !== "resolved") {
                throw Error(`${name} does not resolve`);
            }
            const found = drawnFieldsFailures(
                flatDast,
                resolved.component.componentIdx,
                drawn,
            );
            if (found.length > 0) failures[name] = found;
        }
        return failures;
    } finally {
        await core.terminate();
    }
}

describe("The fields read on their own", () => {
    for (const core of CORES) {
        describe(core, () => {
            it("reads what is drawn as a button to click", async () => {
                const doenetML = `
<setup><number name="n">1</number></setup>
<updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t $fixed $blank $num $lab $lab2 $img $bare"/>
<p><text name="t">a</text> <text name="u">b</text> <text name="fixed" fixed>c</text> <text name="blank"> </text>
<number name="num">5</number> <label name="lab">x</label> <label name="lab2"><m>x</m></label></p>
<image name="img" source="a.png"><shortDescription>a cat</shortDescription></image>
<image name="bare" source="a.png"/>
<text name="hidden" hide>d</text>`;
                expect(
                    await failuresOf(core, doenetML, {
                        t: { clickable: true },
                        u: { clickable: false },
                        fixed: { clickable: false },
                        blank: { clickable: false },
                        num: { clickable: true },
                        lab: { clickable: true },
                        lab2: { clickable: true },
                        img: { clickable: true },
                        bare: { clickable: false },
                    }),
                ).toEqual({});
                expect(
                    await failuresOf(core, doenetML, {
                        t: { clickable: false },
                        hidden: { clickable: false },
                        lab: { link: "#a" },
                    }),
                ).toEqual({
                    t: ["clickable is true, expected false"],
                    hidden: [
                        "it is not drawn (it is hidden, or inside something hidden)",
                    ],
                    lab: ["a <label> has no link"],
                });
            });

            it("reads as plain what the viewers draw plain, and as one to click what a click presses in a graph", async () => {
                expect(
                    await failuresOf(
                        core,
                        `
<setup><number name="n">1</number></setup>
<updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$decorative $none $inLink $aroundLink $inChoice $inLabel $inTitle $inG $imgInG $blankInG $fixedInG"/>
<image name="decorative" source="a.png" decorative><shortDescription>x</shortDescription></image>
<image name="none"><shortDescription>x</shortDescription></image>
<p><ref to="https://doenet.org"><text name="inLink">a</text></ref> <label name="aroundLink">a <ref to="https://doenet.org">b</ref></label></p>
<choiceInput><choice><text name="inChoice">a</text></choice></choiceInput>
<updateValue target="$n" newValue="3"><label><text name="inLabel">a</text></label></updateValue>
<section><title><text name="inTitle">a</text></title></section>
<graph><text name="inG">a</text><image name="imgInG" source="a.png"/><text name="blankInG"/><text name="fixedInG" fixed>a</text></graph>`,
                        {
                            decorative: { clickable: false },
                            none: { clickable: false },
                            inLink: { clickable: false },
                            aroundLink: { clickable: false },
                            inChoice: { clickable: false },
                            inLabel: { clickable: false },
                            inTitle: { clickable: true },
                            inG: { clickable: true },
                            imgInG: { clickable: true },
                            blankInG: { clickable: false },
                            fixedInG: { clickable: false },
                        },
                    ),
                ).toEqual({});
            });

            it("reads as plain what a heading that opens its content holds, and what has nothing to click", async () => {
                expect(
                    await failuresOf(
                        core,
                        `
<setup><number name="n">1</number></setup>
<updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$inHint $inOpens $inPlain $noValue $noId $uploaded"/>
<hint><title><text name="inHint">a</text></title><p>b</p></hint>
<section collapsible><title><text name="inOpens">a</text></title><p>b</p></section>
<section><title><text name="inPlain">a</text></title><p>b</p></section>
<p><mathInput name="mi"/><number name="noValue">$mi</number></p>
<image name="noId" source="doenet:"><shortDescription>x</shortDescription></image>
<image name="uploaded" source="doenet:abc"><shortDescription>x</shortDescription></image>`,
                        {
                            inHint: { clickable: false },
                            inOpens: { clickable: false },
                            inPlain: { clickable: true },
                            // The JavaScript core draws `NaN`, a button;
                            // the cells core a blank alone.
                            noValue: { clickable: core === "js" },
                            noId: { clickable: false },
                            uploaded: { clickable: true },
                        },
                    ),
                ).toEqual({});
            });

            it("clicks only what is drawn as a button", async () => {
                const factory = await headlessFactory(core);
                const made = await factory.create({
                    doenetML: `<text name="t">a</text> <text name="u">b</text> <number name="n">0</number><updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t"/>`,
                } as any);
                await takeStep(made, core, {
                    do: "click",
                    name: "t",
                    expect: {},
                });
                expect(JSON.stringify(await made.getFlatDast())).toContain(
                    `"text":"1"`,
                );
                await expect(
                    takeStep(made, core, {
                        do: "click",
                        name: "u",
                        expect: {},
                    }),
                ).rejects.toThrow(
                    "no click on the text: clickable is false, expected true",
                );
                await made.terminate();
            });

            it("reads each value drawn, with a name or not", async () => {
                const doenetML = `
<setup><number name="n">1</number><text name="t">a</text></setup>
<updateValue target="$n" newValue="2" triggerWhenObjectsClicked="$t"/>
<p name="p" styleNumber="3"><text>a</text> <em><number>1</number></em> <math styleNumber="2">x</math> <text hide>b</text> $t <foo/><mathInput/> c <boolean>true</boolean></p>
<p name="q"><math renderMode="display">x</math> <me>x</me> <men>x</men> <md><mrow>x</mrow><mrow>y</mrow></md></p>
<p name="r"><list type="number">4 5</list> <point>(1,2)</point></p><p name="e"/>
<section name="s"><title name="st"><math>x</math></title><p>$n</p></section>
<tabular name="tab"><row><cell name="c"/><cell>$n</cell></row></tabular>`;
                expect(
                    await failuresOf(core, doenetML, {
                        p: {
                            values: [
                                { as: "text", clickable: false },
                                "text",
                                {
                                    as: "inline",
                                    textColor: "#d4042d",
                                    textColorDarkMode: "#ff7a7a",
                                },
                                { as: "text", clickable: true },
                                "text",
                            ],
                        },
                        q: {
                            values: [
                                "display",
                                "display",
                                "numbered",
                                "aligned",
                            ],
                        },
                        r: { values: ["text", "text", "inline"] },
                        e: { values: [] },
                        s: { values: ["inline", "text"] },
                        st: { values: ["inline"] },
                        tab: { values: ["text"] },
                        c: { values: [] },
                    }),
                ).toEqual({});
                expect(
                    (
                        await failuresOf(core, doenetML, {
                            r: { values: ["text", "inline", "inline"] },
                        })
                    ).r[0],
                ).toContain(`expected ["text","inline","inline"]`);
                // One left out, or one too many, fails; so does a color of the
                // dark theme.
                for (const values of [
                    ["text", "text"],
                    ["text", "text", "inline", "text"],
                    [{ textColorDarkMode: "#123456" }, "text", "inline"],
                ]) {
                    const found = await failuresOf(core, doenetML, {
                        r: { values },
                    });
                    expect(found.r, JSON.stringify(values)).toHaveLength(1);
                }
                expect(
                    await failuresOf(
                        core,
                        `<setup><number name="n">1</number></setup><updateValue target="$n" newValue="2" triggerWhenObjectsClicked="$t"/><p name="p"><ref to="https://doenet.org"><text name="t">a</text></ref></p>`,
                        { p: { values: [{ as: "text", clickable: false }] } },
                    ),
                ).toEqual({});
            });

            it("reads the lines an error's box names, and an uploaded image's id", async () => {
                expect(
                    await failuresOf(
                        core,
                        `<foo name="f"/>
<foo name="g">
</foo><graph><foo name="h"/></graph><p name="p">x</p>
<image name="i" source="doenet:abc"/><image name="j" source="a.png"/>`,
                        {
                            f: { foundOn: [1, 1] },
                            g: { foundOn: [2, 3] },
                            h: { foundOn: [3, 3], link: "#a" },
                            p: { foundOn: [3, 3] },
                            i: { imageId: "abc" },
                            j: { imageId: null },
                        },
                    ),
                ).toEqual({
                    h: ["an error has no link"],
                    p: ["a <p> has no foundOn"],
                });
            });

            it("reads where a link leads", async () => {
                expect(
                    await failuresOf(
                        core,
                        `<p name="p">x</p><ref name="here" to="$p">a</ref><ref name="web" to="https://doenet.org">b</ref><ref name="other" to="doenet:abc?v=2#p">c</ref>`,
                        {
                            here: { link: "#p" },
                            web: { link: "https://doenet.org" },
                            other: { link: "doenet:abc?v=2#p" },
                        },
                    ),
                ).toEqual({});
                // Null is a ref that leads nowhere, not one that leads somewhere.
                expect(
                    await failuresOf(
                        core,
                        `<p name="p">x</p><ref name="here" to="$p">a</ref>`,
                        { here: { link: null } },
                    ),
                ).toEqual({ here: ['link is "#p", expected null'] });
            });

            it("counts the inputs drawn in a math", async () => {
                expect(
                    await failuresOf(
                        core,
                        `<m name="none">x</m><m name="one">x + <mathInput/></m><m name="hidden">x + <mathInput hide/></m><md name="rows"><mrow name="row">a + <mathInput/></mrow><mrow><mathInput/></mrow></md>`,
                        {
                            none: { inputsDrawn: 0 },
                            one: { inputsDrawn: 1 },
                            hidden: { inputsDrawn: 0 },
                            rows: { inputsDrawn: 2 },
                            row: { inputsDrawn: 1 },
                        },
                    ),
                ).toEqual({ row: ["a <mrow> has no inputsDrawn"] });
            });

            it("reads where an item's number is", async () => {
                expect(
                    await failuresOf(
                        core,
                        `<ol><li name="text">x</li><li name="p"><p>x</p></li><li name="g"><graph/></li></ol><section asList><problem name="q"><graph/></problem></section><problem name="alone"><graph/></problem>`,
                        {
                            text: { markerAt: "firstLine" },
                            p: { markerAt: "firstLine" },
                            g: { markerAt: "top" },
                            q: { markerAt: "top" },
                            alone: { markerAt: "top" },
                        },
                    ),
                ).toEqual({
                    alone: [`markerAt is not sent, expected "top"`],
                });
            });

            it("reads the widths of a spreadsheet's columns", async () => {
                expect(
                    await failuresOf(
                        core,
                        `<spreadsheet name="s"><column width="200px"/><column colNum="3" width="30%"/></spreadsheet><spreadsheet name="t"/>`,
                        {
                            s: { columnWidths: ["200px", null, "30%"] },
                            t: { columnWidths: [] },
                        },
                    ),
                ).toEqual({});
            });

            it("reads a graph's controls in the order drawn", async () => {
                expect(
                    await failuresOf(
                        core,
                        `<graph name="g" addControls="all"><point/><circle addControls="center" controlOrder="1"/><point addControls="none"/></graph>`,
                        { g: { controls: ["circle center", "point both"] } },
                    ),
                ).toEqual({});
            });

            it("reads the page a paginator is on", async () => {
                expect(
                    await failuresOf(
                        core,
                        `<paginatorControls name="c" paginator="$g"/><paginator name="g"><section/><section/></paginator>`,
                        { c: { page: [1, 2] } },
                    ),
                ).toEqual({});
            });

            it("checks in a case the fields written beside the component's others, and those too", async () => {
                const failures = await runCase(
                    {
                        doenetML: `<graph name="g"/>`,
                        expect: {
                            renders: {
                                g: { controls: ["point both"], xMin: 5 },
                            },
                        },
                    },
                    core,
                );
                expect(failures).toEqual([
                    `after the load: renders g: controls is [], expected ["point both"]`,
                    expect.stringContaining("renders g: xMin is -10"),
                ]);
            });

            it("reads whether a solution can be closed", async () => {
                const doenetML = `<solution name="s"><p>a</p></solution>`;
                expect(
                    await failuresOf(core, doenetML, {
                        s: { canBeClosed: true },
                    }),
                ).toEqual({});
                expect(
                    await failuresOf(
                        core,
                        doenetML,
                        { s: { canBeClosed: false } },
                        { solutionDisplayMode: "displayed" },
                    ),
                ).toEqual({});
            });

            it("reads a shape's pattern and a button's color", async () => {
                expect(
                    await failuresOf(
                        core,
                        `<setup><styleDefinition styleNumber="4" fillStyle="dots" fillPatternOpacity="0.5"/></setup><number name="n">1</number><updateValue name="b" styleNumber="2" target="$n" newValue="2"/><graph><circle name="c" filled styleNumber="4"/><circle name="d"/><circle name="e" filled/><circle name="f" filled fillStyle="zigzag"/></graph><p><circle name="out" filled/></p>`,
                        {
                            c: { fillPattern: "dots", fillPatternOpacity: 0.5 },
                            d: { fillPattern: "none" },
                            e: { fillPattern: "solid" },
                            f: { fillPattern: "solid" },
                            out: { fillPattern: "solid" },
                            b: { buttonColor: "#d4042d" },
                        },
                    ),
                ).toEqual({
                    out: ["a <circle> outside a graph has no fillPattern"],
                });
            });
        });
    }

    for (const core of CORES) {
        it(`counts the feedbacks drawn in a component, on ${core}`, async () => {
            expect(
                await failuresOf(
                    core,
                    `
<div name="d"><feedback name="f"><p>a</p></feedback><div><feedback>b</feedback></div><feedback condition="false">c</feedback></div>
<div name="e"><p>a</p></div>`,
                    {
                        d: { feedbacksDrawn: 2 },
                        e: { feedbacksDrawn: 1 },
                        f: { feedbacksDrawn: 0 },
                    },
                ),
            ).toEqual({ e: ["feedbacksDrawn is 0, expected 1"] });
        });

        it(`reads which names an input's editor makes function names, on ${core}`, async () => {
            const failures = await failuresOf(
                core,
                `
<mathInput name="a"/><mathInput name="b" additionalFunctionNames="erf" removedFunctionNames="sin"/>
<mathInput name="c" resetFunctionNames="abc"/><mathInput name="d" list/><textInput name="t"/>`,
                {
                    a: { functionNames: { sin: true, erf: false } },
                    b: { functionNames: { sin: false, erf: true, cos: true } },
                    c: { functionNames: { abc: true, cos: true } },
                    d: { functionNames: { sin: true } },
                    t: { functionNames: { sin: true } },
                },
            );
            expect(failures).toEqual({
                c: [
                    'functionNames is ["abc"], expected {"abc":true,"cos":true}',
                ],
                t: ["a <textInput> has no functionNames"],
            });
        });
    }

    it("refuses a count of feedbacks or a mapping of names of the wrong form", () => {
        expect(
            drawnFieldsProblems({ feedbacksDrawn: -1, functionNames: ["sin"] }),
        ).toEqual([
            "feedbacksDrawn is not a number of feedbacks",
            "functionNames is not a mapping of names, each true or false",
        ]);
        expect(drawnFieldsProblems({ functionNames: { sin: 1 } })).toHaveLength(
            1,
        );
        expect(
            drawnFieldsProblems({
                feedbacksDrawn: 0,
                functionNames: { a: true },
            }),
        ).toEqual([]);
    });

    it("marks a nested document's language, on the core that draws one", async () => {
        expect(
            await failuresOf(
                "js",
                `<document lang="en"><document name="es" lang="es"/><document name="same"/></document>`,
                { es: { markedLang: "es" }, same: { markedLang: null } },
            ),
        ).toEqual({});
    });

    it("knows the patterns the viewers draw", () => {
        const source = readFileSync(
            new URL(
                "../../../../doenetml-legacy/src/Viewer/renderers/utils/fillPatterns.ts",
                import.meta.url,
            ),
            "utf8",
        );
        const defs = source.slice(source.indexOf("FILL_PATTERN_DEFS"));
        const names = defs
            .slice(0, defs.indexOf("\n};"))
            .matchAll(/^ {4}(\w+): \{/gm);
        expect([...names].map((m) => m[1]).sort()).toEqual(
            [...FILL_PATTERNS].sort(),
        );
    });

    it("orders controls as the viewer does", () => {
        const control = (controlType: string, controlOrder: number) => ({
            controlType,
            addControls: "both",
            controlOrder,
        });
        expect(
            controlsDrawn([
                control("a", 0),
                control("b", 2),
                control("c", 0),
                control("d", 9),
                control("e", 2),
            ]),
        ).toEqual(["a", "b", "e", "c", "d"].map((k) => `${k} both`));
        expect(controlsDrawn(undefined)).toBeUndefined();
        for (const orders of [
            [3, 0, 1, 1, 7, 0],
            [0, 0, 2, 5, 1, 0, 9],
            [4, 4, 2],
        ]) {
            const sent = orders.map((order, i) => control(`k${i}`, order));
            expect(controlsDrawn(sent), String(orders)).toEqual(
                viewer
                    .sortGraphControlsForDisplay(sent as any)
                    .map((c: any) => `${c.controlType} both`),
            );
        }
    });

    it("takes the parts the viewer does for a control sent with none", () => {
        const parts = {
            point: viewer.normalizePointControlsMode,
            vector: viewer.normalizeVectorControlsMode,
            lineSegment: viewer.normalizeLineSegmentControlsMode,
            circle: viewer.normalizeCircleControlsMode,
            regularPolygon: viewer.normalizeRegularPolygonControlsMode,
            polygon: viewer.normalizePolygonControlsMode,
            triangle: viewer.normalizeTriangleControlsMode,
            rectangle: viewer.normalizeRectangleControlsMode,
        };
        for (const [controlType, mode] of Object.entries(parts)) {
            expect(controlsDrawn([{ controlType }])).toEqual([
                `${controlType} ${mode(undefined)}`,
            ]);
        }
    });

    it("splits its fields from the rest, and checks their form", () => {
        expect(splitDrawnFields({ kind: "ref", link: "#a" })).toEqual({
            drawn: { link: "#a" },
            rest: { kind: "ref" },
        });
        expect(splitDrawnFields({ kind: "ref" }).drawn).toBeNull();
        expect(
            drawnFieldsProblems({
                values: [{ color: "red" }],
                foundOn: 3,
                imageId: 4,
                clickable: "yes",
                link: "",
                inputsDrawn: -1,
                markerAt: "bottom",
                columnWidths: ["a", 2],
                controls: "point both",
                page: [1],
                canBeClosed: null,
                markedLang: "",
                fillPattern: 1,
                fillPatternOpacity: "1",
                buttonColor: 3,
            }).length,
        ).toBe(15);
        expect(
            caseProblems({
                name: "n",
                doenetML: "<p/>",
                expect: { renders: { t: { clickable: "yes" } } },
            }),
        ).toEqual([expect.stringContaining("clickable is not true or false")]);
        expect(
            drawnFieldsProblems({
                markedLang: null,
                columnWidths: [null],
                values: ["text", { as: "inline" }],
            }),
        ).toEqual([]);
    });
});
