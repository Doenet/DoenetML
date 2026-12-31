import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import { principle } from "../principles/principle";
import {
    updateBooleanInputValue,
    updateMathInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * DIAGNOSTICS-1.1: an error is decided when the document loads, from the
 * DoenetML alone, so no error appears while a reader works. Each document
 * below has content that is made only after an interaction (a case that is
 * not true yet, an iteration of a repeat whose length starts at 0), with an
 * error in it that follows from what the author wrote. The error is reported
 * when the document loads, and is the same, once, after the content is made.
 */
const before = `<booleanInput name="b"/><mathInput name="n" prefill="0"/><math name="mm">y</math>`;
const inCase = (content: string) =>
    `<conditionalContent name="cc"><case condition="$b">${content}</case></conditionalContent>`;
const inRepeat = (content: string) =>
    `<repeatForSequence name="r" length="$n" valueName="v">${content}</repeatForSequence>`;

const documents: [string, string, string[]][] = [
    // a name in a case with no else, as a tag it can't be
    [
        "a name in a case, as a tag of another type",
        `${inCase(`<math name="m">x</math>`)}<p extend="$m"/>`,
        ["doenet-e0065"],
    ],
    [
        "a name after the conditionalContent, as a tag of another type",
        `${inCase(`<math name="m">x</math>`)}<p extend="$cc.m"/>`,
        ["doenet-e0065"],
    ],
    [
        "a point in a case, as a text",
        `${inCase(`<point name="P">(1,2)</point>`)}<text extend="$P"/>`,
        ["doenet-e0065"],
    ],
    [
        "a math in a case, as an input",
        `${inCase(`<math name="m">x</math>`)}<mathInput extend="$m"/>`,
        ["doenet-e0062"],
    ],
    // a name in an iteration not made yet
    [
        "a name in an iteration, as a tag of another type",
        `${inRepeat(`<math name="m">$v</math>`)}<p extend="$r[1].m"/>`,
        ["doenet-e0065"],
    ],
    [
        "a paragraph in an iteration, as a math",
        `${inRepeat(`<p name="q">$v</p>`)}<math extend="$r[1].q"/>`,
        ["doenet-e0063"],
    ],
    // a tag in content made later
    [
        "a tag in a case, of a component outside it",
        inCase(`<p extend="$mm"/>`),
        ["doenet-e0065"],
    ],
    [
        "a tag in a repeat, of a component outside it",
        inRepeat(`<p extend="$mm"/>`),
        ["doenet-e0065"],
    ],
    [
        "a tag in a repeat, of its value",
        inRepeat(`<p extend="$v"/>`),
        ["doenet-e0065"],
    ],
    [
        "a tag in a case, of a group of two",
        inCase(
            `<group name="gg"><math>1</math><math>2</math></group><math extend="$gg"/>`,
        ),
        ["doenet-e0064"],
    ],
    [
        "a list tag in a repeat, of a group of two types",
        inRepeat(`<mathList extend="$gg"/>`) +
            `<group name="gg"><math>1</math><text>a</text></group>`,
        ["doenet-e0066"],
    ],
    [
        "a tag in a case, of the conditionalContent holding it",
        inCase(`<math extend="$cc"/>`),
        ["doenet-e0005"],
    ],
    // a bare reference to a name of different types in the branches
    [
        "a bare reference in a case, to a name of different types",
        `<conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent>${inCase(`$x`)}`,
        ["doenet-e0094"],
    ],
    // a tag that does not exist
    ["an unknown tag in a case", inCase(`<bogus/>`), ["doenet-e0002"]],
    ["an unknown tag in a repeat", inRepeat(`<bogus/>`), ["doenet-e0002"]],
    // an extend that would change what its source makes (REFERENCES-1.9)
    [
        "an extend in a case that changes a sequence's content",
        `<sequence name="s" from="1" to="3"/>${inCase(`<sequence extend="$s" to="5"/>`)}`,
        ["doenet-e0056"],
    ],
    [
        "an extend in a repeat that adds a repeat's template",
        `<repeat name="rr" for="1 2" valueName="w"><text>$w</text></repeat>${inRepeat(`<repeat extend="$rr"><text>z</text></repeat>`)}`,
        ["doenet-e0057"],
    ],
    [
        "an extend in a case of a case",
        `<conditionalContent><case name="c1" condition="true"><text>a</text></case></conditionalContent>${inCase(`<case extend="$c1"/>`)}`,
        ["doenet-e0061"],
    ],
    [
        "an extend in a repeat, written as a math, of an option",
        `<select><option name="o"><text>a</text></option></select>${inRepeat(`<math extend="$o"/>`)}`,
        ["doenet-e0061"],
    ],
    [
        "an extend in a case of a choiceInput that shuffles it",
        `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>${inCase(`<choiceInput extend="$ci" shuffleOrder/>`)}`,
        ["doenet-e0059"],
    ],
    [
        "an extend in a case of a choiceInput that adds a choice",
        `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>${inCase(`<choiceInput extend="$ci"><choice>c</choice></choiceInput>`)}`,
        ["doenet-e0058"],
    ],
    [
        "an extend in a case of a module that sets one of its attributes",
        `<module name="mod"><moduleAttributes><text name="title">t</text></moduleAttributes><p>$title</p></module>${inCase(`<module extend="$mod" title="u"/>`)}`,
        ["doenet-e0060"],
    ],
    [
        "an extend in a case of a sequence named in an iteration",
        `<repeat name="rs" for="1 2" valueName="w"><sequence name="s" from="1" to="$w"/></repeat>${inCase(`<sequence extend="$rs[1].s" to="5"/>`)}`,
        ["doenet-e0056"],
    ],
    [
        "an extend in a case of a choiceInput picked by a select, that shuffles it (#2781)",
        `<select name="sp" numToSelect="2"><option><choiceInput><choice>a</choice><choice>b</choice></choiceInput></option><option><choiceInput><choice>c</choice><choice>d</choice></choiceInput></option></select>${inCase(`<choiceInput extend="$sp[1]" shuffleOrder/>`)}`,
        ["doenet-e0059"],
    ],
    [
        "an extend in a case of a sequence picked by a select (#2781)",
        `<select name="sq" numToSelect="2"><option><sequence from="1" to="3"/></option><option><sequence from="4" to="6"/></option></select>${inCase(`<sequence extend="$sq[2]" to="5"/>`)}`,
        ["doenet-e0056"],
    ],
    // a group made from a collection keeps it a collection (REFERENCES-2.2)
    [
        "a group in a case, of a repeat, with a child",
        `<repeat name="rr" for="1 2" valueName="w"><text>$w</text></repeat>${inCase(`<group extend="$rr"><text>z</text></group>`)}`,
        ["doenet-e0065"],
    ],
    // a tag that makes its content itself, from another kind (COPIES-2.4)
    [
        "a repeat in a case, of a number",
        `<number name="nn">2</number>${inCase(`<repeat extend="$nn"/>`)}`,
        ["doenet-e0071"],
    ],
    // an award or a choice can only be copied (ANSWERS-2.2)
    [
        "an award extend in a case",
        `<setup><award name="aw"><when>$b</when></award></setup>${inCase(`<answer><award extend="$aw"/></answer>`)}`,
        ["doenet-e0078"],
    ],
    [
        "an award copyWithState in a repeat",
        `<setup><award name="aw"><when>$b</when></award></setup>${inRepeat(`<answer><award copyWithState="$aw"/></answer>`)}`,
        ["doenet-e0078"],
    ],
    [
        "a choice extend in a repeat",
        `<setup><choice name="c">a</choice></setup>${inRepeat(`<choiceInput><choice extend="$c"/><choice>b</choice></choiceInput>`)}`,
        ["doenet-e0078"],
    ],
    // a select whose literals keep it from selecting
    [
        "a select in a case with more to select than options",
        inCase(`<select numToSelect="3"><option>a</option></select>`),
        ["doenet-e0035"],
    ],
    [
        "a select in a repeat with more to select than options, without replacement",
        inRepeat(
            `<select numToSelect="2" withReplacement="false"><option>a</option></select>`,
        ),
        ["doenet-e0035"],
    ],
    [
        "a select in a case with a numToSelect that rounds to more than its options",
        inCase(`<select numToSelect="2.5"><option>a</option></select>`),
        ["doenet-e0035"],
    ],
    [
        "a select in a case with withReplacement written as False",
        inCase(
            `<select numToSelect="3" withReplacement="False"><option>a</option></select>`,
        ),
        ["doenet-e0035"],
    ],
    [
        "a select in a case with an option and an extend of it, which is no option",
        inCase(
            `<select numToSelect="2"><option name="o1">a</option><option extend="$o1"/></select>`,
        ),
        ["doenet-e0061", "doenet-e0035"],
    ],
    // what is decided at load is what the content gives when it is made
    [
        "a select in a case with no options, which selects nothing",
        inCase(`<select numToSelect="2"/><select></select>`),
        [],
    ],
    [
        "a select in a case with withReplacement written as an expression, which is true",
        inCase(
            `<select numToSelect="3" withReplacement="true"><option>a</option></select><select numToSelect="3" withReplacement="1>0"><option>a</option></select>`,
        ),
        [],
    ],
    [
        "a select in a case with an option written as an extend, which is no option",
        `<option name="o">q</option>${inCase(`<select numToSelect="3"><option extend="$o"/></select>`)}`,
        ["doenet-e0061"],
    ],
    // a scalar tag of a list whose entries are written
    [
        "a tag in a case, of a list of two written entries",
        `<mathList name="ml">1 2</mathList>${inCase(`<math extend="$ml"/>`)}`,
        ["doenet-e0064"],
    ],
    [
        "a tag in a repeat, of a list with no entries",
        `<numberList name="nl"/>${inRepeat(`<number extend="$nl"/>`)}`,
        ["doenet-e0064"],
    ],
    [
        "a tag in a case, of a list of entries separated by commas",
        `<mathList name="ml">x + 1, y</mathList>${inCase(`<math extend="$ml"/>`)}`,
        ["doenet-e0064"],
    ],
    [
        "a tag in a repeat, of a list of texts with spaces, separated by commas",
        `<textList name="tl">a b, c</textList>${inRepeat(`<text extend="$tl"/>`)}`,
        ["doenet-e0064"],
    ],
    [
        "a tag in a case, of a list of points separated by a comma",
        `<pointList name="pl">(1,2), (3,4)</pointList>${inCase(`<point extend="$pl"/>`)}`,
        ["doenet-e0064"],
    ],
    [
        "a tag in a repeat, of a list of booleans, one an expression",
        `<booleanList name="bl">true x=x</booleanList>${inRepeat(`<boolean extend="$bl"/>`)}`,
        ["doenet-e0064"],
    ],
    // a math is one value, so one entry (option D), whatever its value
    [
        "a tag in a case, of a list of two maths written as tags",
        `<mathList name="ml"><math>1</math><math>2</math></mathList>${inCase(`<math extend="$ml"/>`)}`,
        ["doenet-e0064"],
    ],
    [
        "a tag in a repeat, of a list of a math and a written entry, written as <list>",
        `<list name="l"><math>x</math> 2</list>${inRepeat(`<math extend="$l"/>`)}`,
        ["doenet-e0064"],
    ],
    [
        "a tag in a case, of a list of two numbers written as tags",
        `<numberList name="nl"><number>1</number><number>2</number></numberList>${inCase(`<number extend="$nl"/>`)}`,
        ["doenet-e0064"],
    ],
    [
        "a tag in a case, of a list whose maxNumber keeps two of its entries",
        `<numberList name="nl" maxNumber="2.5">1 2 3</numberList>${inCase(`<number extend="$nl"/>`)}`,
        ["doenet-e0064"],
    ],
    [
        "a tag in a case, of a list whose maxNumber keeps one of its entries",
        `<numberList name="nl" maxNumber="1.5">1 2</numberList>${inCase(`<number extend="$nl"/>`)}`,
        [],
    ],
    [
        "a tag in a case, of a list of one tuple, with commas in brackets",
        `<mathList name="ml">(1, 2)</mathList>${inCase(`<math extend="$ml"/>`)}`,
        [],
    ],
    [
        "a tag in a case, of a list with an entry in error",
        `<mathList name="ml">1 <bogus/></mathList>${inCase(`<math extend="$ml"/>`)}`,
        ["doenet-e0002"],
    ],
    [
        "a tag in a case, of a list with an error inside an entry",
        `<numberList name="nl"><number><bogus/></number><number>2</number></numberList>${inCase(`<number extend="$nl"/>`)}`,
        ["doenet-e0002"],
    ],
    // a module made from what is not one
    [
        "a module in a case, of a math",
        inCase(`<module extend="$mm"/>`),
        ["doenet-e0065"],
    ],
    [
        "a module in a repeat, of a group",
        `<group name="g"><text>a</text></group>${inRepeat(`<module extend="$g" name="mg"/>`)}`,
        ["doenet-e0065"],
    ],
    [
        "a module in a case, of a math holding an error",
        `<math name="me"><bogus/></math>${inCase(`<module extend="$me"/>`)}`,
        ["doenet-e0002"],
    ],
    [
        "a module in a case, of a module",
        `<module name="mod"><text>a</text></module>${inCase(`<module extend="$mod"/>`)}`,
        [],
    ],
];

describe(
    "Errors are decided when the document loads (DIAGNOSTICS-1.1) @group4",
    { tags: principle("DIAGNOSTICS-1.1") },
    () => {
        for (const [label, body, codes] of documents) {
            it(label, async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `${before}${body}`,
                });
                const errorCodes = () =>
                    getDiagnosticsByType(core).errors.map((e) => e.code);

                await core.returnAllStateVariables(false, true);
                expect(errorCodes(), "at load").eqls(codes);

                // what is made after an interaction gives no new error
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: await resolvePathToNodeIdx("b"),
                    core,
                });
                await updateMathInputValue({
                    latex: "2",
                    componentIdx: await resolvePathToNodeIdx("n"),
                    core,
                });
                await core.returnAllStateVariables(false, true);
                expect(errorCodes(), "after").eqls(codes);
            });
        }
    },
);

