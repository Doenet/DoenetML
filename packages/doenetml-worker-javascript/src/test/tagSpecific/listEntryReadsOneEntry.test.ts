import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    getDiagnosticsBesideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import { principle } from "../principles/principle";
import { updateMathInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/** Load `doenetML` and return the text of each of `names`, and the diagnostics. */
async function textsOf(doenetML: string, names: string[]) {
    const { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    async function texts() {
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
    // the deprecation of each typed list tag written is checked apart
    const diagnostics = getDiagnosticsBesideTypedListTagDeprecations(
        core,
        doenetML,
    );
    return {
        core,
        resolvePathToNodeIdx,
        texts,
        errors: diagnostics.errors.map((error: any) => error.code),
        warnings: diagnostics.warnings.map((warning: any) => warning.code),
    };
}

/**
 * An index into a list reads one entry, and what decides where that entry
 * is: the children before it whose count of entries can vary (NAMES-1.7,
 * Doenet/DoenetML#2685). So an entry may read another entry of its own
 * list, as it could in 0.7. Real cycles are still errors; those are in
 * `diagnostics/circularReferences.test.ts`.
 */
describe("An entry reading another entry of its own list @group4", async () => {
    it(
        "a number reading the entry before it (#2685)",
        { tags: principle("NAMES-1.7") },
        async () => {
            const { texts, errors, warnings } = await textsOf(
                `<numberList name="L">
  <number>3</number>
  <number>$L[1]+1</number>
</numberList>
<p name="p">$L</p>`,
                ["p"],
            );
            expect(errors).eqls([]);
            expect(warnings).eqls([]);
            expect(await texts()).eqls({ p: "3, 4" });
        },
    );

    it("an allocation made one stratum at a time, from an input", async () => {
        // the shape of the activity #2685 was found in
        const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
            `<mathInput name="mi" prefill="20"/>
<number name="numSamples">$mi</number>
<numberList name="popSizeSort">5 8 30 40</numberList>
<numberList name="alloc">
  <number>round(min(0.8$numSamples, $popSizeSort[1]))</number>
  <number>round(min(0.9$numSamples-$alloc[1], $popSizeSort[2]))</number>
  <number>round(min(0.95$numSamples-$alloc[1]-$alloc[2], $popSizeSort[3]))</number>
  <number>$numSamples-$alloc[1]-$alloc[2]-$alloc[3]</number>
</numberList>
<p name="p">$alloc</p>
<p name="q">$alloc[4]</p>`,
            ["p", "q"],
        );
        expect(errors).eqls([]);
        expect(await texts()).eqls({ p: "5, 8, 6, 1", q: "1" });
        await updateMathInputValue({
            latex: "40",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await texts()).eqls({ p: "5, 8, 25, 2", q: "2" });
    });

    it(
        "a reference among the children reading an earlier entry, in each list",
        { tags: principle("NAMES-1.7") },
        async () => {
            const { texts, errors } = await textsOf(
                `<mathList name="m">1 $m[1]</mathList>
<numberList name="n">$n[2] 5</numberList>
<textList name="t">a $t[1]</textList>
<booleanList name="b">true $b[1]</booleanList>
<p name="pm">$m</p><p name="pn">$n</p><p name="pt">$t</p><p name="pb">$b</p>`,
                ["pm", "pn", "pt", "pb"],
            );
            expect(errors).eqls([]);
            expect(await texts()).eqls({
                pm: "1, 1",
                pn: "5, 5",
                pt: "a, a",
                pb: "true, true",
            });
        },
    );

    it(
        "an entry past the end, among entries that are one each, is a blank",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
                `<numberList name="n">1 $n[1] $n[9]</numberList><p name="p">$n</p>`,
                ["p"],
            );
            expect(errors).eqls([]);
            expect(await texts()).eqls({ p: "1, 1, ＿" });
            // missing, by the reference's own `valueMissing`
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .entriesMissing,
            ).eqls([false, false, true]);
        },
    );

    it(
        "two lists, each reading an entry of the other",
        { tags: principle("NAMES-1.7") },
        async () => {
            const { texts, errors } = await textsOf(
                `<numberList name="a">1 $b[1]</numberList><numberList name="b">2 $a[1]</numberList><p name="p">$a; $b</p>`,
                ["p"],
            );
            expect(errors).eqls([]);
            expect(await texts()).eqls({ p: "1, 2; 2, 1" });
        },
    );

    it("each entry is shown with its own display settings", async () => {
        const { texts, errors } = await textsOf(
            `<numberList name="L" displayDigits="2"><number displayDigits="5">pi</number><number>$L[1]+1</number></numberList>
<p name="p">$L</p><p name="q">$L[1]</p><p name="r">$L[2]</p>`,
            ["p", "q", "r"],
        );
        expect(errors).eqls([]);
        expect(await texts()).eqls({ p: "3.1416, 4.1", q: "3.1416", r: "4.1" });
    });

    it(
        "an entry reading a fixed entry is fixed as its source is",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
                `<mathList name="L"><math fixed>1</math>$L[1] <math>2</math></mathList><p name="p">$L</p>`,
                ["p"],
            );
            expect(errors).eqls([]);
            expect(await texts()).eqls({ p: "1, 1, 2" });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("L")].stateValues
                    .entryFixed,
            ).eqls([true, true, false]);
        },
    );

    it("an entry follows a change to the entry it reads", async () => {
        const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
            `<numberList name="L"><number>3</number><number>$L[1]+1</number></numberList>
<mathInput name="mi" bindValueTo="$L[1]"/>
<p name="p">$L</p>`,
            ["p"],
        );
        expect(errors).eqls([]);
        await updateMathInputValue({
            latex: "7",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await texts()).eqls({ p: "7, 8" });
    });

    it("a sort or a shuffle of points gives each entry's fixed, held whole", async () => {
        // their class is chosen by the type of the entries, and a list of
        // points holds `entryFixed` as one value (`listEntrySettingsPerEntry`)
        const { texts, errors, warnings } = await textsOf(
            `<sort name="s"><point fixed>(3,4)</point><point>(1,2)</point></sort>
<shuffle name="h"><point fixed>(3,4)</point></shuffle>
<p name="p">$s[1].fixed $s[2].fixed $h[1].fixed</p>`,
            ["p"],
        );
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
        expect(await texts()).eqls({ p: "false true true" });
    });
});

