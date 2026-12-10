import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";
import {
    updateBooleanInputValue,
    updateMathInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/** The codes of the diagnostics a type change reports. */
const TYPE_CHANGE_CODES = [
    "doenet-e0062",
    "doenet-e0063",
    "doenet-e0064",
    "doenet-e0065",
    "doenet-e0066",
    "doenet-e0067",
    "doenet-e0071",
    "doenet-i0053",
    "doenet-i0054",
];

async function setup(doenetML: string) {
    const { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const diagnostics = getDiagnosticsByType(core);

    /** The text of each named component. */
    async function texts(names: string[]) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        const result: Record<string, string> = {};
        for (const name of names) {
            result[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.text;
        }
        return result;
    }

    /**
     * The diagnostics of a type change, as code, level and line, in the
     * order they are written: one decided when the document loads is
     * reported then, before those decided as components are made.
     */
    function typeChangeDiagnostics() {
        const inOrder = (list: any[]) =>
            [...list].sort(
                (a: any, b: any) =>
                    (a.position?.start.offset ?? 0) -
                    (b.position?.start.offset ?? 0),
            );
        return [
            ...inOrder(diagnostics.errors),
            ...inOrder(diagnostics.warnings),
            ...inOrder(diagnostics.infos),
        ]
            .filter((d: any) => TYPE_CHANGE_CODES.includes(d.code))
            .map((d: any) => ({
                code: d.code,
                type: d.type,
                line: d.position?.start.line,
                message: d.message,
            }));
    }

    return { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics };
}

describe("A copy of a <sort> reads the text written in it as its own type (#2414) @group4", () => {
    it("type on a copy of a sort", async () => {
        const { texts } = await setup(`
<p name="ps"><sort name="s">10 3 1</sort></p>
<p name="p1"><sort copy="$s" type="text"/></p>
<p name="p2"><sort type="text">10 3 1</sort></p>
<p name="p3"><sort copy="$s"/></p>
<p name="p4"><sort copy="$s" type="number"/></p>
`);
        expect(await texts(["ps", "p1", "p2", "p3", "p4"])).eqls({
            ps: "1, 3, 10",
            p1: "1, 10, 3",
            p2: "1, 10, 3",
            p3: "1, 3, 10",
            p4: "1, 3, 10",
        });
    });

    it("type on a copy of a sort made by an extend", async () => {
        const { texts } = await setup(`
<group name="A"><group name="g"><sort name="s">10 3 1</sort></group></group>
<group name="B"><group name="gB" extend="$A.g"/></group>
<p name="p1"><sort copy="$B.gB.s" type="text"/></p>
`);
        expect(await texts(["p1"])).eqls({ p1: "1, 10, 3" });
    });

    it(
        "references beside the text keep their place",
        { tags: principle("LISTS-2.5") },
        async () => {
            const { texts } = await setup(`
<number name="x">5</number>
<number name="y">20</number>
<p name="ps"><sort name="s">10 $x 3 1</sort></p>
<p name="p1"><sort copy="$s" type="text"/></p>
<p name="pt"><sort name="t" type="text">$x 10 3 $y</sort></p>
<p name="p2"><sort copy="$t" type="number"/></p>
`);
            // Numbers among text are items of two types, an error at load
            // (LISTS-2.5), as is a copy of it; they used to be sorted as text.
            expect(await texts(["ps", "p1", "pt", "p2"])).eqls({
                ps: "1, 3, 5, 10",
                // the texts, with the number `$x` first: a value with a
                // numerical value is ordered before those without (D46 part 1
                // item 8)
                p1: "5, 1, 10, 3",
                pt: "",
                p2: "",
            });
        },
    );

    it("a sort of text read as numbers by a copy", async () => {
        const { texts } = await setup(`
<p name="ps"><sort name="s" type="text">10 3 1</sort></p>
<p name="p1"><sort copy="$s" type="number"/></p>
`);
        expect(await texts(["ps", "p1"])).eqls({
            ps: "1, 10, 3",
            p1: "1, 3, 10",
        });
    });

    it("type on a copy of another tag that reads its text as its type", async () => {
        const { texts } = await setup(`
<p name="pi"><indexOf name="io" target="1">01 1</indexOf></p>
<p name="pi1"><indexOf copy="$io" type="text"/></p>
<p name="pt"><tally name="t">1 01 1</tally></p>
<p name="pt1"><tally copy="$t" type="text"/></p>
<p name="psi"><sortIndices name="si">10 3 1</sortIndices></p>
<p name="psi1"><sortIndices copy="$si" type="text"/></p>
`);
        expect(await texts(["pi", "pi1", "pt", "pt1", "psi", "psi1"])).eqls({
            pi: "1",
            pi1: "2",
            pt: "3",
            pt1: "1, 2",
            psi: "3, 2, 1",
            psi1: "3, 1, 2",
        });
    });
});

describe("A reference written as a different tag is allowed only between related types (D26) @group4", () => {
    const SOURCES = `
<setup>
  <text name="t5">5</text>
  <math name="m">x+1</math>
  <math name="tup">(5,6)</math>
  <number name="n3">3</number>
  <boolean name="bt">true</boolean>
  <vector name="v">(1,2)</vector>
  <point name="P">(3,4)</point>
  <group name="g1"><text>one</text></group>
  <group name="gm"><math>y</math></group>
  <group name="g2"><math>a</math><math>b</math></group>
  <select name="sel"><option><number>7</number></option></select>
  <repeat name="rep" for="1 2" valueName="i"><math>$i</math></repeat>
  <selectFromSequence name="sfs" from="4" to="4"/>
  <substitute name="sub" type="math" match="b" replacement="a">b+1</substitute>
  <line name="l1" through="(0,0) (1,0)"/>
  <line name="l2" through="(0,0) (0,1)"/>
  <intersection name="i">$l1 $l2</intersection>
  <group name="gc" hide><math>x</math></group>
  <collect name="c" componentType="math" from="$gc"/>
  <sort name="srt"><math>3</math></sort>
  <conditionalContent name="cc"><case condition="false"><math>1</math></case><else><math>2</math></else></conditionalContent>
  <mathList name="ml">1 2</mathList>
  <angle name="ang">pi/2</angle>
  <label name="lab">hello</label>
  <ion name="ion" symbol="Na" charge="1"/>
</setup>
<p name="sp">hello <math>x</math></p>
<section name="sec"><p>hi</p></section>
<mathInput name="mi" prefill="2"/>
`;

    it("between related types, from a group that holds one component, and from content made at run time that does", async () => {
        const allowed: Record<string, [string, string]> = {
            numberFromText: [`<number extend="$t5"/>`, "5"],
            textFromMath: [`<text extend="$m"/>`, "x + 1"],
            mathFromNumber: [`<math extend="$n3"/>`, "3"],
            textFromBoolean: [`<text extend="$bt"/>`, "true"],
            pointFromVector: [`<point extend="$v"/>`, "(1, 2)"],
            vectorFromPoint: [`<vector extend="$P"/>`, "(3, 4)"],
            coordsFromVector: [`<coords extend="$v"/>`, "(1, 2)"],
            mathFromPoint: [`<math extend="$P"/>`, "(3, 4)"],
            pointFromTuple: [`<point extend="$tup"/>`, "(5, 6)"],
            mathFromInput: [`<math extend="$mi"/>`, "2"],
            numberFromInput: [`<number extend="$mi"/>`, "2"],
            textFromGroup: [`<text extend="$g1"/>`, "one"],
            mathFromGroup: [`<math extend="$gm"/>`, "y"],
            numberFromSelect: [`<number extend="$sel"/>`, "7"],
            mathFromIteration: [`<math extend="$rep[1]"/>`, "1"],
            numberFromSelectFromSequence: [`<number extend="$sfs"/>`, "4"],
            mathFromSubstitute: [`<math extend="$sub"/>`, "a + 1"],
            mathFromSort: [`<math extend="$srt"/>`, "3"],
            textFromConditionalContent: [`<text extend="$cc"/>`, "2"],
            textCopyFromGroup: [`<text copy="$g1"/>`, "one"],
            numberCopyFromSelect: [`<number copy="$sel"/>`, "7"],
            mathCopyFromPoint: [`<math copy="$P"/>`, "(3, 4)"],
            textCopyFromConditionalContent: [`<text copy="$cc"/>`, "2"],
            pointCopyFromTuple: [`<point copy="$tup"/>`, "(5, 6)"],
            // what a component stands for elsewhere (its adapters)
            mathFromAngle: [`<math extend="$ang"/>`, "π/2"],
            textFromLabel: [`<text extend="$lab"/>`, "hello"],
            textFromIon: [`<text extend="$ion"/>`, "Sodium"],
        };
        const { texts, typeChangeDiagnostics } = await setup(
            SOURCES +
                Object.entries(allowed)
                    .map(([name, [tag]]) => `<p name="${name}">${tag}</p>`)
                    .join("\n"),
        );

        expect(await texts(Object.keys(allowed))).eqls(
            Object.fromEntries(
                Object.entries(allowed).map(([name, [, text]]) => [name, text]),
            ),
        );
        expect(typeChangeDiagnostics()).eqls([]);
    });

    it(
        "any other pair is an error, located on the reference, shown in its place",
        { tags: ["internal"] },
        async () => {
            const doenetML = `<p name="before">before</p>
<p name="sp">hello <math>x</math></p>
<section name="sec"><p>hi</p></section>
<math name="m">x+1</math>
<text name="t">5</text>
<point name="P">(3,4)</point>
<group name="g2"><math>a</math><math>b</math></group>
<mathList name="ml">1 2</mathList>
<group name="g0"> </group>
<p name="textFromP"><text extend="$sp"/></p>
<p name="textCopyFromP"><text copy="$sp"/></p>
<p name="mathFromSection"><math extend="$sec"/></p>
<p name="mathInputFromMath"><mathInput extend="$m"/></p>
<p name="choiceInputFromText"><choiceInput extend="$t"/></p>
<p name="mathFromGroupOfTwo"><math extend="$g2"/></p>
<p name="textFromGroupOfTwo"><text extend="$g2"/></p>
<p name="textFromPoint"><text extend="$P"/></p>
<p name="pointFromText"><point copy="$t"/></p>
<p name="mathFromList"><math extend="$ml"/></p>
<p name="mathFromEmptyGroup"><math extend="$g0"/></p>
<p name="after">after</p>
`;
            const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
                await setup(doenetML);

            const names = [
                "textFromP",
                "textCopyFromP",
                "mathFromSection",
                "mathInputFromMath",
                "choiceInputFromText",
                "mathFromGroupOfTwo",
                "textFromGroupOfTwo",
                "textFromPoint",
                "pointFromText",
                "mathFromList",
            ];
            const shown = await texts([
                "before",
                "after",
                ...names,
                "mathFromEmptyGroup",
            ]);
            expect(shown.before).eq("before");
            expect(shown.after).eq("after");
            for (const name of names) {
                expect(shown[name], name).eq("");
            }
            // A group holding nothing is no error: the math is missing (D37).
            expect(shown.mathFromEmptyGroup).eq("＿");

            // The error is shown in place of the reference.
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of names) {
                const children =
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .activeChildren;
                expect(
                    children.map(
                        (child: any) =>
                            stateVariables[child.componentIdx].componentType,
                    ),
                    name,
                ).eqls(["_error"]);
            }
            const fromEmptyGroup =
                stateVariables[
                    stateVariables[
                        await resolvePathToNodeIdx("mathFromEmptyGroup")
                    ].activeChildren[0].componentIdx
                ];
            expect(fromEmptyGroup.componentType).eq("math");
            expect(fromEmptyGroup.stateValues.text).eq("＿");

            const lines = doenetML.split("\n");
            const lineOf = (name: string) =>
                lines.findIndex((line) => line.includes(`name="${name}"`)) + 1;

            expect(typeChangeDiagnostics()).eqls([
                {
                    code: "doenet-e0063",
                    type: "error",
                    line: lineOf("textFromP"),
                    message:
                        "A `<text>` can't be made from `$sp`, a `<p>` holding other content. To use its text, write `$sp.text`.",
                },
                {
                    code: "doenet-e0063",
                    type: "error",
                    line: lineOf("textCopyFromP"),
                    message:
                        "A `<text>` can't be made from `$sp`, a `<p>` holding other content. To use its text, write `$sp.text`.",
                },
                {
                    // a `<section>` has no `text` to suggest
                    code: "doenet-e0065",
                    type: "error",
                    line: lineOf("mathFromSection"),
                    message:
                        "A `<math>` can't be made from `$sec`, which gives a `<section>`. To show it as it is, write `$sec`.",
                },
                {
                    code: "doenet-e0062",
                    type: "error",
                    line: lineOf("mathInputFromMath"),
                    message:
                        "A `<mathInput>` can't be made from `$m`, a `<math>`: an input isn't the same thing as its value. To edit `$m`, write `<mathInput>$m</mathInput>`. To start from its value, write `<mathInput prefill=\"$m\"/>`.",
                },
                {
                    code: "doenet-e0062",
                    type: "error",
                    line: lineOf("choiceInputFromText"),
                    message:
                        "A `<choiceInput>` can't be made from `$t`, a `<text>`: an input isn't the same thing as its value. To edit `$t`, write `<choiceInput bindValueTo=\"$t\"/>`.",
                },
                {
                    code: "doenet-e0064",
                    type: "error",
                    line: lineOf("mathFromGroupOfTwo"),
                    message:
                        "A `<math>` can be made from a `<group>` only when it holds one component, and `$g2` holds 2. To use one of them, give it a name and refer to it by that name. To read them all as one value, write `<math>$g2</math>`.",
                },
                {
                    code: "doenet-e0064",
                    type: "error",
                    line: lineOf("textFromGroupOfTwo"),
                    message:
                        "A `<text>` can be made from a `<group>` only when it holds one component, and `$g2` holds 2. To use one of them, give it a name and refer to it by that name. To read them all as one value, write `<text>$g2</text>`.",
                },
                {
                    code: "doenet-e0065",
                    type: "error",
                    line: lineOf("textFromPoint"),
                    message:
                        "A `<text>` can't be made from `$P`, which gives a `<point>`. To show it as it is, write `$P`.",
                },
                {
                    code: "doenet-e0065",
                    type: "error",
                    line: lineOf("pointFromText"),
                    message:
                        "A `<point>` can't be made from `$t`, which gives a `<text>`. To show it as it is, write `$t`.",
                },
                {
                    code: "doenet-e0064",
                    type: "error",
                    line: lineOf("mathFromList"),
                    message:
                        'A `<math>` can be made from a `<mathList>` only when it holds one component, and `$ml` holds 2. To use one of them, write `$ml[1]` or name it. To keep them all, write `<list extend="$ml"/>`.',
                },
            ]);
        },
    );

    it("an error in place of what is referenced is not reported again as a type change", async () => {
        const { texts, typeChangeDiagnostics } = await setup(`
<p name="p0"><count name="bad" displayDigits>1</count></p>
<group name="g"><count displayDigits>1</count></group>
<p name="p1"><count copy="$bad"/></p>
<p name="p2"><text extend="$bad"/></p>
<p name="p3"><text extend="$g"/></p>
<p name="p4"><collect copy="$bad"/></p>
`);
        // a blank in place of the error, which is reported once, at its
        // cause (#2449)
        expect(await texts(["p1", "p2", "p3", "p4"])).eqls({
            p1: "＿",
            p2: "＿",
            p3: "＿",
            p4: "＿",
        });
        expect(typeChangeDiagnostics()).eqls([]);
    });

    it("a collect copied from a conditionalContent is an error (#2415)", async () => {
        const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
            await setup(`
<booleanInput name="b"/>
<group name="G">
  <conditionalContent name="cc">
    <case condition="$b"><text>yes</text></case>
    <else><text>no</text></else>
  </conditionalContent>
</group>
<p name="p1"><collect copy="$G.cc"/></p>
<p name="p2"><text copy="$G.cc"/></p>
<p name="p3"><conditionalContent copy="$G.cc"/></p>
<p name="p4"><text extend="$G.cc"/></p>
`);
        expect(await texts(["p1", "p2", "p3", "p4"])).eqls({
            p1: "",
            p2: "no",
            p3: "no",
            p4: "no",
        });
        expect(typeChangeDiagnostics()).eqls([
            {
                // a tag that makes its content itself is made only from a
                // reference that always names the same written tag (D78.1)
                code: "doenet-e0071",
                type: "error",
                line: 9,
                message:
                    'A `<collect>` makes its content itself, so it can be made only from a reference that always names the same `<collect>`, and `$G.cc` names what the case shown holds, which would change with what is shown. To keep what is shown as a list, write `<list extend="$G.cc"/>`.',
            },
        ]);
        // No longer the warning that blamed a missing source.
        expect(
            getDiagnosticsByType(core).warnings.filter(
                (d: any) => d.code === "doenet-w0072",
            ),
        ).eqls([]);

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        // The copy `p2` is a snapshot of the text; the copy `p3` is a new
        // conditionalContent, with its own cases.
        expect(await texts(["p1", "p2", "p3", "p4"])).eqls({
            p1: "",
            p2: "no",
            p3: "yes",
            p4: "yes",
        });
    });

    it("a group whose content is written, through groups and references, is decided", async () => {
        // A `<setup>` shows nothing, so `g` holds two maths.
        const { texts, typeChangeDiagnostics } = await setup(`
<math name="m">x</math>
<point name="P">(1,2)</point>
<group name="g"><setup><math name="h">5</math></setup><math>1</math><math>2</math></group>
<group name="g1"><text>one</text></group>
<group name="g5">$P</group>
<group name="g7"><group>$m</group><text>t</text></group>
<p name="p1"><math extend="$g"/></p>
<p name="p2"><text extend="$g5"/></p>
<p name="p3"><math extend="$g7"/></p>
<p name="p4"><point extend="$g1"/></p>
<p name="p5"><collect copy="$g1"/></p>
`);
        expect(await texts(["p1", "p2", "p3", "p4", "p5"])).eqls({
            p1: "",
            p2: "",
            p3: "",
            p4: "",
            p5: "",
        });
        expect(
            typeChangeDiagnostics().map(({ code, type, line }) => [
                code,
                type,
                line,
            ]),
        ).eqls([
            ["doenet-e0064", "error", 8],
            ["doenet-e0065", "error", 9],
            ["doenet-e0064", "error", 10],
            ["doenet-e0065", "error", 11],
            ["doenet-e0071", "error", 12],
        ]);
    });

    it("a math's value that does not allow the type is an info, and the tag is missing (D37)", async () => {
        const { texts, typeChangeDiagnostics } = await setup(`
<math name="m">x+1</math><text name="t">x+1</text>
<mathInput name="mi" prefill="x"/>
<p name="p1"><number extend="$t"/></p>
<p name="p2"><point extend="$m"/></p>
<p name="p3"><point copy="$m"/></p>
<p name="p4"><point extend="$mi"/></p>
`);
        expect(await texts(["p1", "p2", "p3", "p4"])).eqls({
            p1: "＿",
            p2: "＿",
            p3: "＿",
            p4: "＿",
        });
        expect(typeChangeDiagnostics()).eqls([
            {
                code: "doenet-i0053",
                type: "info",
                line: 4,
                message:
                    "A `<number>` can't be made from `$t` while its value, “x+1”, isn't a number, so it is missing until it is.",
            },
            {
                code: "doenet-i0053",
                type: "info",
                line: 5,
                message:
                    "A `<point>` can't be made from `$m` while its value, x + 1, isn't a tuple of coordinates, so it is missing until it is.",
            },
            {
                code: "doenet-i0053",
                type: "info",
                line: 6,
                message:
                    "A `<point>` can't be made from `$m` while its value, x + 1, isn't a tuple of coordinates, so it is missing until it is.",
            },
            {
                code: "doenet-i0053",
                type: "info",
                line: 7,
                message:
                    "A `<point>` can't be made from `$mi` while its value, x, isn't a tuple of coordinates, so it is missing until it is.",
            },
        ]);
    });

    it("content that holds a list is not decided", async () => {
        // What a list stands for can change without the composite holding
        // it making new replacements, so it is left as it was: here it
        // shows its one entry. A `<repeatForSequence>` can hold any number
        // of components, so an iteration holding one is an error (D36).
        const { texts, typeChangeDiagnostics } = await setup(`
<group name="g"><mathList>7</mathList></group>
<repeat name="rep" for="1 2" valueName="v"><repeatForSequence length="$v"><math>1</math></repeatForSequence></repeat>
<p name="p1"><math extend="$g"/></p>
<p name="p2"><math extend="$rep[1]"/></p>
`);
        expect(await texts(["p1", "p2"])).eqls({ p1: "7", p2: "" });
        expect(
            typeChangeDiagnostics().map((d) => [d.code, d.type, d.line]),
        ).eqls([["doenet-e0064", "error", 5]]);
    });

    it("a point made from a math is shown while its value is a tuple", async () => {
        const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
            await setup(`
<mathInput name="mi" prefill="x"/>
<math name="m">$mi</math>
<p name="p1"><point extend="$m"/></p>
`);
        expect(await texts(["p1"])).eqls({ p1: "＿" });
        expect(typeChangeDiagnostics().map((d) => [d.code, d.type])).eqls([
            ["doenet-i0053", "info"],
        ]);

        await updateMathInputValue({
            latex: "(1,2)",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await texts(["p1"])).eqls({ p1: "(1, 2)" });

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await texts(["p1"])).eqls({ p1: "＿" });
    });

    it("a point made from a value reference follows its value both ways", async () => {
        // `$g` shows its case, which holds only the value reference
        // `$m.value` (`_ref`), which presents a math: its value is depended
        // on as a math's is.
        for (const [start, point] of [
            ["x", "＿"],
            ["(1,2)", "(1, 2)"],
        ]) {
            const { core, resolvePathToNodeIdx, texts } = await setup(`
<mathInput name="mi" prefill="${start}"/>
<math name="m">$mi</math>
<p><conditionalContent name="g"><case condition="true">$m.value</case></conditionalContent></p>
<p name="p1"><point extend="$g"/></p>
`);
            expect(await texts(["p1"])).eqls({ p1: point });
            const mi = await resolvePathToNodeIdx("mi");
            for (const [latex, p1] of [
                ["(3,4)", "(3, 4)"],
                ["y", "＿"],
                ["(5,6)", "(5, 6)"],
                ["1", "＿"],
            ]) {
                await updateMathInputValue({ latex, componentIdx: mi, core });
                expect(await texts(["p1"])).eqls({ p1 });
            }
        }
    });

    it(
        "a point made from a math is kept, not made again, while its value stays a tuple",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await setup(`
<mathInput name="mi" prefill="(1,2)"/>
<math name="m">$mi</math>
<graph><point extend="$m" name="P"/></graph>
`);
            /** The point the extend shows. */
            async function pointShown() {
                return (core as any).core._components[
                    await resolvePathToNodeIdx("P")
                ];
            }
            const before = await pointShown();
            expect(before.componentType).eq("point");
            expect((await before.stateValues.coords).toString()).eq("(1, 2)");

            await updateMathInputValue({
                latex: "(3,4)",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            const after = await pointShown();
            expect(after === before).eq(true);
            expect((await after.stateValues.coords).toString()).eq("(3, 4)");
        },
    );

    it("a copy of the content holding a point made from a math is missing while it is", async () => {
        // The copy of the content (`<p extend>`, `$h`, an extend of `h`) is
        // made from what the point is: missing while the value is not a
        // tuple (D37). An empty point made by the copy of the content itself
        // once took the index of the point when the value became a tuple
        // ("Found a duplicate componentIdx").
        const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
            await setup(`
<mathInput name="mi" prefill="x"/>
<math name="m">$mi</math>
<group name="h"><point extend="$m"/></group>
<p name="p1"><point extend="$h"/></p>
<p name="p2">$h</p>
<p name="pp"><point extend="$m"/></p>
<p name="p3" extend="$pp"/>
`);
        const names = ["p1", "p2", "p3"];
        const blank = { p1: "＿", p2: "＿", p3: "＿" };
        expect(await texts(names)).eqls(blank);

        const mi = await resolvePathToNodeIdx("mi");
        await updateMathInputValue({ latex: "(1,2)", componentIdx: mi, core });
        expect(await texts(names)).eqls({
            p1: "(1, 2)",
            p2: "(1, 2)",
            p3: "(1, 2)",
        });

        await updateMathInputValue({ latex: "y", componentIdx: mi, core });
        expect(await texts(names)).eqls(blank);

        await updateMathInputValue({ latex: "(3,4)", componentIdx: mi, core });
        expect(await texts(names)).eqls({
            p1: "(3, 4)",
            p2: "(3, 4)",
            p3: "(3, 4)",
        });

        await updateMathInputValue({ latex: "1", componentIdx: mi, core });
        expect(await texts(names)).eqls(blank);

        // `h` always holds one point, so only its value is checked.
        const { errors } = getDiagnosticsByType(core);
        expect(errors).eqls([]);
        expect(
            typeChangeDiagnostics().every(
                (d) => d.type === "info" && d.code === "doenet-i0053",
            ),
        ).eq(true);
    });

    it("a group holding a reference holds what it names, decided when the document loads (D36)", async () => {
        const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
            await setup(`
<mathInput name="n" prefill="1"/>
<mathList name="ml">7 8</mathList>
<group name="g1">$ml[$n]</group>
<select name="s"><option><group name="go"><text>a</text><text>b</text></group></option></select>
<group name="g2">$s.go</group>
<math name="m">x</math>
<group name="g3"><text>a</text><point extend="$m"/></group>
<p name="p1"><math extend="$g1"/></p>
<p name="p2"><text extend="$s.go"/></p>
<p name="p3"><point extend="$g2"/></p>
<p name="p4"><text extend="$g3"/></p>
`);
        // `g1` holds an entry of a list of maths. `go` holds two texts, and
        // `g3` a text and a point, whatever their values.
        expect(await texts(["p1", "p2", "p3", "p4"])).eqls({
            p1: "7",
            p2: "",
            p3: "",
            p4: "",
        });
        expect(
            typeChangeDiagnostics().map((d) => [d.code, d.type, d.line]),
        ).eqls([
            ["doenet-e0064", "error", 10],
            ["doenet-e0064", "error", 11],
            ["doenet-e0064", "error", 12],
            ["doenet-i0053", "info", 8],
        ]);
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        expect(await texts(["p1"])).eqls({ p1: "8" });
    });

    it("a group holding an extend written as a tag holds that tag, whatever the value it is made from (D36)", async () => {
        // `a2` always holds one point, whatever the value of the math in
        // `a1`, so a text or a boolean made from it is an error.
        const { texts, typeChangeDiagnostics } = await setup(`
<group name="a1"><math>(1,2)</math></group>
<group name="a2"><point extend="$a1"/></group>
<p name="p1"><text extend="$a2"/></p>
<p name="p2"><boolean extend="$a2"/></p>
`);
        expect(await texts(["p1", "p2"])).eqls({ p1: "", p2: "" });
        expect(
            typeChangeDiagnostics().map((d) => [d.code, d.type, d.line]),
        ).eqls([
            ["doenet-e0065", "error", 4],
            ["doenet-e0065", "error", 5],
        ]);
    });

    it(
        "a group holding a reference to a conditionalContent with no else is missing while no case is true (D37)",
        { tags: ["internal"] },
        async () => {
            // What `$cc` holds is the active case, which is nothing while no
            // case is true: no error, the math is missing then.
            const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
                await setup(`
<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><math>1</math></case></conditionalContent>
<group name="g">$cc</group>
<group name="g1">$g</group>
<p name="p1"><math extend="$g"/></p>
<p name="p2"><math extend="$g1"/></p>
`);
            async function missing() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const result = [];
                for (const name of ["p1", "p2"]) {
                    const shown =
                        stateVariables[
                            stateVariables[await resolvePathToNodeIdx(name)]
                                .activeChildren[0].componentIdx
                        ];
                    result.push([
                        shown.componentType,
                        shown.stateValues.valueMissing,
                    ]);
                }
                return result;
            }
            expect(await texts(["p1", "p2"])).eqls({ p1: "＿", p2: "＿" });
            expect(await missing()).eqls([
                ["math", true],
                ["math", true],
            ]);
            expect(
                typeChangeDiagnostics().filter((d) => d.type === "error"),
            ).eqls([]);

            const b = await resolvePathToNodeIdx("b");
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: b,
                core,
            });
            expect(await texts(["p1", "p2"])).eqls({ p1: "1", p2: "1" });
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: b,
                core,
            });
            expect(await texts(["p1", "p2"])).eqls({ p1: "＿", p2: "＿" });

            // Showing the case and hiding it again once made a shadowed
            // replacement with an index another component held, an error caught
            // into the document as `Found a duplicate componentIdx` (#2475).
            expect(getDiagnosticsByType(core).errors).eqls([]);
        },
    );

    it("an extend of a group holding an extend follows it when what it holds changes", async () => {
        // `g0` and `h0` each always hold one component of one type, so each
        // is allowed (D36) and made from what it holds now: the math from
        // the text `a`.
        const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
            await setup(`
<booleanInput name="b"/>
<group name="g0"><conditionalContent><case condition="$b"><text>1</text></case><else><text>a</text></else></conditionalContent></group>
<group name="g1"><math extend="$g0"/></group>
<p name="p1"><math extend="$g1"/></p>
<group name="h0"><conditionalContent><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point></else></conditionalContent></group>
<group name="h1"><point extend="$h0"/></group>
<p name="p2"><point extend="$h1"/></p>
`);
        expect(await texts(["p1", "p2"])).eqls({ p1: "a", p2: "(3, 4)" });

        const b = await resolvePathToNodeIdx("b");
        await updateBooleanInputValue({ boolean: true, componentIdx: b, core });
        expect(await texts(["p1", "p2"])).eqls({ p1: "1", p2: "(1, 2)" });

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: b,
            core,
        });
        expect(await texts(["p1", "p2"])).eqls({ p1: "a", p2: "(3, 4)" });

        await updateBooleanInputValue({ boolean: true, componentIdx: b, core });
        expect(await texts(["p1", "p2"])).eqls({ p1: "1", p2: "(1, 2)" });
        expect(typeChangeDiagnostics()).eqls([]);
    });

    it("an extend in the content it is of is a circular dependency, not a document that fails to load, as on main", async () => {
        const { core, texts } = await setup(`
<p name="p1"><group name="g"><text>a</text><math extend="$g"/></group></p>
<mathInput name="n" prefill="(1,2)"/>
<p name="p2"><group name="h"><conditionalContent><case condition="$n=(1,2)"><point extend="$h"/></case></conditionalContent></group></p>
<p name="p3"><group name="k"><math extend="$l"/></group><group name="l"><math extend="$k"/></group></p>
<p name="p4"><repeat name="r" for="1 2" valueName="v"><math extend="$r"/></repeat></p>
<p name="p5"><select name="s"><option><math extend="$s"/></option></select></p>
`);
        // `g` holds two components, `h` a conditionalContent with no
        // else, and `r` is a repeat, all decided when the document loads
        // (D36); `k` and `l`, each made from a copy of the other, are a
        // circular dependency.
        expect(await texts(["p1", "p2", "p3", "p4", "p5"])).eqls({
            p1: "a",
            p2: "",
            p3: "",
            p4: "",
            p5: "",
        });
        // One error at each extend: the type error of `g` and `r`, decided
        // when the document loads, and not circular too once made; the
        // extend in `h` and in `s`'s option, in what it is of; and the
        // extends in `k` and `l`, extending each other, found when the
        // document loads (`referenceCycles.ts`).
        expect(
            getDiagnosticsByType(core)
                .errors.map((d: any) => `${d.position?.start.line} ${d.code}`)
                .sort(),
        ).eqls([
            "2 doenet-e0064",
            "4 doenet-e0005",
            "5 doenet-e0005",
            "5 doenet-e0005",
            "6 doenet-e0064",
            "7 doenet-e0005",
        ]);
    });

    it("a setup reached by the index of a child is not decided", async () => {
        const { texts, typeChangeDiagnostics } = await setup(`
<group name="g"><setup><number name="n">3</number></setup><math>x</math></group>
<p name="p1"><math extend="$g[1]"/></p>
`);
        expect(await texts(["p1"])).eqls({ p1: "＿" });
        expect(typeChangeDiagnostics()).eqls([]);
    });

    it(
        "a list whose entries are written is decided again when how many it holds changes, missing while a value makes it more than one",
        { tags: principle("DIAGNOSTICS-2.2", "DIAGNOSTICS-1.1") },
        async () => {
            const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
                await setup(`
<mathInput name="n" prefill="1"/>
<mathList name="ml" maxNumber="$n">1 2</mathList>
<p name="p1"><math extend="$ml"/></p>
`);
            expect(await texts(["p1"])).eqls({ p1: "1" });
            expect(typeChangeDiagnostics()).eqls([]);

            const n = await resolvePathToNodeIdx("n");
            // How many it holds is decided by a value (`maxNumber="$n"`), so the
            // tag is missing, with an info, and no error appears (DIAGNOSTICS-1.1)
            await updateMathInputValue({ latex: "2", componentIdx: n, core });
            expect(await texts(["p1"])).eqls({ p1: "＿" });
            expect(typeChangeDiagnostics().map((d) => [d.code, d.type])).eqls([
                ["doenet-e0064", "info"],
            ]);

            await updateMathInputValue({ latex: "1", componentIdx: n, core });
            expect(await texts(["p1"])).eqls({ p1: "1" });
        },
    );

    it(
        "the value of the one entry of a list whose entries are written is checked as a math's, and followed",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
                await setup(`
<mathInput name="mi" prefill="x"/>
<mathInput name="n" prefill="1"/>
<mathList name="ml">$mi</mathList>
<mathList name="ml2" maxNumber="$n">$mi (7,8)</mathList>
<p name="p1"><point name="P" extend="$ml"/></p>
<p name="p3"><coords extend="$ml2"/></p>
`);
            const names = ["p1", "p3"];
            let reported = new Set<string>();
            /**
             * The type change diagnostics reported now that were not when this
             * was last called, errors first. One that ended is no longer
             * reported (B33).
             */
            function newDiagnostics() {
                const added = [];
                const now = new Set<string>();
                for (const type of ["error", "info"]) {
                    for (const d of typeChangeDiagnostics().filter(
                        (d) => d.type === type,
                    )) {
                        const key = JSON.stringify([d.line, d.message]);
                        now.add(key);
                        if (!reported.has(key)) {
                            added.push(d);
                        }
                    }
                }
                reported = now;
                return added.map((d) => [d.code, d.type, d.line]);
            }
            async function setMath(name: string, latex: string) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            /** The point the extend shows. */
            async function pointShown() {
                return (core as any).core._components[
                    await resolvePathToNodeIdx("P")
                ];
            }

            expect(await texts(names)).eqls({
                p1: "＿",
                p3: "＿",
            });
            expect(typeChangeDiagnostics()[0].message).eq(
                "A `<point>` can't be made from `$ml` while its value, x, isn't a tuple of coordinates, so it is missing until it is.",
            );
            expect(newDiagnostics()).eqls([
                ["doenet-i0053", "info", 6],
                ["doenet-i0053", "info", 7],
            ]);

            await setMath("mi", "(1,2)");
            expect(await texts(names)).eqls({
                p1: "(1, 2)",
                p3: "(1, 2)",
            });
            expect(newDiagnostics()).eqls([]);
            const before = await pointShown();
            expect(before.componentType).eq("point");

            // a value that still passes leaves the point as it was made
            await setMath("mi", "(3,4)");
            expect(await texts(names)).eqls({
                p1: "(3, 4)",
                p3: "(3, 4)",
            });
            expect((await pointShown()) === before).eq(true);
            expect(newDiagnostics()).eqls([]);

            await setMath("n", "2");
            expect(await texts(names)).eqls({ p1: "(3, 4)", p3: "＿" });
            expect(newDiagnostics()).eqls([["doenet-e0064", "info", 7]]);

            await setMath("n", "1");
            expect(await texts(names)).eqls({
                p1: "(3, 4)",
                p3: "(3, 4)",
            });

            await setMath("mi", "1");
            expect(await texts(names)).eqls({ p1: "＿", p3: "＿" });
            newDiagnostics();

            // decided once the count has caught up with the values, not from
            // the blank entry the list holds until then
            await setMath("n", "0");
            expect(await texts(names)).eqls({ p1: "＿", p3: "＿" });
            expect(newDiagnostics()).eqls([["doenet-e0064", "info", 7]]);
        },
    );

    it("a boolean is not made from an interval, or a list of them, which are maths", async () => {
        // D47 decision 4: a math is not true or false
        const { texts, typeChangeDiagnostics } = await setup(`
<mathInput name="mi" prefill="x"/>
<intervalList name="il"><interval>$mi</interval></intervalList>
<interval name="i">$mi</interval>
<p name="p1"><boolean extend="$il"/></p>
<p name="p2"><boolean extend="$i"/></p>
`);
        expect(await texts(["p1", "p2"])).eqls({ p1: "", p2: "" });
        expect(
            typeChangeDiagnostics().map((d) => [d.code, d.type, d.line]),
        ).eqls([
            ["doenet-e0065", "error", 5],
            ["doenet-e0065", "error", 6],
        ]);
    });

    it("a coords follows the rules of a point and a vector, not of a math", async () => {
        // A `<coords>` inherits from `<math>`, but is geometric.
        const { texts, typeChangeDiagnostics } = await setup(`
<math name="m">x+1</math>
<math name="tup">(1,2)</math>
<coords name="c">(3,4)</coords>
<point name="P">(5,6)</point>
<p name="p1"><coords extend="$m"/></p>
<p name="p2"><coords copy="$m"/></p>
<p name="p3"><coords extend="$tup"/></p>
<p name="p4"><number extend="$c"/></p>
<p name="p5"><math extend="$c"/></p>
<p name="p6"><point extend="$c"/></p>
<p name="p7"><coords extend="$P"/></p>
`);
        expect(await texts(["p1", "p2", "p3", "p4", "p5", "p6", "p7"])).eqls({
            p1: "＿",
            p2: "＿",
            p3: "(1, 2)",
            p4: "",
            p5: "(3, 4)",
            p6: "(3, 4)",
            p7: "(5, 6)",
        });
        expect(
            typeChangeDiagnostics().map((d) => [d.code, d.type, d.line]),
        ).eqls([
            ["doenet-e0065", "error", 9],
            ["doenet-i0053", "info", 6],
            ["doenet-i0053", "info", 7],
        ]);
    });

    it("a point is made from a math written with angle brackets", async () => {
        const { texts, typeChangeDiagnostics } = await setup(`
<math name="m">⟨1,2⟩</math>
<p name="p1"><point extend="$m"/></p>
<p name="p2"><vector copy="$m"/></p>
`);
        expect(await texts(["p1", "p2"])).eqls({ p1: "(1, 2)", p2: "(1, 2)" });
        expect(typeChangeDiagnostics()).eqls([]);
    });

    it("a boolean is not made from a math, whatever its value", async () => {
        // D47 decision 4: a number or a math is not true or false. A
        // comparison (`$half != 0`) decides a boolean from it.
        const { texts, typeChangeDiagnostics } = await setup(`
<math name="half">1/2</math>
<math name="two">1+1</math>
<math name="zero">1-1</math>
<math name="inf" simplify>1/0</math>
<math name="x">x</math>
<p name="p1"><boolean extend="$half"/></p>
<p name="p2"><boolean copy="$two"/></p>
<p name="p3"><boolean extend="$zero"/></p>
<p name="p4"><boolean extend="$inf"/></p>
<p name="p5"><boolean extend="$x"/></p>
`);
        expect(await texts(["p1", "p2", "p3", "p4", "p5"])).eqls({
            p1: "",
            p2: "",
            p3: "",
            p4: "",
            p5: "",
        });
        expect(
            typeChangeDiagnostics().map((d) => [d.code, d.type, d.line]),
        ).eqls([
            ["doenet-e0065", "error", 7],
            ["doenet-e0065", "error", 8],
            ["doenet-e0065", "error", 9],
            ["doenet-e0065", "error", 10],
            ["doenet-e0065", "error", 11],
        ]);
    });

    it("a container without a text is an unrelated pair, not one whose text is suggested", async () => {
        // `$g.text` of a graph, a section or a div shows nothing.
        const { texts, typeChangeDiagnostics } = await setup(`
<graph name="g"><point>(1,2)</point></graph>
<div name="d"><p>hi</p></div>
<p name="sp">hello</p>
<p name="p1"><text extend="$g"/></p>
<p name="p2"><text copy="$d"/></p>
<p name="p3"><text extend="$sp"/></p>
`);
        expect(await texts(["p1", "p2", "p3"])).eqls({
            p1: "",
            p2: "",
            p3: "",
        });
        expect(typeChangeDiagnostics().map((d) => d.message)).eqls([
            "A `<text>` can't be made from `$g`, which gives a `<graph>`. To show it as it is, write `$g`.",
            "A `<text>` can't be made from `$d`, which gives a `<div>`. To show it as it is, write `$d`.",
            "A `<text>` can't be made from `$sp`, a `<p>` holding other content. To use its text, write `$sp.text`.",
        ]);
    });

    it(
        "a value that changes while it does not convert replaces its info, without making the replacements again",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, texts, typeChangeDiagnostics } =
                await setup(`
<mathInput name="mi" prefill="x"/>
<math name="m">$mi</math>
<p name="p1"><point extend="$m"/></p>
`);
            const copyClass = (core as any).core.componentInfoObjects
                .allComponentClasses._copy;
            const made = vi.spyOn(copyClass, "createReplacementsFromSources");
            const mi = await resolvePathToNodeIdx("mi");
            await updateMathInputValue({ latex: "y", componentIdx: mi, core });
            await updateMathInputValue({ latex: "z", componentIdx: mi, core });
            expect(await texts(["p1"])).eqls({ p1: "＿" });
            expect(made).not.toHaveBeenCalled();
            // One info, naming the value as it is now (B33).
            expect(
                typeChangeDiagnostics().map((d) => d.message.split(",")[1]),
            ).eqls([" z"]);

            await updateMathInputValue({
                latex: "(1,2)",
                componentIdx: mi,
                core,
            });
            expect(await texts(["p1"])).eqls({ p1: "(1, 2)" });
            made.mockRestore();
        },
    );
});

