import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { updateBooleanInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Names inside a `<conditionalContent>` or a one-pick `<select>` (CHOICES-1.5,
 * #2450). A name in a case, the `<else>`, or an option of a select
 * that picks one is visible outside it, as a `<group>`'s is: `$x` finds the
 * `x` of the active branch, as `$cc.x` does. It resolves only if every
 * branch declares it, with the same tag, so that what a reference names
 * never changes type with the active branch; otherwise it is an error at
 * load, shown in the reference's place, bare or as a tag (`doenet-e0093`,
 * CHOICES-1.5). A mix of types is an error, bare or as a tag, with one code
 * (`doenet-e0094`, REFERENCES-1.1, REFERENCES-2.2, CHOICES-1.5; #2781 decision 1). Integer, number and
 * math are one type (LISTS-2.5; #2781 decision 2).
 */
async function setUp(doenetML: string) {
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML: `<booleanInput name="b"/>${doenetML}`,
    });
    async function text() {
        const stateVariables = await core.returnAllStateVariables(false, true);
        return stateVariables[await resolvePathToNodeIdx("p")].stateValues.text;
    }
    async function toggle(value: boolean) {
        await updateBooleanInputValue({
            boolean: value,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
    }
    const diagnostics = getDiagnosticsByType(core);
    return { core, text, toggle, diagnostics, resolvePathToNodeIdx };
}

function codes(records: { code?: string }[]) {
    return records.map((record) => record.code);
}

const sameTypeCases = `<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
    <else><math name="x">2</math></else>
</conditionalContent>`;

// The same, with each name on a `<group>`, which a `<group>` tag can be made
// from (a `<group>` made from a `<math>` is `doenet-e0065`).
const sameTypeGroupCases = `<conditionalContent name="cc">
    <case condition="$b"><group name="x"><math>1</math></group></case>
    <else><group name="x"><math>2</math></group></else>
</conditionalContent>`;

describe(
    "Names in the branches of a conditionalContent or a one-pick select @group3",
    { tags: principle("CHOICES-1.5") },
    async () => {
        it("finds the active case's name from outside, as $cc.x does", async () => {
            const { text, toggle, diagnostics } = await setUp(
                `${sameTypeCases}<p name="p">[$x][$cc.x][<math>$x+1</math>]</p>`,
            );
            expect(await text()).eq("[2][2][2 + 1]");
            await toggle(true);
            expect(await text()).eq("[1][1][1 + 1]");
            await toggle(false);
            expect(await text()).eq("[2][2][2 + 1]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("finds a property or a name after the name", async () => {
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent>
    <case condition="$b"><point name="P">(1,2)</point></case>
    <else><point name="P">(3,4)</point></else>
</conditionalContent>
<p name="p">[$P.x][$P.y]</p>`);
            expect(await text()).eq("[3][4]");
            await toggle(true);
            expect(await text()).eq("[1][2]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("finds a branch's own name from inside it", async () => {
            const { text, toggle } = await setUp(`
<conditionalContent>
    <case condition="$b"><math name="x">1</math><p name="p">[$x]</p></case>
    <else><math name="x">2</math><p name="p">[$x]</p></else>
</conditionalContent>`);
            expect(await text()).eq("[2]");
            await toggle(true);
            expect(await text()).eq("[1]");
        });

        it("names nothing while no case is active, with no else", async () => {
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
</conditionalContent>
<p name="p">[$x][$cc.x]</p>`);
            expect(await text()).eq("[＿][＿]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
            await toggle(true);
            expect(await text()).eq("[1][1]");
            await toggle(false);
            expect(await text()).eq("[＿][＿]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it(
            "is ambiguous with the same name beside the conditionalContent, an error (DIAGNOSTICS-2.1, DIAGNOSTICS-1.1)",
            {
                tags: [
                    ...principle(
                        "DIAGNOSTICS-2.1",
                        "DIAGNOSTICS-1.1",
                        "DIAGNOSTICS-2.7",
                    ),
                    "changed",
                ],
            },
            async () => {
                const { text, diagnostics } = await setUp(
                    `<math name="x">9</math>${sameTypeCases}<p name="p">[$x][$cc.x]</p>`,
                );
                // ambiguous whatever is shown, so the error in its place (DIAGNOSTICS-2.7)
                expect(await text()).eq("[][2]");
                expect(codes(diagnostics.warnings)).eqls([]);
                expect(codes(diagnostics.errors)).eqls(["doenet-e0105"]);
                expect(diagnostics.errors[0].message).contain("`$x`");
            },
        );

        it(
            "is an error for a name of different types, as on a tag",
            { tags: principle("DIAGNOSTICS-2.7") },
            async () => {
                // A mix of types is an error whether the reference is bare or a tag
                // (`<math extend="$x"/>` is `doenet-e0094` too): the error is shown in
                // place of the reference.
                const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
    <else><text name="x">t</text></else>
</conditionalContent>
<p name="p">[$x][$cc.x]</p>`);
                expect(await text()).eq("[][]");
                await toggle(true);
                expect(await text()).eq("[][]");
                expect(codes(diagnostics.errors)).eqls([
                    "doenet-e0094",
                    "doenet-e0094",
                ]);
                expect(diagnostics.warnings).eqls([]);
                expect(diagnostics.errors.map((w) => w.message)).eqls([
                    "`$x` can't be used: `x` is a `<math>` in one case of `cc` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
                    "`$cc.x` can't be used: `x` is a `<math>` in one case of `cc` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
                ]);
            },
        );

        it("is an error for a name a branch lacks", async () => {
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
    <else><math name="y">2</math></else>
</conditionalContent>
<p name="p">[$x][$cc.x]</p>`);
            expect(await text()).eq("[][]");
            await toggle(true);
            expect(await text()).eq("[][]");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0093",
                "doenet-e0093",
            ]);
            expect(diagnostics.warnings).eqls([]);
            expect(diagnostics.errors.map((w) => w.message)).eqls([
                "`$x` can't be used: the `<else>` of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
                "`$cc.x` can't be used: the `<else>` of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
            ]);
        });

        it("names the case that lacks the name, and an unnamed container by its tag", async () => {
            const { text, diagnostics } = await setUp(`
<conditionalContent>
    <case condition="$b"><math name="x">1</math></case>
    <case condition="true"><math name="y">1</math></case>
    <else><math name="x">2</math></else>
</conditionalContent>
<p name="p">[$x]</p>`);
            expect(await text()).eq("[]");
            expect(diagnostics.errors.map((w) => w.message)).eqls([
                "`$x` can't be used: case 2 of the `<conditionalContent>` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
            ]);
        });

        it("on a tag, a mix of types is the bare form's error (#2781 decision 1)", async () => {
            const { text, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
    <else><text name="x">t</text></else>
</conditionalContent>
<p name="p"><math extend="$cc.x"/><math extend="$x"/></p>`);
            expect(await text()).eq("");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0094",
                "doenet-e0094",
            ]);
            expect(diagnostics.warnings).eqls([]);
        });

        it("on a tag, a name a branch lacks is an error", async () => {
            const { text, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
    <else><math name="y">2</math></else>
</conditionalContent>
<p name="p"><math extend="$cc.x"/></p>`);
            // the tag is an `_error`, which shows nothing
            expect(await text()).eq("");
            expect(diagnostics.warnings).eqls([]);
            expect(codes(diagnostics.errors)).eqls(["doenet-e0093"]);
            expect(diagnostics.errors[0].message).eq(
                "`$cc.x` can't be used: the `<else>` of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
            );
        });

        it("on a tag, a name that can be absent, with no else, is missing while no case is active", async () => {
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
</conditionalContent>
<p name="p"><math extend="$cc.x"/><math extend="$x"/></p>`);
            expect(await text()).eq("＿＿");
            await toggle(true);
            expect(await text()).eq("11");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("on a tag, a name that can be absent is missing while no case is active, as the case comes and goes", async () => {
            // The tag is missing while no case is active, and is made again
            // when one is (VALUES-1.2, #2454).
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><number name="x">1</number></case>
</conditionalContent>
<p name="p">[<number extend="$x"/>][<number extend="$cc.x"/>][<math extend="$x"/>][$x]</p>`);
            expect(await text()).eq("[＿][＿][＿][＿]");
            await toggle(true);
            expect(await text()).eq("[1][1][1][1]");
            await toggle(false);
            expect(await text()).eq("[＿][＿][＿][＿]");
            await toggle(true);
            expect(await text()).eq("[1][1][1][1]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);

            // the same for a name in a select in the case
            const select = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><select name="s">
        <option><number name="x">1</number></option>
        <option><number name="x">1</number></option>
    </select></case>
</conditionalContent>
<p name="p">[<number extend="$s.x"/>][<number extend="$x"/>][$s.x]</p>`);
            expect(await select.text()).eq("[＿][＿][＿]");
            await select.toggle(true);
            expect(await select.text()).eq("[1][1][1]");
            await select.toggle(false);
            expect(await select.text()).eq("[＿][＿][＿]");
            await select.toggle(true);
            expect(await select.text()).eq("[1][1][1]");
            expect([
                ...select.diagnostics.warnings,
                ...select.diagnostics.errors,
            ]).eqls([]);
        });

        it("on a tag, a name every case has with one type follows the case both ways", async () => {
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><number name="x">1</number></case>
    <else><number name="x">2</number></else>
</conditionalContent>
<p name="p">[<number extend="$x"/>][<number extend="$cc.x"/>][<number copy="$x"/>]</p>`);
            expect(await text()).eq("[2][2][2]");
            await toggle(true);
            expect(await text()).eq("[1][1][2]");
            await toggle(false);
            expect(await text()).eq("[2][2][2]");
            await toggle(true);
            expect(await text()).eq("[1][1][2]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("on a tag, a name every case has with one type is made", async () => {
            const { text, toggle, diagnostics } = await setUp(
                `${sameTypeCases}<p name="p"><math extend="$x"/>, <number extend="$cc.x"/></p>`,
            );
            expect(await text()).eq("2, 2");
            await toggle(true);
            expect(await text()).eq("1, 1");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("on a group tag, a mix of types is an error, as the group would change type with the case", async () => {
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
    <else><text name="x">t</text></else>
</conditionalContent>
<p name="p">[<group extend="$x"/>][<group extend="$cc.x"/>][<group copy="$x"/>]</p>`);
            expect(await text()).eq("[][][]");
            await toggle(true);
            expect(await text()).eq("[][][]");
            expect(diagnostics.warnings).eqls([]);
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0094",
                "doenet-e0094",
                "doenet-e0094",
            ]);
            expect(diagnostics.errors.map((e) => e.message)).eqls([
                "`$x` can't be used: `x` is a `<math>` in one case of `cc` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
                "`$cc.x` can't be used: `x` is a `<math>` in one case of `cc` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
                "`$x` can't be used: `x` is a `<math>` in one case of `cc` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);

            const select = await setUp(`
<select name="s">
    <option><math name="x">1</math></option>
    <option><text name="x">t</text></option>
</select>
<p name="p">[<group extend="$x"/>][<group extend="$s.x"/>]</p>`);
            expect(await select.text()).eq("[][]");
            expect(codes(select.diagnostics.errors)).eqls([
                "doenet-e0094",
                "doenet-e0094",
            ]);
            expect(select.diagnostics.warnings).eqls([]);
        });

        it("on a group tag, a name a branch lacks is an error", async () => {
            const { text, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
    <else><math name="y">2</math></else>
</conditionalContent>
<p name="p">[<group extend="$x"/>][<group extend="$cc.x"/>]</p>`);
            expect(await text()).eq("[][]");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0093",
                "doenet-e0093",
            ]);
            expect(diagnostics.warnings).eqls([]);
        });

        it("on a group tag or a list tag, a name every case has with one type is made", async () => {
            const { text, toggle, diagnostics } = await setUp(
                `${sameTypeGroupCases}<p name="p">[<group extend="$x"/>][<group extend="$cc.x"/>][<mathList extend="$x"/>]</p>`,
            );
            expect(await text()).eq("[2][2][2]");
            // but the `<mathList>`'s deprecation
            expect(
                codes([...diagnostics.warnings, ...diagnostics.errors]),
            ).eqls(["doenet-w0267"]);
            await toggle(true);
            expect(await text()).eq("[1][1][1]");
        });

        // Doenet/DoenetML#2453 (B40): the `<group>` an extend makes was also
        // where its reference was resolved from, so making it again updated the
        // extend again, until it was reported as circular (`doenet-e0005`) and
        // left empty.
        it("on a group tag, a name every case has with one type follows the case both ways", async () => {
            const { text, toggle, diagnostics } = await setUp(
                `${sameTypeGroupCases}<p name="p">[<group extend="$cc.x"/>][<group extend="$x"/>][<math extend="$cc.x"/>][$cc.x]</p>`,
            );
            expect(await text()).eq("[2][2][2][2]");
            await toggle(true);
            expect(await text()).eq("[1][1][1][1]");
            await toggle(false);
            expect(await text()).eq("[2][2][2][2]");
            await toggle(true);
            expect(await text()).eq("[1][1][1][1]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        // A tag extending a composite in a case not shown is missing, with no
        // info, whether the case was off when the document loaded or turned off
        // since: not the info of a composite that holds nothing (`doenet-i0055`).
        it("a tag extending a group in a case gives no info while the case is off", async () => {
            const { core, text, toggle } = await setUp(
                `<conditionalContent><case condition="$b"><group name="g"><math>1</math></group></case></conditionalContent><p name="p">[<math extend="$g"/>]</p>`,
            );
            const shown: string[] = [];
            const infos: (string | undefined)[][] = [];
            for (const value of [undefined, true, false, true]) {
                if (value !== undefined) {
                    await toggle(value);
                }
                shown.push(await text());
                infos.push(codes(getDiagnosticsByType(core).infos));
            }
            expect(shown).eqls(["[＿]", "[1]", "[＿]", "[1]"]);
            expect(infos).eqls([[], [], [], []]);
        });

        it("on a list tag, a mix of types is the bare form's error", async () => {
            const { text, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
    <else><text name="x">t</text></else>
</conditionalContent>
<p name="p">[<mathList extend="$x"/>]</p>`);
            expect(await text()).eq("[]");
            // as `<mathList>$x</mathList>` is (CHOICES-1.5, #2731 item 12)
            expect(codes(diagnostics.errors)).eqls(["doenet-e0094"]);
            // but the `<mathList>`'s deprecation
            expect(codes(diagnostics.warnings)).eqls(["doenet-w0267"]);
        });

        it("a list of numbers in one case and of maths in another is one type, as the case changes", async () => {
            // Integer, number and math are one type (LISTS-2.5, LISTS-2.8), so the two collections match (CHOICES-1.5's "a collection of T",
            // #2731 item 14), bare or as a tag; the list is of maths, the widest.
            // A `<number>` and a `<math>` of one name stay two types.
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><numberList name="x">1 2</numberList></case>
    <else><mathList name="x">x y</mathList></else>
</conditionalContent>
<p name="p">[$x][<list extend="$x"/>][<mathList extend="$cc.x"/>][$cc.x[1]][<math>$x[2]^2</math>]</p>`);
            expect(await text()).eq("[x, y][x, y][x, y][x][y²]");
            await toggle(true);
            expect(await text()).eq("[1, 2][1, 2][1, 2][1][2²]");
            await toggle(false);
            expect(await text()).eq("[x, y][x, y][x, y][x][y²]");
            // but each typed list tag's deprecation
            expect(
                codes([...diagnostics.warnings, ...diagnostics.errors]),
            ).eqls(Array(3).fill("doenet-w0267"));
        });

        it("finds a name in a nested conditionalContent that satisfies the rule", async () => {
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b">
        <conditionalContent>
            <case condition="$b"><math name="x">1</math></case>
            <else><math name="x">2</math></else>
        </conditionalContent>
    </case>
    <else><math name="x">3</math></else>
</conditionalContent>
<p name="p">[$x][$cc.x]</p>`);
            expect(await text()).eq("[3][3]");
            await toggle(true);
            expect(await text()).eq("[1][1]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("finds the name again after a branch holding a nested conditionalContent is left", async () => {
            const { core, text, toggle, diagnostics, resolvePathToNodeIdx } =
                await setUp(`
<booleanInput name="b2"/>
<conditionalContent name="cc">
    <case condition="$b">
        <conditionalContent>
            <case condition="$b2"><math name="x">1</math></case>
            <else><math name="x">2</math></else>
        </conditionalContent>
    </case>
    <else><math name="x">3</math></else>
</conditionalContent>
<p name="p">[$x][$cc.x]</p>`);
            expect(await text()).eq("[3][3]");
            await toggle(true);
            expect(await text()).eq("[2][2]");
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b2"),
                core,
            });
            expect(await text()).eq("[1][1]");
            await toggle(false);
            expect(await text()).eq("[3][3]");
            await toggle(true);
            expect(await text()).eq("[1][1]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("reports a nested conditionalContent that does not satisfy the rule", async () => {
            const { text, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b">
        <conditionalContent name="inner">
            <case condition="$b"><math name="x">1</math></case>
            <else><text name="x">t</text></else>
        </conditionalContent>
    </case>
    <else><math name="x">3</math></else>
</conditionalContent>
<p name="p">[$x]</p>`);
            expect(await text()).eq("[]");
            expect(diagnostics.errors.map((w) => w.message)).eqls([
                "`$x` can't be used: `x` is a `<math>` in one case of `inner` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);
        });

        it("a one-pick select works the same way", async () => {
            for (const numToSelect of ["", `numToSelect="1"`]) {
                const { text, diagnostics } = await setUp(`
<select name="s" ${numToSelect}>
    <option><math name="x">1</math></option>
    <option><math name="x">1</math></option>
</select>
<p name="p">[$x][$s.x]</p>`);
                expect(await text(), numToSelect).eq("[1][1]");
                expect(
                    [...diagnostics.warnings, ...diagnostics.errors],
                    numToSelect,
                ).eqls([]);
            }

            const { text, diagnostics } = await setUp(`
<select name="s">
    <option><math name="x">1</math></option>
    <option><text name="x">t</text></option>
</select>
<p name="p">[$x][$s.x]</p>`);
            expect(await text()).eq("[][]");
            expect(diagnostics.errors.map((w) => w.message)).eqls([
                "`$x` can't be used: `x` is a `<math>` in one option of `s` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
                "`$s.x` can't be used: `x` is a `<math>` in one option of `s` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);
        });

        it(
            "a multi-pick select keeps its names private, so `$x` is an error (DIAGNOSTICS-2.1)",
            { tags: [...principle("DIAGNOSTICS-2.1"), "changed"] },
            async () => {
                const { text, diagnostics } = await setUp(`
<select name="s" numToSelect="2">
    <option><math name="x">1</math></option>
    <option><math name="x">1</math></option>
</select>
<p name="p">[$x][$s[1].x][$s[2].x]</p>`);
                // `$x` names nothing whatever is picked: the error in its place (DIAGNOSTICS-2.7)
                expect(await text()).eq("[][1][1]");
                expect(codes(diagnostics.warnings)).eqls([]);
                expect(codes(diagnostics.errors)).eqls(["doenet-e0104"]);
            },
        );

        it("a name after a one-pick select, or an index into a select's picks, is an error when an option lacks it", async () => {
            // An index after a one-pick select reaches into what it picks
            // (CHOICES-1.8), so a name after it is written after the select.
            for (const [numToSelect, s] of [
                ["", "$s"],
                [`numToSelect="2"`, "$s[1]"],
            ]) {
                const { text, diagnostics } = await setUp(`
<select name="s" ${numToSelect}>
    <option><math name="x">1</math></option>
    <option><math name="y">2</math></option>
</select>
<p name="p">[${s}.x]</p>`);
                expect(await text(), numToSelect).eq("[]");
                expect(
                    diagnostics.errors.map((w) => w.message),
                    numToSelect,
                ).eqls([
                    `\`${s}.x\` can't be used: option 2 of \`s\` has no \`x\`, so what it names would change with what is shown. Give it one, or use a name every option has.`,
                ]);
                expect(diagnostics.warnings, numToSelect).eqls([]);
            }
        });

        it("a name after a one-pick select, or an index into a select's picks, is an error when options declare different types", async () => {
            // An index after a one-pick select reaches into what it picks
            // (CHOICES-1.8), so a name after it is written after the select. A select
            // written with `extend` picks as many as its source: one that picks
            // one is not a collection either, so an index after it reaches into
            // the pick, which holds a different type in each option. The
            // message names `s2`, as the reference is written.
            for (const [numToSelect, s] of [
                ["", "$s"],
                [`numToSelect="2"`, "$s[1]"],
            ]) {
                const { text, diagnostics } = await setUp(`
<select name="s" ${numToSelect}>
    <option><math name="x">1</math></option>
    <option><text name="x">t</text></option>
</select>
<select name="s2" extend="$s"/>
<p name="p">[${s}.x][$s2[1].x]</p>`);
                expect(await text(), numToSelect).eq("[][]");
                expect(
                    diagnostics.errors.map((w) => w.message),
                    numToSelect,
                ).eqls([
                    `\`${s}.x\` can't be used: \`x\` is a \`<math>\` in one option of \`s\` and a \`<text>\` in another, so its type would change with what is shown. Use the same type, or different names.`,
                    numToSelect
                        ? "`$s2[1].x` can't be used: `x` is a `<math>` in one option of `s2` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names."
                        : "`$s2[1].x` can't be used: an index after `s2` reaches into what the pick holds, which must be one component of one type in every option, and one holds a `<math>` and another a `<text>`. Hold one type in each.",
                ]);
            }
        });

        it("a name after an index into a select's picks, every option with one type, is found", async () => {
            const { text, diagnostics } = await setUp(`
<select name="s" numToSelect="2">
    <option><math name="x">1</math></option>
    <option><group><math name="x">1</math></group></option>
</select>
<p name="p">[$s[1].x][$s[2].x]<math extend="$s[2].x"/></p>`);
            expect(await text()).eq("[1][1]1");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("on a tag, a name after an index into a select's picks is an error when an option lacks it or types differ", async () => {
            const missing = await setUp(`
<select name="s" numToSelect="2">
    <option><math name="x">1</math></option>
    <option><math name="y">2</math></option>
</select>
<p name="p"><math extend="$s[1].x"/></p>`);
            expect(await missing.text()).eq("");
            expect(codes(missing.diagnostics.errors)).eqls(["doenet-e0093"]);
            expect(missing.diagnostics.warnings).eqls([]);

            const mixed = await setUp(`
<select name="s" numToSelect="2">
    <option><math name="x">1</math></option>
    <option><text name="x">t</text></option>
</select>
<p name="p"><math extend="$s[1].x"/></p>`);
            expect(await mixed.text()).eq("");
            expect(codes(mixed.diagnostics.errors)).eqls(["doenet-e0094"]);
            expect(mixed.diagnostics.warnings).eqls([]);
        });

        it("a name after a conditionalContent is held to the every-case rule, and an index after it reaches into the case", async () => {
            const mixed = `<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math></case>
    <else><text name="x">t</text></else>
</conditionalContent>`;
            const bare = await setUp(`${mixed}<p name="p">[$cc.x]</p>`);
            expect(await bare.text()).eq("[]");
            expect(bare.diagnostics.errors.map((w) => w.message)).eqls([
                "`$cc.x` can't be used: `x` is a `<math>` in one case of `cc` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);

            const onTag = await setUp(
                `${mixed}<p name="p"><math extend="$cc.x"/></p>`,
            );
            expect(codes(onTag.diagnostics.errors)).eqls(["doenet-e0094"]);

            // `$cc[1]` no longer names the case: the index reaches into what it
            // shows (CHOICES-1.8), here a `<math>` in one case and a `<text>` in the
            // other, an error at load (CHOICES-1.5)
            const indexed = await setUp(`${mixed}<p name="p">[$cc[1].x]</p>`);
            expect(await indexed.text()).eq("[]");
            expect(codes(indexed.diagnostics.errors)).eqls(["doenet-e0095"]);
            expect(indexed.diagnostics.errors[0].message).eq(
                "`$cc[1].x` can't be used: an index after `cc` reaches into what the case shown holds, which must be one component of one type in every case, and one holds a `<math>` and another a `<text>`. Hold one type in each.",
            );

            const same = await setUp(
                `${sameTypeCases}<p name="p">[$cc.x]<math extend="$cc.x"/></p>`,
            );
            expect(await same.text()).eq("[2]2");
            await same.toggle(true);
            expect(await same.text()).eq("[1]1");
            expect([
                ...same.diagnostics.warnings,
                ...same.diagnostics.errors,
            ]).eqls([]);
        });

        it("a name after a name in the branches is held to the every-branch rule", async () => {
            const branches = (caseX: string, elseX: string) => `
<conditionalContent name="cc">
    <case condition="$b"><group name="h">${caseX}</group></case>
    <else><group name="h">${elseX}</group></else>
</conditionalContent>`;

            const mixed = await setUp(
                `${branches(`<math name="x">1</math>`, `<text name="x">t</text>`)}<p name="p">[$h.x][$cc.h.x]</p>`,
            );
            expect(await mixed.text()).eq("[][]");
            await mixed.toggle(true);
            expect(await mixed.text()).eq("[][]");
            expect(mixed.diagnostics.errors.map((w) => w.message)).eqls([
                "`$h.x` can't be used: `x` is a `<math>` in one case of `cc` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
                "`$cc.h.x` can't be used: `x` is a `<math>` in one case of `cc` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);

            const missing = await setUp(
                `${branches(`<math name="x">1</math>`, `<math name="y">2</math>`)}<p name="p">[$h.x]<math extend="$h.x"/></p>`,
            );
            expect(await missing.text()).eq("[]");
            expect(missing.diagnostics.warnings).eqls([]);
            expect(missing.diagnostics.errors.map((w) => w.message)).eqls([
                "`$h.x` can't be used: the `<else>` of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
                "`$h.x` can't be used: the `<else>` of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
            ]);

            // A name in a select in every case, of different types in its options
            const nested = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><select name="t"><option><math name="x">1</math></option><option><text name="x">a</text></option></select></case>
    <else><select name="t"><option><math name="x">1</math></option><option><math name="x">2</math></option></select></else>
</conditionalContent>
<p name="p">[$t.x]</p>`);
            expect(await nested.text()).eq("[]");
            expect(nested.diagnostics.errors.map((w) => w.message)).eqls([
                "`$t.x` can't be used: `x` is a `<math>` in one option of `t` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);

            const same = await setUp(
                `${branches(`<math name="x">1</math>`, `<math name="x">2</math>`)}<p name="p">[$h.x][$h.x.value]<math extend="$h.x"/></p>`,
            );
            expect(await same.text()).eq("[2][2]2");
            await same.toggle(true);
            expect(await same.text()).eq("[1][1]1");
            expect([
                ...same.diagnostics.warnings,
                ...same.diagnostics.errors,
            ]).eqls([]);
        });

        it("a name after a name is held to the rule through a nested conditionalContent", async () => {
            // Every branch's `P` is a point, so `x` is its property, though a
            // component of the document is named `x`
            const property = await setUp(`
<math name="x">9</math>
<conditionalContent name="cc">
    <case condition="$b"><point name="P">(1,2)</point></case>
    <else><conditionalContent>
        <case condition="true"><point name="P">(5,6)</point></case>
        <else><point name="P">(3,4)</point></else>
    </conditionalContent></else>
</conditionalContent>
<p name="p">[$P.x]</p>`);
            expect(await property.text()).eq("[5]");
            await property.toggle(true);
            expect(await property.text()).eq("[1]");
            expect([
                ...property.diagnostics.warnings,
                ...property.diagnostics.errors,
            ]).eqls([]);

            // The `h` of each branch of the nested one has no `x`
            const missing = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><group name="h"><math name="x">1</math></group></case>
    <else><conditionalContent>
        <case condition="true"><group name="h"><math name="y">1</math></group></case>
        <else><group name="h"><math name="y">2</math></group></else>
    </conditionalContent></else>
</conditionalContent>
<p name="p">[$h.x]</p>`);
            expect(await missing.text()).eq("[]");
            expect(missing.diagnostics.errors.map((w) => w.message)).eqls([
                "`$h.x` can't be used: the `<else>` of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
            ]);
        });

        it("a property after a name in the branches is not a name, even one the document has", async () => {
            const { text, toggle, diagnostics } = await setUp(`
<math name="value">7</math>
<conditionalContent name="cc">
    <case condition="$b"><math name="h">1</math></case>
    <else><math name="h">2</math></else>
</conditionalContent>
<p name="p">[$h.value]</p>`);
            expect(await text()).eq("[2]");
            await toggle(true);
            expect(await text()).eq("[1]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("a property of the container is not a name", async () => {
            const { text, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math>1</math></case>
    <else><math>2</math></else>
</conditionalContent>
<p name="p">[$cc.value][$cc.notThere]</p>`);
            expect(await text()).eq("[2][＿]");
            expect(diagnostics.warnings.map((w) => w.message)).eqls([
                "No referent found for reference: `$cc.notThere`",
            ]);
        });

        it("a branch lacking a name nearer the start is reported, though another lacks one after it", async () => {
            // The case's `h.x` lacks `y`, but the else's `h` lacks `x` itself
            const { text, toggle, diagnostics } = await setUp(`
<math name="y">5</math>
<conditionalContent name="cc">
    <case condition="$b"><group name="h"><group name="x"><math name="z">1</math></group></group></case>
    <else><group name="h"><math name="w">3</math></group></else>
</conditionalContent>
<p name="p">[$h.x.y]</p>`);
            expect(await text()).eq("[]");
            await toggle(true);
            expect(await text()).eq("[]");
            expect(diagnostics.errors.map((w) => w.message)).eqls([
                "`$h.x.y` can't be used: the `<else>` of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
            ]);
        });

        it("a branch lacking a name is reported, though another declares it twice", async () => {
            // The case's `x` is ambiguous, which the run time reports while it
            // is shown; the else has none, which is decided at load
            const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><math name="x">1</math><section><math name="x">2</math></section></case>
    <case condition="true"><math>3</math></case>
</conditionalContent>
<p name="p">[$cc.x]</p>`);
            expect(await text()).eq("[]");
            await toggle(true);
            expect(await text()).eq("[]");
            expect(diagnostics.errors.map((w) => w.message)).eqls([
                "`$cc.x` can't be used: case 2 of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
            ]);
        });

        it("an else written with copy is held to the rule as an else", async () => {
            const { text, diagnostics } = await setUp(`
<conditionalContent name="c0">
    <case condition="false"><math>1</math></case>
    <else name="e"><math>2</math></else>
</conditionalContent>
<conditionalContent name="cc">
    <case condition="true"><math name="x">3</math></case>
    <else copy="$e"/>
</conditionalContent>
<p name="p">[$cc.x]</p>`);
            expect(await text()).eq("[]");
            expect(diagnostics.errors.map((w) => w.message)).eqls([
                "`$cc.x` can't be used: the `<else>` of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
            ]);
        });

        it("a copy in a branch is not evidence that a name after it is a name", async () => {
            const { text, toggle, diagnostics } = await setUp(`
<math name="m">7</math>
<text name="value">v</text>
<conditionalContent name="cc">
    <case condition="$b"><math name="h" extend="$m"/></case>
    <else><math name="h">2</math></else>
</conditionalContent>
<p name="p">[$h.value]</p>`);
            expect(await text()).eq("[2]");
            await toggle(true);
            expect(await text()).eq("[7]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("a copy of a select is held to the rule with the options it adds", async () => {
            const { text, diagnostics } = await setUp(`
<select name="s">
    <option><math name="x">1</math></option>
</select>
<select name="t" copy="$s"><option><text name="x">t</text></option></select>
<p name="p">[$t[1].x][$t.x]</p>`);
            expect(await text()).eq("[][]");
            expect(diagnostics.errors.map((w) => w.message)).eqls([
                // a copy of a one-pick select picks one (COPIES-1.1), so an index
                // after it reaches into the pick (CHOICES-1.8)
                "`$t[1].x` can't be used: an index after `t` reaches into what the pick holds, which must be one component of one type in every option, and one holds a `<math>` and another a `<text>`. Hold one type in each.",
                "`$t.x` can't be used: `x` is a `<math>` in one option of `t` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);
        });

        it("on a tag, a private name in a repeat in a branch does not count", async () => {
            const { text, diagnostics } = await setUp(`
<select name="s">
    <option><math name="x">1</math><repeat for="1 2" valueName="v"><text name="x">a</text></repeat></option>
    <option><math name="x">1</math></option>
</select>
<p name="p"><math extend="$s.x"/><math extend="$x"/></p>`);
            expect(await text()).eq("11");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("a property after a name in the branches warns when the type lacks it", async () => {
            const { text, toggle, diagnostics } = await setUp(
                `${sameTypeCases}<p name="p">[$x.nonexistent][$cc.x.nonexistent]</p>`,
            );
            expect(await text()).eq("[＿][＿]");
            await toggle(true);
            expect(await text()).eq("[＿][＿]");
            expect(diagnostics.warnings.map((w) => w.message)).eqls([
                "No referent found for reference: `$x.nonexistent`",
                "No referent found for reference: `$cc.x.nonexistent`",
            ]);

            // and after an index into a select's picks
            const indexed = await setUp(`
<select name="s" numToSelect="2">
    <option><math name="x">1</math></option>
    <option><math name="x">2</math></option>
</select>
<p name="p">[$s[1].x.nonexistent]</p>`);
            expect(await indexed.text()).eq("[＿]");
            expect(indexed.diagnostics.warnings.map((w) => w.message)).eqls([
                "No referent found for reference: `$s[1].x.nonexistent`",
            ]);
        });

        it("on a tag, a name a nested case without an else holds can be absent, whatever follows it, and is missing then", async () => {
            // `x` is also a name of the document, so `$P.x` is followed as a
            // name into each `P`, which lacks it
            const { text, diagnostics } = await setUp(`
<math name="x">5</math>
<conditionalContent>
    <case condition="$b"><conditionalContent>
        <case condition="$b"><point name="P">(1,2)</point></case>
    </conditionalContent></case>
    <else><point name="P">(3,4)</point></else>
</conditionalContent>
<p name="p"><number extend="$P.x"/></p>`);
            expect(await text()).eq("3");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);
        });

        it("on a tag, a select copied in each case is held to the rule in each", async () => {
            const { text, diagnostics } = await setUp(`
<select name="s">
    <option><math name="x">1</math></option>
    <option><text name="x">t</text></option>
</select>
<conditionalContent>
    <case condition="$b"><select name="t" copy="$s"/></case>
    <else><select name="t" copy="$s"/></else>
</conditionalContent>
<p name="p"><math extend="$t.x"/></p>`);
            expect(await text()).eq("");
            expect(codes(diagnostics.errors)).eqls(["doenet-e0094"]);
        });

        it("a name after a select in each case is held to the rule", async () => {
            const doenetML = (reference: string) => `
<conditionalContent>
    <case condition="$b"><select name="h">
        <option><math name="x">1</math></option>
        <option><text name="x">t</text></option>
    </select></case>
    <else><select name="h">
        <option><math name="x">2</math></option>
        <option><text name="x">u</text></option>
    </select></else>
</conditionalContent>
<p name="p">${reference}</p>`;
            const bare = await setUp(doenetML("[$h.x]"));
            expect(await bare.text()).eq("[]");
            expect(bare.diagnostics.errors.map((w) => w.message)).eqls([
                "`$h.x` can't be used: `x` is a `<math>` in one option of `h` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);
            const onTag = await setUp(doenetML(`<math extend="$h.x"/>`));
            expect(await onTag.text()).eq("");
            expect(codes(onTag.diagnostics.errors)).eqls(["doenet-e0094"]);
        });

        // A select that picks several: an index after a one-pick select
        // reaches into what it picks (CHOICES-1.8), so it is never past its picks.
        it("on a tag, an index past what a select picks is missing, with a warning, before the name after it", async () => {
            const { text, diagnostics } = await setUp(`
<select name="s" numToSelect="2">
    <option><math name="x">1</math></option>
    <option><math name="x">2</math></option>
</select>
<p name="p"><math extend="$s[3].x"/></p>`);
            expect(await text()).eq("＿");
            expect(codes(diagnostics.warnings)).eqls(["doenet-w0181"]);
            expect(diagnostics.errors).eqls([]);
        });

        it("on a tag, an index past what a select picks is missing, with a warning, before an option lacking the name", async () => {
            const { text, diagnostics } = await setUp(`
<select name="s" numToSelect="2">
    <option><math name="x">1</math></option>
    <option><math name="y">2</math></option>
</select>
<p name="p"><math extend="$s[3].x"/></p>`);
            expect(await text()).eq("＿");
            expect(codes(diagnostics.warnings)).eqls(["doenet-w0181"]);
            expect(diagnostics.errors).eqls([]);
        });

        it("on a tag, an index between names past what each select picks is missing, with a warning", async () => {
            // Selects that pick several: an index after a one-pick select
            // reaches into what it picks (CHOICES-1.8).
            const doenetML = (index: string) => `
<conditionalContent>
    <case condition="$b"><select name="h" numToSelect="2">
        <option><math name="x">1</math></option>
        <option><math name="x">3</math></option>
    </select></case>
    <else><select name="h" numToSelect="2">
        <option><math name="x">2</math></option>
        <option><math name="x">4</math></option>
    </select></else>
</conditionalContent>
<p name="p"><math extend="$h[${index}].x"/></p>`;
            const past = await setUp(doenetML("3"));
            expect(await past.text()).eq("＿");
            expect(codes(past.diagnostics.warnings)).eqls(["doenet-w0181"]);
            expect(past.diagnostics.errors).eqls([]);

            // past each though they pick different numbers
            const pastBoth = await setUp(
                doenetML("4").replace(
                    `<else><select name="h" numToSelect="2">`,
                    `<else><select name="h" numToSelect="3"><option><math name="x">6</math></option>`,
                ),
            );
            expect(await pastBoth.text()).eq("＿");
            expect(pastBoth.diagnostics.errors).eqls([]);
            expect(pastBoth.diagnostics.warnings.map((e) => e.message)).eqls([
                "`$h[4].x`: the `<select>` made only 3 picks.",
            ]);

            const within = await setUp(doenetML("2"));
            expect(["2", "4"]).toContain(await within.text());
            expect([
                ...within.diagnostics.warnings,
                ...within.diagnostics.errors,
            ]).eqls([]);
        });

        it("a property after a name of different types in the branches is an error, though a component has its name", async () => {
            const doenetML = (reference: string, elseTag = "text") => `
<text name="value">v</text>
<conditionalContent>
    <case condition="$b"><math name="x">1</math></case>
    <else><${elseTag} name="x">2</${elseTag}></else>
</conditionalContent>
<p name="p">${reference}</p>`;
            const message =
                "`$x.value` can't be used: `x` is a `<math>` in one case of the `<conditionalContent>` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.";
            const bare = await setUp(doenetML("[$x.value]"));
            expect(await bare.text()).eq("[]");
            expect(bare.diagnostics.errors.map((w) => w.message)).eqls([
                message,
            ]);

            const onTag = await setUp(doenetML(`<text extend="$x.value"/>`));
            expect(await onTag.text()).eq("");
            expect(onTag.diagnostics.errors.map((w) => w.message)).eqls([
                message,
            ]);

            // and when no component has its name
            const unnamed = (reference: string) =>
                doenetML(reference).replace(`<text name="value">v</text>`, "");
            const bareUnnamed = await setUp(unnamed("[$x.value]"));
            expect(await bareUnnamed.text()).eq("[]");
            expect(bareUnnamed.diagnostics.errors.map((w) => w.message)).eqls([
                message,
            ]);
            const onTagUnnamed = await setUp(
                unnamed(`<text extend="$x.value"/>`),
            );
            expect(await onTagUnnamed.text()).eq("");
            expect(onTagUnnamed.diagnostics.errors.map((w) => w.message)).eqls([
                message,
            ]);

            const same = await setUp(doenetML("[$x.value]", "math"));
            expect(await same.text()).eq("[2]");
            expect([
                ...same.diagnostics.warnings,
                ...same.diagnostics.errors,
            ]).eqls([]);
        });

        it("a name that is a number in one case and a math in another is one type, the widest (#2781 decision 2)", async () => {
            // Integer, number and math are one type, read as the widest present
            // (LISTS-2.5), for a lone value as for a collection of them:
            // bare, on a tag, and its property, following the case shown
            for (const [caseX, elseX] of [
                [`<number name="x">2.5</number>`, `<math name="x">y</math>`],
                [`<math name="x">y</math>`, `<number name="x">2.5</number>`],
            ]) {
                const { text, toggle, diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b">${caseX}</case>
    <else>${elseX}</else>
</conditionalContent>
<p name="p">[$cc.x]|[$x]|<math extend="$cc.x"/>|<number extend="$x"/>|[$x.value]|<math>2$cc.x</math></p>`);
                const shows = async (b: boolean) => {
                    await toggle(b);
                    const shown = (b ? caseX : elseX).includes("2.5")
                        ? "[2.5]|[2.5]|2.5|2.5|[2.5]|2 * 2.5"
                        : "[y]|[y]|y|NaN|[y]|2 y";
                    expect(await text()).eq(shown);
                };
                await shows(false);
                await shows(true);
                await shows(false);
                expect([...diagnostics.warnings, ...diagnostics.errors]).eqls(
                    [],
                );
            }

            // a number beside a text stays two types, bare and on a tag
            const { diagnostics } = await setUp(`
<conditionalContent name="cc">
    <case condition="$b"><number name="x">1</number></case>
    <else><text name="x">a</text></else>
</conditionalContent>
<p name="p">[$cc.x]<number extend="$cc.x"/></p>`);
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0094",
                "doenet-e0094",
            ]);
        });

        it("a name that is an integer in one case and a number in another is one type, its property too (LISTS-2.5)", async () => {
            // Integer, number and math are one type (LISTS-2.5, #2781
            // decision 2): `x` and its `value` work bare and on any of those
            // tags, and follow the case shown.
            const doenetML = (reference: string, named = "") => `${named}
<conditionalContent name="cc">
    <case condition="$b"><integer name="x">1</integer></case>
    <else><number name="x">2.5</number></else>
</conditionalContent>
<p name="p">${reference}</p>`;
            const tags = `<number extend="$x"/>|<number extend="$x.value"/>|<number extend="$cc.x.value"/>|[$x.value]|<math extend="$x.value"/>|<math extend="$x"/>`;
            for (const named of ["", `<text name="value">v</text>`]) {
                const { text, toggle, diagnostics } = await setUp(
                    doenetML(tags, named),
                );
                expect(await text()).eq("2.5|2.5|2.5|[2.5]|2.5|2.5");
                await toggle(true);
                expect(await text()).eq("1|1|1|[1]|1|1");
                await toggle(false);
                expect(await text()).eq("2.5|2.5|2.5|[2.5]|2.5|2.5");
                expect([...diagnostics.warnings, ...diagnostics.errors]).eqls(
                    [],
                );
            }

            // with no else, it can be absent, so is missing while no case is
            // active (VALUES-1.2)
            const noElse = await setUp(
                doenetML(`<number extend="$x.value"/>`).replace(
                    `<else><number name="x">2.5</number></else>`,
                    `<case condition="true"><number name="x">2.5</number></case>`,
                ),
            );
            expect(await noElse.text()).eq("2.5");
            expect([
                ...noElse.diagnostics.warnings,
                ...noElse.diagnostics.errors,
            ]).eqls([]);
        });

        it("a name after a tag made from a container, not a composite, is its property", async () => {
            // `m` is a math, so `$m.value` is its value, though a component
            // is named `value`, not a name in the branches of `s`
            const doenetML = (tag: string) => `
<text name="value">v</text>
<select name="s">
    <option><math>2</math></option>
    <option><math>2</math></option>
</select>
<${tag} name="m" extend="$s"/>
<p name="p">[$m.value]</p>`;
            const { text, diagnostics } = await setUp(doenetML("math"));
            expect(await text()).eq("[2]");
            expect([...diagnostics.warnings, ...diagnostics.errors]).eqls([]);

            // a group holds what it copies, so the name is in the branches
            const group = await setUp(doenetML("group"));
            expect(await group.text()).eq("[]");
            expect(codes(group.diagnostics.errors)).eqls(["doenet-e0093"]);
        });

        it("a select picks one for its names only when numToSelect is written as 1", async () => {
            // `01` picks one, but its names are private, as the resolver
            // reads it: the else has no visible `x`
            const { text, diagnostics } = await setUp(`
<conditionalContent>
    <case condition="$b"><math name="x">1</math></case>
    <else><select numToSelect="01"><option><math name="x">2</math></option></select></else>
</conditionalContent>
<p name="p">[$x]</p>`);
            expect(await text()).eq("[]");
            expect(diagnostics.errors.map((w) => w.message)).eqls([
                "`$x` can't be used: the `<else>` of the `<conditionalContent>` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.",
            ]);
        });
    },
);