/**
 * A name or property after an index into a list is the entry's own (LISTS-2.3):
 * `$g[2].list` is what `.list` gives of the entry written alone (#2684).
 */
describe("An array property after an index into a list @group4", async () => {
    it(
        "is the entry's, as of the entry written alone (#2684)",
        { tags: principle("LISTS-2.3") },
        async () => {
            const properties = [
                "list",
                "list[2]",
                "list[3]",
                "list[0]",
                "list[2][1]",
                "vector",
                "vector[2]",
                "x",
                "numListItems",
            ];
            for (const property of properties) {
                const entry = await textsOf(
                    `<mathList name="g"><math>(1,2)</math><math>(3,4)</math></mathList><p name="a">$g[2].${property}</p>`,
                    ["a"],
                );
                const alone = await textsOf(
                    `<math name="w">(3,4)</math><p name="a">$w.${property}</p>`,
                    ["a"],
                );
                expect(await entry.texts(), property).eqls(await alone.texts());
                expect(entry.warnings, property).eqls(alone.warnings);
            }
        },
    );

    it(
        "the items of an entry, read as a list, as numbers and summed",
        { tags: principle("LISTS-2.3") },
        async () => {
            const { texts, errors, warnings } = await textsOf(
                `<mathList name="g"><math>(1,2)</math><math>(3,4)</math></mathList>
<p name="a">$g[2].list</p>
<p name="b">$g[2].list[2]</p>
<numberList name="cl">$g[1].list $g[2].list</numberList><p name="c">$cl</p>
<p name="d"><sum>$g[1].list[1] $g[2].list[1]</sum></p>
<p name="e">$cl.numItems</p>`,
                ["a", "b", "c", "d", "e"],
            );
            expect(errors).eqls([]);
            expect(warnings).eqls([]);
            expect(await texts()).eqls({
                a: "3, 4",
                b: "4",
                c: "1, 2, 3, 4",
                d: "4",
                e: "4",
            });
        },
    );

    it(
        "an item of an entry, read as a list, is written back to the entry",
        { tags: principle("LISTS-2.3") },
        async () => {
            const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
                `<mathList name="g"><math>(1,2)</math><math>(3,4)</math></mathList>
<mathInput name="mi" bindValueTo="$g[2].list[1]"/>
<p name="p">$g</p>`,
                ["p"],
            );
            expect(errors).eqls([]);
            await updateMathInputValue({
                latex: "9",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await texts()).eqls({ p: "(1, 2), (9, 4)" });
        },
    );

    it(
        "an attribute made from the items of an entry",
        { tags: [...principle("LISTS-2.3"), "internal"] },
        async () => {
            // as `numInCategories` of the sampler in the activity #2684 was found in
            const { core, resolvePathToNodeIdx, errors } = await textsOf(
                `<mathList name="g"><math>(2,3,4)</math></mathList>
<sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="$g[1].list" numDraws="5"/>`,
                [],
            );
            expect(errors).eqls([]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sampler =
                stateVariables[await resolvePathToNodeIdx("s")].stateValues;
            expect(sampler.numInCategories).eqls([2, 3, 4]);
            const sampled = sampler.sampledValues as number[];
            expect(sampled).toHaveLength(3);
            expect(sampled.reduce((a, b) => a + b, 0)).eq(5);
        },
    );

    it(
        "a row, a column or an entry of the entry read as a matrix, as of the entry written alone (#2699)",
        { tags: principle("LISTS-2.3") },
        async () => {
            const properties = [
                "matrix[1]",
                "matrix[2]",
                "matrix[3]",
                "matrix[2][1]",
                "matrix[1][3]",
                "columns[2]",
                "rows[1]",
            ];
            for (const value of [
                "3",
                "(3,4)",
                "\\begin{bmatrix}1&2\\\\3&4\\end{bmatrix}",
            ]) {
                for (const property of properties) {
                    const entry = await textsOf(
                        `<mathList name="g"><math>1</math><math format="latex">${value}</math></mathList><p name="a">$g[2].${property}</p>`,
                        ["a"],
                    );
                    const alone = await textsOf(
                        `<math name="w" format="latex">${value}</math><p name="a">$w.${property}</p>`,
                        ["a"],
                    );
                    expect(await entry.texts(), `${value} ${property}`).eqls(
                        await alone.texts(),
                    );
                    expect(entry.warnings, `${value} ${property}`).eqls(
                        alone.warnings,
                    );
                }
            }
        },
    );

    it("a row or an entry of the entry read as a matrix is read only", async () => {
        // unlike the same property of a `<math>` written alone, which an
        // input bound to it changes; each value is of the property's shape
        const matrix = "\\begin{bmatrix}1&2\\\\3&4\\end{bmatrix}";
        for (const [property, latex] of [
            ["matrix[1][1]", "9"],
            ["matrix[1]", "\\begin{bmatrix}9&8\\end{bmatrix}"],
            ["matrix", "\\begin{bmatrix}9&8\\\\7&6\\end{bmatrix}"],
        ]) {
            for (const [doenetML, changes] of [
                [
                    `<mathList name="g"><math>1</math><math format="latex">${matrix}</math></mathList>
<mathInput name="mi" bindValueTo="$g[2].${property}"/>
<p name="p">$g</p>`,
                    false,
                ],
                [
                    `<math name="g" format="latex">${matrix}</math>
<mathInput name="mi" bindValueTo="$g.${property}"/>
<p name="p">$g</p>`,
                    true,
                ],
            ] as const) {
                const { core, resolvePathToNodeIdx, texts, errors } =
                    await textsOf(doenetML, ["p", "mi"]);
                expect(errors, property).eqls([]);
                const before = await texts();
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
                const after = await texts();
                if (changes) {
                    expect(after.p, property).not.eq(before.p);
                } else {
                    expect(after, property).eqls(before);
                }
            }
        }
    });

    it(
        "a property the entry doesn't have names nothing, as on the entry written alone (#2699) (DIAGNOSTICS-2.1)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.7"),
                "changed",
            ],
        },
        async () => {
            // On the entry written alone, the DoenetML proves it names nothing:
            // the error at load, in its place (DIAGNOSTICS-2.7). After an index, the load
            // check doesn't yet follow the entry's type, so it is the warning
            // still (#2674 lists it as remaining).
            for (const property of ["xs", "Text", "nothing"]) {
                const entry = await textsOf(
                    `<mathList name="g"><math>1</math><math>3</math></mathList><p name="a">$g[2].${property}</p>`,
                    ["a"],
                );
                const alone = await textsOf(
                    `<math name="w">3</math><p name="a">$w.${property}</p>`,
                    ["a"],
                );
                expect(await entry.texts(), property).eqls({ a: "＿" });
                expect(entry.warnings, property).eqls(["doenet-w0104"]);
                expect(await alone.texts(), property).eqls({ a: "" });
                expect(alone.warnings, property).eqls([]);
                expect(alone.errors, property).eqls(["doenet-e0106"]);
            }
        },
    );

    it(
        "an index after a property of an entry is what it is on a point (B18, NAMES-1.3) (LISTS-1.2)",
        { tags: [...principle("LISTS-1.2"), "changed"] },
        async () => {
            // `coords[1]` named nothing on both (B18), and is now the first
            // coordinate on both (NAMES-1.3)
            for (const property of [
                "coords[1]",
                "coords[3]",
                "coords[1][1]",
                "xs[0]",
                "xs[2]",
                "coords",
            ]) {
                const entry = await textsOf(
                    `<pointList name="g">(1,2) (3,4)</pointList><p name="a">$g[2].${property}</p>`,
                    ["a"],
                );
                const alone = await textsOf(
                    `<point name="w">(3,4)</point><p name="a">$w.${property}</p>`,
                    ["a"],
                );
                expect(await entry.texts(), property).eqls(await alone.texts());
                expect(entry.warnings, property).eqls(alone.warnings);
                if (property === "coords[1]") {
                    expect(await entry.texts()).eqls({ a: "3" });
                    expect(entry.warnings).eqls([]);
                }
            }
        },
    );
});