describe("A tag in what it is of @group4", () => {
    it("is made from what a group holds when it is in the group's setup", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<group name="g"><setup><math extend="$g" name="z"/></setup><math>1</math></group><p name="out">$z</p>`,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(getDiagnosticsByType(core).errors).eqls([]);
        expect(
            stateVariables[await resolvePathToNodeIdx("out")].stateValues.text,
        ).eq("1");
    });
});

/**
 * The same errors, in an option a `<select>` did not pick: its content is
 * never made, but the error is still reported, at load. Each document is
 * loaded with the content in the first option and in the second, so that
 * in one of the two it is not picked.
 */
const inOption = (content: string, first: boolean) => {
    const options = [
        `<option><text>other</text></option>`,
        `<option>${content}</option>`,
    ];
    return `<select>${(first ? options.reverse() : options).join("")}</select>`;
};

const inOptions: [string, string, string, string[]][] = [
    [
        "an extend that changes a sequence's content",
        `<sequence name="s" from="1" to="3"/>`,
        `<sequence extend="$s" to="5"/>`,
        ["doenet-e0056"],
    ],
    [
        "a select with more to select than options",
        "",
        `<select numToSelect="3"><option>a</option></select>`,
        ["doenet-e0035"],
    ],
    [
        "a tag of a list of two written entries",
        `<mathList name="ml">1, 2</mathList>`,
        `<math extend="$ml"/>`,
        ["doenet-e0064"],
    ],
    [
        "a module of a math",
        `<math name="m">x</math>`,
        `<module extend="$m"/>`,
        ["doenet-e0065"],
    ],
];

describe(
    "Errors are decided when the document loads, in an option not picked (DIAGNOSTICS-1.1) @group4",
    { tags: principle("DIAGNOSTICS-1.1") },
    () => {
        for (const [label, outside, content, codes] of inOptions) {
            it(label, async () => {
                for (const first of [true, false]) {
                    const { core } = await createTestCore({
                        doenetML: `${outside}${inOption(content, first)}`,
                    });
                    await core.returnAllStateVariables(false, true);
                    expect(
                        getDiagnosticsByType(core).errors.map((e) => e.code),
                        `first: ${first}`,
                    ).eqls(codes);
                }
            });
        }
    },
);

/**
 * What the DoenetML does not give exactly as a literal is not decided at
 * load, and is decided when the content is made, as it was: the same error
 * where the content is made at load. These are the inputs where a check at
 * load once disagreed with the run time (#2491).
 */
const leftToRunTime: [string, string, string[]][] = [
    [
        "a numToSelect written as an expression",
        `<select numToSelect="1+2"><option>a</option></select>`,
        ["doenet-e0035"],
    ],
    [
        "a withReplacement written empty, which is false",
        `<select numToSelect="3" withReplacement=""><option>a</option></select>`,
        ["doenet-e0035"],
    ],
    [
        "a list extending a list of two written entries",
        `<mathList name="ml">1 2</mathList><mathList name="ml2" extend="$ml"/><math extend="$ml2"/>`,
        ["doenet-e0064"],
    ],
    [
        "a list holding a list of two written entries",
        `<mathList name="ml">1 2</mathList><mathList name="ml2">$ml</mathList><math extend="$ml2"/>`,
        ["doenet-e0064"],
    ],
    [
        "a list copying a list that keeps one, with an entry added",
        `<mathList name="ml" maxNumber="1">1 2</mathList><mathList name="ml2" copy="$ml">3</mathList><math extend="$ml2"/>`,
        [],
    ],
    [
        "a list with a maxNumber written as an expression",
        `<mathList name="ml" maxNumber="1+1">1 2</mathList><math extend="$ml"/>`,
        ["doenet-e0064"],
    ],
    [
        "a module of a repeat, with an attribute of the repeat",
        `<repeat name="x" for="1 2" valueName="w"><text>$w</text></repeat><module extend="$x" for="3"/>`,
        ["doenet-e0065"],
    ],
    [
        "a module of a sequence, changing its content",
        `<sequence name="q" to="3"/><module extend="$q" to="5"/>`,
        ["doenet-e0056"],
    ],
];

describe("What is not a literal is decided when the content is made, as before @group4", () => {
    for (const [label, body, codes] of leftToRunTime) {
        it(label, async () => {
            const { core } = await createTestCore({ doenetML: body });
            await core.returnAllStateVariables(false, true);
            expect(getDiagnosticsByType(core).errors.map((e) => e.code)).eqls(
                codes,
            );
        });
    }
});

describe(
    "How many entries a value makes a list hold (DIAGNOSTICS-2.2, DIAGNOSTICS-1.1) @group4",
    { tags: principle("DIAGNOSTICS-2.2", "DIAGNOSTICS-1.1") },
    () => {
        async function setup(doenetML: string) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            async function text(name: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.text;
            }
            async function setN(latex: string) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx("n"),
                    core,
                });
            }
            function countDiagnostics() {
                return core.core!.diagnostics.filter(
                    (d: any) => d.code === "doenet-e0064",
                );
            }
            return { core, resolvePathToNodeIdx, text, setN, countDiagnostics };
        }

        it("makes a tag of it missing, with an info, never an error", async () => {
            const { core, text, setN, countDiagnostics } = await setup(`
<mathInput name="n" prefill="1"/>
<mathList name="ml" maxNumber="$n">1 2</mathList>
<p name="p1"><math extend="$ml"/></p>
`);
            expect(await text("p1")).eq("1");
            expect(countDiagnostics()).eqls([]);

            await setN("2");
            expect(await text("p1")).eq("＿");
            expect(
                countDiagnostics().map((d: any) => [d.type, d.args.count]),
            ).eqls([["info", 2]]);

            await setN("0");
            expect(await text("p1")).eq("＿");
            expect(
                countDiagnostics().map((d: any) => [d.type, d.args.count]),
            ).eqls([["info", 0]]);

            await setN("1");
            expect(await text("p1")).eq("1");
            expect(countDiagnostics()).eqls([]);
            expect(getDiagnosticsByType(core).errors).eqls([]);
        });

        it("is an info at load, in content made later, and through an extend of the list", async () => {
            const { core, resolvePathToNodeIdx, text, countDiagnostics } =
                await setup(`
<booleanInput name="b"/>
<mathInput name="n" prefill="2"/>
<mathList name="ml" maxNumber="$n">1 2</mathList>
<mathList name="ml2" extend="$ml"/>
<p name="p1"><math extend="$ml"/></p>
<p name="p2"><math extend="$ml2"/></p>
<conditionalContent><case condition="$b"><p name="p3"><math extend="$ml"/></p></case></conditionalContent>
`);
            expect(await text("p1")).eq("＿");
            expect(await text("p2")).eq("＿");
            expect(countDiagnostics().map((d: any) => d.type)).eqls([
                "info",
                "info",
            ]);
            expect(getDiagnosticsByType(core).errors).eqls([]);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });
            expect(await text("p3")).eq("＿");
            expect(countDiagnostics().map((d: any) => d.type)).eqls([
                "info",
                "info",
                "info",
            ]);
            expect(getDiagnosticsByType(core).errors).eqls([]);
        });
    },
);

describe(
    "A select whose literals keep it from selecting (DIAGNOSTICS-1.1) @group4",
    { tags: principle("DIAGNOSTICS-1.1") },
    () => {
        it("is reported at load, and takes the error from its mark when made, selecting nothing", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<booleanInput name="b"/>${inCase(`<select name="s" numToSelect="3"><option><text>a</text></option></select>`)}`,
            });
            const errors = () =>
                getDiagnosticsByType(core).errors.map((e) => [
                    e.code,
                    e.message,
                    e.position?.start.line,
                    e.position?.start.column,
                ]);
            await core.returnAllStateVariables(false, true);
            const atLoad = errors();
            expect(atLoad).eqls([
                [
                    "doenet-e0035",
                    "Cannot select 3 components from only 1.",
                    1,
                    76,
                ],
            ]);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("s")].stateValues
                    .selectedIndices,
            ).eqls([]);
            expect(errors()).eqls(atLoad);
        });

        it("is decided again for a copy that writes its own numToSelect", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<select name="s" numToSelect="3"><option><text>a</text></option></select><select name="c" copy="$s" numToSelect="1"/>`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(getDiagnosticsByType(core).errors.map((e) => e.code)).eqls([
                "doenet-e0035",
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("c")].stateValues
                    .selectedIndices,
            ).eqls([1]);
        });
    },
);

/**
 * CHOICES-2.8 (#2508 part 5, #2506): a warning about what the author wrote is
 * reported at load in every case, option and iteration template, picked or
 * not, at its line, as an error is. What a reference written there names
 * is decided when the document loads, as is an attribute a copy doesn't
 * have (`doenet-e0004`).
 */
describe("Warnings decided at load, in content made later (CHOICES-2.8) @group4", () => {
    // A reference that can never name anything is an error at load (DIAGNOSTICS-2.7),
    // the same in every case, option and iteration template, picked or not
    // (DIAGNOSTICS-1.1).
    const errorsIn: [string, string, string, string][] = [
        [
            "a literal index that names nothing",
            `<mathList name="l">1 2</mathList>`,
            `<p>$l[0]</p>`,
            "doenet-e0104",
        ],
        ["a name that names nothing", "", `<p>$nothing</p>`, "doenet-e0104"],
        [
            "a name that names more than one thing",
            `<math name="t">1</math><math name="t">2</math>`,
            `<p>$t</p>`,
            "doenet-e0105",
        ],
        [
            "a property the component's tag doesn't have",
            `<math name="m1">1</math>`,
            `<p>$m1.bogus</p>`,
            "doenet-e0106",
        ],
        [
            "a property the component's tag doesn't have, on a tag",
            `<math name="m1">1</math>`,
            `<math extend="$m1.VALUE"/>`,
            "doenet-e0106",
        ],
    ];
    for (const [label, outside, content, code] of errorsIn) {
        it(
            `${label} is an error (DIAGNOSTICS-2.1, DIAGNOSTICS-1.1)`,
            {
                tags: [
                    ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-1.1"),
                    "changed",
                ],
            },
            async () => {
                for (const [where, doenetML] of [
                    ["a case", `${before}${outside}${inCase(content)}`],
                    ["a repeat", `${before}${outside}${inRepeat(content)}`],
                    ["an option", `${outside}${inOption(content, true)}`],
                    ["an option", `${outside}${inOption(content, false)}`],
                ]) {
                    const { core } = await createTestCore({ doenetML });
                    await core.returnAllStateVariables(false, true);
                    const { errors, warnings } = getDiagnosticsByType(core);
                    expect(
                        errors.map((w) => w.code),
                        where,
                    ).eqls([code]);
                    expect(
                        besideTypedListTagDeprecations(warnings, doenetML),
                        where,
                    ).eqls([]);
                }
            },
        );
    }

    // What the load can't prove names nothing stays a warning: a false error
    // is worse than a missed one (DIAGNOSTICS-2.7). Never an error, in
    // every case, option and iteration template, picked or not (DIAGNOSTICS-1.1).
    const warningsIn: [string, string, string, string[], string[]][] = [
        [
            "a property after an index into a repeat",
            `<repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat>`,
            `<p>$rp[1].bogus</p>`,
            [],
            ["doenet-w0104"],
        ],
        [
            "a property of a group, which takes what its items have",
            `<group name="gp"><math>1</math></group>`,
            `<p>$gp.bogus</p>`,
            [],
            ["doenet-w0104"],
        ],
        [
            "a property after a property's value",
            `<math name="m1">1</math>`,
            `<p>$m1.value.bogus</p>`,
            [],
            ["doenet-w0104"],
        ],
        [
            "a property of a repeat's value",
            "",
            `<repeat for="1" valueName="u"><p>$u.bogus</p></repeat>`,
            [],
            ["doenet-w0104"],
        ],
        [
            "an index into a group of one holding a reference that names nothing",
            `<group name="g1">$nothing</group>`,
            `<p>$g1[1]</p>`,
            ["doenet-e0104"],
            ["doenet-w0104"],
        ],
        [
            "an index into such a group, after a name",
            `<section name="s1"><group name="g1">$nothing</group></section>`,
            `<p>$s1.g1[1]</p>`,
            ["doenet-e0104"],
            ["doenet-w0104"],
        ],
    ];
    for (const [
        label,
        outside,
        content,
        errorCodes,
        warningCodes,
    ] of warningsIn) {
        it(
            `${label} stays a warning (DIAGNOSTICS-2.1, DIAGNOSTICS-1.1)`,
            { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-1.1") },
            async () => {
                for (const [where, doenetML] of [
                    ["a case", `${before}${outside}${inCase(content)}`],
                    ["a repeat", `${before}${outside}${inRepeat(content)}`],
                    ["an option", `${outside}${inOption(content, true)}`],
                    ["an option", `${outside}${inOption(content, false)}`],
                ]) {
                    const { core } = await createTestCore({ doenetML });
                    await core.returnAllStateVariables(false, true);
                    const { errors, warnings } = getDiagnosticsByType(core);
                    expect(
                        errors.map((w) => w.code),
                        where,
                    ).eqls(errorCodes);
                    // a warning decided at run time is reported once the
                    // content is made (the known gap below), never an error
                    for (const w of warnings) {
                        expect(warningCodes, where).toContain(w.code);
                    }
                }
            },
        );
    }

    it(
        "an alias a tag declares is a property it has (DIAGNOSTICS-2.1)",
        { tags: principle("DIAGNOSTICS-2.1") },
        async () => {
            // `value` of a `<vector>` is an alias: not an error at load, as
            // a false error is worse than a missed one (DIAGNOSTICS-2.7)
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<vector name="vec" displacement="(5,6)"/><p name="p">$vec.value[2]</p>`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("6");
            expect(getDiagnosticsByType(core).errors).eqls([]);
        },
    );

    it(
        "an attribute an extend doesn't have is an error, decided at load",
        {
            tags: principle(
                "CHOICES-2.8",
                "DIAGNOSTICS-1.1",
                "DIAGNOSTICS-2.8",
            ),
        },
        async () => {
            const outside = `<math name="m1">1</math>`;
            const content = `<text extend="$m1" bar="1"/>`;
            for (const [where, doenetML] of [
                ["a case", `${before}${outside}${inCase(content)}`],
                ["a repeat", `${before}${outside}${inRepeat(content)}`],
                ["an option", `${outside}${inOption(content, true)}`],
                ["an option", `${outside}${inOption(content, false)}`],
            ]) {
                const { core } = await createTestCore({ doenetML });
                await core.returnAllStateVariables(false, true);
                expect(
                    getDiagnosticsByType(core).errors.map((e) => e.code),
                    where,
                ).eqls(["doenet-e0004"]);
                expect(getDiagnosticsByType(core).warnings, where).eqls([]);
            }
        },
    );

    it("a warning a component decides when it is made is not reported before (known gap)", async () => {
        // `w0027` is decided by the `<circle>` it is about, which is made
        // only when the case is shown; once shown it stays (#2506).
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `${before}${inCase(`<graph><circle through="(x,1) (2,3) (4,1)"/></graph>`)}`,
        });
        const warnings = () =>
            getDiagnosticsByType(core).warnings.map((w) => w.code);
        await core.returnAllStateVariables(false, true);
        expect(warnings()).eqls([]);
        for (const boolean of [true, false]) {
            await updateBooleanInputValue({
                boolean,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });
            await core.returnAllStateVariables(false, true);
            expect(warnings(), `shown: ${boolean}`).eqls(["doenet-w0027"]);
        }
    });
});

