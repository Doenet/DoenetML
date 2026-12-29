import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { updateMathInputValue, updateTextInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

async function load(doenetML: string) {
    const { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const stateVariables = await core.returnAllStateVariables(false, true);
    async function stateOf(name: string) {
        return stateVariables[await resolvePathToNodeIdx(name)];
    }
    const { errors, warnings, infos } = getDiagnosticsByType(core);
    /** What each diagnostic marks in `doenetML`. */
    function marked(diagnostics: any[]) {
        return diagnostics.map((d) =>
            doenetML.substring(
                d.position!.start.offset!,
                d.position!.end.offset!,
            ),
        );
    }
    return { stateOf, errors, warnings, infos, marked };
}

/**
 * DIAGNOSTICS-2.8 (#2675 item 3): an attribute the tag has that does nothing as written,
 * because the mode written doesn't read it, is a warning at the attribute,
 * saying why (`doenet-w0217`).
 */
describe("An attribute the mode written doesn't read @group4", () => {
    it(
        "is a warning at the attribute, naming the modes that read it",
        { tags: ["internal"] },
        async () => {
            const doenetML = `<sampleRandomNumbers name="s1" type="uniform" mean="3" variance="2" from="1" to="2"/>
<sampleRandomNumbers name="s2" type="gaussian" from="3" to="5" mean="1"/>
<sampleRandomNumbers name="s3" mean="3"/>
<selectRandomNumbers name="s4" type="discreteUniform" from="1" to="5" exclude="2" variance="3"/>`;
            const { errors, warnings, infos, marked, stateOf } =
                await load(doenetML);
            expect(errors).eqls([]);
            expect(infos).eqls([]);
            expect(warnings.map((w) => w.code)).eqls(
                Array(6).fill("doenet-w0217"),
            );
            expect(marked(warnings)).eqls([
                `mean="3"`,
                `variance="2"`,
                `from="3"`,
                `to="5"`,
                `mean="3"`,
                `variance="3"`,
            ]);
            expect(warnings.map((w) => w.message)).eqls([
                "The `mean` attribute is ignored: a `<sampleRandomNumbers>` reads it only when `type` is `gaussian` or `poisson`, and here `type` is `uniform`.",
                "The `variance` attribute is ignored: a `<sampleRandomNumbers>` reads it only when `type` is `gaussian`, and here `type` is `uniform`.",
                "The `from` attribute is ignored: a `<sampleRandomNumbers>` reads it only when `type` is `uniform` or `discreteUniform`, and here `type` is `gaussian`.",
                "The `to` attribute is ignored: a `<sampleRandomNumbers>` reads it only when `type` is `uniform` or `discreteUniform`, and here `type` is `gaussian`.",
                "The `mean` attribute is ignored: a `<sampleRandomNumbers>` reads it only when `type` is `gaussian` or `poisson`, and here `type` is `uniform` (the default).",
                "The `variance` attribute is ignored: a `<selectRandomNumbers>` reads it only when `type` is `gaussian`, and here `type` is `discreteUniform`.",
            ]);
            // the sample is made as written, the ignored attribute aside
            const s1 = (await stateOf("s1")).stateValues.sampledValues[0];
            expect(s1).within(1, 2);
        },
    );

    it("is not reported where the mode reads it, nor where the DoenetML doesn't give the mode", async () => {
        const { errors, warnings, infos } = await load(
            `<sampleRandomNumbers type="gaussian" mean="3" standardDeviation="2"/>
<sampleRandomNumbers type="poisson" mean="3"/>
<sampleRandomNumbers type="discreteUniform" from="1" to="5" step="2" exclude="3"/>
<sampleRandomNumbers from="1" to="2"/>
<text name="t">uniform</text>
<sampleRandomNumbers type="$t" mean="3"/>`,
        );
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
        expect(infos).eqls([]);
    });

    it("a chart's attributes that only some types draw with", async () => {
        const doenetML = `<chart type="pie" yMin="2" bins="3" displayValues><series>1 2</series></chart>
<chart type="bar" barWidth="0.5" markers><series>1 2</series></chart>`;
        const { warnings, marked } = await load(doenetML);
        expect(warnings.map((w) => w.code)).eqls([
            "doenet-w0217",
            "doenet-w0217",
            "doenet-w0217",
        ]);
        expect(marked(warnings)).eqls([`yMin="2"`, `bins="3"`, `markers`]);
    });

    it("a text slider's from, to and step (#2738 item 7)", async () => {
        const doenetML = `<slider type="text" from="1" to="3" step="1"><text>a</text><text>b</text></slider>
<slider from="1" to="3" step="1"/>`;
        const { warnings, marked } = await load(doenetML);
        expect(warnings.map((w) => w.code)).eqls(Array(3).fill("doenet-w0217"));
        expect(marked(warnings)).eqls([`from="1"`, `to="3"`, `step="1"`]);
        expect(warnings[0].message).eq(
            "The `from` attribute is ignored: a `<slider>` reads it only when `type` is `number`, and here `type` is `text`.",
        );
    });

    it("on a copy or extend, with the mode the copy will have (#2738 item 6)", async () => {
        const doenetML = `<chart name="c" type="bar"><series>1 2</series></chart>
<chart name="d" copy="$c" type="pie" yMin="0"/>
<chart extend="$c" yMin="0" bins="2"/>
<chart extend="$d" bins="2"/>
<sampleRandomNumbers name="s" type="gaussian"/>
<sampleRandomNumbers copy="$s" from="2"/>
<sampleRandomNumbers copy="$s" type="uniform" mean="1"/>
<sampleRandomNumbers name="s2"/>
<sampleRandomNumbers copy="$s2" mean="1"/>
<sampleRandomNumbers name="s3" type="$t"/><text name="t">gaussian</text>
<sampleRandomNumbers copy="$s3" from="1"/>`;
        const { warnings, errors, marked } = await load(doenetML);
        expect(errors).eqls([]);
        expect(warnings.map((w) => w.code)).eqls(Array(6).fill("doenet-w0217"));
        // written on the copy, else on what it is made from, else its
        // default; nothing where the DoenetML doesn't say (a mode written
        // with a reference)
        expect(marked(warnings)).eqls([
            `yMin="0"`,
            `bins="2"`,
            `bins="2"`,
            `from="2"`,
            `mean="1"`,
            `mean="1"`,
        ]);
        expect(warnings.map((w) => w.message)).eqls([
            "The `yMin` attribute is ignored: a `<chart>` reads it only when `type` is `bar`, `line`, `scatter`, `box`, or `histogram`, and here `type` is `pie`.",
            "The `bins` attribute is ignored: a `<chart>` reads it only when `type` is `histogram`, and here `type` is `bar`.",
            "The `bins` attribute is ignored: a `<chart>` reads it only when `type` is `histogram`, and here `type` is `pie`.",
            "The `from` attribute is ignored: a `<sampleRandomNumbers>` reads it only when `type` is `uniform` or `discreteUniform`, and here `type` is `gaussian`.",
            "The `mean` attribute is ignored: a `<sampleRandomNumbers>` reads it only when `type` is `gaussian` or `poisson`, and here `type` is `uniform`.",
            "The `mean` attribute is ignored: a `<sampleRandomNumbers>` reads it only when `type` is `gaussian` or `poisson`, and here `type` is `uniform` (the default).",
        ]);
    });
});

/**
 * #164 (DIAGNOSTICS-2.8): an attribute that does nothing on any tag is removed,
 * so it is an attribute the tag doesn't have.
 */
describe("A <proof> has no number to include @group4", () => {
    it(
        "includeAutoNumber and includeAutoNumberIfNoTitle are e0004",
        { tags: principle("DIAGNOSTICS-2.8") },
        async () => {
            for (const attribute of [
                "includeAutoNumber",
                "includeAutoNumberIfNoTitle",
            ]) {
                const doenetML = `<proof name="pr" ${attribute}><p>a</p></proof>`;
                const { errors, warnings, marked, stateOf } =
                    await load(doenetML);
                expect(warnings).eqls([]);
                expect(errors.map((e) => e.code)).eqls(["doenet-e0004"]);
                expect(errors[0].message).eq(
                    `Invalid attribute "${attribute}" for a component of type \`<proof>\`.`,
                );
                // marked at the attribute, and the proof is made without it
                // (DIAGNOSTICS-2.8)
                expect(marked(errors)).eqls([attribute]);
                expect((await stateOf("pr")).componentType).eq("proof");
            }
        },
    );

    it("a proof is still titled without a number", async () => {
        const { stateOf, errors, warnings } = await load(
            `<proof name="pr"><p>a</p></proof>`,
        );
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
        expect((await stateOf("pr")).stateValues.title).eq("Proof");
    });
});

/**
 * #1886 (DIAGNOSTICS-2.1): a tag that only some parents use, placed where it
 * is taken only as any component, does nothing, and is an invalid child
 * (`doenet-w0107`), also when a composite put it there.
 */
describe("A tag placed where no parent uses it @group4", () => {
    it("is an invalid child, written directly or through a composite", async () => {
        for (const [doenetML, parent, child] of [
            [`<section><series>4</series></section>`, "section", "series"],
            [
                `<section><group><series>4</series></group></section>`,
                "section",
                "series",
            ],
            [
                `<section><repeat for="1 2" valueName="v"><series>$v</series></repeat></section>`,
                "section",
                "series",
            ],
            [`<award>x</award>`, "document", "award"],
            [`<legend/>`, "document", "legend"],
            [
                `<section><constrainToGrid/></section>`,
                "section",
                "constrainToGrid",
            ],
        ]) {
            const { errors, warnings } = await load(doenetML);
            expect(errors, doenetML).eqls([]);
            expect(
                warnings.map((w) => [w.code, w.message]),
                doenetML,
            ).eqls([
                [
                    "doenet-w0107",
                    `Invalid children for \`<${parent}>\`: Found invalid children: \`<${child}>\``,
                ],
            ]);
        }
    });

    it("is not reported where its parent uses it, through a composite too", async () => {
        for (const doenetML of [
            `<chart type="bar"><series>1 2</series></chart>`,
            `<chart type="bar"><repeat for="1 2" valueName="v"><series>$v</series></repeat></chart>`,
            `<chart type="bar"><group><series>1 2</series></group></chart>`,
            `<answer><mathInput name="mi"/><award><when>$mi=x</when></award></answer>`,
            `<answer><mathInput name="mi"/><group><award><when>$mi=x</when></award></group></answer>`,
            `<graph><legend/><point>(1,2)</point></graph>`,
        ]) {
            const { errors, warnings } = await load(doenetML);
            expect(errors, doenetML).eqls([]);
            expect(warnings, doenetML).eqls([]);
        }
    });

    it("is not reported where it is defined to be used where it is referenced (ANSWERS-2.2)", async () => {
        for (const doenetML of [
            `<award name="aw"><when>$mi=x</when></award><answer><mathInput name="mi"/><award copy="$aw"/></answer>`,
            `<section><award name="aw"><when>$mi=x</when></award></section><answer><mathInput name="mi"/><award copy="$aw"/></answer>`,
            `<group name="g"><when>$mi=x</when></group><answer><mathInput name="mi"/><award>$g</award></answer>`,
            `<legend name="l"/><graph>$l<point>(1,2)</point></graph>`,
            // referenced where it isn't shown yet
            `<boolean name="b">false</boolean><award name="aw"><when>$mi=x</when></award><conditionalContent><case condition="$b"><answer><mathInput name="mi"/><award copy="$aw"/></answer></case></conditionalContent>`,
        ]) {
            const { errors, warnings } = await load(doenetML);
            expect(errors, doenetML).eqls([]);
            expect(warnings, doenetML).eqls([]);
        }
    });

    it("is reported beside the children its parent doesn't take at all", async () => {
        const { warnings } = await load(`<p><when>true</when><section/></p>`);
        expect(warnings.map((w) => [w.code, w.message])).eqls([
            [
                "doenet-w0107",
                "Invalid children for `<p>`: Found invalid children: `<section>`, `<when>`",
            ],
        ]);
    });

    it("is not reported where it is referenced in an iteration of a repeat, or by index", async () => {
        for (const doenetML of [
            // each iteration's `$l` names that iteration's legend
            `<repeat for="1 2" valueName="v"><legend name="l"/><graph>$l<point>(1,2)</point></graph></repeat>`,
            `<repeat for="1 2" valueName="v" name="r"><legend/></repeat><graph>$r[1]<point>(1,2)</point></graph>`,
            // and in a case not shown in that iteration, as outside a repeat
            `<repeat for="1 2" valueName="v"><legend name="l"/><conditionalContent><case condition="false"><graph>$l<point>(1,2)</point></graph></case></conditionalContent></repeat>`,
        ]) {
            const { errors, warnings } = await load(doenetML);
            expect(errors, doenetML).eqls([]);
            expect(warnings, doenetML).eqls([]);
        }
    });

    it("a property of it read elsewhere doesn't use the tag itself", async () => {
        for (const doenetML of [
            `<award name="aw"><when>true</when></award><p>$aw.awarded</p>`,
            `<repeat for="1" valueName="v"><award name="aw"><when>true</when></award><conditionalContent><case condition="false"><p>$aw.awarded</p></case></conditionalContent></repeat>`,
        ]) {
            const { warnings } = await load(doenetML);
            expect(
                warnings.map((w) => w.code),
                doenetML,
            ).eqls(["doenet-w0107"]);
        }
    });
});

/**
 * #1788: a size (`width`, `height`) written as something it can't be read
 * as is warned of at the attribute, instead of being misread or ignored with
 * no word.
 */
describe("A size it can't read as written @group4", () => {
    it("on a copy or extend is warned of, and the size is that of what it is made from (#2738 items 5, 6)", async () => {
        const doenetML = `<codeEditor name="c" width="300px"/>
<codeEditor name="c1" copy="$c" width="wide"/>
<codeEditor name="c2" extend="$c" width="-20px"/>
<codeEditor name="c3" copyWithState="$c" width="300 furlongs"/>
<codeEditor name="c4" extend="$c" width="150%"/>
<codeEditor name="c5" extend="$c" width="2em"/>
<image name="i" source="a.png" width="300px"/>
<image name="i1" source="a.png" extend="$i" width="wide"/>
<image name="i2" source="a.png" extend="$i"/>`;
        const { stateOf, warnings, errors, marked } = await load(doenetML);
        expect(errors).eqls([]);
        expect(warnings.map((w) => w.code)).eqls([
            "doenet-w0218",
            "doenet-w0218",
            "doenet-w0218",
            "doenet-w0220",
            "doenet-w0220",
            "doenet-w0218",
        ]);
        expect(marked(warnings)).eqls([
            `width="wide"`,
            `width="-20px"`,
            `width="300 furlongs"`,
            `width="150%"`,
            `width="2em"`,
            `width="wide"`,
        ]);
        expect(warnings[0].message).eq(
            "The `width` attribute is ignored, so the size of what it is made from is used: a size begins with a number, such as `300px` or `50%`, and it is `wide`.",
        );
        const sourceWidth = (await stateOf("c")).stateValues.width;
        for (const name of ["c1", "c2", "c3"]) {
            expect((await stateOf(name)).stateValues.width, name).eqls(
                sourceWidth,
            );
        }
        for (const name of ["c4", "c5"]) {
            expect((await stateOf(name)).stateValues.width, name).eqls({
                size: 100,
                isAbsolute: false,
            });
        }
        expect((await stateOf("i1")).stateValues.width).eqls(
            (await stateOf("i2")).stateValues.width,
        );
    });

    it("a size in scientific notation is read as a number (#2738 item 5)", async () => {
        const doenetML = `<codeEditor name="c1" width="1e2px"/>
<codeEditor name="c2" width="100px"/>
<codeEditor name="c3" width="2.5E1%"/>
<codeEditor name="c4" width="2em"/>`;
        const { stateOf, warnings, errors } = await load(doenetML);
        expect(errors).eqls([]);
        // only the em
        expect(warnings.map((w) => w.code)).eqls(["doenet-w0220"]);
        expect((await stateOf("c1")).stateValues.width).eqls(
            (await stateOf("c2")).stateValues.width,
        );
        expect((await stateOf("c3")).stateValues.width).eqls({
            size: 25,
            isAbsolute: false,
        });
    });

    it("a math holding a unit, referenced as a size, is read as its value written there (#2738 item 5)", async () => {
        const doenetML = `<math name="m">50%</math>
<math name="n">120</math>
<codeEditor name="c1" width="$m"/>
<codeEditor name="c2" width="50%"/>
<codeEditor name="c3" width="$n"/>
<codeEditor name="c4" width="120px"/>`;
        const { stateOf, warnings, errors } = await load(doenetML);
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
        expect((await stateOf("c1")).stateValues.width).eqls({
            size: 50,
            isAbsolute: false,
        });
        expect((await stateOf("c1")).stateValues.width).eqls(
            (await stateOf("c2")).stateValues.width,
        );
        expect((await stateOf("c3")).stateValues.width).eqls(
            (await stateOf("c4")).stateValues.width,
        );
    });

    it(
        "a size written back through a math referenced as a size is a percentage or a number (#2738 item 5)",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<math name="m">50%</math>
<math name="n">120</math>
<codeEditor name="c1" width="$m"/>
<codeEditor name="c2" width="$n"/>`,
            });
            const components = (core as any).core._components;
            for (const [name, componentSize] of [
                ["c1", { size: 30, isAbsolute: false }],
                ["c2", { size: 200, isAbsolute: true }],
            ] as const) {
                const editor = components[await resolvePathToNodeIdx(name)];
                await (core as any).core.performUpdate({
                    updateInstructions: [
                        {
                            updateType: "updateValue",
                            componentIdx:
                                editor.attributes.width.component.componentIdx,
                            stateVariable: "componentSize",
                            value: componentSize,
                        },
                    ],
                });
            }
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const valueOf = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;
            expect((await valueOf("m")).value.tree).eqls(["unit", 30, "%"]);
            expect((await valueOf("n")).value.tree).eqls(200);
            expect((await valueOf("c1")).width).eqls({
                size: 30,
                isAbsolute: false,
            });
            expect((await valueOf("c2")).width).eqls({
                size: 200,
                isAbsolute: true,
            });
        },
    );

    it("an unknown unit, no number and a negative size are ignored, with a warning, and the default used", async () => {
        const doenetML = `<codeEditor name="c1" width="300 furlongs"/>
<codeEditor name="c2" width="wide"/>
<codeEditor name="c3" width="-20px"/>
<codeEditor name="c4"/>`;
        const { stateOf, warnings, errors, marked } = await load(doenetML);
        expect(errors).eqls([]);
        expect(warnings.map((w) => [w.code, w.args?.reason])).eqls([
            ["doenet-w0218", "unit"],
            ["doenet-w0218", "no-number"],
            ["doenet-w0218", "negative"],
        ]);
        expect(marked(warnings)).eqls([
            `width="300 furlongs"`,
            `width="wide"`,
            `width="-20px"`,
        ]);
        expect(warnings[0].message).eq(
            "The `width` attribute is ignored, so the default is used: `furlongs` isn't a unit of size. Write pixels (`px`), a percentage (`%`), or `in`, `cm`, `mm` or `pt`.",
        );
        const defaultWidth = (await stateOf("c4")).stateValues.width;
        for (const name of ["c1", "c2", "c3"]) {
            expect((await stateOf(name)).stateValues.width, name).eqls(
                defaultWidth,
            );
        }
    });

    it("a percentage past 100% is read as 100%, and em is read as a percentage, with a warning", async () => {
        const doenetML = `<codeEditor name="c1" width="150%"/>
<codeEditor name="c2" width="2em"/>
<codeEditor name="c3" width="0.5em"/>
<codeEditor name="c4" width="50%" height="1in"/>`;
        const { stateOf, warnings, errors, marked } = await load(doenetML);
        expect(errors).eqls([]);
        expect(warnings.map((w) => w.code)).eqls([
            "doenet-w0220",
            "doenet-w0220",
            "doenet-w0219",
        ]);
        expect(marked(warnings)).eqls([
            `width="150%"`,
            `width="2em"`,
            `width="0.5em"`,
        ]);
        expect(warnings[2].message).eq(
            "The `width` attribute is `0.5em`, which is read as 50% of the space available, not as a size relative to the font. Write `50%` to say so.",
        );
        expect((await stateOf("c1")).stateValues.width).eqls({
            size: 100,
            isAbsolute: false,
        });
        expect((await stateOf("c2")).stateValues.width).eqls({
            size: 100,
            isAbsolute: false,
        });
        expect((await stateOf("c3")).stateValues.width).eqls({
            size: 50,
            isAbsolute: false,
        });
        expect((await stateOf("c4")).stateValues.width).eqls({
            size: 50,
            isAbsolute: false,
        });
    });

    it("a unit is read in any case", async () => {
        // a unit is a keyword in the value (ATTRIBUTES-1.1)
        const doenetML = `<codeEditor name="c1" width="5 PX" height="1 In"/>
<codeEditor name="c2" width="50 %" height="2 CM"/>
<codeEditor name="c3" width="0.5 EM"/>`;
        const { stateOf, warnings, errors } = await load(doenetML);
        expect(errors).eqls([]);
        expect(warnings.map((w) => w.code)).eqls(["doenet-w0219"]);
        expect((await stateOf("c1")).stateValues.width).eqls({
            size: 5,
            isAbsolute: true,
        });
        expect((await stateOf("c1")).stateValues.height).eqls({
            size: 96,
            isAbsolute: true,
        });
        expect((await stateOf("c2")).stateValues.height.size).closeTo(
            75.590592,
            1e-6,
        );
        expect((await stateOf("c3")).stateValues.width).eqls({
            size: 50,
            isAbsolute: false,
        });
    });

    it("a unit is read in any case as the document runs", async () => {
        const doenetML = `<mathInput name="mi" prefill="5"/>
<codeEditor name="c" width="$mi PX" height="$mi In"/>
<number name="half">0.5</number><codeEditor name="d" width="$half EM"/>`;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const c = stateVariables[await resolvePathToNodeIdx("c")].stateValues;
        expect(c.width).eqls({ size: 6, isAbsolute: true });
        expect(c.height).eqls({ size: 576, isAbsolute: true });
        expect(
            stateVariables[await resolvePathToNodeIdx("d")].stateValues.width,
        ).eqls({ size: 50, isAbsolute: false });
    });

    it(
        "a size from a reference is read as the same size written out, as it changes too",
        { tags: principle("VALUES-1.1") },
        async () => {
            // VALUES-1.1: each written size beside the same size from a reference;
            // only the written one is warned of
            const doenetML = `<mathInput name="mi" prefill="6"/>
<textInput name="ti" prefill="5px"/>
<codeEditor name="cDefault"/>
<codeEditor name="cEmW" width="6em"/>
<codeEditor name="cEmR" width="$mi em"/>
<codeEditor name="cPctW" width="150%"/>
<codeEditor name="cPctR" width="$mi%"/>
<codeEditor name="cPxW" width="6px" height="-20px"/>
<codeEditor name="cPxR" width="$mi px" height="$mi px"/>
<codeEditor name="cUnitW" width="6 furlongs"/>
<codeEditor name="cUnitR" width="$mi furlongs"/>
<codeEditor name="cTextW" width="5px"/>
<codeEditor name="cTextR" width="$ti"/>
<image name="iDefault" source="a.png"/>
<image name="iNegW" source="a.png" width="-20px"/>
<image name="iR" source="a.png" width="$mi px"/>`;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const { warnings, errors } = getDiagnosticsByType(core);
            expect(errors).eqls([]);
            expect(warnings.map((w) => w.code)).eqls([
                "doenet-w0220",
                "doenet-w0220",
                "doenet-w0218",
                "doenet-w0218",
                "doenet-w0218",
            ]);

            async function sizes() {
                const sv = await core.returnAllStateVariables(false, true);
                const of = async (name: string) =>
                    sv[await resolvePathToNodeIdx(name)].stateValues;
                const ce = async (name: string) => {
                    const { width, height } = await of(name);
                    return { width, height };
                };
                const im = async (name: string) => {
                    const { size, width } = await of(name);
                    return { size, width };
                };
                return {
                    default: await ce("cDefault"),
                    emW: await ce("cEmW"),
                    emR: await ce("cEmR"),
                    pctW: await ce("cPctW"),
                    pctR: await ce("cPctR"),
                    pxW: await ce("cPxW"),
                    pxR: await ce("cPxR"),
                    unitW: await ce("cUnitW"),
                    unitR: await ce("cUnitR"),
                    textW: await ce("cTextW"),
                    textR: await ce("cTextR"),
                    imageDefault: await im("iDefault"),
                    imageNegW: await im("iNegW"),
                    imageR: await im("iR"),
                };
            }

            // at load: 6em and 6% past 100% are 100%; a negative size, and a
            // unit it doesn't read, are as if not written
            let s = await sizes();
            const full = { size: 100, isAbsolute: false };
            expect(s.emW.width).eqls(full);
            expect(s.emR.width).eqls(full);
            expect(s.pctW.width).eqls(full);
            expect(s.pctR.width).eqls({ size: 6, isAbsolute: false });
            expect(s.pxW.width).eqls({ size: 6, isAbsolute: true });
            expect(s.pxR.width).eqls({ size: 6, isAbsolute: true });
            expect(s.pxW.height).eqls(s.default.height);
            expect(s.unitW.width).eqls(s.default.width);
            expect(s.unitR.width).eqls(s.default.width);
            expect(s.textW.width).eqls({ size: 5, isAbsolute: true });
            expect(s.textR.width).eqls({ size: 5, isAbsolute: true });
            expect(s.imageR.size).eq("tiny");

            // 150 is past 100%, as 150% written is
            await updateMathInputValue({
                latex: "150",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            s = await sizes();
            expect(s.pctR.width).eqls(s.pctW.width);
            expect(s.emR.width).eqls(full);

            // a negative size is as if not written, as -20px written is
            await updateMathInputValue({
                latex: "-20",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            s = await sizes();
            expect(s.pxR.width).eqls(s.default.width);
            expect(s.pxR.height).eqls(s.default.height);
            expect(s.pxR.height).eqls(s.pxW.height);
            expect(s.emR.width).eqls(s.default.width);
            expect(s.pctR.width).eqls(s.default.width);
            expect(s.imageR).eqls(s.imageDefault);
            expect(s.imageNegW).eqls(s.imageDefault);
            expect(s.imageDefault.size).eq("medium");

            // and back to a size it reads
            await updateMathInputValue({
                latex: "0.5",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            s = await sizes();
            expect(s.emR.width).eqls({ size: 50, isAbsolute: false });
            expect(s.pxR.height).eqls({ size: 0.5, isAbsolute: true });

            // text that isn't a size is as if not written; one that is, is read
            await updateTextInputValue({
                text: "wide",
                componentIdx: await resolvePathToNodeIdx("ti"),
                core,
            });
            s = await sizes();
            expect(s.textR.width).eqls(s.default.width);
            await updateTextInputValue({
                text: "2em",
                componentIdx: await resolvePathToNodeIdx("ti"),
                core,
            });
            s = await sizes();
            expect(s.textR.width).eqls(full);

            // none of the referenced sizes is warned of
            expect(
                getDiagnosticsByType(core).warnings.map((w) => w.code),
            ).toHaveLength(5);
        },
    );

    it("a size from a reference it can't read is the default where the component reads the size itself", async () => {
        const doenetML = `<number name="neg">-20</number>
<textInput name="t0"/><textInput name="t1" width="$neg px"/>
<graph name="g0"/><graph name="g1" width="$neg px"/>
<video name="v0" youtube="x"/><video name="v1" youtube="x" width="$neg px"/>
<sideBySide name="s0"><p>a</p><p>b</p></sideBySide>
<sideBySide name="s1" width="$neg %"><p>a</p><p>b</p></sideBySide>
<spreadsheet name="sp0"/><spreadsheet name="sp1" height="$neg px"/>
<DiscreteSimulationResultList name="d0"/><DiscreteSimulationResultList name="d1" height="$neg px"/>`;
        const { stateOf, warnings, errors } = await load(doenetML);
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
        const t0 = (await stateOf("t0")).stateValues;
        expect((await stateOf("t1")).stateValues.width).eqls(t0.width);
        for (const [d, r] of [
            ["g0", "g1"],
            ["v0", "v1"],
        ]) {
            const dflt = (await stateOf(d)).stateValues;
            const read = (await stateOf(r)).stateValues;
            expect([read.size, read.width], r).eqls([dflt.size, dflt.width]);
        }
        expect((await stateOf("s1")).stateValues.widths).eqls(
            (await stateOf("s0")).stateValues.widths,
        );
        for (const [d, r] of [
            ["sp0", "sp1"],
            ["d0", "d1"],
        ]) {
            const dflt = (await stateOf(d)).stateValues.height;
            expect(dflt, d).not.eq(null);
            expect((await stateOf(r)).stateValues.height, r).eqls(dflt);
        }
    });

    it("a width from a reference it can't read, in or on an <sbsGroup>, is as if not written", async () => {
        // a side by side in a group takes the group's widths, and a group
        // shares out the width, as when the same width is written out
        const doenetML = `<mathInput name="mi" prefill="-20"/>
<sbsGroup widths="30% 60%">
<sideBySide name="s0"><p>a</p><p>b</p></sideBySide>
<sideBySide name="sW" width="-20%"><p>a</p><p>b</p></sideBySide>
<sideBySide name="sR" width="$mi %"><p>a</p><p>b</p></sideBySide>
</sbsGroup>
<sbsGroup name="g0"><sideBySide name="g0s"><p>a</p><p>b</p></sideBySide></sbsGroup>
<sbsGroup name="gW" width="-20%"><sideBySide name="gWs"><p>a</p><p>b</p></sideBySide></sbsGroup>
<sbsGroup name="gR" width="$mi %"><sideBySide name="gRs"><p>a</p><p>b</p></sideBySide></sbsGroup>`;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        async function layouts() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const layout: Record<string, any> = {};
            for (const name of ["s0", "sW", "sR", "g0s", "gWs", "gRs"]) {
                const { widths, margins } =
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                layout[name] = { widths, margins };
            }
            return layout;
        }
        let layout = await layouts();
        expect(layout.s0.widths).eqls([30, 60]);
        expect(layout.sW).eqls(layout.s0);
        expect(layout.sR).eqls(layout.s0);
        expect(layout.g0s.widths).eqls([50, 50]);
        expect(layout.gWs).eqls(layout.g0s);
        expect(layout.gRs).eqls(layout.g0s);
        expect(getDiagnosticsByType(core).warnings.map((w) => w.code)).eqls([
            "doenet-w0218",
            "doenet-w0218",
        ]);

        // read once it can be read
        await updateMathInputValue({
            latex: "40",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        layout = await layouts();
        expect(layout.sR.widths).eqls([40, 40]);
        expect(layout.gRs.widths).eqls([40, 40]);

        // and as if not written once it can't be read again
        await updateMathInputValue({
            latex: "-5",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        layout = await layouts();
        expect(layout.sR).eqls(layout.s0);
        expect(layout.gRs).eqls(layout.g0s);
    });

    it("the percentage an em is read as is written as a person would write it", async () => {
        // 0.29 × 100 is 28.999999999999996 in floating point
        const { warnings } = await load(`<codeEditor width="0.29em"/>`);
        expect(warnings.map((w) => w.message)).eqls([
            "The `width` attribute is `0.29em`, which is read as 29% of the space available, not as a size relative to the font. Write `29%` to say so.",
        ]);
    });
});

/**
 * #1186: a `<row>` or `<column>` in a `<matrix>` is the matrix's row or
 * column before its attributes are read, so a table's `<row>` and
 * `<column>` no longer declare the matrix row's attributes.
 */
describe("A row or column in a matrix, and in a table @group4", () => {
    it(
        "functionSymbols on a table's row or column is e0004",
        { tags: principle("DIAGNOSTICS-2.8") },
        async () => {
            for (const doenetML of [
                `<tabular><row functionSymbols="h"><cell>a</cell></row></tabular>`,
                `<tabular><column functionSymbols="h"><cell>a</cell></column></tabular>`,
            ]) {
                const { errors, marked } = await load(doenetML);
                expect(
                    errors.map((e) => e.code),
                    doenetML,
                ).eqls(["doenet-e0004"]);
                expect(marked(errors)[0], doenetML).contain(
                    `functionSymbols="h"`,
                );
            }
        },
    );

    it("in a matrix, a row's attributes are a matrix row's, and one it doesn't have names <row>", async () => {
        const doenetML = `<matrix name="A"><row functionSymbols="h">h(x) 2</row><row>3 4</row></matrix>
<matrix name="B"><repeat for="1 2" valueName="v"><row splitSymbols="false">$v xy</row></repeat></matrix>
<matrix name="C"><row foo="h">1 2</row></matrix>`;
        const { stateOf, errors, warnings } = await load(doenetML);
        expect(warnings).eqls([]);
        expect(errors.map((e) => e.message)).eqls([
            'Invalid attribute "foo" for a component of type `<row>`.',
        ]);
        expect((await stateOf("A")).stateValues.value.tree[2][1][1]).eqls([
            "apply",
            "h",
            "x",
        ]);
        expect((await stateOf("B")).stateValues.value.tree[1]).eqls([
            "tuple",
            2,
            2,
        ]);
        expect((await stateOf("B")).stateValues.value.tree[2][1][2]).eq("xy");
    });
});