/**
 * The entries an index decides at load, beyond #2696 (Doenet/DoenetML#2699):
 * a `<textList>` or `<booleanList>` holding a `<sequence>` is held to NAMES-1.7 as
 * a `<mathList>` is, a reference to a property is counted by the type of its
 * value (TYPES-2.3), and an index not written as a number into a list is one
 * entry of it.
 */
describe("Entries counted at load, and lists holding a list @group4", async () => {
    it("an entry beside a sequence may read a piece of text before it, in each list", async () => {
        const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
            `<mathInput name="mi" prefill="2"/>
<textList name="t">a <text>$t[1]</text> <sequence type="letters" length="$mi"/></textList>
<numberList name="n">3 <number>$n[1]+1</number><sequence length="$mi"/></numberList>
<p name="pt">$t</p><p name="pn">$n</p>`,
            ["pt", "pn"],
        );
        expect(errors).eqls([]);
        expect(await texts()).eqls({ pt: "a, a, a, b", pn: "3, 4, 1, 2" });
        for (const latex of ["3", "0"]) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
        }
        expect(await texts()).eqls({ pt: "a, a", pn: "3, 4" });
    });

    it("a reference to a property is one entry, of its type", async () => {
        const { core, resolvePathToNodeIdx, texts, errors, warnings } =
            await textsOf(
                `<mathInput name="mi" prefill="3"/>
<point name="P">($mi, 4)</point>
<numberList name="L">$P.x <number>$L[1]+1</number></numberList>
<text name="s">hi</text>
<textList name="T">$s.value <text>$T[1]</text></textList>
<p name="p">$L</p><p name="q">$T</p>`,
                ["p", "q"],
            );
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
        expect(await texts()).eqls({ p: "3, 4", q: "hi, hi" });
        await updateMathInputValue({
            latex: "7",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await texts()).eqls({ p: "7, 8", q: "hi, hi" });
    });

    it("an index not written as a number is one entry of the list", async () => {
        const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
            `<mathInput name="mi" prefill="1"/>
<numberList name="o">5 6</numberList>
<numberList name="L">$o[$mi] <number>$L[1]+1</number></numberList>
<p name="p">$L</p>`,
            ["p"],
        );
        expect(errors).eqls([]);
        expect(await texts()).eqls({ p: "5, 6" });
        for (const [latex, p] of [
            ["2", "6, 7"],
            ["5", "＿, ＿"],
            ["1", "5, 6"],
        ]) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await texts(), latex).eqls({ p });
        }
    });
});