/**
 * A reference that is an error at load (DIAGNOSTICS-2.7), written in an attribute: the
 * error is at the reference, and the tag is made, with a blank in the
 * reference's place, as a tag with an attribute it doesn't have is made
 * (DIAGNOSTICS-2.8; DIAGNOSTICS-2.4, DIAGNOSTICS-2.5). An attribute can't show an error, and
 * the tag isn't in error, so it isn't the error in its place.
 */
describe("A reference that is an error, in an attribute @group4", () => {
    /** What each diagnostic marks in `doenetML`. */
    function marked(doenetML: string, diagnostics: any[]) {
        return diagnostics.map((d) =>
            doenetML.substring(d.position.start.offset, d.position.end.offset),
        );
    }

    const shapes: [string, string, string, string][] = [
        [
            "a name no component has",
            "",
            `<point name="P" styleNumber="$typo">(1,2)</point>`,
            "$typo",
        ],
        [
            "a name more than one component has",
            `<group><math name="a">1</math></group><group><math name="a">2</math></group>`,
            `<point name="P" styleNumber="$a">(1,2)</point>`,
            "$a",
        ],
        [
            "a property the component's tag doesn't have",
            `<math name="m1">1</math>`,
            `<point name="P" styleNumber="$m1.bogus">(1,2)</point>`,
            "$m1.bogus",
        ],
        [
            "a property the function doesn't have, in a function reference",
            `<function name="g">x</function>`,
            `<point name="P" x="1" y="$$g.bogus(2)" styleNumber="2"/>`,
            "$$g.bogus(2)",
        ],
        [
            "a function reference that names nothing",
            "",
            `<point name="P" x="1" y="$$h(2)" styleNumber="2"/>`,
            "$$h(2)",
        ],
        [
            "a name no component has, in a graph",
            "",
            `<graph><point name="P" styleNumber="$typo">(1,2)</point></graph>`,
            "$typo",
        ],
        [
            "a name no component has, beside text, in a coordinate",
            "",
            `<point name="P" x="1" y="$typo+2" styleNumber="2"/>`,
            "$typo",
        ],
    ];
    for (const [label, outside, content, reference] of shapes) {
        it(
            `${label}: the error is at the reference, and the tag is made (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5)`,
            {
                tags: [
                    ...principle("DIAGNOSTICS-2.4", "DIAGNOSTICS-2.5"),
                    "changed",
                ],
            },
            async () => {
                const doenetML = `${outside}${content}`;
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const { errors, warnings } = getDiagnosticsByType(core);
                expect(errors.length).eq(1);
                expect(marked(doenetML, errors)).eqls([reference]);
                expect(warnings).eqls([]);
                const P = stateVariables[await resolvePathToNodeIdx("P")];
                expect(P.componentType).eq("point");
                expect(P.stateValues.xs[0].tree).eq(1);
            },
        );
    }

    it(
        "is a blank in its place: a condition is false and a credit none, not read as if unwritten (DIAGNOSTICS-2.5)",
        { tags: [...principle("DIAGNOSTICS-2.5"), "changed"] },
        async () => {
            const doenetML = `<conditionalContent name="cc"><case condition="$typo"><p name="p1">case</p></case><else><p name="p2">else</p></else></conditionalContent>
<answer name="ans"><mathInput name="mi"/><award credit="$typo2"><when>$mi=1</when></award></answer>
<p name="hidden" hide="$typo3">shown</p>`;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            await core.returnAllStateVariables(false, true);
            const { errors, warnings } = getDiagnosticsByType(core);
            expect(errors.map((e) => e.code)).eqls(
                Array(3).fill("doenet-e0104"),
            );
            expect(marked(doenetML, errors)).eqls([
                "$typo",
                "$typo2",
                "$typo3",
            ]);
            expect(warnings).eqls([]);
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("ans"),
                actionName: "submitAnswer",
                args: {},
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .text,
            ).eq("else");
            expect(
                stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                    .creditAchieved,
            ).eq(0);
            expect(
                stateVariables[await resolvePathToNodeIdx("hidden")].stateValues
                    .hidden,
            ).eq(false);
        },
    );

    it(
        "a label's `for` in a graph, which the label ignores, leaves the label (DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.5", "DIAGNOSTICS-2.7"),
                "changed",
            ],
        },
        async () => {
            const doenetML = `<graph><label name="l" for="$typo">hi</label></graph>`;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const { errors } = getDiagnosticsByType(core);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            expect(marked(doenetML, errors)).eqls(["$typo"]);
            const l = stateVariables[await resolvePathToNodeIdx("l")];
            expect(l.componentType).eq("label");
            expect(l.stateValues.text).eq("hi");
        },
    );

    it(
        "in a case not shown and an iteration not made, is reported at load, and the tag is made when shown (DIAGNOSTICS-2.5, DIAGNOSTICS-1.1)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.5",
                    "DIAGNOSTICS-1.1",
                    "DIAGNOSTICS-2.7",
                ),
                "changed",
            ],
        },
        async () => {
            for (const content of [
                `<point name="P" styleNumber="$typo">(1,2)</point>`,
                `<point name="P" styleNumber="$mm.bogus">(1,2)</point>`,
            ]) {
                for (const [where, doenetML, show, name] of [
                    ["a case", `${before}${inCase(content)}`, "b", "cc.P"],
                    [
                        "a repeat",
                        `${before}${inRepeat(content)}`,
                        "n",
                        "r[1].P",
                    ],
                ]) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        { doenetML },
                    );
                    await core.returnAllStateVariables(false, true);
                    const codes = () =>
                        getDiagnosticsByType(core).errors.map((e) => e.code);
                    const expected = content.includes("bogus")
                        ? ["doenet-e0106"]
                        : ["doenet-e0104"];
                    expect(codes(), where).eqls(expected);
                    if (show === "b") {
                        await updateBooleanInputValue({
                            boolean: true,
                            componentIdx: await resolvePathToNodeIdx("b"),
                            core,
                        });
                    } else {
                        await updateMathInputValue({
                            latex: "1",
                            componentIdx: await resolvePathToNodeIdx("n"),
                            core,
                        });
                    }
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    expect(codes(), `${where}, shown`).eqls(expected);
                    const P = stateVariables[await resolvePathToNodeIdx(name)];
                    expect(P.componentType, `${where}, ${content}`).eq("point");
                    expect(
                        P.stateValues.xs.map((x: any) => x.tree),
                        where,
                    ).eqls([1, 2]);
                }
            }
        },
    );
});

