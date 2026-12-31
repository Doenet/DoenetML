import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import {
    compositedContrastRatio,
    TEXT_CONTRAST_THRESHOLD,
} from "@doenet/utils/style";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import {
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";
import { PublicDoenetMLCore } from "../../CoreWorker";
import { getDiagnosticsByType } from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Sectioning tag tests @group3", async () => {
    async function test_section_credit(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
        check_items: (arg: number[]) => Promise<void>,
    ) {
        let ansCredits = Array(9).fill(0);

        await check_items(ansCredits);

        let stateVariables = await core.returnAllStateVariables(false, true);

        let mathinput1Name =
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .inputChildren[0].componentIdx;
        let mathinput2Name =
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .inputChildren[0].componentIdx;
        let mathinput3Name =
            stateVariables[await resolvePathToNodeIdx("ans3")].stateValues
                .inputChildren[0].componentIdx;
        let mathinput4Name =
            stateVariables[await resolvePathToNodeIdx("ans4")].stateValues
                .inputChildren[0].componentIdx;
        let mathinput5Name =
            stateVariables[await resolvePathToNodeIdx("ans5")].stateValues
                .inputChildren[0].componentIdx;
        let mathinput6Name =
            stateVariables[await resolvePathToNodeIdx("ans6")].stateValues
                .inputChildren[0].componentIdx;
        let mathinput7Name =
            stateVariables[await resolvePathToNodeIdx("ans7")].stateValues
                .inputChildren[0].componentIdx;
        let mathinput8Name =
            stateVariables[await resolvePathToNodeIdx("ans8")].stateValues
                .inputChildren[0].componentIdx;
        let mathinput9Name =
            stateVariables[await resolvePathToNodeIdx("ans9")].stateValues
                .inputChildren[0].componentIdx;

        // enter first correct answer
        await updateMathInputValue({
            latex: "u",
            componentIdx: mathinput1Name,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans1"),
            core,
        });
        ansCredits[0] = 1;
        await check_items(ansCredits);

        // enter additional correct answers
        await updateMathInputValue({
            latex: "y",
            componentIdx: mathinput3Name,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans3"),
            core,
        });
        ansCredits[2] = 1;
        await updateMathInputValue({
            latex: "v",
            componentIdx: mathinput5Name,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans5"),
            core,
        });
        ansCredits[4] = 1;
        await updateMathInputValue({
            latex: "q",
            componentIdx: mathinput7Name,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans7"),
            core,
        });
        ansCredits[6] = 1;
        await check_items(ansCredits);

        // enter most other correct answers
        await updateMathInputValue({
            latex: "x",
            componentIdx: mathinput2Name,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans2"),
            core,
        });
        ansCredits[1] = 1;
        await updateMathInputValue({
            latex: "z",
            componentIdx: mathinput4Name,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans4"),
            core,
        });
        ansCredits[3] = 1;
        await updateMathInputValue({
            latex: "w",
            componentIdx: mathinput6Name,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans6"),
            core,
        });
        ansCredits[5] = 1;
        await updateMathInputValue({
            latex: "r",
            componentIdx: mathinput8Name,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans8"),
            core,
        });
        ansCredits[7] = 1;
        await check_items(ansCredits);

        // enter last correct answer
        await updateMathInputValue({
            latex: "s",
            componentIdx: mathinput9Name,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans9"),
            core,
        });
        ansCredits[8] = 1;
        await check_items(ansCredits);
    }

    it(
        "sections default to not aggregating scores",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <title>Activity</title>
    <p>Credit achieved for $_document1.title:
    <number extend="$_document1.creditAchieved" name="docCa" />, or <number extend="$_document1.percentCreditAchieved" name="docPca" />%</p>

    <p>Enter <m>u</m>: <answer name="ans1">u</answer></p>

    <section name="section1"><title>Section 1</title>
      <p>Credit achieved for $section1.title:
      <number extend="$section1.creditAchieved" name="section1Ca" />, or <number extend="$section1.percentCreditAchieved" name="section1Pca" />%</p>

      <p>Enter <m>x</m>: <answer name="ans2">x</answer></p>
      <p>Enter <m>y</m>: <answer name="ans3" weight="2">y</answer></p>


    </section>
    <section name="section2"><title>Section 2</title>
      <p>Credit achieved for $section2.title:
      <number extend="$section2.creditAchieved" name="section2Ca" />, or <number extend="$section2.percentCreditAchieved" name="section2Pca" />%</p>

      <p>Enter <m>z</m>: <answer name="ans4">z</answer></p>

      <subsection name="section21"><title>Section 2.1</title>
        <p>Credit achieved for $section21.title:
        <number extend="$section21.creditAchieved" name="section21Ca" />, or <number extend="$section21.percentCreditAchieved" name="section21Pca" />%</p>


        <p>Enter <m>v</m>: <answer name="ans5" weight="0.5">v</answer></p>
        <p>Enter <m>w</m>: <answer name="ans6">w</answer></p>

      </subsection>
      <subsection name="section22"><title>Section 2.2</title>
        <p>Credit achieved for $section22.title:
        <number extend="$section22.creditAchieved" name="section22Ca" />, or <number extend="$section22.percentCreditAchieved" name="section22Pca" />%</p>

        <p>Enter <m>q</m>: <answer name="ans7">q</answer></p>

        <subsubsection name="section221"><title>Section 2.2.1</title>
          <p>Credit achieved for $section221.title:
          <number extend="$section221.creditAchieved" name="section221Ca" />, or <number extend="$section221.percentCreditAchieved" name="section221Pca" />%</p>

          <p>Enter <m>r</m>: <answer name="ans8">r</answer></p>

        </subsubsection>
        <subsubsection name="section222"><title>Section 2.2.2</title>
          <p>Credit achieved for $section222.title:
          <number extend="$section222.creditAchieved" name="section222Ca" />, or <number extend="$section222.percentCreditAchieved" name="section222Pca" />%</p>

          <p>Enter <m>s</m>: <answer name="ans9" weight="3">s</answer></p>

        </subsubsection>
      </subsection>

    </section>
    `,
            });

            let weight = [1, 1, 2, 1, 0.5, 1, 1, 1, 3];
            let totWeight = weight.reduce((a, b) => a + b);

            let sectionNames = [
                "section1",
                "section2",
                "section21",
                "section22",
                "section221",
                "section222",
            ];

            async function check_items(ansCredits: number[]) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                for (let [i, credit] of ansCredits.entries()) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(`ans${i + 1}`)
                        ].stateValues.creditAchieved,
                    ).eq(credit);
                }

                let docCredit =
                    weight.reduce((a, c, i) => a + ansCredits[i] * c, 0) /
                    totWeight;

                expect(
                    stateVariables[await resolvePathToNodeIdx("docCa")]
                        .stateValues.value,
                ).eq(docCredit);
                expect(
                    stateVariables[await resolvePathToNodeIdx("docPca")]
                        .stateValues.value,
                ).eq(docCredit * 100);
                expect(
                    stateVariables[await resolvePathToNodeIdx("_document1")]
                        .stateValues.creditAchieved,
                ).eq(docCredit);
                expect(
                    stateVariables[await resolvePathToNodeIdx("_document1")]
                        .stateValues.percentCreditAchieved,
                ).eq(docCredit * 100);
                for (let name of sectionNames) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.creditAchieved,
                    ).eq(0);
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.percentCreditAchieved,
                    ).eq(0);
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`${name}Ca`)]
                            .stateValues.value,
                    ).eq(0);
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`${name}Pca`)]
                            .stateValues.value,
                    ).eq(0);
                }
            }

            await test_section_credit(core, resolvePathToNodeIdx, check_items);
        },
    );

    it(
        "sections aggregating scores default to weight 1",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <document name="doc">
    <title>Activity</title>
    <p>Credit achieved for $doc.title:
    <number extend="$doc.creditAchieved" name="docCa" />, or <number extend="$doc.percentCreditAchieved" name="docPca" />%</p>

    <p>Enter <m>u</m>: <answer name="ans1">u</answer></p>

    <section name="section1" aggregateScores><title>Section 1</title>
      <p>Credit achieved for $section1.title:
      <number extend="$section1.creditAchieved" name="section1Ca" />, or <number extend="$section1.percentCreditAchieved" name="section1Pca" />%</p>

      <p>Enter <m>x</m>: <answer name="ans2">x</answer></p>
      <p>Enter <m>y</m>: <answer name="ans3" weight="2">y</answer></p>


    </section>
    <section name="section2" aggregateScores><title>Section 2</title>
      <p>Credit achieved for $section2.title:
      <number extend="$section2.creditAchieved" name="section2Ca" />, or <number extend="$section2.percentCreditAchieved" name="section2Pca" />%</p>

      <p>Enter <m>z</m>: <answer name="ans4">z</answer></p>

      <subsection name="section21" aggregateScores><title>Section 2.1</title>
        <p>Credit achieved for $section21.title:
        <number extend="$section21.creditAchieved" name="section21Ca" />, or <number extend="$section21.percentCreditAchieved" name="section21Pca" />%</p>


        <p>Enter <m>v</m>: <answer name="ans5" weight="0.5">v</answer></p>
        <p>Enter <m>w</m>: <answer name="ans6">w</answer></p>

      </subsection>
      <subsection name="section22"><title>Section 2.2</title>
        <p>Credit achieved for $section22.title:
        <number extend="$section22.creditAchieved" name="section22Ca" />, or <number extend="$section22.percentCreditAchieved" name="section22Pca" />%</p>

        <p>Enter <m>q</m>: <answer name="ans7">q</answer></p>

        <subsubsection name="section221" aggregateScores><title>Section 2.2.1</title>
          <p>Credit achieved for $section221.title:
          <number extend="$section221.creditAchieved" name="section221Ca" />, or <number extend="$section221.percentCreditAchieved" name="section221Pca" />%</p>

          <p>Enter <m>r</m>: <answer name="ans8">r</answer></p>

        </subsubsection>
        <subsubsection name="section222" aggregateScores><title>Section 2.2.2</title>
          <p>Credit achieved for $section222.title:
          <number extend="$section222.creditAchieved" name="section222Ca" />, or <number extend="$section222.percentCreditAchieved" name="section222Pca" />%</p>

          <p>Enter <m>s</m>: <answer name="ans9" weight="3">s</answer></p>

        </subsubsection>
      </subsection>

    </section>
    </document>
    `,
            });

            let weight = [1, 1, 2, 1, 0.5, 1, 1, 1, 3];

            let sectionNames = [
                "doc",
                "section1",
                "section2",
                "section21",
                "section22",
                "section221",
                "section222",
            ];

            async function check_items(ansCredits: number[]) {
                let sectionCredits = Array(7).fill(0);

                // section 1
                sectionCredits[1] =
                    (ansCredits[1] * weight[1] + ansCredits[2] * weight[2]) /
                    (weight[1] + weight[2]);

                // section 21
                sectionCredits[3] =
                    (ansCredits[4] * weight[4] + ansCredits[5] * weight[5]) /
                    (weight[4] + weight[5]);
                // section 221
                sectionCredits[5] = ansCredits[7];
                // section 222
                sectionCredits[6] = ansCredits[8];

                // section 2
                sectionCredits[2] =
                    (ansCredits[3] * weight[3] +
                        sectionCredits[3] +
                        ansCredits[6] * weight[6] +
                        sectionCredits[5] +
                        sectionCredits[6]) /
                    (weight[3] + weight[6] + 3);

                // doc
                sectionCredits[0] =
                    (ansCredits[0] * weight[0] +
                        sectionCredits[1] +
                        sectionCredits[2]) /
                    (weight[0] + 2);

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                for (let [i, credit] of ansCredits.entries()) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(`ans${i + 1}`)
                        ].stateValues.creditAchieved,
                    ).eq(credit);
                }

                for (let [i, name] of sectionNames.entries()) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.creditAchieved,
                    ).eq(sectionCredits[i]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.percentCreditAchieved,
                    ).eq(sectionCredits[i] * 100);
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`${name}Ca`)]
                            .stateValues.value,
                    ).eq(sectionCredits[i]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`${name}Pca`)]
                            .stateValues.value,
                    ).eq(sectionCredits[i] * 100);
                }
            }

            await test_section_credit(core, resolvePathToNodeIdx, check_items);
        },
    );

    it(
        "sections aggregating scores, with weights",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <document name="doc">
    <title>Activity</title>
    <p>Credit achieved for $doc.title:
    <number extend="$doc.creditAchieved" name="docCa" />, or <number extend="$doc.percentCreditAchieved" name="docPca" />%</p>

    <p>Enter <m>u</m>: <answer name="ans1">u</answer></p>

    <section name="section1" aggregateScores weight="0.5"><title>Section 1</title>
      <p>Credit achieved for $section1.title:
      <number extend="$section1.creditAchieved" name="section1Ca" />, or <number extend="$section1.percentCreditAchieved" name="section1Pca" />%</p>

      <p>Enter <m>x</m>: <answer name="ans2">x</answer></p>
      <p>Enter <m>y</m>: <answer name="ans3" weight="2">y</answer></p>


    </section>
    <section name="section2" aggregateScores weight="2"><title>Section 2</title>
      <p>Credit achieved for $section2.title:
      <number extend="$section2.creditAchieved" name="section2Ca" />, or <number extend="$section2.percentCreditAchieved" name="section2Pca" />%</p>

      <p>Enter <m>z</m>: <answer name="ans4">z</answer></p>

      <subsection name="section21" aggregateScores weight="3"><title>Section 2.1</title>
        <p>Credit achieved for $section21.title:
        <number extend="$section21.creditAchieved" name="section21Ca" />, or <number extend="$section21.percentCreditAchieved" name="section21Pca" />%</p>


        <p>Enter <m>v</m>: <answer name="ans5" weight="0.5">v</answer></p>
        <p>Enter <m>w</m>: <answer name="ans6">w</answer></p>

      </subsection>
      <subsection name="section22" aggregateScores weight="4"><title>Section 2.2</title>
        <p>Credit achieved for $section22.title:
        <number extend="$section22.creditAchieved" name="section22Ca" />, or <number extend="$section22.percentCreditAchieved" name="section22Pca" />%</p>

        <p>Enter <m>q</m>: <answer name="ans7">q</answer></p>

        <subsubsection name="section221" aggregateScores weight="5"><title>Section 2.2.1</title>
          <p>Credit achieved for $section221.title:
          <number extend="$section221.creditAchieved" name="section221Ca" />, or <number extend="$section221.percentCreditAchieved" name="section221Pca" />%</p>

          <p>Enter <m>r</m>: <answer name="ans8">r</answer></p>

        </subsubsection>
        <subsubsection name="section222" aggregateScores weight="1"><title>Section 2.2.2</title>
          <p>Credit achieved for $section222.title:
          <number extend="$section222.creditAchieved" name="section222Ca" />, or <number extend="$section222.percentCreditAchieved" name="section222Pca" />%</p>

          <p>Enter <m>s</m>: <answer name="ans9" weight="3">s</answer></p>

        </subsubsection>
      </subsection>

    </section>
    </document>
    `,
            });

            let weight = [1, 1, 2, 1, 0.5, 1, 1, 1, 3];
            let sectionWeight = [NaN, 0.5, 2, 3, 4, 5, 1];

            let sectionNames = [
                "doc",
                "section1",
                "section2",
                "section21",
                "section22",
                "section221",
                "section222",
            ];

            async function check_items(ansCredits: number[]) {
                let sectionCredits = Array(7).fill(0);

                // section 1
                sectionCredits[1] =
                    (ansCredits[1] * weight[1] + ansCredits[2] * weight[2]) /
                    (weight[1] + weight[2]);

                // section 21
                sectionCredits[3] =
                    (ansCredits[4] * weight[4] + ansCredits[5] * weight[5]) /
                    (weight[4] + weight[5]);
                // section 221
                sectionCredits[5] = ansCredits[7];
                // section 222
                sectionCredits[6] = ansCredits[8];

                // section 22
                sectionCredits[4] =
                    (ansCredits[6] * weight[6] +
                        sectionCredits[5] * sectionWeight[5] +
                        sectionCredits[6] * sectionWeight[6]) /
                    (weight[6] + sectionWeight[5] + sectionWeight[6]);

                // section 2
                sectionCredits[2] =
                    (ansCredits[3] * weight[3] +
                        sectionCredits[3] * sectionWeight[3] +
                        sectionCredits[4] * sectionWeight[4]) /
                    (weight[3] + sectionWeight[3] + sectionWeight[4]);

                // doc
                sectionCredits[0] =
                    (ansCredits[0] * weight[0] +
                        sectionCredits[1] * sectionWeight[1] +
                        sectionCredits[2] * sectionWeight[2]) /
                    (weight[0] + sectionWeight[1] + sectionWeight[2]);

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                for (let [i, credit] of ansCredits.entries()) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(`ans${i + 1}`)
                        ].stateValues.creditAchieved,
                    ).eq(credit);
                }

                for (let [i, name] of sectionNames.entries()) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.creditAchieved,
                    ).eq(sectionCredits[i]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.percentCreditAchieved,
                    ).eq(sectionCredits[i] * 100);
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`${name}Ca`)]
                            .stateValues.value,
                    ).eq(sectionCredits[i]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`${name}Pca`)]
                            .stateValues.value,
                    ).eq(sectionCredits[i] * 100);
                }
            }

            await test_section_credit(core, resolvePathToNodeIdx, check_items);
        },
    );

    it("section-wide check work button implies aggregate scores", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section sectionWideCheckWork name="theSection">
      <p>Enter x: <answer><mathInput name="mi1" />x</answer></p>
      <p>Enter y: <answer><mathInput name="mi2" />y</answer></p>
    </section>
    `,
        });

        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });

        await core.requestAction({
            componentIdx: await resolvePathToNodeIdx("theSection"),
            actionName: "submitAllAnswers",
            args: {},
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theSection")].stateValues
                .creditAchieved,
        ).eq(0.5);
        expect(
            stateVariables[await resolvePathToNodeIdx("theSection")].stateValues
                .aggregateScores,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theSection")].stateValues
                .sectionWideCheckWork,
        ).eq(true);
    });

    it("paragraphs", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <paragraphs name="ps"><title>Some paragraphs</title>

    <p>Paragraph 1</p>
    <p>Paragraph 2</p>

    </paragraphs>
    
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ps")].stateValues.title,
        ).eq("Some paragraphs");
        let pNames = stateVariables[
            await resolvePathToNodeIdx("ps")
        ].activeChildren.map((v) => v.componentIdx);

        expect(stateVariables[pNames[2]].stateValues.text).eq("Paragraph 1");
        expect(stateVariables[pNames[4]].stateValues.text).eq("Paragraph 2");
    });

    it("copy and overwrite title", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <section includeAutoName includeAutoNumber name="sec">
        <title>A title</title>
        <p>Hello</p>
      </section>
    
      <section includeAutoName includeAutoNumber name="revised" extend="$sec">
        <title>A better title</title>
        <p>Good day!</p>
      </section>

      <p>Copy of original title: <text extend="$sec.title" name="title1" /></p>
      <p>Copy of revised title: <text extend="$revised.title" name="title2" /></p>
      <p>Original section number: <text extend="$sec.sectionNumber" name="sectionNumber1" /></p>
      <p>Revised section number: <text extend="$revised.sectionNumber" name="sectionNumber2" /></p>
   
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("sec")].stateValues.title,
        ).eq("A title");
        expect(
            stateVariables[await resolvePathToNodeIdx("sec")].stateValues
                .titlePrefix,
        ).eq("Section 1: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("revised")].stateValues
                .title,
        ).eq("A better title");
        expect(
            stateVariables[await resolvePathToNodeIdx("revised")].stateValues
                .titlePrefix,
        ).eq("Section 2: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("title1")].stateValues
                .value,
        ).eq("A title");
        expect(
            stateVariables[await resolvePathToNodeIdx("title2")].stateValues
                .value,
        ).eq("A better title");
        expect(
            stateVariables[await resolvePathToNodeIdx("sectionNumber1")]
                .stateValues.value,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("sectionNumber2")]
                .stateValues.value,
        ).eq("2");
    });

    async function test_auto_naming({
        customTitles = false,
        autoNumber = false,
        autoName = false,
        noParent = false,
        initialCounter,
    }: {
        customTitles?: boolean;
        autoNumber?: boolean;
        autoName?: boolean;
        noParent?: boolean;
        initialCounter?: number;
    }) {
        const includeAutoNumber = autoNumber ? "includeAutoNumber " : "";
        const includeAutoName = autoName ? "includeAutoName " : "";
        const includeParentNumber = noParent
            ? 'includeParentNumber="false" '
            : "";

        const offset = initialCounter ? initialCounter - 1 : 0;
        const s1 = (1 + offset).toString();
        const s2 = (2 + offset).toString();

        let byIndex: Record<
            string,
            { title: string; number: string; level: number }
        > = {
            1: { title: "A", number: `${s1}`, level: 1 },
            2: { title: "B", number: `${s2}`, level: 1 },
            21: { title: "BA", number: `${s2}.1`, level: 2 },
            211: { title: "BAA", number: `${s2}.1.1`, level: 3 },
            2111: { title: "BAAA", number: `${s2}.1.1.1`, level: 4 },
            2112: { title: "BAAB", number: `${s2}.1.1.2`, level: 4 },
            22: { title: "BB", number: `${s2}.2`, level: 2 },
            221: { title: "BBA", number: `${s2}.2.1`, level: 3 },
            222: { title: "BBB", number: `${s2}.2.2`, level: 3 },
            223: { title: "BBC", number: `${s2}.2.3`, level: 3 },
            2231: { title: "BBCA", number: `${s2}.2.3.1`, level: 4 },
            23: { title: "BC", number: `${s2}.3`, level: 2 },
        };

        if (noParent) {
            byIndex[211].number = "1";
            byIndex[2111].number = "1.1";
            byIndex[2112].number = "1.2";
            byIndex[22].number = "2";
            byIndex[221].number = "2.1";
            byIndex[222].number = "2.2";
            byIndex[223].number = "2.3";
            byIndex[2231].number = "2.3.1";
        }

        let titles: Record<string, string> = {};
        for (let ind in byIndex) {
            if (customTitles) {
                titles[ind] = `\n<title>${byIndex[ind].title}</title>`;
            } else {
                titles[ind] = "";
            }
        }

        const doenetML = `
      <section ${includeAutoNumber}${includeAutoName}name="sec1">${titles[1]}
        <p><lorem generateSentences="1" /></p>
      </section>
      <section ${includeAutoNumber}${includeAutoName}name="sec2">${titles[2]}
        <p><lorem generateSentences="1" /></p>

        <section ${includeAutoNumber}${includeAutoName}name="sec21">${titles[21]}
          <p><lorem generateSentences="1" /></p>
          <section ${includeAutoNumber}${includeAutoName}name="sec211" ${includeParentNumber}>${titles[211]}
            <p><lorem generateSentences="1" /></p>
            <section ${includeAutoNumber}${includeAutoName}name="sec2111">${titles[2111]}
              <p><lorem generateSentences="1" /></p>
            </section>
            <section ${includeAutoNumber}${includeAutoName}name="sec2112">${titles[2112]}
              <p><lorem generateSentences="1" /></p>
            </section>
          </section>
        </section>
        <section ${includeAutoNumber}${includeAutoName}name="sec22" ${includeParentNumber}>${titles[22]}
          <p><lorem generateSentences="1" /></p>
          <section ${includeAutoNumber}${includeAutoName}name="sec221">${titles[221]}
            <p><lorem generateSentences="1" /></p>
          </section>
          <section ${includeAutoNumber}${includeAutoName}name="sec222">${titles[222]}
            <p><lorem generateSentences="1" /></p>
          </section>
          <section ${includeAutoNumber}${includeAutoName}name="sec223">${titles[223]}
            <p><lorem generateSentences="1" /></p>

            <section ${includeAutoNumber}${includeAutoName}name="sec2231">${titles[2231]}
              <p><lorem generateSentences="1" /></p>
            </section>
          </section>

        </section>

        <section ${includeAutoNumber}${includeAutoName}name="sec23">${titles[23]}
          <p><lorem generateSentences="1" /></p>
        </section>
      </section>
  

      <p>Title 1: <text name="title1" extend="$sec1.title" /></p>
      <p>Title 2: <text name="title2" extend="$sec2.title" /></p>
      <p>Title 2.1: <text name="title21" extend="$sec21.title" /></p>
      <p>Title 2.1.1: <text name="title211" extend="$sec211.title" /></p>
      <p>Title 2.1.1.1: <text name="title2111" extend="$sec2111.title" /></p>
      <p>Title 2.1.1.2: <text name="title2112" extend="$sec2112.title" /></p>
      <p>Title 2.2: <text name="title22" extend="$sec22.title" /></p>
      <p>Title 2.2.1: <text name="title221" extend="$sec221.title" /></p>
      <p>Title 2.2.2: <text name="title222" extend="$sec222.title" /></p>
      <p>Title 2.2.3: <text name="title223" extend="$sec223.title" /></p>
      <p>Title 2.2.3.1: <text name="title2231" extend="$sec2231.title" /></p>
      <p>Title 2.3: <text name="title23" extend="$sec23.title" /></p>

      <p>Number for 1: <text name="sectionNumber1" extend="$sec1.sectionNumber" /></p>
      <p>Number for 2: <text name="sectionNumber2" extend="$sec2.sectionNumber" /></p>
      <p>Number for 2.1: <text name="sectionNumber21" extend="$sec21.sectionNumber" /></p>
      <p>Number for 2.1.1: <text name="sectionNumber211" extend="$sec211.sectionNumber" /></p>
      <p>Number for 2.1.1.1: <text name="sectionNumber2111" extend="$sec2111.sectionNumber" /></p>
      <p>Number for 2.1.1.2: <text name="sectionNumber2112" extend="$sec2112.sectionNumber" /></p>
      <p>Number for 2.2: <text name="sectionNumber22" extend="$sec22.sectionNumber" /></p>
      <p>Number for 2.2.1: <text name="sectionNumber221" extend="$sec221.sectionNumber" /></p>
      <p>Number for 2.2.2: <text name="sectionNumber222" extend="$sec222.sectionNumber" /></p>
      <p>Number for 2.2.3: <text name="sectionNumber223" extend="$sec223.sectionNumber" /></p>
      <p>Number for 2.2.3.1: <text name="sectionNumber2231" extend="$sec2231.sectionNumber" /></p>
      <p>Number for 2.3: <text name="sectionNumber23" extend="$sec23.sectionNumber" /></p>
    `;

        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            initializeCounters: initialCounter
                ? { section: initialCounter }
                : {},
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        let prefixStart = !customTitles || includeAutoName ? "Section" : "";

        for (let ind in byIndex) {
            let secStateValues =
                stateVariables[await resolvePathToNodeIdx(`sec${ind}`)]
                    .stateValues;
            let data = byIndex[ind];
            let title = customTitles ? data.title : `Section ${data.number}`;
            expect(secStateValues.title).eq(title);
            let titlePrefix = prefixStart;
            if (!customTitles || includeAutoNumber) {
                if (titlePrefix) {
                    titlePrefix += " ";
                }
                titlePrefix += data.number;
            }

            if (titlePrefix && customTitles) {
                if (prefixStart) {
                    titlePrefix = titlePrefix + ": ";
                } else {
                    titlePrefix = titlePrefix + ". ";
                }
            }

            expect(secStateValues.titlePrefix).eq(titlePrefix);
            expect(secStateValues.level).eq(data.level);

            expect(
                stateVariables[await resolvePathToNodeIdx(`title${ind}`)]
                    .stateValues.value,
            ).eq(title);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx(`sectionNumber${ind}`)
                ].stateValues.value,
            ).eq(data.number);
        }
    }

    it("Auto naming of section titles", { tags: ["internal"] }, async () => {
        await test_auto_naming({});
    });

    it(
        "Not auto naming of section titles with custom titles, by default",
        { tags: ["internal"] },
        async () => {
            await test_auto_naming({ customTitles: true });
        },
    );

    it(
        "Add auto number to section titles with custom titles",
        { tags: ["internal"] },
        async () => {
            await test_auto_naming({ customTitles: true, autoNumber: true });
        },
    );

    it(
        "Add auto name and number to section titles with custom titles",
        { tags: ["internal"] },
        async () => {
            await test_auto_naming({
                customTitles: true,
                autoName: true,
                autoNumber: true,
            });
        },
    );

    it(
        "Add auto name to section titles with custom titles",
        { tags: ["internal"] },
        async () => {
            await test_auto_naming({ customTitles: true, autoName: true });
        },
    );

    it(
        "Add auto name and number to section titles with custom titles, turning off include parent number",
        { tags: ["internal"] },
        async () => {
            await test_auto_naming({
                customTitles: true,
                autoName: true,
                autoNumber: true,
                noParent: true,
            });
        },
    );

    it(
        "Auto naming of section titles, initialCounter",
        { tags: ["internal"] },
        async () => {
            await test_auto_naming({ initialCounter: 3 });
        },
    );

    it("Example, problems, exercise do not include parent number", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <section name="sec1">
        <problem name="prob11">
          <p><lorem generateSentences="1" /></p>
        </problem>
        <exercise name="exer11">
          <p><lorem generateSentences="1" /></p>
        </exercise>
        <example name="exam11">
          <p><lorem generateSentences="1" /></p>
        </example>
        <problem name="prob12">
          <p><lorem generateSentences="1" /></p>
        </problem>
        <exercise name="exer12">
          <p><lorem generateSentences="1" /></p>
        </exercise>
        <example name="exam12">
          <p><lorem generateSentences="1" /></p>
        </example>

      </section>
  

      <p>Title Section 1: <text name="titleSec1" extend="$sec1.title" /></p>
      <p>Title Problem 1.1: <text name="titleProb11" extend="$prob11.title" /></p>
      <p>Title Exercise 1.1: <text name="titleExer11" extend="$exer11.title" /></p>
      <p>Title Example 1.1: <text name="titleExam11" extend="$exam11.title" /></p>
      <p>Title Problem 1.2: <text name="titleProb12" extend="$prob12.title" /></p>
      <p>Title Exercise 1.2: <text name="titleExer12" extend="$exer12.title" /></p>
      <p>Title Example 1.2: <text name="titleExam12" extend="$exam12.title" /></p>


      <p>Number for Section 1: <text name="sectionNumberSec1" extend="$sec1.sectionNumber" /></p>
      <p>Number for Problem 1.1: <text name="sectionNumberProb11" extend="$prob11.sectionNumber" /></p>
      <p>Number for Exercise 1.1: <text name="sectionNumberExer11" extend="$exer11.sectionNumber" /></p>
      <p>Number for Example 1.1: <text name="sectionNumberExam11" extend="$exam11.sectionNumber" /></p>
      <p>Number for Problem 1.2: <text name="sectionNumberProb12" extend="$prob12.sectionNumber" /></p>
      <p>Number for Exercise 1.2: <text name="sectionNumberExer12" extend="$exer12.sectionNumber" /></p>
      <p>Number for Example 1.2: <text name="sectionNumberExam12" extend="$exam12.sectionNumber" /></p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("sec1")].stateValues
                .title,
        ).eq("Section 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("prob11")].stateValues
                .title,
        ).eq("Problem 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("exer11")].stateValues
                .title,
        ).eq("Exercise 2");
        expect(
            stateVariables[await resolvePathToNodeIdx("exam11")].stateValues
                .title,
        ).eq("Example 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("prob12")].stateValues
                .title,
        ).eq("Problem 4");
        expect(
            stateVariables[await resolvePathToNodeIdx("exer12")].stateValues
                .title,
        ).eq("Exercise 5");
        expect(
            stateVariables[await resolvePathToNodeIdx("exam12")].stateValues
                .title,
        ).eq("Example 6");

        expect(
            stateVariables[await resolvePathToNodeIdx("titleProb11")]
                .stateValues.value,
        ).eq("Problem 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("titleExer11")]
                .stateValues.value,
        ).eq("Exercise 2");
        expect(
            stateVariables[await resolvePathToNodeIdx("titleExam11")]
                .stateValues.value,
        ).eq("Example 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("titleProb12")]
                .stateValues.value,
        ).eq("Problem 4");
        expect(
            stateVariables[await resolvePathToNodeIdx("titleExer12")]
                .stateValues.value,
        ).eq("Exercise 5");
        expect(
            stateVariables[await resolvePathToNodeIdx("titleExam12")]
                .stateValues.value,
        ).eq("Example 6");

        expect(
            stateVariables[await resolvePathToNodeIdx("sectionNumberProb11")]
                .stateValues.value,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("sectionNumberExer11")]
                .stateValues.value,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("sectionNumberExam11")]
                .stateValues.value,
        ).eq("3");
        expect(
            stateVariables[await resolvePathToNodeIdx("sectionNumberProb12")]
                .stateValues.value,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("sectionNumberExer12")]
                .stateValues.value,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("sectionNumberExam12")]
                .stateValues.value,
        ).eq("6");
    });

    it("Can open aside in read only mode", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <aside name="aside1">
        <title>Hello</title>
        <p>Content</p>
      </aside>

      <p><textinput name="ti" /></p>
    `,
            flags: { readOnly: true },
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("aside1")].stateValues
                .open,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ti")].stateValues
                .disabled,
        ).eq(true);

        await core.requestAction({
            actionName: "revealSection",
            componentIdx: await resolvePathToNodeIdx("aside1"),
            args: {},
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("aside1")].stateValues
                .open,
        ).eq(true);

        await core.requestAction({
            actionName: "closeSection",
            componentIdx: await resolvePathToNodeIdx("aside1"),
            args: {},
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("aside1")].stateValues
                .open,
        ).eq(false);
    });

    it("startOpen only affects collapsible sectioning components", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <section name="closedSection" collapsible startOpen="false">
        <title>Closed section</title>
        <p>Content</p>
      </section>
      <example name="openExample" collapsible>
        <title>Open example</title>
        <p>Content</p>
      </example>
      <section name="plainSection" startOpen="false">
        <title>Plain section</title>
        <p name="plainText">Plain content</p>
      </section>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        // collapsible + startOpen="false" → starts closed
        expect(
            stateVariables[await resolvePathToNodeIdx("closedSection")]
                .stateValues.open,
        ).eq(false);
        // collapsible without startOpen → starts open (default startOpen=true)
        expect(
            stateVariables[await resolvePathToNodeIdx("openExample")]
                .stateValues.open,
        ).eq(true);
        // not collapsible → always open; startOpen is ignored
        expect(
            stateVariables[await resolvePathToNodeIdx("plainSection")]
                .stateValues.open,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("plainText")].stateValues
                .text,
        ).eq("Plain content");

        await core.requestAction({
            actionName: "revealSection",
            componentIdx: await resolvePathToNodeIdx("closedSection"),
            args: {},
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("closedSection")]
                .stateValues.open,
        ).eq(true);
    });

    it("sectioning components default to collapsible=false; aside and proof default to collapsible=true", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <section name="sec" />
      <example name="ex" />
      <theorem name="thm"><title>T</title><p>P</p></theorem>
      <aside name="as" />
      <proof name="pf"><p>P</p></proof>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        // Non-collapsible by default
        for (const name of ["sec", "ex", "thm"]) {
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .collapsible,
                `${name} should default to collapsible=false`,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .open,
                `${name} should be open`,
            ).eq(true);
        }

        // Collapsible by default
        for (const name of ["as", "pf"]) {
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .collapsible,
                `${name} should default to collapsible=true`,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .open,
                `${name} should start closed`,
            ).eq(false);
        }
    });

    it("section with dynamic collapsible attribute stays open when collapsible toggles to false", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <booleanInput name="toggle" />
      <section name="sec" collapsible="$toggle" startOpen="false">
        <title>Dynamic section</title>
        <p name="content">Content</p>
      </section>
    `,
        });

        // Initially collapsible=false (toggle is false), so open must be true
        // regardless of startOpen="false"
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("sec")].stateValues
                .collapsible,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("sec")].stateValues.open,
        ).eq(true);

        // Enable collapsible — section starts closed per startOpen="false",
        // so the essential open value is now false
        await core.requestAction({
            actionName: "updateBoolean",
            componentIdx: await resolvePathToNodeIdx("toggle"),
            args: { boolean: true },
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("sec")].stateValues
                .collapsible,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("sec")].stateValues.open,
        ).eq(false);

        // Disable collapsible with the section still closed (essential open=false) —
        // the section must be forced open despite the stored essential value
        await core.requestAction({
            actionName: "updateBoolean",
            componentIdx: await resolvePathToNodeIdx("toggle"),
            args: { boolean: false },
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("sec")].stateValues
                .collapsible,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("sec")].stateValues.open,
        ).eq(true);
    });

    it("aside content with postponeRendering isn't created before opening", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <aside name="aside" postponeRendering>
        <title>My aside</title>
        <p name="asideText">This is the text of the aside.</p>
      </aside>
      `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("aside")].stateValues
                .title,
        ).eq("My aside"); // title is created before opening
        expect(stateVariables[await resolvePathToNodeIdx("asideText")]).be
            .undefined;

        await core.requestAction({
            actionName: "revealSection",
            componentIdx: await resolvePathToNodeIdx("aside"),
            args: {},
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("aside")].stateValues
                .title,
        ).eq("My aside");
        expect(
            stateVariables[await resolvePathToNodeIdx("asideText")].stateValues
                .text,
        ).eq("This is the text of the aside.");
    });

    it("aside content without postponeRendering is created before opening", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <aside name="aside">
        <title>My aside</title>
        <p name="asideText">This is the text of the aside.</p>
      </aside>
      `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("aside")].stateValues
                .title,
        ).eq("My aside");
        expect(
            stateVariables[await resolvePathToNodeIdx("asideText")].stateValues
                .text,
        ).eq("This is the text of the aside.");

        await core.requestAction({
            actionName: "revealSection",
            componentIdx: await resolvePathToNodeIdx("aside"),
            args: {},
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("aside")].stateValues
                .title,
        ).eq("My aside");
        expect(
            stateVariables[await resolvePathToNodeIdx("asideText")].stateValues
                .text,
        ).eq("This is the text of the aside.");
    });

    it("proof content with postponeRendering isn't created before opening", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <proof name="proof" postponeRendering>
        <title>My proof</title>
        <p name="proofText">This is the text of the proof.</p>
      </proof>
      `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("proof")].stateValues
                .title,
        ).eq("My proof"); // title is created before opening
        expect(stateVariables[await resolvePathToNodeIdx("proofText")]).be
            .undefined;

        await core.requestAction({
            actionName: "revealSection",
            componentIdx: await resolvePathToNodeIdx("proof"),
            args: {},
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("proof")].stateValues
                .title,
        ).eq("My proof");
        expect(
            stateVariables[await resolvePathToNodeIdx("proofText")].stateValues
                .text,
        ).eq("This is the text of the proof.");
    });

    it("proof content without postponeRendering is created before opening", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <proof name="proof">
        <title>My proof</title>
        <p name="proofText">This is the text of the proof.</p>
      </proof>
      `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("proof")].stateValues
                .title,
        ).eq("My proof");
        expect(
            stateVariables[await resolvePathToNodeIdx("proofText")].stateValues
                .text,
        ).eq("This is the text of the proof.");

        await core.requestAction({
            actionName: "revealSection",
            componentIdx: await resolvePathToNodeIdx("proof"),
            args: {},
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("proof")].stateValues
                .title,
        ).eq("My proof");
        expect(
            stateVariables[await resolvePathToNodeIdx("proofText")].stateValues
                .text,
        ).eq("This is the text of the proof.");
    });

    it(
        "Exercise with statement, hint, givenanswer, and solution",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `

    <exercise name="exer">
      <title name="title">An exercise</title>
      <statement name="statement">The exercise</statement>
      <hint name="hint">
        <p>Try harder</p>
      </hint>
      <givenAnswer name="givenAnswer">
        <p name="pGivenAns">The correct answer</p>
      </givenAnswer>
      <solution name="solution">
        <p name="pSol">Here's how you do it.</p>
      </solution>
    </exercise>

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("title")].stateValues
                    .value,
            ).eq("An exercise");
            expect(
                stateVariables[await resolvePathToNodeIdx("statement")]
                    .activeChildren,
            ).eqls(["The exercise"]);
            expect(
                stateVariables[await resolvePathToNodeIdx("hint")].stateValues
                    .title,
            ).eq("Hint");
            expect(
                stateVariables[await resolvePathToNodeIdx("hint")].stateValues
                    .open,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("statement")]
                    .activeChildren,
            ).eqls(["The exercise"]);
            expect(stateVariables[await resolvePathToNodeIdx("pGivenAns")]).be
                .undefined;
            expect(stateVariables[await resolvePathToNodeIdx("pSol")]).be
                .undefined;

            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("hint"),
                actionName: "revealHint",
                args: {},
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("hint")].stateValues
                    .open,
            ).eq(true);
            expect(stateVariables[await resolvePathToNodeIdx("pGivenAns")]).be
                .undefined;
            expect(stateVariables[await resolvePathToNodeIdx("pSol")]).be
                .undefined;

            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("givenAnswer"),
                actionName: "revealSolution",
                args: {},
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("pGivenAns")]
                    .stateValues.text,
            ).eq("The correct answer");
            expect(stateVariables[await resolvePathToNodeIdx("pSol")]).be
                .undefined;

            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("solution"),
                actionName: "revealSolution",
                args: {},
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("pSol")].stateValues
                    .text,
            ).eq("Here's how you do it.");
        },
    );

    it("Title color based on progress", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `

    <exercise name="exer" boxed notStartedColor="beige" inProgressColor="cyan" completedColor="blue">
      <title name="title">An exercise</title>

      <p>1+1=<answer name="ans1">2</answer></p>
      <p>1+2=<answer name="ans2">3</answer></p>
    </exercise>

    `,
        });

        async function check_values(credit: number) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("exer")].stateValues
                    .creditAchieved,
            ).eq(credit);
            expect(
                stateVariables[await resolvePathToNodeIdx("exer")].stateValues
                    .title,
            ).eq("An exercise");
            expect(
                stateVariables[await resolvePathToNodeIdx("exer")].stateValues
                    .titleColor,
            ).eq(credit === 0 ? "beige" : credit === 1 ? "blue" : "cyan");
        }

        const stateVariables = await core.returnAllStateVariables(false, true);
        const answer1Idx = await resolvePathToNodeIdx("ans1");
        const mathInput1Idx =
            stateVariables[answer1Idx].stateValues.inputChildren[0]
                .componentIdx;
        const answer2Idx = await resolvePathToNodeIdx("ans2");
        const mathInput2Idx =
            stateVariables[answer2Idx].stateValues.inputChildren[0]
                .componentIdx;

        await check_values(0);

        await updateMathInputValue({
            latex: "3",
            componentIdx: mathInput1Idx,
            core,
        });
        await submitAnswer({ componentIdx: answer1Idx, core });
        await check_values(0);

        await updateMathInputValue({
            latex: "2",
            componentIdx: mathInput1Idx,
            core,
        });
        await submitAnswer({ componentIdx: answer1Idx, core });
        await check_values(0.5);

        await updateMathInputValue({
            latex: "3",
            componentIdx: mathInput2Idx,
            core,
        });
        await submitAnswer({ componentIdx: answer2Idx, core });
        await check_values(1);

        await updateMathInputValue({
            latex: "1",
            componentIdx: mathInput1Idx,
            core,
        });
        await submitAnswer({ componentIdx: answer1Idx, core });
        await check_values(0.5);
    });

    // A hand-graded answer scores 0 until an instructor gets to it, which is
    // long after the reader has finished. The bar reflects what the reader can
    // act on, so by default it goes green once they have answered everything.
    it(
        "title color counts a hand-graded answer as completed once answered",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <exercise name="exer" boxed notStartedColor="beige" inProgressColor="cyan" completedColor="blue">
      <title>An exercise</title>

      <p>1+1=<answer name="ans1">2</answer></p>
      <p>Why? <answer handGraded name="ans2" type="text" /></p>
    </exercise>
    `,
            });

            const exerIdx = await resolvePathToNodeIdx("exer");
            const answer1Idx = await resolvePathToNodeIdx("ans1");
            const answer2Idx = await resolvePathToNodeIdx("ans2");

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const mathInputIdx =
                stateVariables[answer1Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const textInputIdx =
                stateVariables[answer2Idx].stateValues.inputChildren[0]
                    .componentIdx;

            expect(stateVariables[exerIdx].stateValues.titleColor).eq("beige");

            await updateMathInputValue({
                latex: "2",
                componentIdx: mathInputIdx,
                core,
            });
            await submitAnswer({ componentIdx: answer1Idx, core });

            // Half the answers are done, so the bar is in progress either way.
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[exerIdx].stateValues.titleColor).eq("cyan");

            // An untouched input is not an answer, so it does not finish the bar.
            await submitAnswer({ componentIdx: answer2Idx, core });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[exerIdx].stateValues.titleColor).eq("cyan");

            await updateTextInputValue({
                text: "because it is",
                componentIdx: textInputIdx,
                core,
            });
            await submitAnswer({ componentIdx: answer2Idx, core });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[exerIdx].stateValues.titleColor).eq("blue");

            // The score itself is still half, awaiting the grade.
            expect(stateVariables[exerIdx].stateValues.creditAchieved).eq(0.5);
        },
    );

    // The opt-out, for an instructor who wants the bar to mean "graded and
    // correct". It inherits, so setting it on the enclosing section covers
    // every section within.
    it(
        "completedColorRequiresCredit holds the bar until the grade arrives",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <section name="outer" completedColorRequiresCredit>
      <exercise name="exer" boxed notStartedColor="beige" inProgressColor="cyan" completedColor="blue">
        <title>An exercise</title>

        <p>Why? <answer handGraded name="ans" type="text" /></p>
      </exercise>

      <exercise name="optedOut" completedColorRequiresCredit="false" boxed notStartedColor="beige" inProgressColor="cyan" completedColor="blue">
        <title>An exercise that opts back out</title>

        <p>Why? <answer handGraded name="ans" type="text" /></p>
      </exercise>
    </section>

    <exercise name="loose" boxed notStartedColor="beige" inProgressColor="cyan" completedColor="blue">
      <title>Another exercise</title>

      <p>Why? <answer handGraded name="ans" type="text" /></p>
    </exercise>
    `,
            });

            const exerIdx = await resolvePathToNodeIdx("exer");
            const looseIdx = await resolvePathToNodeIdx("loose");
            const optedOutIdx = await resolvePathToNodeIdx("optedOut");
            const strictAnswerIdx = await resolvePathToNodeIdx("exer.ans");
            const looseAnswerIdx = await resolvePathToNodeIdx("loose.ans");
            const optedOutAnswerIdx =
                await resolvePathToNodeIdx("optedOut.ans");

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            // Inherited from the enclosing section rather than set on the exercise.
            expect(
                stateVariables[exerIdx].stateValues
                    .completedColorRequiresCredit,
            ).eq(true);
            expect(
                stateVariables[looseIdx].stateValues
                    .completedColorRequiresCredit,
            ).eq(false);

            // An explicit value wins over an inheriting ancestor, in the direction
            // that returns to the default as well as away from it. This is what the
            // `usedDefault` guard buys: without it the ancestor would overwrite a
            // value the author wrote out.
            expect(
                stateVariables[optedOutIdx].stateValues
                    .completedColorRequiresCredit,
            ).eq(false);

            for (const [answerIdx, sectionIdx] of [
                [strictAnswerIdx, exerIdx],
                [looseAnswerIdx, looseIdx],
                [optedOutAnswerIdx, optedOutIdx],
            ]) {
                const textInputIdx =
                    stateVariables[answerIdx].stateValues.inputChildren[0]
                        .componentIdx;
                await updateTextInputValue({
                    text: "because it is",
                    componentIdx: textInputIdx,
                    core,
                });
                await submitAnswer({ componentIdx: answerIdx, core });
            }

            stateVariables = await core.returnAllStateVariables(false, true);

            // Same response, same ungraded score, opposite bars.
            expect(stateVariables[exerIdx].stateValues.titleColor).eq("beige");
            expect(stateVariables[looseIdx].stateValues.titleColor).eq("blue");
            expect(stateVariables[optedOutIdx].stateValues.titleColor).eq(
                "blue",
            );
            expect(stateVariables[exerIdx].stateValues.creditAchieved).eq(0);
            expect(stateVariables[looseIdx].stateValues.creditAchieved).eq(0);
            expect(stateVariables[optedOutIdx].stateValues.creditAchieved).eq(
                0,
            );
        },
    );

    // Mirrors the `completedColorRequiresCredit` example on the `<section>`
    // reference page, which nothing else executes — docs examples are rendered
    // at build time, never run. It is a plain `<section>`, so it needs
    // `aggregateScores` spelled out to roll up the answers it contains at all;
    // the third section here is the same markup without it, and is why the
    // example says so.
    it(
        "the section reference example for completedColorRequiresCredit",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <section boxed aggregateScores name="lenient">
      <title>Colored once answered</title>
      <p><answer name="auto"><label>What is <m>1+1</m>?</label>2</answer></p>
      <p><answer handGraded type="text" name="hand">
        <label>Explain your reasoning.</label>
      </answer></p>
    </section>

    <section boxed aggregateScores completedColorRequiresCredit name="strict">
      <title>Colored once graded</title>
      <p><answer name="auto"><label>What is <m>1+1</m>?</label>2</answer></p>
      <p><answer handGraded type="text" name="hand">
        <label>Explain your reasoning.</label>
      </answer></p>
    </section>

    <section boxed name="unaggregated">
      <title>No aggregateScores</title>
      <p><answer name="auto"><label>What is <m>1+1</m>?</label>2</answer></p>
      <p><answer handGraded type="text" name="hand">
        <label>Explain your reasoning.</label>
      </answer></p>
    </section>
    `,
            });

            const sectionNames = ["lenient", "strict", "unaggregated"] as const;

            async function answerSection(name: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const autoIdx = await resolvePathToNodeIdx(`${name}.auto`);
                const handIdx = await resolvePathToNodeIdx(`${name}.hand`);

                await updateMathInputValue({
                    latex: "2",
                    componentIdx:
                        stateVariables[autoIdx].stateValues.inputChildren[0]
                            .componentIdx,
                    core,
                });
                await submitAnswer({ componentIdx: autoIdx, core });

                await updateTextInputValue({
                    text: "because it is",
                    componentIdx:
                        stateVariables[handIdx].stateValues.inputChildren[0]
                            .componentIdx,
                    core,
                });
                await submitAnswer({ componentIdx: handIdx, core });
            }

            // Every input the example creates carries a label, so the page does not
            // model markup that trips the accessibility diagnostic. Matched on the
            // record's `type` rather than on its English message, the way the
            // heading-contrast tests below do.
            expect(
                core.core!.diagnostics.filter(
                    (d: any) => d.type === "accessibility",
                ),
            ).eqls([]);

            for (const name of sectionNames) {
                await answerSection(name);
            }

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const titleColorOf = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .titleColor;

            // The claim the page makes: answering both questions turns the first
            // banner green, and the second stays gray awaiting the grade.
            expect(await titleColorOf("lenient")).eq("var(--lightGreen)");
            expect(await titleColorOf("strict")).eq("var(--mainGray)");

            // And the reason `aggregateScores` is in the example: without it a
            // plain section rolls up nothing, so the banner never turns green
            // however much the reader answers.
            expect(await titleColorOf("unaggregated")).eq("var(--mainGray)");
            expect(
                stateVariables[await resolvePathToNodeIdx("unaggregated")]
                    .stateValues.creditAchieved,
            ).eq(0);
        },
    );

    it(
        "determine if starts with introduction or ends with conclusion",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `

    <section name="sec1">
      <title>Section 1</title>
      <introduction name="intro1">
        <p>Welcome to section 1</p>
      </introduction>

      <part><p>Some content</p></part>

      <conclusion name="concl1">
        <p>Thanks for reading section 1</p>
      </conclusion>
    </section>

    <section name="sec2">
        <title>Section 2</title>
        <p>Some content</p>
    </section>

    <section name="sec3">
      <conclusion name="concl3">
        <p>Thanks for reading section 3</p>
      </conclusion>
      <title>Section 3</title>
    </section>

    <section name="sec4">
        <title>Section 4</title>
        <introduction name="intro4">
            <p>Welcome to section 4</p>
        </introduction>
    </section>

    <section name="sec5">
      <stylePalette palette="okabeito" />
      <styleDefinition styleNumber="2" lineOpacity="1" />
      <introduction name="intro5">
        <p>Welcome to section 5</p>
      </introduction>
      <p>Some content</p>
      <conclusion name="concl5">
        <p>Thanks for reading section 5</p>
      </conclusion>
    </section>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("sec1")].stateValues
                    .startsWithIntroduction,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("sec1")].stateValues
                    .endsWithConclusion,
            ).eq(true);

            expect(
                stateVariables[await resolvePathToNodeIdx("sec2")].stateValues
                    .startsWithIntroduction,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("sec2")].stateValues
                    .endsWithConclusion,
            ).eq(false);

            expect(
                stateVariables[await resolvePathToNodeIdx("sec3")].stateValues
                    .startsWithIntroduction,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("sec3")].stateValues
                    .endsWithConclusion,
            ).eq(true);

            expect(
                stateVariables[await resolvePathToNodeIdx("sec4")].stateValues
                    .startsWithIntroduction,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("sec4")].stateValues
                    .endsWithConclusion,
            ).eq(false);

            // `startsWithIntroduction`/`endsWithConclusion` look up
            // `childIndicesToRender` in their own child list, so the two must be
            // derived from the same (complete) list of children. The unrendered
            // configuration children of `sec5` occupy slots in that list.
            expect(
                stateVariables[await resolvePathToNodeIdx("sec5")].stateValues
                    .startsWithIntroduction,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("sec5")].stateValues
                    .endsWithConclusion,
            ).eq(true);
        },
    );

    /**
     * The component indices of the children a section actually handed to the
     * renderer. Read from the renderer instructions rather than from
     * `childIndicesToRender` so that the tests below assert the outcome the
     * reader sees. Instruction slots that are strings (whitespace between the
     * children) or `null` (a child that was not rendered) are dropped.
     */
    function renderedChildComponentIndices(
        core: PublicDoenetMLCore,
        sectionIdx: number,
    ) {
        return core
            .core!.rendererState[sectionIdx].childrenInstructions.filter(
                (child: any) => child !== null && typeof child === "object",
            )
            .map((child: any) => child.componentIdx);
    }

    // The two tests below cover the bug where `childIndicesToRender`, which is
    // consumed as positions in `activeChildren`, was computed from a child list
    // that left out the `<stylePalette>`, `<styleDefinition>`, and
    // `<feedbackDefinition>` groups. Each such child shifted the positions down
    // by one and silently dropped a child off the end of the section.

    it(
        "renders all children of a section that configures its own style",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<section name="sec">
  <stylePalette palette="grumpynarwhal" />
  <styleDefinition styleNumber="2" lineOpacity="1" />

  <graph name="g1">
    <vector name="v">(3,4)</vector>
  </graph>

  <graph name="g2" copy="$g1">
    <circle filled center="(5,2)" />
  </graph>
</section>`,
            });

            expect(
                renderedChildComponentIndices(
                    core,
                    await resolvePathToNodeIdx("sec"),
                ),
            ).eqls([
                await resolvePathToNodeIdx("g1"),
                await resolvePathToNodeIdx("g2"),
            ]);
        },
    );

    it(
        "renders all children of a section that defines feedback and styles",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<section name="sec">
  <stylePalette palette="okabeito" />
  <styleDefinition styleNumber="2" lineOpacity="1" />
  <feedbackDefinition code="lostPI" text="You lost pi" />

  <p name="p1">First</p>
  <p name="p2">Second</p>
  <p name="p3">Third</p>
</section>`,
            });

            expect(
                renderedChildComponentIndices(
                    core,
                    await resolvePathToNodeIdx("sec"),
                ),
            ).eqls([
                await resolvePathToNodeIdx("p1"),
                await resolvePathToNodeIdx("p2"),
                await resolvePathToNodeIdx("p3"),
            ]);
        },
    );

    /**
     * A list item delegates its inline first-line rendering, and the alignment
     * of its hanging number, to its first visible child. A child that renders
     * nothing must never be picked as that child; if it is, the child that
     * actually renders first keeps its top margin and never reports the
     * alignment the section uses to place the number.
     *
     * "Renders nothing" covers both a child whose component type has no
     * renderer at all and a child of a rendering type that hid itself with
     * `hide` — the cases below cover both.
     *
     * `doenetML` must define two `<part>`s: `pa`, which opens with the
     * non-rendering child under test, and the control `pb`, which does not.
     * The child that should be picked in each is named `ca` and `cb`
     * respectively; both parts must reach the same result.
     */
    async function test_first_visible_child_skips_non_rendering_child({
        doenetML,
        componentType,
        alignment,
    }: {
        doenetML: string;
        componentType: string;
        alignment: string;
    }) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        for (const [partName, childName] of [
            ["pa", "ca"],
            ["pb", "cb"],
        ]) {
            const part =
                stateVariables[await resolvePathToNodeIdx(partName)]
                    .stateValues;
            const child =
                stateVariables[await resolvePathToNodeIdx(childName)]
                    .stateValues;

            expect(part.firstVisibleChild.componentType, partName).eq(
                componentType,
            );
            expect(part.firstChildListItemAlignment, partName).eq(alignment);
            // Checked separately from the alignment because a non-rendering
            // child can report the same alignment by coincidence: only this
            // tells the two apart when the expected alignment is `baseline`.
            expect(child.renderInlineForListItem, childName).eq(true);
        }
    }

    // A `<graph>` declares `flex-start` to opt out of baseline alignment, so
    // the number sits at the top of the graph rather than at its bottom.
    it(
        "does not delegate list-item rendering to a leading <setup>",
        { tags: ["internal"] },
        async () => {
            await test_first_visible_child_skips_non_rendering_child({
                doenetML: `
<problem>
  <part name="pa">
    <setup><number name="n">5</number></setup>
    <graph name="ca" size="small"><point>(1,2)</point></graph>
  </part>
  <part name="pb">
    <graph name="cb" size="small"><point>(1,2)</point></graph>
  </part>
</problem>`,
                componentType: "graph",
                alignment: "flex-start",
            });
        },
    );

    it(
        "does not delegate list-item rendering to a leading <variantControl>",
        { tags: ["internal"] },
        async () => {
            await test_first_visible_child_skips_non_rendering_child({
                doenetML: `
<problem>
  <part name="pa">
    <variantControl numVariants="2" />
    <p name="ca">First</p>
  </part>
  <part name="pb">
    <p name="cb">Second</p>
  </part>
</problem>`,
                componentType: "p",
                alignment: "baseline",
            });
        },
    );

    // `<setup>` and `<variantControl>` are excluded as configuration children;
    // every other component with no `rendererType` is caught by the general
    // check, for which `<animateFromSequence>` stands in here.
    it(
        "does not delegate list-item rendering to any leading child that renders nothing",
        { tags: ["internal"] },
        async () => {
            await test_first_visible_child_skips_non_rendering_child({
                doenetML: `
<problem>
  <part name="pa">
    <animateFromSequence target="$Pa.x" from="1" to="5" />
    <graph name="ca" size="small"><point name="Pa">(1,2)</point></graph>
  </part>
  <part name="pb">
    <graph name="cb" size="small"><point name="Pb">(1,2)</point></graph>
  </part>
</problem>`,
                componentType: "graph",
                alignment: "flex-start",
            });
        },
    );

    // A `<figure>` forwards the item's signal to the content it holds rather than
    // keeping it, and past the `<caption>` naming that content — so a section
    // leading with a figure lines its number up with the figure's graph, and the
    // graph loses the top margin the item wanted suppressed. Both kinds of list
    // item map their lead through `listItemNumberAlignmentForLead()`, so this is
    // the section half of the `<li>` case in `lists.test.ts`: without the
    // forward, a `<figure>` reports no alignment of its own and the number falls
    // back to a baseline the figure has no text on.
    it(
        "delegates list-item alignment through a leading <figure> to its content",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<problem>
  <part name="item">
    <figure name="fig">
      <caption>A graph</caption>
      <graph name="g" size="small"><point>(1,2)</point></graph>
    </figure>
  </part>
</problem>`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const stateValuesOf = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;

            const part = await stateValuesOf("item");
            expect(part.firstVisibleChild.componentType).eq("figure");
            expect(part.firstChildListItemAlignment).eq("flex-start");
            expect((await stateValuesOf("fig")).renderInlineForListItem).eq(
                true,
            );
            expect((await stateValuesOf("g")).renderInlineForListItem).eq(true);
        },
    );

    // The plain "leading child hid itself" case for a section lives in the
    // lead-selection matrix in `lists.test.ts`, which asks it of all five
    // selection rules at once. What is left here is the section-only shapes.
    //
    // A composite is never the lead itself — it expands into its replacements in
    // `activeChildren` — so hiding one has to be caught on those replacements,
    // which inherit `hiddenIgnoreParent` from their source composite.
    //
    // This is also what catches a narrowed `firstVisibleChild` child dependency:
    // it indexes `allChildren` by the positions in `childIndicesToRender`, and a
    // composite expanding to two replacements in the middle of the child list
    // offsets those positions enough that swapping
    // `sectionAllChildrenDependency()` for `childGroups: ["anything"]` indexes
    // past the end of the narrowed list, and this document stops loading at all
    // — verified by making that change; it is the only case here that catches it.
    it(
        "does not delegate list-item rendering to the replacements of a hidden leading composite",
        { tags: ["internal"] },
        async () => {
            await test_first_visible_child_skips_non_rendering_child({
                doenetML: `
<problem>
  <part name="pa">
    <repeat hide for="1 2" valueName="v"><p>Hidden $v</p></repeat>
    <p name="ca">First</p>
  </part>
  <part name="pb">
    <p name="cb">Second</p>
  </part>
</problem>`,
                componentType: "p",
                alignment: "baseline",
            });
        },
    );

    // Only the child's own `hide` counts. Hiding the container leaves the lead
    // where it was: nothing in a hidden section is on screen to realign, and the
    // lead it shows once revealed must not depend on having been hidden. This is
    // the guard on reading `hiddenIgnoreParent` rather than `hidden` — it is what
    // fails if that changes. See `listItemChildVisibilityDependency()`.
    it(
        "keeps the lead of a list-item section whose container is hidden",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<problems name="probs" hide>
  <problem name="prob">
    <p name="lead">First</p>
    <p>Second</p>
  </problem>
</problems>`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const prob =
                stateVariables[await resolvePathToNodeIdx("prob")].stateValues;
            const lead =
                stateVariables[await resolvePathToNodeIdx("lead")].stateValues;

            expect(prob.hidden).eq(true);
            expect(lead.hidden).eq(true);
            expect(prob.firstVisibleChild.componentIdx).eq(
                await resolvePathToNodeIdx("lead"),
            );
            expect(lead.renderInlineForListItem).eq(true);
        },
    );

    // `firstVisibleChild` only asks its children for their visibility while the
    // section actually delegates alignment, which is a
    // `stateVariablesDeterminingDependencies` gate on
    // `nonBoxedListItemWithoutTitle` — so a section that *becomes* a list item
    // has to acquire that request, and the lead it then picks has to be the one
    // it would have had if it had been a list item all along. This is the guard
    // on the gate: without the rebuild, the lead stays `null` and nothing is
    // delegated to.
    it(
        "picks up a lead when a section becomes a list item",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<booleanInput name="b" />
<section name="sec" asList="$b">
  <problem name="prob">
    <p name="hiddenChild" hide>Hidden setup text</p>
    <p name="lead">Lead</p>
  </problem>
</section>`,
            });

            async function leadOfProb() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return {
                    isListItem:
                        stateVariables[await resolvePathToNodeIdx("prob")]
                            .stateValues.isListItem,
                    lead:
                        stateVariables[await resolvePathToNodeIdx("prob")]
                            .stateValues.firstVisibleChild?.componentIdx ??
                        null,
                    leadDelegatedTo:
                        stateVariables[await resolvePathToNodeIdx("lead")]
                            .stateValues.renderInlineForListItem,
                };
            }

            expect(await leadOfProb()).eqls({
                isListItem: false,
                lead: null,
                leadDelegatedTo: false,
            });

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });

            expect(await leadOfProb()).eqls({
                isListItem: true,
                lead: await resolvePathToNodeIdx("lead"),
                leadDelegatedTo: true,
            });
        },
    );

    // Asking a child for its `hiddenIgnoreParent` is not free: it reaches the
    // child's `hide`, an author may point `hide` at another component's `hidden`,
    // and `hidden` reads its parent's `childrenToHide`. So `firstVisibleChild`
    // asks on its own and the shared `returnSectionChildDependencies()` does not;
    // move the request there, so that `childrenToHide` asks too, and this
    // document stops loading at all with a circular dependency — measured. It
    // loads on both sides of this change.
    //
    // The `<problems>` wrapper is load-bearing: `firstVisibleChild` only asks its
    // children for their visibility when the section is a list item, so a bare
    // `<problem>` would never make the request this guards.
    it(
        "loads a section whose child's hide references another child's hidden",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<problems name="probs">
  <problem name="prob">
    <p name="a" hide="$b.hidden">Hidden whenever b is</p>
    <p name="b" hide>Hidden</p>
    <p name="c">Lead</p>
  </problem>
</problems>`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const prob =
                stateVariables[await resolvePathToNodeIdx("prob")].stateValues;

            // Both of the first two children are off screen, so the third leads.
            expect(
                stateVariables[await resolvePathToNodeIdx("a")].stateValues
                    .hidden,
            ).eq(true);
            expect(prob.firstVisibleChild.componentIdx).eq(
                await resolvePathToNodeIdx("c"),
            );
        },
    );

    it("<problems> and <exercises> are numbered among the divisions, not with figures and tables", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="intro"><title>Intro</title></section>
    <problems name="set"><problem name="first"><p>a</p></problem><problem name="second"><p>b</p></problem></problems>
    <exercises name="more"><title>More</title></exercises>
    <section name="outro"><title>Outro</title></section>
    <figure name="fig"><caption>c</caption></figure>
    <table name="tab"><title>t</title><tabular><row><cell>1</cell></row></tabular></table>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const numberOf = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .sectionNumber;

        // `<problems>` and `<exercises>` are numbered among the sections.
        expect(await numberOf("intro")).eq("1");
        expect(await numberOf("set")).eq("2");
        expect(await numberOf("more")).eq("3");
        expect(await numberOf("outro")).eq("4");

        // The problems inside the container count among themselves.
        expect(await numberOf("first")).eq("1");
        expect(await numberOf("second")).eq("2");

        // A separate sequence for the figures and tables, which no division
        // draws from.
        expect(
            stateVariables[await resolvePathToNodeIdx("fig")].stateValues
                .figureName,
        ).eq("Figure 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("tab")].stateValues
                .tableName,
        ).eq("Table 2");
    });

    it("sections are numbered among themselves, and titled blocks share one counter within their section", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <aside name="a1"><p>a</p></aside>
    <section name="s1"><p>b</p></section>
    <aside name="a2"><p>c</p></aside>
    <section name="s2">
        <definition name="d21"><p>d</p></definition>
        <subsection name="ss21"><p>e</p></subsection>
        <example name="e21"><p>f</p></example>
        <aside name="a21"><p>g</p></aside>
        <subsection name="ss22">
            <theorem name="t221"><p>h</p></theorem>
            <note name="n221"><p>i</p></note>
        </subsection>
    </section>
    <definition name="d1"><p>j</p></definition>
    <problem name="p1"><p>k</p></problem>
    <example name="e1"><p>l</p></example>
    <section name="s3"><p>m</p></section>
    <paragraphs name="pa1"><p>n</p></paragraphs>
    <objectives name="o1"><p>o</p></objectives>
    <exercise name="x1"><p>p</p></exercise>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;

        // Sections are numbered among themselves, whatever titled blocks are
        // between them.
        expect((await sv("s1")).title).eq("Section 1");
        expect((await sv("s2")).title).eq("Section 2");
        expect((await sv("s3")).title).eq("Section 3");
        expect((await sv("pa1")).sectionNumber).eq("4");

        // The titled blocks of a level share one counter, apart from the
        // sections'.
        expect((await sv("a1")).title).eq("Aside 1");
        expect((await sv("a2")).title).eq("Aside 2");
        expect((await sv("d1")).title).eq("Definition 3");
        expect((await sv("p1")).title).eq("Problem 4");
        expect((await sv("e1")).title).eq("Example 5");
        expect((await sv("o1")).sectionNumber).eq("6");
        expect((await sv("x1")).title).eq("Exercise 7");
        expect((await sv("x1")).ownNumber).eq(7);

        // Inside a section, its subsections are numbered among themselves,
        // with the section's number, and its blocks share their own counter.
        expect((await sv("ss21")).sectionNumber).eq("2.1");
        expect((await sv("ss22")).sectionNumber).eq("2.2");
        expect((await sv("ss22")).ownNumber).eq(2);
        expect((await sv("d21")).title).eq("Definition 1");
        expect((await sv("e21")).title).eq("Example 2");
        expect((await sv("a21")).title).eq("Aside 3");
        expect((await sv("t221")).title).eq("Theorem 1");
        expect((await sv("n221")).title).eq("Note 2");
    });

    it("a titled block inside a titled block is numbered within it (#2781 decision 4)", async () => {
        // A numbered block bounds what it holds, as a division does: the
        // blocks inside it count from 1 again, and the outer count goes on.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <aside name="a1">
        <aside name="a11"><p>a</p></aside>
        <aside name="a12"><p>b</p></aside>
        <definition name="d13"><p>c</p></definition>
    </aside>
    <aside name="a2"><p>d</p></aside>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;

        expect((await sv("a1")).title).eq("Aside 1");
        expect((await sv("a11")).title).eq("Aside 1");
        expect((await sv("a12")).title).eq("Aside 2");
        expect((await sv("d13")).title).eq("Definition 3");
        expect((await sv("a2")).title).eq("Aside 2");
    });

    it("a block with includeParentNumber counts among the blocks of its section", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="s1"><p>a</p></section>
    <section name="s2">
        <subsection name="ss21"><p>b</p></subsection>
        <example name="e21" includeParentNumber><p>c</p></example>
        <subsection name="ss22"><p>d</p></subsection>
        <example name="e22" includeParentNumber><p>e</p></example>
    </section>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;

        expect((await sv("e21")).title).eq("Example 2.1");
        expect((await sv("e22")).title).eq("Example 2.2");
        expect((await sv("ss22")).sectionNumber).eq("2.2");
    });

    it("a section after a composite making blocks, and blocks after one making sections, keep their own counts", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="s1"><p>a</p></section>
    <repeatForSequence length="2"><aside><p>b</p></aside></repeatForSequence>
    <section name="s2"><p>c</p></section>
    <repeatForSequence length="2"><section><p>d</p></section></repeatForSequence>
    <aside name="a3"><p>e</p></aside>
    <section name="s5"><p>f</p></section>
    <p name="ref">$s5.sectionNumber, $a3.sectionNumber</p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;

        expect((await sv("s2")).title).eq("Section 2");
        expect((await sv("a3")).title).eq("Aside 3");
        expect((await sv("s5")).title).eq("Section 5");
        expect((await sv("ref")).text).eq("5, 3");
    });

    it("the hosting page's initial counters start the counter of the type they name", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="s1"><p>a</p></section>
    <problem name="p1"><p>b</p></problem>
    <section name="s2"><p>c</p></section>
    <example name="e1"><p>d</p></example>
    `,
            initializeCounters: { problem: 5 },
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;

        expect((await sv("s1")).title).eq("Section 1");
        expect((await sv("p1")).title).eq("Problem 5");
        expect((await sv("s2")).title).eq("Section 2");
        expect((await sv("e1")).title).eq("Example 6");
    });

    it(
        "<problems> keeps `renameTo`, which the divisions it groups do not have",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <section name="intro"><title>Intro</title></section>
    <problems name="renamed" renameTo="Lección"><p>a</p></problems>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const renamed =
                stateVariables[await resolvePathToNodeIdx("renamed")]
                    .stateValues;

            expect(renamed.sectionName).eq("Lección");
            expect(renamed.title).eq("Lección 2");
        },
    );

    it("the divisions that <problems> groups still reject `renameTo`", async () => {
        const { core } = await createTestCore({
            doenetML: `
    <section renameTo="Lección"><title>A</title></section>
    <problem renameTo="Lección"><p>a</p></problem>
    `,
        });

        const errors = getDiagnosticsByType(core).errors.map((e) => e.message);
        expect(errors).toHaveLength(2);
        expect(errors[0]).contain(
            `Invalid attribute "renameTo" for a component of type \`<section>\``,
        );
        expect(errors[1]).contain(
            `Invalid attribute "renameTo" for a component of type \`<problem>\``,
        );
    });

    it("<problems> and <exercises> take `includeParentNumber`", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="first"><title>First</title></section>
    <section name="second"><title>Second</title>
      <problems name="drill" includeParentNumber renameTo="Drill"><problem><p>a</p></problem></problems>
      <exercises name="more" includeParentNumber><exercise><p>b</p></exercise></exercises>
      <subsection name="after" />
    </section>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const stateOf = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;

        expect((await stateOf("drill")).title).eq("Drill 2.1");
        expect((await stateOf("more")).title).eq("Exercises 2.2");
        expect((await stateOf("after")).sectionNumber).eq("2.3");
    });

    it("the wrappers an external copy and a future layout tag arrive in take no number", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <externalContent name="ext"><section name="inExt"><title>A</title></section></externalContent>
    <standinForFutureLayoutTag name="standin"><p>b</p></standinForFutureLayoutTag>
    <figure name="fig"><caption>c</caption></figure>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const stateOf = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;

        expect((await stateOf("ext")).sectionNumber).eq(null);
        expect((await stateOf("inExt")).sectionNumber).eq("1");
        expect((await stateOf("standin")).sectionNumber).eq(null);
        expect((await stateOf("standin")).title).eq(
            "StandinForFutureLayoutTag",
        );
        expect((await stateOf("fig")).figureName).eq("Figure 1");
    });

    // A container that shows no number of its own passes the numbering of the
    // divisions around it through: the divisions inside it are numbered among
    // the divisions beside it, and the count continues after it.
    describe("divisions are numbered through the containers that show no number", () => {
        async function numbersOf(
            doenetML: string,
            names: string[],
            initializeCounters?: Record<string, number>,
        ) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initializeCounters,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const numbers: string[] = [];
            for (const name of names) {
                numbers.push(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .sectionNumber,
                );
            }
            return numbers;
        }

        for (const wrapper of ["cascade", "div"]) {
            it(`a subsection inside a <${wrapper}> continues the subsections around it`, async () => {
                expect(
                    await numbersOf(
                        `
<section name="s"><title>S</title>
  <subsection name="a"><title>A</title></subsection>
  <${wrapper}><subsection name="b"><title>B</title></subsection></${wrapper}>
  <subsection name="c"><title>C</title></subsection>
</section>`,
                        ["s", "a", "b", "c"],
                    ),
                ).eqls(["1", "1.1", "1.2", "1.3"]);
            });
        }

        for (const wrapper of [
            "cascade",
            "div",
            "externalContent",
            "standinForFutureLayoutTag",
        ]) {
            it(`a top-level section inside a <${wrapper}> continues the sections around it`, async () => {
                expect(
                    await numbersOf(
                        `
<section name="s1"><title>S1</title></section>
<${wrapper}><section name="s2"><title>S2</title></section></${wrapper}>
<section name="s3"><title>S3</title></section>`,
                        ["s1", "s2", "s3"],
                    ),
                ).eqls(["1", "2", "3"]);
            });
        }

        it("nested containers continue one sequence", async () => {
            expect(
                await numbersOf(
                    `
<section name="a"/>
<div>
  <section name="b"/>
  <cascade>
    <div><section name="c"/><div><section name="d"/></div></div>
    <section name="e"/>
  </cascade>
  <section name="f"/>
</div>
<section name="g"/>`,
                    ["a", "b", "c", "d", "e", "f", "g"],
                ),
            ).eqls(["1", "2", "3", "4", "5", "6", "7"]);
        });

        it("several divisions in a container, and containers back to back, are one sequence", async () => {
            expect(
                await numbersOf(
                    `
<section name="a"/>
<div><section name="b"/><section name="c"/></div>
<cascade><section name="d"/><section name="e"/></cascade>
<div><section name="f"/></div>
<group><section name="g"/></group>
<section name="h"/>`,
                    ["a", "b", "c", "d", "e", "f", "g", "h"],
                ),
            ).eqls(["1", "2", "3", "4", "5", "6", "7", "8"]);
        });

        it("the counter a hosting page initializes continues through a container", async () => {
            expect(
                await numbersOf(
                    `
<section name="a"/>
<div><section name="b"/><cascade><section name="c"/></cascade></div>
<section name="d"/>`,
                    ["a", "b", "c", "d"],
                    { section: 3 },
                ),
            ).eqls(["3", "4", "5", "6"]);
        });

        it("the counter a hosting page initializes applies to top-level divisions inside a container", async () => {
            expect(
                await numbersOf(
                    `
<div><section name="a"/><section name="b"/></div>`,
                    ["a", "b"],
                    { section: 5 },
                ),
            ).eqls(["5", "6"]);
        });

        // The sections have one counter and the titled blocks share
        // another (PROPERTIES-2.2), so an entry for a section starts the
        // sections' and an entry for one type of block starts it for all
        // blocks.
        it("the counters a hosting page initializes are the sections' and the blocks'", async () => {
            expect(
                await numbersOf(
                    `
<example name="a"/>
<section name="b"/>
<div><problem name="c"/></div>`,
                    ["a", "b", "c"],
                    { section: 5 },
                ),
            ).eqls(["1", "5", "2"]);
            expect(
                await numbersOf(
                    `
<example name="a"/>
<section name="b"/>
<div><problem name="c"/></div>`,
                    ["a", "b", "c"],
                    { section: 5, example: 3 },
                ),
            ).eqls(["3", "5", "4"]);
        });

        it("the titled blocks share one sequence through a container, apart from the sections", async () => {
            expect(
                await numbersOf(
                    `
<section name="a"/>
<div><example name="b"/><problem name="c"/><aside name="d"/><section name="e"/></div>
<theorem name="f"/>
<section name="g"/>`,
                    ["a", "b", "c", "d", "e", "f", "g"],
                ),
            ).eqls(["1", "1", "2", "3", "2", "4", "3"]);
        });

        it("a division inside a container with includeParentNumber takes the enclosing section's number", async () => {
            expect(
                await numbersOf(
                    `
<section name="first"/>
<section name="second">
  <subsection name="a"/>
  <div>
    <subsection name="b"/>
    <cascade><subsection name="c"/></cascade>
  </div>
  <externalContent><subsection name="d"/></externalContent>
  <subsection name="e"/>
</section>`,
                    ["second", "a", "b", "c", "d", "e"],
                ),
            ).eqls(["2", "2.1", "2.2", "2.3", "2.4", "2.5"]);
        });

        it("a division inside a container without includeParentNumber keeps its place in the sequence", async () => {
            expect(
                await numbersOf(
                    `
<section name="first"/>
<section name="second">
  <subsection name="a"/>
  <div><subsection name="b" includeParentNumber="false"/></div>
</section>`,
                    ["a", "b"],
                ),
            ).eqls(["2.1", "2"]);
        });

        it("a <statement> is a container like <div>", async () => {
            expect(
                await numbersOf(
                    `
<problem name="p">
  <statement><subsection name="a"/></statement>
  <subsection name="b"/>
</problem>`,
                    ["p", "a", "b"],
                ),
            ).eqls(["1", "1.1", "1.2"]);
        });

        it("<introduction> and <conclusion> are containers like <div>", async () => {
            expect(
                await numbersOf(
                    `
<section name="s">
  <introduction><subsection name="a"/></introduction>
  <subsection name="b"/>
  <conclusion><subsection name="c"/></conclusion>
</section>`,
                    ["a", "b", "c"],
                ),
            ).eqls(["1.1", "1.2", "1.3"]);
        });

        // A proof shows no number either, but it is a division with a heading
        // of its own, which starts closed: the sections inside it are numbered
        // among themselves, and it takes no place in the sequence around it.
        it("a <proof> bounds the sequence and takes no place in it", async () => {
            expect(
                await numbersOf(
                    `
<section name="s">
  <subsection name="a"/>
  <div>
    <proof startOpen><subsection name="inProof" includeParentNumber="false"/></proof>
    <subsection name="b"/>
  </div>
</section>`,
                    ["a", "inProof", "b"],
                ),
            ).eqls(["1.1", "1", "1.2"]);
        });

        // A container that is not a division bounds the sequence too: it
        // numbers its own divisions from 1, and counts through a container
        // among them just as a section does.
        for (const boundary of [
            "li",
            "sideBySide",
            "paginator",
            "hint",
            "blockQuote",
        ]) {
            const [open, close] =
                boundary === "li"
                    ? ["<ol><li>", "</li></ol>"]
                    : [`<${boundary}>`, `</${boundary}>`];
            it(`a <${boundary}> numbers its divisions from 1, through a container among them`, async () => {
                expect(
                    await numbersOf(
                        `
<section name="s">
  <subsection name="a"/>
  ${open}
    <subsection name="x"/>
    <div><subsection name="y"/></div>
    <cascade><subsection name="z"/></cascade>
  ${close}
  <subsection name="b"/>
</section>`,
                        ["a", "x", "y", "z", "b"],
                    ),
                ).eqls(["1.1", "1.1", "1.2", "1.3", "1.2"]);
            });
        }

        // A solution creates its children only once it is revealed.
        it("a <solution> numbers its divisions from 1, through a container among them", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<section name="s">
  <subsection name="a"/>
  <solution name="sol">
    <subsection name="x"/>
    <div><subsection name="y"/></div>
  </solution>
  <subsection name="b"/>
</section>`,
            });
            await core.requestAction({
                actionName: "revealSolution",
                componentIdx: await resolvePathToNodeIdx("sol"),
                args: {},
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const numbers: string[] = [];
            for (const name of ["a", "x", "y", "b"]) {
                numbers.push(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .sectionNumber,
                );
            }
            expect(numbers).eqls(["1.1", "1.1", "1.2", "1.2"]);
        });

        // The divisions a `<select>` or `<shuffle>` puts in a container are
        // numbered in the order they are shown.
        it(
            "divisions selected or shuffled into a container are numbered in the order shown",
            { tags: ["internal"] },
            async () => {
                for (const composite of ["select", "shuffle"]) {
                    const children =
                        composite === "select"
                            ? `<select numToSelect="3">
    <option><section><title>X</title></section></option>
    <option><section><title>Y</title></section></option>
    <option><section><title>Z</title></section></option>
  </select>`
                            : `<shuffle>
    <section><title>X</title></section>
    <section><title>Y</title></section>
    <section><title>Z</title></section>
  </shuffle>`;
                    const orders = new Set<string>();
                    for (const requestedVariantIndex of [1, 2, 3]) {
                        const { core, resolvePathToNodeIdx } =
                            await createTestCore({
                                doenetML: `
<section name="a"/>
<div name="d">
  ${children}
</div>
<section name="b"/>`,
                                requestedVariantIndex,
                            });
                        const stateVariables =
                            await core.returnAllStateVariables(false, true);
                        const shown = stateVariables[
                            await resolvePathToNodeIdx("d")
                        ].activeChildren
                            .filter((child: any) => typeof child === "object")
                            .map(
                                (child: any) =>
                                    stateVariables[child.componentIdx]
                                        .stateValues,
                            )
                            .filter(
                                (sv: any) => sv.sectionNumber !== undefined,
                            );
                        orders.add(shown.map((sv: any) => sv.title).join(""));
                        expect(shown.map((sv: any) => sv.sectionNumber)).eqls([
                            "2",
                            "3",
                            "4",
                        ]);
                        expect(
                            stateVariables[await resolvePathToNodeIdx("b")]
                                .stateValues.sectionNumber,
                        ).eq("5");
                    }
                    // The variants put the divisions in different orders.
                    expect(orders.size).greaterThan(1);
                }
            },
        );

        // Regression guard: inside a `<problems>`, the problems are numbered
        // as items of its list, through a cascade, while the `<problems>`
        // itself keeps its place among the divisions beside it.
        it("a list inside a section keeps its items' numbers apart from the divisions around it", async () => {
            expect(
                await numbersOf(
                    `
<section name="s">
  <subsection name="s1"/>
  <problems name="ps">
    <problem name="p1"/>
    <cascade><problem name="p2"/></cascade>
    <problem name="p3"/>
  </problems>
  <subsection name="s2"/>
</section>`,
                    ["s1", "ps", "p1", "p2", "p3", "s2"],
                ),
            ).eqls(["1.1", "2", "1", "2", "3", "1.3"]);
        });

        it("figures and tables are numbered in their own sequence, around the containers too", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<section name="a"/>
<figure name="f1"><caption>a</caption></figure>
<div>
  <figure name="f2"><caption>b</caption></figure>
  <section name="b"/>
</div>
<cascade><table name="t3"><title>t</title><tabular><row><cell>1</cell></row></tabular></table></cascade>
<section name="c"/>
`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const stateOf = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;

            expect((await stateOf("a")).sectionNumber).eq("1");
            expect((await stateOf("b")).sectionNumber).eq("2");
            expect((await stateOf("c")).sectionNumber).eq("3");
            expect((await stateOf("f1")).figureName).eq("Figure 1");
            expect((await stateOf("f2")).figureName).eq("Figure 2");
            expect((await stateOf("t3")).tableName).eq("Table 3");
        });

        it(
            "the number agrees wherever it is read",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="first"/>
<section name="second">
  <subsection name="a"/>
  <div><subsection name="b"/></div>
</section>
<cascade><section name="third"/></cascade>
<p name="copied">$b.sectionNumber $third.sectionNumber</p>
<p><ref name="rb" to="$b" /> <ref name="rthird" to="$third" /></p>
`,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const stateOf = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;

                expect((await stateOf("b")).sectionNumber).eq("2.2");
                expect((await stateOf("b")).enumeration).eqls([2, 2]);
                expect((await stateOf("b")).title).eq("Section 2.2");
                expect((await stateOf("third")).sectionNumber).eq("3");
                expect((await stateOf("third")).enumeration).eqls([3]);
                expect((await stateOf("third")).title).eq("Section 3");
                expect((await stateOf("copied")).text).eq("2.2 3");
                expect((await stateOf("rb")).linkText).eq("Section 2.2");
                expect((await stateOf("rthird")).linkText).eq("Section 3");
            },
        );

        // The divisions a container holds, and the divisions beside it, can
        // change while the document runs; the divisions after them follow.
        it("numbers follow a count of divisions that changes at runtime", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<mathInput name="n" prefill="2" />
<booleanInput name="show" prefill="true" />
<section name="a"/>
<div>
  <repeatForSequence name="r" length="$n"><section name="p"/></repeatForSequence>
</div>
<section name="b"/>
<conditionalContent name="cc" condition="$show"><section name="shown"/></conditionalContent>
<cascade><section name="c"/></cascade>
<repeatForSequence name="s" length="$n"><section name="q"/></repeatForSequence>
<div><section name="d"/></div>
`,
            });

            async function numberOf(name: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.sectionNumber;
            }

            const nIdx = await resolvePathToNodeIdx("n");
            const showIdx = await resolvePathToNodeIdx("show");

            for (const [n, show] of [
                [2, true],
                [3, true],
                [3, false],
                [0, false],
                [1, true],
            ] as const) {
                await updateMathInputValue({
                    latex: String(n),
                    componentIdx: nIdx,
                    core,
                });
                await updateBooleanInputValue({
                    boolean: show,
                    componentIdx: showIdx,
                    core,
                });
                const shown = show ? 1 : 0;
                expect(await numberOf("a")).eq("1");
                expect(await numberOf("b")).eq(String(2 + n));
                if (show) {
                    expect(await numberOf("cc.shown")).eq(String(3 + n));
                }
                expect(await numberOf("c")).eq(String(3 + n + shown));
                expect(await numberOf("d")).eq(String(4 + 2 * n + shown));
                if (n > 0) {
                    expect(await numberOf(`r[${n}].p`)).eq(String(1 + n));
                    expect(await numberOf(`s[${n}].q`)).eq(
                        String(3 + 2 * n + shown),
                    );
                }
            }
        });
    });

    // A composite after a section whose parameter reads the section's number
    // used to fail with a circular dependency: the number was read from the
    // numbers of all the parent's children, which waited for the composite to
    // expand (#2578 item 1). A number depends only on what comes before it.
    it("a composite after a section reads the section's number", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="s0"><p>first</p></section>
    <section name="s"><p>hi</p></section>
    <sequence name="seq" to="$s.sectionNumber"/>
    <selectRandomNumbers name="srn" from="$s.sectionNumber" to="$s.sectionNumber" />
    <select name="sel"><option selectWeight="$s.sectionNumber"><p name="a">a</p></option><option selectWeight="0"><p>b</p></option></select>
    <section name="t"><p>after</p></section>
    <p name="pseq">$seq</p>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s")].stateValues
                .sectionNumber,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues
                .sectionNumber,
        ).eq("3");
        expect(
            stateVariables[await resolvePathToNodeIdx("pseq")].stateValues.text,
        ).eq("1, 2");
        expect(
            stateVariables[await resolvePathToNodeIdx("srn")].stateValues
                .selectedValues,
        ).eqls([2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("sel.a")].stateValues
                .text,
        ).eq("a");
    });

    it("a section after composites and pass-throughs is numbered by what comes before it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="s1"/>
    <div><section name="s2"/></div>
    <sequence name="seq" to="$s2.sectionNumber"/>
    <section name="s3"/>
    <repeatForSequence name="r" from="1" to="$s3.sectionNumber" valueName="v">
      <section name="sr"/>
    </repeatForSequence>
    <section name="s4"/>
    <p><section name="sp1"/><sequence to="$sp1.sectionNumber"/><section name="sp2"/></p>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        async function sectionNumber(name: string) {
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .sectionNumber;
        }
        expect(await sectionNumber("s1")).eq("1");
        expect(await sectionNumber("s2")).eq("2");
        expect(await sectionNumber("s3")).eq("3");
        expect(await sectionNumber("r[1].sr")).eq("4");
        expect(await sectionNumber("r[3].sr")).eq("6");
        expect(await sectionNumber("s4")).eq("7");
        // a `<p>` is a block, which numbers the divisions among its children
        // from 1
        expect(await sectionNumber("sp1")).eq("1");
        expect(await sectionNumber("sp2")).eq("2");
    });
    it("a section is renumbered when the sections before it change at runtime", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <booleanInput name="b"/>
    <mathInput name="n" prefill="1"/>
    $later
    <conditionalContent condition="$b"><section name="c1"/><section name="c2"/></conditionalContent>
    <div><repeatForSequence to="$n"><section/></repeatForSequence></div>
    <section name="s"/>
    <cascade><div><section name="t"/></div></cascade>
    <section name="later"/>
    `,
        });
        async function sectionNumbers() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const numbers: Record<string, string> = {};
            for (const name of ["s", "t", "later"]) {
                numbers[name] =
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.sectionNumber;
            }
            return numbers;
        }
        // the copy of `later` written first is section 1
        expect(await sectionNumbers()).eqls({ s: "3", t: "4", later: "5" });

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        expect(await sectionNumbers()).eqls({ s: "5", t: "6", later: "7" });

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        expect(await sectionNumbers()).eqls({ s: "7", t: "8", later: "9" });
    });

    // The same for the items numbered as a list, and for a section in a list
    // item: each failed with a circular dependency through its parent.
    it("a composite after a part, a problem among problems, or a section in a list item reads its number", async () => {
        for (const [doenetML, first, second] of [
            [
                `<problem><part name="a"/><sequence name="seq" to="$a.sectionNumber"/><part name="b"/></problem>`,
                "a",
                "b",
            ],
            [
                `<problems><problem name="a"/><sequence name="seq" to="$a.sectionNumber"/><problem name="b"/></problems>`,
                "a",
                "b",
            ],
            [
                `<ol><li><section name="a"/><sequence name="seq" to="$a.sectionNumber"/><section name="b"/></li></ol>`,
                "a",
                "b",
            ],
        ]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `${doenetML}<p name="p">$seq</p>`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx(first)].stateValues
                    .sectionNumber,
                doenetML,
            ).eq("1");
            expect(
                stateVariables[await resolvePathToNodeIdx(second)].stateValues
                    .sectionNumber,
                doenetML,
            ).eq("2");
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
                doenetML,
            ).eq("1");
        }
    });

    // A composite before a section may make sections, so the section's number
    // waits for it to expand. One that reads that number to expand is a
    // genuine cycle. Not waiting would number the section before the
    // sections the composite makes, and the count would run away. It stopped
    // the document; it is `doenet-e0005` at the reference, and the rest
    // renders (#2614 item 2, NAMES-1.7, DIAGNOSTICS-2.5). A cycle through what a composite
    // counts is found at load; one through a `condition`, which can only
    // flip a case, is left to the run time, and the load backstop blames the
    // reference when it throws (DIAGNOSTICS-2.5).
    it(
        "a composite before a section that reads the section's number and may make a section: an error at the reference",
        { tags: ["tier3"] },
        async () => {
            for (const [doenetML, reference] of [
                [
                    `<repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence>
<section name="s"><p name="p">hi</p></section>`,
                    "$s.sectionNumber",
                ],
                [
                    `<conditionalContent condition="$s.sectionNumber = 2"><section/></conditionalContent>
<section name="s"><p name="p">hi</p></section>`,
                    "$s.sectionNumber",
                ],
                // in a group, written in a div, before the div holding `s`
                [
                    `<div><group><select numToSelect="$s.sectionNumber"><option><section/></option><option><p/></option></select></group></div>
<div><section name="s"><p name="p">hi</p></section></div>`,
                    "$s.sectionNumber",
                ],
                // the number of a section in `s` includes the number of `s`
                [
                    `<conditionalContent condition="$sub.sectionNumber = 1.1"><section/></conditionalContent>
<section name="s" includeAutoNumber><section name="sub" includeParentNumber><p name="p">hi</p></section></section>`,
                    "$sub.sectionNumber",
                ],
                // the value of a `<repeat>` over a section is a section
                [
                    `<section/><repeat for="$a" valueName="v"><repeatForSequence to="$s.sectionNumber">$v</repeatForSequence></repeat><section name="a"/>
<section name="s"><p name="p">hi</p></section>`,
                    "$s.sectionNumber",
                ],
                // in a group: the group waits for what it holds to expand
                [
                    `<group><repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence></group>
<section name="s"><p name="p">hi</p></section>`,
                    "$s.sectionNumber",
                ],
                // in the template of a repeat
                [
                    `<repeat for="1 2"><repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence></repeat>
<section name="s"><p name="p">hi</p></section>`,
                    "$s.sectionNumber",
                ],
                // in a group after `s`, copied before it
                [
                    `$g<section name="s"><p name="p">hi</p></section>
<group name="g"><conditionalContent condition="$s.sectionNumber = 2"><section/></conditionalContent></group>`,
                    "$s.sectionNumber",
                ],
                // a title is made from the number
                [
                    `<conditionalContent condition="$s.title = 'Section 1'"><section/></conditionalContent>
<section name="s"><p name="p">hi</p></section>`,
                    "$s.title",
                ],
                // a collect waits for what it collects from to expand
                [
                    `<collect from="$r" componentType="section"/>
<section name="s"><p name="p">hi</p></section>
<repeatForSequence name="r" to="$s.sectionNumber"><section/></repeatForSequence>`,
                    "$s.sectionNumber",
                ],
                [
                    `<collect from="$g" componentType="section"/>
<section name="s"><p name="p">hi</p></section>
<group name="g"><repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence></group>`,
                    "$s.sectionNumber",
                ],
                // a path into a composite is read once it has expanded, even
                // one that makes no section
                [
                    `$cc.hidden<section name="s"><p name="p">hi</p></section>
<conditionalContent name="cc" condition="$s.sectionNumber = 1"><p/></conditionalContent>`,
                    "$s.sectionNumber",
                ],
                // (was `$r.numIterations`, which names nothing since LISTS-2.3: a
                // property after a repeat is its own)
                [
                    `$r.numItems<section name="s"><p name="p">hi</p></section>
<repeatForSequence name="r" to="$s.sectionNumber"><p/></repeatForSequence>`,
                    "$s.sectionNumber",
                ],
                // an item of a repeat is copied once the composites in it have
                // expanded, even one that makes no section
                [
                    `$r[1]<section name="s"><p name="p">hi</p></section>
<repeatForSequence name="r" to="2"><section/><conditionalContent condition="$s.sectionNumber = 1"><p/></conditionalContent></repeatForSequence>`,
                    "$s.sectionNumber",
                ],
                // a problem among problems is numbered the same way
                [
                    `<problems><repeatForSequence to="$b.sectionNumber"><problem/></repeatForSequence><problem name="b"><p name="p">hi</p></problem></problems>`,
                    "$b.sectionNumber",
                ],
                // a section's own number reads the same numbering (PROPERTIES-1.4)
                [
                    `<repeatForSequence to="$s.ownNumber"><section/></repeatForSequence>
<section name="s"><p name="p">hi</p></section>`,
                    "$s.ownNumber",
                ],
                [
                    `<conditionalContent condition="$s.ownNumber = 2"><section/></conditionalContent>
<section name="s"><p name="p">hi</p></section>`,
                    "$s.ownNumber",
                ],
                // only the load-time numbering check sees this one: without
                // `ownnumber` among its properties, the choice check gives
                // e0074 instead
                [
                    `<select numToSelect="$s.ownNumber"><option><section/></option><option><section/></option></select>
<section name="s"><p name="p">hi</p></section>`,
                    "$s.ownNumber",
                ],
            ] as const) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("p")].stateValues
                        .text,
                    doenetML,
                ).eq("hi");
                const { errors, warnings } = getDiagnosticsByType(core);
                expect(warnings, doenetML).eqls([]);
                expect(
                    errors.map((error: any) => error.code),
                    doenetML,
                ).eqls(["doenet-e0005"]);
                const lines = doenetML.split("\n");
                const { start, end } = errors[0].position;
                expect(start.line, doenetML).eq(end.line);
                expect(
                    lines[start.line - 1].slice(
                        start.column - 1,
                        end.column - 1,
                    ),
                    doenetML,
                ).eq(reference);
            }
        },
    );

    // A cycle through the `condition` of a case can only flip the case, so
    // the load check has no edge for it (DIAGNOSTICS-2.5): the run time
    // settles, or reports the loop at the composite, and the rest renders.
    // Before DIAGNOSTICS-2.5, each was `doenet-e0005` at the reference, found at load,
    // which was false where the run time settles.
    it("a case before a section whose condition reads the section's number: left to the run time", async () => {
        for (const [doenetML, sectionNumber, errorAt] of [
            // settles with the condition false: no section, `s` is 1
            [
                `<group><conditionalContent condition="$s.sectionNumber = 2"><section/></conditionalContent></group>
<section name="s"><p name="p">hi</p></section>`,
                "1",
                undefined,
            ],
            // never settles: the loop is reported at the composite
            [
                `<group><conditionalContent condition="$s.sectionNumber = 1"><section/></conditionalContent></group>
<section name="s"><p name="p">hi</p></section>`,
                "1",
                `<conditionalContent condition="$s.sectionNumber = 1"><section/></conditionalContent>`,
            ],
            // the same with the condition on a `<case>`
            [
                `<group><conditionalContent><case condition="$s.sectionNumber = 2"><section/></case></conditionalContent></group>
<section name="s"><p name="p">hi</p></section>`,
                "1",
                undefined,
            ],
            [
                `<group><conditionalContent><case condition="$s.sectionNumber = 1"><section/></case></conditionalContent></group>
<section name="s"><p name="p">hi</p></section>`,
                "1",
                `<conditionalContent><case condition="$s.sectionNumber = 1"><section/></case></conditionalContent>`,
            ],
            // an `<option>`'s `selectWeight` only weighs which option is
            // chosen: the one option is, and `s` is 2
            [
                `<group><select><option selectWeight="$s.sectionNumber"><section/></option></select></group>
<section name="s"><p name="p">hi</p></section>`,
                "2",
                undefined,
            ],
        ] as const) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
                doenetML,
            ).eq("hi");
            expect(
                stateVariables[await resolvePathToNodeIdx("s")].stateValues
                    .sectionNumber,
                doenetML,
            ).eq(sectionNumber);
            const { errors } = getDiagnosticsByType(core);
            const lines = doenetML.split("\n");
            expect(
                errors.map((error: any) => {
                    const { start, end } = error.position;
                    return [
                        error.code,
                        lines[start.line - 1].slice(
                            start.column - 1,
                            end.column - 1,
                        ),
                    ];
                }),
                doenetML,
            ).eqls(errorAt === undefined ? [] : [["doenet-e0005", errorAt]]);
        }
    });

    // `sectionNumber` is the number shown, a text ("2.3"); `ownNumber` is
    // the section's own place, a number (3), missing for a section with no
    // number (PROPERTIES-1.4, #2623 item 9).
    describe("ownNumber", () => {
        it(
            "a section's own place, as a number",
            { tags: principle("PROPERTIES-1.4", "PROPERTIES-2.2") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="a"/>
<section name="b">
  <section name="b1"/>
  <section name="b2"/>
  <section name="b3" includeParentNumber="false"/>
  <proof name="pr"/>
</section>
<example name="e"/>
<p name="p">$a.ownNumber, $b.ownNumber, $b1.ownNumber, $b2.ownNumber, $b3.ownNumber, $e.ownNumber</p>
<p name="shown">$b2.sectionNumber, $b3.sectionNumber</p>
<p name="unnumbered">$pr.ownNumber</p>
<number name="n" extend="$b2.ownNumber"/>
<boolean name="later">$b3.ownNumber > 2</boolean>
`,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                // the example is the first titled block, numbered apart from
                // the sections (PROPERTIES-2.2)
                expect((await sv("p")).text).eq("1, 2, 1, 2, 3, 1");
                expect((await sv("shown")).text).eq("2.2, 3");
                expect((await sv("unnumbered")).text).eq("＿");
                expect((await sv("pr")).ownNumber).eq(null);
                expect((await sv("b2")).ownNumber).eq(2);
                expect((await sv("n")).value).eq(2);
                expect((await sv("later")).value).eq(true);
                expect(getDiagnosticsByType(core).warnings).eqls([]);
                expect(getDiagnosticsByType(core).errors).eqls([]);
            },
        );

        it(
            "a sectioning component numbered as a list item",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="sec" asList>
  <problem name="p1"/>
  <problem name="p2"/>
</section>
<p name="p">$p2.ownNumber, $p2.sectionNumber</p>
`,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                        .isListItem,
                ).eq(true);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p")].stateValues
                        .text,
                ).eq("2, 2");
            },
        );

        it("two references that a repeat's count reads are each e0005", async () => {
            // Without `ownnumber` among the numbering check's properties,
            // the load backstop can't blame these and the document stops.
            const doenetML = `<repeat for="$s.ownNumber $s.ownNumber" valueName="v"><section/></repeat>
<section name="s"><p name="p">hi</p></section>`;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("hi");
            const { errors, warnings } = getDiagnosticsByType(core);
            expect(warnings).eqls([]);
            expect(errors.map((error: any) => error.code)).eqls([
                "doenet-e0005",
                "doenet-e0005",
            ]);
            expect(
                errors.map((error: any) =>
                    doenetML.slice(
                        error.position.start.offset,
                        error.position.end.offset,
                    ),
                ),
            ).eqls(["$s.ownNumber", "$s.ownNumber"]);
        });

        it("follows the count as it changes", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<booleanInput name="bi"/>
<conditionalContent condition="$bi"><section/></conditionalContent>
<section name="s"/>
<p name="p">$s.ownNumber</p>
`,
            });
            async function text() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx("p")]
                    .stateValues.text;
            }
            expect(await text()).eq("1");
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("bi"),
                core,
            });
            expect(await text()).eq("2");
        });
    });

    // A composite that the DoenetML shows can make no section is not waited
    // for, so one before a section can read its number to expand: a
    // `<conditionalContent>` whose cases hold none, a `<select>` whose
    // options hold none, a `<repeat>` whose template holds none, a reference
    // to a property, in the section's siblings, in a div before it, or in its
    // parent's siblings. It failed with a circular dependency (#2614 item
    // 2a).
    it("a composite that can make no section reads the number of a section after it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <booleanInput name="bi"/>
    <section name="first"/>
    <conditionalContent name="cc"><case condition="$s.sectionNumber = 3"><text>third</text></case><else><text>not third</text></else></conditionalContent>
    <div><select name="sel"><option><text>$s.sectionNumber</text></option></select></div>
    <repeatForSequence name="r" to="$s.sectionNumber" valueName="v"><text>$v</text></repeatForSequence>
    <conditionalContent condition="$bi"><section name="extra"/></conditionalContent>
    <div>
      <group><text name="t">$s.title</text></group>
      $s.sectionNumber
      <section name="s"/>
    </div>
    <problems>
      <conditionalContent name="cb" condition="$b.sectionNumber = 2"><text>second</text></conditionalContent>
      <problem name="a"/>
      <problem name="b"/>
    </problems>
    <p name="pc">$cc</p>
    <p name="po">$sel</p>
    <p name="pb">$cb</p>
    <p name="pr">$r</p>
    `,
        });
        async function check(sNumber: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sv = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;
            expect((await sv("first")).sectionNumber).eq("1");
            expect((await sv("s")).sectionNumber).eq(sNumber);
            expect((await sv("pc")).text).eq(
                sNumber === "3" ? "third" : "not third",
            );
            expect((await sv("po")).text).eq(sNumber);
            expect((await sv("pr")).text).eq(
                Array.from({ length: Number(sNumber) }, (_, i) => i + 1).join(
                    ", ",
                ),
            );
            expect((await sv("t")).value).eq(`Section ${sNumber}`);
            expect((await sv("b")).sectionNumber).eq("2");
            expect((await sv("pb")).text).eq("second");
        }
        await check("2");
        expect(getDiagnosticsByType(core).errors).eqls([]);

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("bi"),
            core,
        });
        await check("3");
    });

    // A composite given the type of a section makes exactly one, so it is
    // counted as one without waiting for it to expand, and it can read the
    // number of a section after it. It failed with a circular dependency
    // (#2614 item 2a).
    it("a section extending an item chosen by the number of a later section is counted as one", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup><repeatForSequence name="r" length="3" valueName="v"><section><title>Item $v</title></section></repeatForSequence></setup>
    <section name="c" extend="$r[$s.sectionNumber]"/>
    <section name="s"/>
    <section name="after"/>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        expect((await sv("c")).sectionNumber).eq("1");
        expect((await sv("s")).sectionNumber).eq("2");
        expect((await sv("after")).sectionNumber).eq("3");
        expect(getDiagnosticsByType(core).errors).eqls([]);
    });

    // A section's number waits for a composite before it to expand, not for
    // the values of what it makes. So a section, made by a composite before
    // `s`, that shows the number or title of `s` (a forward reference, as
    // "see Section 3") is no cycle; nor is one in a group copied before `s`,
    // or in a div extended before it. Finding the cycle at load through what
    // the composite holds reported each of these as `doenet-e0005`.
    it("a section made by a composite before a section can show that section's number", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeat for="1 2" valueName="v"><section><title>Part $v of $s.title</title></section></repeat>
    <group><section name="g"><p name="pg">see $s.sectionNumber</p></section></group>
    <conditionalContent condition="true"><section name="c"><p name="pc">see $s.title</p></section></conditionalContent>
    <select><option><section name="o"><title>Before $s.title</title></section></option></select>
    $h
    <div extend="$d"/>
    <section name="s"><title>Summary</title></section>
    <group name="h"><section><p name="ph">see $s.sectionNumber</p></section></group>
    <div name="d"><section><p name="pd">see $s.sectionNumber</p></section></div>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        expect((await sv("s")).sectionNumber).eq("8");
        expect((await sv("g")).sectionNumber).eq("3");
        expect((await sv("pg")).text).eq("see 8");
        expect((await sv("pc")).text).eq("see Summary");
        expect((await sv("o")).title).eq("Before Summary");
        expect((await sv("ph")).text).eq("see 8");
        expect((await sv("pd")).text).eq("see 8");
        expect(getDiagnosticsByType(core).errors).eqls([]);
    });

    // A reference to an item of a composite (`$r[1]`, `$r[2].q`, `$r.q`)
    // waits for the composite to expand, and for the composites written in
    // the item, before it is copied; not for the values of what the item
    // shows. So an item copied before a section can show that section's
    // number. Finding the cycle at load through the values in the item
    // reported each of these as `doenet-e0005`.
    it("a reference to an item of a composite before a section, whose items show the section's number, loads", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="first"/>
    $r[1]
    $r[2].q
    $r[1].q $r[2].q
    $sel
    <section name="s"/>
    <repeatForSequence name="r" to="2" valueName="v"><p name="q">item $v of $s.sectionNumber</p><group><conditionalContent><case condition="$s.sectionNumber = 3"><p>three</p></case></conditionalContent></group></repeatForSequence>
    <select name="sel"><option><section name="t"><p name="pt">see $s.title</p></section></option></select>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        expect((await sv("s")).sectionNumber).eq("3");
        expect((await sv("pt")).text).eq("see Section 3");
        // the items of `r` and their four copies
        const texts = Object.values(stateVariables)
            .filter((component: any) => component.componentType === "p")
            .map((component: any) => component.stateValues.text)
            .sort();
        expect(texts).eqls([
            ...Array(3).fill("item 1 of 3"),
            ...Array(3).fill("item 2 of 3"),
            "see Section 3",
            "see Section 3",
            "three",
            "three",
            "three",
        ]);
        expect(getDiagnosticsByType(core).errors).eqls([]);
    });

    // A name declared in the cases of a `<conditionalContent>` or the options
    // of a `<select>` is copied once the container has expanded, and what it
    // names is read as a path is: so a reference to it before a section,
    // where it only shows the section's number or title, is no cycle. It was
    // `doenet-e0005`, where it loaded before this check.
    it("a name in the branches of a composite after a section, which shows the section's number, read before it, loads", async () => {
        for (const doenetML of [
            `$cc.q<section name="s"/><conditionalContent name="cc"><case condition="true"><p name="q">$s.sectionNumber</p></case><else><p name="q">$s.sectionNumber</p></else></conditionalContent>`,
            `$sel.q<section name="s"/><select name="sel"><option><p name="q">$s.sectionNumber</p></option><option><p name="q">$s.sectionNumber</p></option></select>`,
            `$sel.q<section name="s"/><select name="sel"><option><p name="q">$s.sectionNumber</p></option></select>`,
            `<div>$sel.q</div><section name="s"/><select name="sel"><option><p name="q">$s.title</p></option></select>`,
        ]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sNumber =
                stateVariables[await resolvePathToNodeIdx("s")].stateValues
                    .sectionNumber;
            expect(sNumber, doenetML).eq("1");
            // the paragraph shown and its copy before the section
            const shown = doenetML.includes("$s.title") ? "Section 1" : sNumber;
            const texts = Object.values(stateVariables)
                .filter((component: any) => component.componentType === "p")
                .map((component: any) => component.stateValues.text);
            expect(texts, doenetML).eqls([shown, shown]);
            expect(getDiagnosticsByType(core).errors, doenetML).eqls([]);
        }
    });

    // The value of a `<repeat>` is an item of its `for`, so a repeat whose
    // template shows its value can make a section only when an item may be
    // one. Over numbers, it can make none, and so it can read the number of
    // a section after it.
    it("a repeat showing its value, over numbers, reads the number of a section after it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="first"/>
    <number name="n">3</number>
    <repeat name="r" for="1 $n" valueName="v"><conditionalContent condition="$s.sectionNumber = 2">$v</conditionalContent></repeat>
    <repeatForSequence name="r2" to="2" valueName="w"><conditionalContent condition="$s.sectionNumber = 2">$w</conditionalContent></repeatForSequence>
    <section name="s"/>
    <p name="p">$r; $r2</p>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        expect((await sv("s")).sectionNumber).eq("2");
        expect((await sv("p")).text).eq("1, 3; 1, 2");
        expect(getDiagnosticsByType(core).errors).eqls([]);
    });

    // A `<collect>` makes only what it collects, so one whose `componentType`
    // is a tag that is no section, nor a container the numbering passes
    // through, can make no section, and is not waited for. It can collect
    // from a composite after the section that reads the section's number,
    // which it waits for. It failed with a circular dependency.
    it(
        "a collect of a tag that is no section reads the number of a section after it",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <section name="first"/>
    <collect name="c" from="$r" componentType="p"/>
    <section name="s"/>
    <repeatForSequence name="r" to="$s.sectionNumber" valueName="v"><section><p>item $v</p></section></repeatForSequence>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sv = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;
            expect((await sv("s")).sectionNumber).eq("2");
            expect((await sv("c")).collectedComponents.length).eq(2);
            expect(getDiagnosticsByType(core).errors).eqls([]);
        },
    );

    // A reference to a property of a component that is no composite makes a
    // value, never a section, so a section's number doesn't wait for it, and
    // what the property is made from can read that number. A polygon's
    // `vertices` and `vertex2.x`, copied before the section whose number a
    // vertex reads, stopped the document with a circular dependency.
    it("a reference to a property before a section, of a component reading the section's number, loads", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="first"/>
    <p name="vs">$pg.vertices</p>
    $pg.vertices
    $pg.vertex2.x
    <section name="s"/>
    <graph><polygon name="pg" vertices="(1,2) ($s.sectionNumber,3)"/></graph>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s")].stateValues
                .sectionNumber,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("vs")].stateValues.text,
        ).eq("(1, 2), (2, 3)");
        expect(getDiagnosticsByType(core).errors).eqls([]);
    });

    // A section in a container that numbers its children from 1, such as a
    // `<blockQuote>`, isn't numbered among the sections before the container,
    // so a composite there can read its number, whatever it makes.
    it("a composite before a container that numbers its sections from one reads a number in it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeatForSequence to="$s.sectionNumber"><section name="x"/></repeatForSequence>
    <blockQuote><section name="s"/></blockQuote>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s")].stateValues
                .sectionNumber,
        ).eq("1");
        expect(getDiagnosticsByType(core).errors).eqls([]);
    });

    // A copy given a type stands in its parent's children as a placeholder
    // for the one component it will make. One that is neither a division nor
    // a container the numbering passes through can't change the count, so a
    // section's number doesn't wait for it, and it can read that number. It
    // failed with a circular dependency. A placeholder for a pass-through
    // such as a `<div>`, or for a composite that may make a section, still
    // waits, as does such a composite with no type (the tests above).
    it("a text before a section reads the section's number", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <booleanInput name="bi"/>
    <text name="t1" extend="$s.sectionNumber"/>
    <div>
      <number name="n1" extend="$s.sectionNumber"/>
      <conditionalContent condition="$bi"><section/></conditionalContent>
      <section name="s"/>
    </div>
    <problem><text name="t2" extend="$a.sectionNumber"/><part name="a"/></problem>
    `,
        });
        async function check(sNumber: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sv = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;
            expect((await sv("s")).sectionNumber).eq(sNumber);
            expect((await sv("t1")).value).eq(sNumber);
            expect((await sv("n1")).value).eq(Number(sNumber));
            expect((await sv("a")).sectionNumber).eq("1");
            expect((await sv("t2")).value).eq("1");
        }
        await check("1");

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("bi"),
            core,
        });
        await check("2");
    });

    // A section or `<div>` that extends one written later, or one in a
    // `<repeatForSequence>`, is made in place as a section or `<div>` (not a
    // placeholder), and a section after it is numbered after what it holds.
    // Each document failed on `main` with a circular dependency through the
    // sequence after `s`.
    it("a section after a copy of a later section, of a repeated section or of a div is numbered after it", async () => {
        for (const [doenetML, numbers, seq] of [
            [
                `<section extend="$later" name="c"/><section name="s"/><section name="later"/><sequence name="seq" to="$s.sectionNumber"/>`,
                { c: "1", s: "2", later: "3" },
                "1, 2",
            ],
            [
                `<repeatForSequence name="r" length="2"><section name="x"/></repeatForSequence><section extend="$r[2].x" name="c"/><section name="s"/><sequence name="seq" to="$s.sectionNumber"/>`,
                { "r[2].x": "2", c: "3", s: "4" },
                "1, 2, 3, 4",
            ],
            [
                `<div extend="$d" name="c"/><section name="s"/><div name="d"><section name="x"/></div><sequence name="seq" to="$s.sectionNumber"/>`,
                { "c.x": "1", s: "2", "d.x": "3" },
                "1, 2",
            ],
        ] as const) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `${doenetML}<p name="p">$seq</p>`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const [name, number] of Object.entries(numbers)) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .sectionNumber,
                    `${name} in ${doenetML}`,
                ).eq(number);
            }
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
                doenetML,
            ).eq(seq);
        }
    });

    // In a parent that numbers no children, such as a `<span>`, the sections
    // are counted from 1 among themselves, a `<div>` among them numbers the
    // sections it holds from 1 and doesn't advance the count, and a section
    // after the `<span>` is numbered among the span's siblings.
    it("a div in a parent that numbers no children starts over and is not counted", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="a"/>
    <span><section name="b"/><div><section name="c"/><section name="d"/></div><section name="e"/></span>
    <section name="f"/>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const numbers: Record<string, string> = {};
        for (const name of ["a", "b", "c", "d", "e", "f"]) {
            numbers[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.sectionNumber;
        }
        expect(numbers).eqls({
            a: "1",
            b: "1",
            c: "1",
            d: "2",
            e: "2",
            f: "2",
        });
    });

    // A `<conditionalContent>`'s `condition` attribute, a `<case
    // condition>` and a `<boolean>` reading a section's number after
    // sections in a group agree: at load, after a section is added before
    // it, and after a reload (#2623 item 2, DIAGNOSTICS-2.6, SAVING-2.1). #2618's review
    // read "one" while `s` was 3, from the text of the `<p>` the case holds,
    // which is made, and withheld, whatever the condition: it was never
    // shown.
    it(
        "a condition reading a section's number agrees with the number",
        { tags: [...principle("SAVING-2.1"), "internal"] },
        async () => {
            const doenetML = `
    <booleanInput name="bi"/>
    <conditionalContent condition="$bi"><section/></conditionalContent>
    <group><section/><section/></group>
    <section name="s"/>
    <conditionalContent name="cc1" condition="$s.sectionNumber = 3"><p name="p1">three</p></conditionalContent>
    <conditionalContent name="cc2"><case condition="$s.sectionNumber = 3"><p name="p2">three</p></case></conditionalContent>
    <conditionalContent name="cc3" condition="$s.sectionNumber = 1"><p name="p3">one</p></conditionalContent>
    <boolean name="b">$s.sectionNumber = 3</boolean>
    `;
            const shownParagraphs: number[][] = [];
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                    updateRenderersCallback: (batch: any) => {
                        for (const instruction of batch.updateInstructions ??
                            []) {
                            for (const state of instruction.rendererStatesToUpdate ??
                                []) {
                                if (state.componentIdx === 0) {
                                    shownParagraphs.push(
                                        (state.childrenInstructions ?? [])
                                            .filter(
                                                (child: any) =>
                                                    typeof child === "object" &&
                                                    child.componentType === "p",
                                            )
                                            .map(
                                                (child: any) =>
                                                    child.componentIdx,
                                            ),
                                    );
                                }
                            }
                        }
                    },
                });

            async function check(three: boolean) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const svOf = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)];
                expect((await svOf("s")).stateValues.sectionNumber).eq(
                    three ? "3" : "4",
                );
                expect((await svOf("b")).stateValues.value).eq(three);
                expect((await svOf("cc1")).stateValues.selectedIndex).eq(
                    three ? 0 : null,
                );
                expect((await svOf("cc2")).stateValues.selectedIndex).eq(
                    three ? 0 : null,
                );
                expect((await svOf("cc3")).stateValues.selectedIndex).eq(null);
                // what the document shows
                const shown = stateVariables[0].activeChildren
                    .map((child: any) => child.componentIdx)
                    .filter(
                        (idx: number) =>
                            stateVariables[idx]?.componentType === "p",
                    )
                    .map((idx: number) => stateVariables[idx].stateValues.text);
                expect(shown).eqls(three ? ["three", "three"] : []);
            }

            await check(true);
            // the `<p>`s first sent to the viewer
            expect(shownParagraphs[0]?.length).eq(2);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("bi"),
                core,
            });
            await check(false);

            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            await check(false);
        },
    );
});