/**
 * A math whose value is a list is merged into the list (LISTS-1.7), so a
 * `<math>` among the children may be several entries. The list places an
 * entry by the counts of the children before it, read from how each is
 * written where that says it, not from their values (NAMES-1.7 at run time,
 * Doenet/DoenetML#2699 item 3): `<math>$l[1]+1</math>` is one entry whatever
 * its value, so it may read an earlier entry. An entry of a list among the
 * children is read alone, with the counts of the children before it.
 */
describe("A list placing an entry by the counts of the children before it @group4", async () => {
    it("a math reading the entry before it, in a math list and a number list (#2678)", async () => {
        const { texts, errors, warnings } = await textsOf(
            `<mathList name="l"><math>3</math><math simplify>$l[1]+1</math></mathList>
<numberList name="n"><number>3</number><math>$n[1]+1</math> 7</numberList>
<mathList name="m"><math>3</math><math>$m[1]+1</math></mathList>
<p name="pl">$l</p><p name="pn">$n</p><p name="pm">$m</p>`,
            ["pl", "pn", "pm"],
        );
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
        // a math is not simplified unless it says so, as written alone
        expect(await texts()).eqls({
            pl: "3, 4",
            pn: "3, 4, 7",
            pm: "3, 3 + 1",
        });
    });

    // A math is one entry whatever its value, so its value decides where
    // no entry is, and it may read an entry after it too (option D, which
    // amends NAMES-1.7's "a `<math>` child reading an entry after it").
    it(
        "a math reading an entry after it is not a cycle, as a math is one entry",
        { tags: principle("NAMES-1.7") },
        async () => {
            const { texts, errors } = await textsOf(
                `<mathList name="l"><math simplify>$l[2]+1</math><math>5</math></mathList>
<numberList name="n"><math>$n[2]+1</math><number>5</number></numberList>
<p name="pl">$l</p><p name="pn">$n</p>`,
                ["pl", "pn"],
            );
            expect(errors).eqls([]);
            expect(await texts()).eqls({ pl: "6, 5", pn: "6, 5" });
        },
    );

    it(
        "two maths, each reading the other's entry, are a cycle",
        { tags: principle("NAMES-1.7") },
        async () => {
            const { errors } = await textsOf(
                `<mathList name="l"><math>$l[2]+1</math><math>$l[1]</math></mathList>`,
                [],
            );
            expect(errors.length).toBeGreaterThan(0);
            expect(errors.every((code) => code === "doenet-e0005")).toBe(true);
        },
    );

    it(
        "an entry after a sequence, a nested list or a repeat may read an entry before them",
        { tags: principle("NAMES-1.7") },
        async () => {
            const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
                `<mathInput name="k" prefill="2"/>
<numberList name="s"><number>1</number><sequence length="$k"/><number>$s[1]+5</number></numberList>
<textList name="t"><text>z</text><sequence type="letters" length="$k"/> <text>$t[1]</text></textList>
<mathList name="m"><math>1</math><mathList><math>2</math><math>3</math></mathList><math simplify>$m[1]+7</math></mathList>
<numberList name="r"><number>1</number><repeat for="1 2" valueName="v"><number>$v</number></repeat><number>$r[1]+5</number></numberList>
<p name="ps">$s</p><p name="pt">$t</p><p name="pm">$m</p><p name="pr">$r</p>
<p name="last">$s[4] $t[4] $m[4] $r[4]</p>`,
                ["ps", "pt", "pm", "pr", "last"],
            );
            expect(errors).eqls([]);
            expect(await texts()).eqls({
                ps: "1, 1, 2, 6",
                pt: "z, a, b, z",
                pm: "1, 2, 3, 8",
                pr: "1, 1, 2, 6",
                last: "6 z 8 6",
            });
            // the sequences change their counts, which place the entry after them
            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("k"),
                core,
            });
            expect((await texts()).ps).eq("1, 1, 2, 3, 6");
            expect((await texts()).pt).eq("z, a, b, c, z");
            await updateMathInputValue({
                latex: "0",
                componentIdx: await resolvePathToNodeIdx("k"),
                core,
            });
            expect((await texts()).ps).eq("1, 6");
            expect((await texts()).pt).eq("z, z");
        },
    );

    it("an entry a sequence after it gives, while the sequence is empty, then as it grows", async () => {
        // Doenet/DoenetML#2699 items 1 and 3: it read every child before, so
        // the document stopped when the sequence grew
        const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
            `<mathInput name="k" prefill="0"/>
<numberList name="l">1 <number>$l[3]</number> <sequence length="$k"/></numberList>
<textList name="t">a <text>$t[3]</text> <sequence type="letters" length="$k"/></textList>
<p name="pl">$l</p><p name="pt">$t</p>`,
            ["pl", "pt"],
        );
        expect(errors).eqls([]);
        expect(await texts()).eqls({ pl: "1, ＿", pt: "a, ＿" });
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("k"),
            core,
        });
        expect(await texts()).eqls({ pl: "1, 1, 1, 2", pt: "a, a, a, b" });
    });

    // A math is one value, so a math whose value is a list (`2, 3`) is one
    // entry, never merged into several (option D), and a value written to
    // that entry goes to the math whole.
    // (A written `<math>` can't hold a list, `doenet-e0098`, LISTS-1.7: a math
    // whose value is a list is computed, here by an operator, which takes
    // no write.)
    it("a math whose value is a list is one entry, among other children", async () => {
        const { texts, errors } = await textsOf(
            `<convertSetToList name="m">{2, 3}</convertSetToList>
<mathList name="l"><math>1</math>$m<math simplify>$l[1]+5</math></mathList>
<p name="p">$l</p><p name="q">$l[3]</p><p name="r">$l[2]</p><p name="n">$l.numItems</p>`,
            ["p", "q", "r", "n"],
        );
        expect(errors).eqls([]);
        expect(await texts()).eqls({
            p: "1, 2, 3, 6",
            q: "6",
            r: "2, 3",
            n: "3",
        });
    });

    // A math input given `1, 2` holds one value that is a list, which is one
    // entry of a list holding the input, for now (option D): the input
    // decides nothing about where the entries after it are, so an entry
    // after it may read one before it, and an input may start from an
    // entry of the list that holds it.
    it("a math input given a list is one entry", async () => {
        const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
            `<mathList name="l"><math>1</math>$mi<math simplify>$l[1]+5</math></mathList>
<mathInput name="mi" prefill="$l[1]"/>
<p name="p">$l</p><p name="q">$l[3]</p><p name="n">$l.numItems</p>`,
            ["p", "q", "n"],
        );
        expect(errors).eqls([]);
        expect(await texts()).eqls({ p: "1, 1, 6", q: "6", n: "3" });
        await updateMathInputValue({
            latex: "7,8",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        // a plain `<mathInput>` takes one value, so a list typed in it is
        // refused (LISTS-1.7): the input is blank, one entry still
        expect(await texts()).eqls({ p: "1, ＿, 6", q: "6", n: "3" });
    });
});