describe("A reference that is an error, in a tag that can't show an error @group4", () => {
    // A `<math>`, a list, a `<line>`, an `<answer>` and its `<award>` can't
    // show an error among their children. The tag is made, with a blank in
    // the reference's place, as before DIAGNOSTICS-2.7, and the error, reported at the
    // reference, is shown once, after the outermost such tag, in the nearest
    // tag that shows it (a `<p>`, the document), or below a `<graph>` (DIAGNOSTICS-2.5).

    /** What each diagnostic marks in `doenetML`. */
    function marked(doenetML: string, diagnostics: any[]) {
        return diagnostics.map((d) =>
            doenetML.substring(d.position.start.offset, d.position.end.offset),
        );
    }

    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const documentIdx = Number(
            Object.keys(stateVariables).find(
                (idx) => stateVariables[idx].componentType === "document",
            ),
        );
        /** The types of the children of `name` (the document if none). */
        async function childTypes(name?: string) {
            const idx =
                name === undefined
                    ? documentIdx
                    : await resolvePathToNodeIdx(name);
            return stateVariables[idx].activeChildren
                .filter((child: any) => typeof child === "object")
                .map(
                    (child: any) =>
                        stateVariables[child.componentIdx].componentType,
                );
        }
        async function sv(name: string) {
            return stateVariables[await resolvePathToNodeIdx(name)];
        }
        return {
            core,
            resolvePathToNodeIdx,
            errors: getDiagnosticsByType(core).errors,
            warnings: getDiagnosticsByType(core).warnings,
            childTypes,
            sv,
        };
    }

    const tags = [
        ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.5"),
        "changed",
        "internal",
    ];

    it(
        "in a math in a paragraph: the math is made with a blank, the error after it (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            const doenetML = `<p name="p">a <math name="m">$typo + 1</math> b</p>`;
            const { errors, warnings, childTypes, sv } = await load(doenetML);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            expect(marked(doenetML, errors)).eqls(["$typo"]);
            expect(warnings).eqls([]);
            const m = await sv("m");
            expect(m.componentType).eq("math");
            expect(m.stateValues.value.tree).eqls(["+", "＿", 1]);
            expect(await childTypes("p")).eqls(["math", "_error"]);
            expect((await sv("p")).stateValues.text).eq("a ＿ + 1 b");
        },
    );

    it(
        "in a math list, a property its tag doesn't have: the list is made with a blank entry (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            const doenetML = `<math name="x">1</math><p name="p"><mathList name="l">1 $x.bogus 3</mathList></p>`;
            const { errors, childTypes, sv } = await load(doenetML);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0106"]);
            expect(marked(doenetML, errors)).eqls(["$x.bogus"]);
            const l = await sv("l");
            expect(l.componentType).eq("mathList");
            expect((await sv("p")).stateValues.text).eq("1, ＿, 3");
            expect(await childTypes("p")).eqls(["mathList", "_error"]);
        },
    );

    it(
        "in a line in a graph, and a point's coordinate: made with a blank, the errors below the board (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            const doenetML = `<graph name="g"><line name="l">$typo</line><point name="P">($typo2, 1)</point><point name="Q">(2,3)</point></graph>`;
            const { errors, childTypes, sv } = await load(doenetML);
            expect(errors.map((e) => e.code)).eqls([
                "doenet-e0104",
                "doenet-e0104",
            ]);
            expect(marked(doenetML, errors)).eqls(["$typo", "$typo2"]);
            expect((await sv("l")).componentType).eq("line");
            expect((await sv("l")).stateValues.equation.tree).eq("＿");
            expect((await sv("P")).componentType).eq("point");
            expect((await sv("P")).stateValues.xs.map((x: any) => x.tree)).eqls(
                ["＿", 1],
            );
            // after the tag holding each, left out of the board and shown
            // below it (`leavesOutChildErrors`)
            expect(await childTypes("g")).eqls([
                "line",
                "_error",
                "point",
                "_error",
                "point",
            ]);
            expect(
                (await sv("g")).stateValues.childErrorsLeftOut.map(
                    (e: any) => e.args.reference,
                ),
            ).eqls(["$typo", "$typo2"]);
            expect(await childTypes()).eqls(["graph"]);
        },
    );

    it(
        "in a condition of an answer: the answer keeps its input and its other awards, the error after it (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            const doenetML = `<answer name="a"><mathInput name="mi"/><award><when>$mi = $typo</when></award><award credit="0.5"><when>$mi = 2</when></award></answer>`;
            const { core, resolvePathToNodeIdx, errors, childTypes, sv } =
                await load(doenetML);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            expect(marked(doenetML, errors)).eqls(["$typo"]);
            expect((await sv("a")).componentType).eq("answer");
            expect(await childTypes()).eqls(["answer", "_error"]);
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("a"),
                actionName: "submitAnswer",
                args: {},
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("a")].stateValues
                    .creditAchieved,
            ).eq(0.5);
        },
    );

    it(
        "as an award's content, or a response to consider: the answer is made, the award gives no credit (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            for (const doenetML of [
                `<p name="p"><answer name="a"><mathInput name="mi"/><award>$typo</award><award credit="0.5">2</award></answer></p>`,
                `<p name="p"><answer name="a"><mathInput name="mi"/><considerAsResponses>$typo</considerAsResponses><award credit="0.5">2</award></answer></p>`,
            ]) {
                const { core, resolvePathToNodeIdx, errors, childTypes, sv } =
                    await load(doenetML);
                expect(
                    errors.map((e) => e.code),
                    doenetML,
                ).eqls(["doenet-e0104"]);
                expect(marked(doenetML, errors), doenetML).eqls(["$typo"]);
                expect((await sv("a")).componentType, doenetML).eq("answer");
                expect(await childTypes("p"), doenetML).eqls([
                    "answer",
                    "_error",
                ]);
                await updateMathInputValue({
                    latex: "2",
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
                await core.requestAction({
                    componentIdx: await resolvePathToNodeIdx("a"),
                    actionName: "submitAnswer",
                    args: {},
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("a")].stateValues
                        .creditAchieved,
                    doenetML,
                ).eq(0.5);
            }
        },
    );

    it(
        "directly in a paragraph, or a tag made from it there: the error in its place (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            const doenetML = `<math name="x">1</math><p name="p">[$typo]</p><p name="q">[<math extend="$x.bogus"/>]</p><function name="f">t</function><p name="r">[$$f.bogus(2)]</p>`;
            const { errors, childTypes, sv } = await load(doenetML);
            expect(errors.map((e) => e.code)).eqls([
                "doenet-e0104",
                "doenet-e0106",
                "doenet-e0106",
            ]);
            expect(marked(doenetML, errors)).eqls([
                "$typo",
                `<math extend="$x.bogus"/>`,
                "$$f.bogus(2)",
            ]);
            for (const name of ["p", "q", "r"]) {
                expect(await childTypes(name), name).eqls(["_error"]);
                expect((await sv(name)).stateValues.text, name).eq("[]");
            }
        },
    );

    it(
        "in an attribute: the tag is made, the error after it (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            const doenetML = `<p name="p"><point name="P" styleNumber="$typo">(1,2)</point></p><graph name="g"><point name="Q" styleNumber="$typo2">(3,4)</point></graph>`;
            const { errors, childTypes, sv } = await load(doenetML);
            expect(marked(doenetML, errors)).eqls(["$typo", "$typo2"]);
            expect((await sv("P")).componentType).eq("point");
            expect((await sv("Q")).componentType).eq("point");
            // the point in a paragraph is shown as its coordinates
            expect((await sv("p")).stateValues.text).eq("(1, 2)");
            expect((await childTypes("p")).at(-1)).eq("_error");
            expect(await childTypes("g")).eqls(["point", "_error"]);
        },
    );

    it(
        "in a case not shown: reported at load, shown with the case once it is (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, DIAGNOSTICS-1.1)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.1",
                    "DIAGNOSTICS-2.5",
                    "DIAGNOSTICS-1.1",
                    "DIAGNOSTICS-2.7",
                ),
                "changed",
                "internal",
            ],
        },
        async () => {
            const doenetML = `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="m">$typo + 1</math></case></conditionalContent><p name="p">after</p>`;
            const { core, resolvePathToNodeIdx, errors, childTypes } =
                await load(doenetML);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            expect(marked(doenetML, errors)).eqls(["$typo"]);
            expect(await childTypes()).eqls(["booleanInput", "p"]);
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const m = stateVariables[await resolvePathToNodeIdx("cc.m")];
            expect(m.componentType).eq("math");
            expect(m.stateValues.value.tree).eqls(["+", "＿", 1]);
            const documentIdx = Number(
                Object.keys(stateVariables).find(
                    (idx) => stateVariables[idx].componentType === "document",
                ),
            );
            expect(
                stateVariables[documentIdx].activeChildren
                    .filter((child: any) => typeof child === "object")
                    .map(
                        (child: any) =>
                            stateVariables[child.componentIdx].componentType,
                    ),
            ).eqls(["booleanInput", "math", "_error", "p"]);
            expect(getDiagnosticsByType(core).errors.map((e) => e.code)).eqls([
                "doenet-e0104",
            ]);
        },
    );

    it(
        "in a repeat: shown with each iteration, reported once (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            const doenetML = `<p name="p"><repeat for="1 2" valueName="v"><math>$typo + $v</math></repeat></p>`;
            const { errors, childTypes, sv } = await load(doenetML);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            expect(marked(doenetML, errors)).eqls(["$typo"]);
            expect(await childTypes("p")).eqls([
                "math",
                "_error",
                "math",
                "_error",
            ]);
            expect((await sv("p")).stateValues.text).eq("＿ + 1, ＿ + 2");
        },
    );

    it(
        "in a list made by a repeat: shown once, after the list (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            const doenetML = `<p name="p"><mathList name="l"><repeat for="1 2" valueName="v"><math>$typo + $v</math></repeat></mathList></p>`;
            const { errors, childTypes, sv } = await load(doenetML);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            expect(await childTypes("p")).eqls(["mathList", "_error"]);
            expect((await sv("p")).stateValues.text).eq("＿ + 1, ＿ + 2");
        },
    );

    it(
        "a copy of the paragraph shows the error again, reported once (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.4",
                    "DIAGNOSTICS-2.5",
                    "DIAGNOSTICS-2.7",
                ),
                "changed",
                "internal",
            ],
        },
        async () => {
            const doenetML = `<p name="p1"><math name="m">$typo + 1</math></p><p name="p2" extend="$p1"/><p name="p3">$m</p>`;
            const { errors, childTypes, sv } = await load(doenetML);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            expect(await childTypes("p1")).eqls(["math", "_error"]);
            expect(await childTypes("p2")).eqls(["math", "_error"]);
            // a reference to the math is the math, with its blank
            expect((await sv("p3")).stateValues.text).eq("＿ + 1");
        },
    );

    it(
        "in a paragraph in a feedback, a cell, an answer: they are kept, the error after the outermost (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            // An error made at load is handed up past a paragraph, and the
            // first tag above it that can't show it would be made the error
            // (`ComponentBuilder`): a feedback shown whatever its condition,
            // a whole answer or table lost.
            const feedback = `<feedback name="fb" condition="false"><p name="p">a <math>$typo</math> b $typo2</p></feedback>`;
            const one = await load(feedback);
            expect(one.errors.map((e) => e.code)).eqls([
                "doenet-e0104",
                "doenet-e0104",
            ]);
            expect((await one.sv("fb")).componentType).eq("feedback");
            expect((await one.sv("fb")).stateValues.hidden).eq(true);
            expect(await one.childTypes("p")).eqls(["math", "_missing"]);
            expect(await one.childTypes()).eqls([
                "feedback",
                "_error",
                "_error",
            ]);

            const answer = `<answer name="a"><mathInput name="mi"/><award><math>x</math><feedback name="fb"><p>a $typo</p></feedback></award></answer>`;
            const two = await load(answer);
            expect(two.errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            expect((await two.sv("a")).componentType).eq("answer");
            expect((await two.sv("fb")).componentType).eq("feedback");
            expect(await two.childTypes()).eqls(["answer", "_error"]);

            const table = `<tabular name="t"><row><cell><p>a $typo</p></cell></row></tabular>`;
            const three = await load(table);
            expect(three.errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            expect((await three.sv("t")).componentType).eq("tabular");
            expect(await three.childTypes()).eqls(["tabular", "_error"]);
        },
    );

    it(
        "in a paragraph in a feedback in a repeat: the error with each iteration, after the feedback (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        { tags: [...tags, "internal"] },
        async () => {
            const doenetML = `<p name="q">q</p><repeat name="r" for="1 2" valueName="v"><feedback><p>$v $typo</p></feedback></repeat>`;
            const { errors, childTypes } = await load(doenetML);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0104"]);
            // each iteration holds the `<setup>` of its `valueName`
            expect(await childTypes()).eqls([
                "p",
                "feedback",
                "_error",
                "setup",
                "feedback",
                "_error",
                "setup",
            ]);
        },
    );
});