describe("Section heading color accessibility diagnostics @group3", async () => {
    it("emits no diagnostics when default CSS-variable colors are used", async () => {
        const { core } = await createTestCore({
            doenetML: `<problem name="p" boxed>
  <title>Default colors</title>
  <p>Content.</p>
</problem>`,
        });
        const diagnostics = core.core!.diagnostics.filter(
            (d: any) => d.type === "accessibility" && d.level === 1,
        );
        expect(diagnostics).to.have.length(0);
    });

    it("emits diagnostics for insufficient light-mode heading colors", async () => {
        // black on black = 1:1, fails 4.5:1
        const { core } = await createTestCore({
            doenetML: `<problem name="p" boxed
  notStartedColor="black"
  inProgressColor="black"
  completedColor="black">
  <title>Bad colors</title>
  <p>Content.</p>
</problem>`,
        });
        const diagnostics = core.core!.diagnostics.filter(
            (d: any) =>
                d.type === "accessibility" &&
                d.level === 1 &&
                d.message?.includes(
                    "insufficient contrast for the section heading text",
                ),
        );
        expect(diagnostics.length).toBeGreaterThanOrEqual(3);
        expect(
            diagnostics.some((d: any) => d.message.includes("completedColor")),
        ).toBe(true);
        expect(
            diagnostics.some((d: any) => d.message.includes("inProgressColor")),
        ).toBe(true);
        expect(
            diagnostics.some((d: any) => d.message.includes("notStartedColor")),
        ).toBe(true);
    });

    it("emits diagnostics for insufficient dark-mode heading colors", async () => {
        // white on white = 1:1, fails 4.5:1
        const { core } = await createTestCore({
            doenetML: `<problem name="p" boxed
  notStartedColorDarkMode="white"
  inProgressColorDarkMode="white"
  completedColorDarkMode="white">
  <title>Bad dark colors</title>
  <p>Content.</p>
</problem>`,
        });
        const diagnostics = core.core!.diagnostics.filter(
            (d: any) =>
                d.type === "accessibility" &&
                d.level === 1 &&
                d.message?.includes(
                    "insufficient contrast for the section heading text",
                ),
        );
        expect(diagnostics.length).toBeGreaterThanOrEqual(3);
        expect(
            diagnostics.some((d: any) =>
                d.message.includes("completedColorDarkMode"),
            ),
        ).toBe(true);
        expect(
            diagnostics.some((d: any) =>
                d.message.includes("inProgressColorDarkMode"),
            ),
        ).toBe(true);
        expect(
            diagnostics.some((d: any) =>
                d.message.includes("notStartedColorDarkMode"),
            ),
        ).toBe(true);
        expect(
            diagnostics.some((d: any) => d.message.includes("(dark mode)")),
        ).toBe(true);
    });

    it("emits no diagnostics for accessible custom colors", async () => {
        // #d0d0d0 on white canvas: black text contrast > 4.5:1
        const { core } = await createTestCore({
            doenetML: `<problem name="p" boxed
  notStartedColor="#d0d0d0"
  notStartedColorDarkMode="#2a2a2a">
  <title>Good colors</title>
  <p>Content.</p>
</problem>`,
        });
        const diagnostics = core.core!.diagnostics.filter(
            (d: any) =>
                d.type === "accessibility" &&
                d.level === 1 &&
                d.message?.includes(
                    "insufficient contrast for the section heading text",
                ),
        );
        expect(diagnostics).to.have.length(0);
    });

    it("does not emit diagnostics for non-boxed sections", async () => {
        // Heading colors are irrelevant for non-boxed/non-collapsible sections.
        const { core } = await createTestCore({
            doenetML: `<section name="sec" notStartedColor="black">
  <title>Non-boxed</title>
  <p>Content.</p>
</section>`,
        });
        const diagnostics = core.core!.diagnostics.filter(
            (d: any) =>
                d.type === "accessibility" &&
                d.level === 1 &&
                d.message?.includes(
                    "insufficient contrast for the section heading text",
                ),
        );
        expect(diagnostics).to.have.length(0);
    });

    it("emits diagnostics when a boxed child inherits inaccessible parent heading colors", async () => {
        const { core } = await createTestCore({
            doenetML: `<section name="parent" notStartedColor="black">
  <section name="child" boxed>
    <title>Inherited bad color</title>
    <p>Content.</p>
  </section>
</section>`,
        });
        const diagnostics = core.core!.diagnostics.filter(
            (d: any) =>
                d.type === "accessibility" &&
                d.level === 1 &&
                d.message?.includes(
                    "insufficient contrast for the section heading text",
                ),
        );
        expect(
            diagnostics.some((d: any) => d.message.includes("notStartedColor")),
        ).toBe(true);
    });

    it("does not duplicate diagnostics across nested boxed sections", async () => {
        const { core } = await createTestCore({
            doenetML: `<section name="parent" boxed notStartedColor="black">
  <title>Parent</title>
  <section name="child" boxed>
    <title>Child</title>
    <p>Content.</p>
  </section>
</section>`,
        });
        const diagnostics = core.core!.diagnostics.filter(
            (d: any) =>
                d.type === "accessibility" &&
                d.level === 1 &&
                d.message?.includes(
                    "insufficient contrast for the section heading text",
                ) &&
                d.message?.includes("notStartedColor"),
        );
        expect(diagnostics).toHaveLength(1);
    });

    it("does not duplicate diagnostics across boxed sections separated by a non-boxed intermediary", async () => {
        const { core } = await createTestCore({
            doenetML: `<section name="parent" boxed notStartedColor="black">
  <title>Parent</title>
  <section name="middle">
    <title>Middle</title>
    <problem name="child" boxed>
      <title>Child</title>
      <p>Content.</p>
    </problem>
  </section>
</section>`,
        });
        const diagnostics = core.core!.diagnostics.filter(
            (d: any) =>
                d.type === "accessibility" &&
                d.level === 1 &&
                d.message?.includes(
                    "insufficient contrast for the section heading text",
                ) &&
                d.message?.includes("notStartedColor"),
        );
        expect(diagnostics).toHaveLength(1);
    });

    it(
        "falls back to the accessible default dark-mode heading color for authored CSS variables",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<section name="sec" boxed notStartedColor="var(--mainGray)">
  <title>CSS variable color</title>
  <p>Content.</p>
</section>`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sectionState =
                stateVariables[await resolvePathToNodeIdx("sec")].stateValues;

            expect(sectionState.titleColor).eq("var(--mainGray)");
            expect(sectionState.titleColorDarkMode).eq("#3a3a3a");
        },
    );

    it("does not emit diagnostics for translucent heading colors that remain accessible after compositing", async () => {
        const { core } = await createTestCore({
            doenetML: `<section name="sec" boxed notStartedColor="rgba(0,0,0,0.5)">
  <title>Translucent heading</title>
  <p>Content.</p>
</section>`,
        });
        const diagnostics = core.core!.diagnostics.filter(
            (d: any) =>
                d.type === "accessibility" &&
                d.level === 1 &&
                d.message?.includes(
                    "insufficient contrast for the section heading text",
                ),
        );
        expect(diagnostics).to.have.length(0);

        const ratio = compositedContrastRatio({
            foreground: "#000000",
            canvas: "#ffffff",
            background: "rgba(0,0,0,0.5)",
        });
        expect(ratio).not.toBeNull();
        expect(ratio!).toBeGreaterThanOrEqual(TEXT_CONTRAST_THRESHOLD);
    });

    it(
        "derives an accessible dark-mode heading color from an authored light-mode color",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<section name="sec" boxed notStartedColor="#d9d9d9">
  <title>Derived dark color</title>
  <p>Content.</p>
</section>`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sectionState =
                stateVariables[await resolvePathToNodeIdx("sec")].stateValues;

            expect(sectionState.titleColor).eq("#d9d9d9");
            expect(sectionState.titleColorDarkMode).not.eq("#3a3a3a");

            const darkRatio = compositedContrastRatio({
                foreground: "#ffffff",
                canvas: sectionState.titleColorDarkMode,
            });
            expect(darkRatio).not.toBeNull();
            expect(darkRatio!).toBeGreaterThanOrEqual(TEXT_CONTRAST_THRESHOLD);

            const diagnostics = core.core!.diagnostics.filter(
                (d: any) =>
                    d.type === "accessibility" &&
                    d.level === 1 &&
                    d.message?.includes(
                        "insufficient contrast for the section heading text",
                    ),
            );
            expect(diagnostics).to.have.length(0);
        },
    );
});