/**
 * A list of points or vectors reads each entry's settings entry by entry
 * too (Doenet/DoenetML#2699 item 4), so a point or vector among its children
 * may read a coordinate of another entry (NAMES-1.7).
 */
describe("Point and vector lists read one entry @group4", async () => {
    it("a point reading a coordinate of the point before it", async () => {
        const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
            `<pointList name="pl"><point>(1,2)</point><point>(<math>$pl[1].x</math>, 5)</point><point>($pl[2].y, $pl[1].y)</point></pointList>
<p name="p">$pl</p>
<mathInput name="mi" bindValueTo="$pl[1].x"/>`,
            ["p"],
        );
        expect(errors).eqls([]);
        expect(await texts()).eqls({ p: "(1, 2), (1, 5), (5, 2)" });
        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await texts()).eqls({ p: "(4, 2), (4, 5), (5, 2)" });
    });

    it("a vector reading a coordinate of the vector before it", async () => {
        const { core, resolvePathToNodeIdx, texts, errors } = await textsOf(
            `<vectorList name="vl"><vector>(1,2)</vector><vector>(<math>$vl[1].x</math>, 5)</vector></vectorList>
<p name="p">$vl</p>
<mathInput name="mi" bindValueTo="$vl[1].x"/>`,
            ["p"],
        );
        expect(errors).eqls([]);
        expect(await texts()).eqls({ p: "(1, 2), (1, 5)" });
        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await texts()).eqls({ p: "(4, 2), (4, 5)" });
    });

    it(
        "a point reading a coordinate of itself is a cycle",
        { tags: principle("NAMES-1.7") },
        async () => {
            const { errors } = await textsOf(
                `<pointList name="pl"><point>(<math>$pl[1].y</math>, 5)</point></pointList>`,
                [],
            );
            expect(errors).eqls(["doenet-e0005"]);
        },
    );
});