describe("A related type is made from the value of what is referenced, not from the component (#2440, #2437) @group4", () => {
    it("a value type from an input, and the value types from one another", async () => {
        // Each was the tag's default before #2440, most with the source put
        // in as a child it can't hold (`doenet-w0107`). A boolean is not a
        // number or a math (D47 decision 3): an error, which suggests
        // `<number convertBoolean>`. A text is not a boolean either (D68).
        const { texts, typeChangeDiagnostics } = await setup(`
<mathInput name="mi" prefill="(1,2)"/>
<mathInput name="mi2" prefill="2"/>
<booleanInput name="bi" prefill="true"/>
<textInput name="ti" prefill="2"/>
<textInput name="tt" prefill="false"/>
<boolean name="b">true</boolean>
<boolean name="bf">false</boolean>
<text name="t">true</text>
<text name="t2">2</text>
<p name="pointFromMathInput"><point extend="$mi"/></p>
<p name="textFromMathInput"><text extend="$mi2"/></p>
<p name="mathFromBooleanInput"><math extend="$bi"/></p>
<p name="textFromBooleanInput"><text extend="$bi"/></p>
<p name="numberFromBooleanInput"><number extend="$bi"/></p>
<p name="mathFromTextInput"><math extend="$ti"/></p>
<p name="numberFromTextInput"><number extend="$ti"/></p>
<p name="booleanFromTextInput"><boolean extend="$tt"/></p>
<p name="mathFromBoolean"><math extend="$b"/></p>
<p name="numberFromBoolean"><number extend="$b"/></p>
<p name="numberFromFalse"><number copy="$bf"/></p>
<p name="booleanFromText"><boolean extend="$t"/></p>
`);
        expect(
            await texts([
                "pointFromMathInput",
                "textFromMathInput",
                "mathFromBooleanInput",
                "textFromBooleanInput",
                "numberFromBooleanInput",
                "mathFromTextInput",
                "numberFromTextInput",
                "booleanFromTextInput",
                "mathFromBoolean",
                "numberFromBoolean",
                "numberFromFalse",
                "booleanFromText",
            ]),
        ).eqls({
            pointFromMathInput: "(1, 2)",
            textFromMathInput: "2",
            mathFromBooleanInput: "",
            textFromBooleanInput: "true",
            numberFromBooleanInput: "",
            mathFromTextInput: "2",
            numberFromTextInput: "2",
            booleanFromTextInput: "",
            mathFromBoolean: "",
            numberFromBoolean: "",
            numberFromFalse: "",
            booleanFromText: "",
        });
        expect(
            typeChangeDiagnostics().map((d) => [d.code, d.type, d.line]),
        ).eqls([
            ["doenet-e0065", "error", 13],
            ["doenet-e0065", "error", 15],
            ["doenet-e0065", "error", 18],
            ["doenet-e0065", "error", 19],
            ["doenet-e0065", "error", 20],
            ["doenet-e0065", "error", 21],
            ["doenet-e0065", "error", 22],
        ]);
    });

    it("a value that doesn't convert is missing, with an info, from a text, an input or a property", async () => {
        const { texts, typeChangeDiagnostics } = await setup(`
<text name="t">two</text>
<textInput name="ti" prefill="yes"/>
<point name="P">(3,4)</point>
<choiceInput name="ci" preselectChoice="1"><choice><math>x</math></choice><choice><math>(1,2)</math></choice></choiceInput>
<p name="p1"><number extend="$t"/></p>
<p name="p2"><number extend="$ti"/></p>
<p name="p3"><point extend="$P.x"/></p>
<p name="p4"><point extend="$ci"/></p>
<p name="p5"><point extend="$P.coords"/></p>
`);
        expect(await texts(["p1", "p2", "p3", "p4", "p5"])).eqls({
            p1: "＿",
            p2: "＿",
            p3: "＿",
            p4: "＿",
            p5: "(3, 4)",
        });
        expect(typeChangeDiagnostics()).eqls([
            {
                code: "doenet-i0053",
                type: "info",
                line: 6,
                message:
                    "A `<number>` can't be made from `$t` while its value, “two”, isn't a number, so it is missing until it is.",
            },
            {
                code: "doenet-i0053",
                type: "info",
                line: 7,
                message:
                    "A `<number>` can't be made from `$ti` while its value, “yes”, isn't a number, so it is missing until it is.",
            },
            {
                code: "doenet-i0053",
                type: "info",
                line: 8,
                message:
                    "A `<point>` can't be made from `$P.x` while its value, 3, isn't a tuple of coordinates, so it is missing until it is.",
            },
            {
                code: "doenet-i0053",
                type: "info",
                line: 9,
                message:
                    "A `<point>` can't be made from `$ci` while its value, x, isn't a tuple of coordinates, so it is missing until it is.",
            },
        ]);
    });

    it("the selected value of a choiceInput that converts makes the tag", async () => {
        // `selectedValues` is an array: the tag is checked against its one
        // entry, not the array, which is never a tuple.
        const { texts, typeChangeDiagnostics } = await setup(`
<choiceInput name="ci" preselectChoice="2"><choice><math>x</math></choice><choice><math>(1,2)</math></choice></choiceInput>
<p name="p1"><point extend="$ci"/></p>
<p name="p2"><vector extend="$ci"/></p>
`);
        expect(await texts(["p1", "p2"])).eqls({
            p1: "(1, 2)",
            p2: "(1, 2)",
        });
        expect(typeChangeDiagnostics()).eqls([]);
    });

    it(
        "a group holding a math beside a repeat with an empty `for` holds the math",
        { tags: ["internal"] },
        async () => {
            // #2488: the repeat in error is missing (#2482), so the point is
            // made from the math, and the error has a code.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<group name="g"><math>(1,2)</math><repeat for=""><math>3</math></repeat></group>
<p name="p1"><point extend="$g"/></p>`,
            });
            const { errors, warnings } = getDiagnosticsByType(core);
            expect(warnings).eqls([]);
            expect(
                errors.map((e) => [e.code, e.message, e.position?.start.line]),
            ).eqls([
                [
                    "doenet-e0072",
                    'The `for` attribute is empty, and it needs a value. Write one, as `for="…"`, or remove the attribute.',
                    1,
                ],
            ]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .text,
            ).eq("(1, 2)");
        },
    );

    it("a group holding a text beside a repeat with an empty `for` is checked at load as the text", async () => {
        // The repeat in error is not one of what the group holds, so the
        // point can't be made from the text, which is said when the
        // document loads (#2488).
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<group name="g"><text>hi</text><repeat for=""/></group>
<p name="p1"><point extend="$g"/></p>`,
        });
        const { errors, warnings } = getDiagnosticsByType(core);
        expect(warnings).eqls([]);
        expect(errors.map((e) => [e.code, e.position?.start.line])).eqls([
            ["doenet-e0072", 1],
            ["doenet-e0065", 2],
        ]);
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("");
    });

    it("the one component a composite stands for is found through references in it", async () => {
        // Each was the tag's default (`(0, 0)`, or `(1, 0)` for a vector)
        // before #2437.
        const { texts, typeChangeDiagnostics } = await setup(`
<math name="m">(1,2)</math>
<conditionalContent name="cc"><case condition="true">$m</case></conditionalContent>
<conditionalContent name="nested"><case condition="true"><conditionalContent><case condition="true"><math>(3,4)</math></case></conditionalContent></case></conditionalContent>
<conditionalContent name="cc5"><case condition="true"><math>(5,6)</math></case></conditionalContent>
<group name="g">$cc5</group>
<group name="h"><point extend="$cc5"/></group>
<p name="p1"><point extend="$cc"/></p>
<p name="p3"><point extend="$nested"/></p>
<p name="p4"><point extend="$g"/></p>
<p name="p5"><vector extend="$h"/></p>
`);
        expect(await texts(["p1", "p3", "p4", "p5"])).eqls({
            p1: "(1, 2)",
            p3: "(3, 4)",
            p4: "(5, 6)",
            p5: "(5, 6)",
        });
        expect(typeChangeDiagnostics()).eqls([]);
    });
});
