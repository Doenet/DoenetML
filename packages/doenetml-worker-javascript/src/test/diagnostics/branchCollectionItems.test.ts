import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { besideTypedListTagDeprecations } from "../utils/diagnostics";
import { setListFormsEnabled } from "../../utils/dast/listForms";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/** One cause, one diagnostic: a `<collect>` with no `componentType`. */
const DIAG4 = { tags: principle("DIAGNOSTICS-2.4") };

/**
 * A name the branches of a `<conditionalContent>` or a one-pick `<select>`
 * declare as collections is a collection of one type of item in every
 * branch (CHOICES-1.5): items of different types are an error
 * (`doenet-e0094`), at load, in the bare form and in the tag form alike
 * (REFERENCES-1.2, CHOICES-1.5), and a type that can't be read at load is a warning
 * (`doenet-w0224`), never a false error (DIAGNOSTICS-2.7). An iteration that isn't one
 * component is a collection of iterations, and a chooser in a branch stands
 * for what it shows (LISTS-1.3). Each document is loaded with and without list
 * forms (LISTS-2.2).
 */

type Result = { texts: Record<string, string>; diagnostics: string[] };

async function load(
    doenetML: string,
    names: string[],
    { asLists = true } = {},
): Promise<Result> {
    setListFormsEnabled(asLists);
    try {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: Record<string, string> = {};
        for (const name of names) {
            const component = stateVariables[await resolvePathToNodeIdx(name)];
            texts[name] =
                component.componentType === "_error"
                    ? "(error)"
                    : String(
                          component.stateValues.text ??
                              component.stateValues.value,
                      );
        }
        const diagnostics = besideTypedListTagDeprecations(
            core.core.diagnostics,
            doenetML,
        )
            .filter((d: any) => !d.code?.startsWith("doenet-a"))
            .map((d: any) => `${d.type} ${d.code}`)
            .sort();
        return { texts, diagnostics };
    } finally {
        setListFormsEnabled(true);
    }
}

/** Loaded with and without list forms, each giving `expected`. */
async function expectBoth(doenetML: string, names: string[], expected: Result) {
    for (const asLists of [true, false]) {
        expect(await load(doenetML, names, { asLists })).toEqual(expected);
    }
}

const group = `<group name="g"><math>1</math><math>2</math></group>`;

/** A `<conditionalContent>` `cc` whose two cases hold `first` and `second`. */
function cc(first: string, second: string) {
    return `<conditionalContent name="cc"><case condition="true">${first}</case><else>${second}</else></conditionalContent>`;
}

describe("an item type that can't be read at load is a warning", () => {
    it(
        "a collect with no componentType beside a list of maths",
        DIAG4,
        async () => {
            await expectBoth(
                group +
                    cc(
                        `<collect name="x" from="$g"/>`,
                        `<mathList name="x">1 2</mathList>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
                ["p"],
                // a `<collect>` with no `componentType` collects nothing, its
                // own warning, which the branch check defers to (DIAGNOSTICS-2.4)
                {
                    texts: { p: "" },
                    diagnostics: ["warning doenet-w0252"],
                },
            );
        },
    );

    it("two collects with no componentType", DIAG4, async () => {
        await expectBoth(
            group +
                cc(
                    `<collect name="x" from="$g"/>`,
                    `<collect name="x" from="$g"/>`,
                ) +
                `<p name="p">$cc.x</p>`,
            ["p"],
            // a `<collect>` with no `componentType` collects nothing: a
            // warning at each (DIAGNOSTICS-2.4)
            {
                texts: { p: "" },
                diagnostics: ["warning doenet-w0252", "warning doenet-w0252"],
            },
        );
    });

    it(
        "a collect beside a math is still an error: one is no collection",
        { tags: principle("DIAGNOSTICS-2.4", "DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                group +
                    cc(
                        `<collect name="x" from="$g"/>`,
                        `<math name="x">1</math>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
                ["p"],
                // (and the collect's own warning, a cause of its own)
                {
                    texts: { p: "" },
                    diagnostics: ["error doenet-e0094", "warning doenet-w0252"],
                },
            );
        },
    );

    it(
        "one in a nested case does not hide items of another type",
        { tags: principle("DIAGNOSTICS-2.4", "DIAGNOSTICS-2.7") },
        async () => {
            // the nested `<conditionalContent>` holds repeats of an unreadable
            // type and of maths; the maths still differ from the texts
            const unreadable = `<repeat name="x" for="$q" valueName="v">$v</repeat>`;
            const maths = `<repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat>`;
            await expectBoth(
                group +
                    `<collect name="q" from="$g"/>` +
                    cc(
                        `<conditionalContent><case condition="true">${unreadable}</case><else>${maths}</else></conditionalContent>`,
                        `<textList name="x">a</textList>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
                ["p"],
                {
                    texts: { p: "" },
                    diagnostics: ["error doenet-e0094", "warning doenet-w0252"],
                },
            );
        },
    );

    it("one two cases deep is still a warning", DIAG4, async () => {
        const inner = (a: string, b: string) =>
            `<conditionalContent><case condition="true">${a}</case><else>${b}</else></conditionalContent>`;
        await expectBoth(
            group +
                cc(
                    inner(
                        inner(
                            `<collect name="x" from="$g"/>`,
                            `<textList name="x">a</textList>`,
                        ),
                        `<textList name="x">b</textList>`,
                    ),
                    `<textList name="x">c</textList>`,
                ) +
                `<p name="p">$cc.x</p>`,
            ["p"],
            // the collect's own warning (DIAGNOSTICS-2.4)
            { texts: { p: "" }, diagnostics: ["warning doenet-w0252"] },
        );
    });

    it("a property of the collection itself says nothing", DIAG4, async () => {
        await expectBoth(
            group +
                cc(
                    `<collect name="x" from="$g"/>`,
                    `<mathList name="x">1 2</mathList>`,
                ) +
                `<p name="p">$cc.x.numItems</p>`,
            ["p"],
            // but for the collect's own warning
            { texts: { p: "0" }, diagnostics: ["warning doenet-w0252"] },
        );
    });
});

/**
 * The `doenet-w0224` and `doenet-w0252` warnings `doenetML` gives, as code
 * and message.
 */
async function collectMessages(doenetML: string) {
    const { core } = await createTestCore({ doenetML });
    return core.core.diagnostics
        .filter((d: any) => ["doenet-w0224", "doenet-w0252"].includes(d.code))
        .map((d: any) => `${d.code}: ${d.message}`);
}

/** The messages of the `doenet-w0224` warnings `doenetML` gives. */
async function unreadableMessages(doenetML: string) {
    const { core } = await createTestCore({ doenetML });
    return core.core.diagnostics
        .filter((d: any) => d.code === "doenet-w0224")
        .map((d: any) => String(d.message));
}

describe("what the warning suggests makes the items readable", () => {
    // a `<repeat>` over a `<collect>` with no `componentType`, whose value
    // `$v` has no type the load reads
    const collect = `<collect name="q" from="$g"/>`;
    const repeatOfValue = (type = "") =>
        `<repeat name="x" for="$q" valueName="v"${type}>$v</repeat>`;

    it(
        "a repeat's written type types its value, which clears it",
        DIAG4,
        async () => {
            await expectBoth(
                group +
                    collect +
                    cc(
                        repeatOfValue(` type="math"`),
                        `<mathList name="x">1 2</mathList>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
                ["p"],
                // a `<collect>` with no `componentType` collects nothing (its
                // own warning)
                { texts: { p: "" }, diagnostics: ["warning doenet-w0252"] },
            );
        },
    );

    it(
        "a repeat's written type that differs from another branch is an error",
        { tags: principle("DIAGNOSTICS-2.4", "DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                group +
                    collect +
                    cc(
                        repeatOfValue(` type="math"`),
                        `<textList name="x">a b</textList>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
                ["p"],
                {
                    texts: { p: "" },
                    diagnostics: ["error doenet-e0094", "warning doenet-w0252"],
                },
            );
        },
    );

    it("without a type it warns, suggesting the type", DIAG4, async () => {
        const doenetML =
            group +
            collect +
            cc(repeatOfValue(), `<textList name="x">a b</textList>`) +
            `<p name="p">$cc.x</p>`;
        // (the repeat's value can be typed at the repeat, so this
        // `w0224` stays beside the collect's own `w0252`)
        await expectBoth(doenetML, ["p"], {
            texts: { p: "" },
            diagnostics: ["warning doenet-w0224", "warning doenet-w0252"],
        });
        const [message] = await unreadableMessages(doenetML);
        expect(message).toContain("Write `type` on the `<repeat>`");
    });

    it("a sort's type is not suggested, as it types only text", async () => {
        const doenetML =
            group +
            collect +
            cc(
                `<sort name="x">$q</sort>`,
                `<mathList name="x">1 2</mathList>`,
            ) +
            `<p name="p">$cc.x</p>`;
        const [message] = await unreadableMessages(doenetML);
        expect(message).not.toContain("`type`");
        expect(message).toContain(
            "Give the `<sort>` items whose type is known: write `componentType` on a `<collect>` it reads",
        );
    });

    it("nor a select's, nor the tag of a nested branch container", async () => {
        const select = `<select name="x" numToSelect="2"><option>$q</option><option>$q</option></select>`;
        const nested = `<conditionalContent><case condition="true"><repeat name="x" for="$q" valueName="v">$v</repeat></case><else><textList name="x">a</textList></else></conditionalContent>`;
        const [ofSelect] = await unreadableMessages(
            group +
                collect +
                cc(select, `<mathList name="x">1 2</mathList>`) +
                `<p name="p">$cc.x</p>`,
        );
        expect(ofSelect).not.toContain("`type`");
        const [ofNested] = await unreadableMessages(
            group +
                collect +
                cc(nested, `<textList name="x">b</textList>`) +
                `<p name="p">$cc.x</p>`,
        );
        // the repeat in the nested case, whose type would clear it
        expect(ofNested).toContain("Write `type` on the `<repeat>`");
    });

    it("a repeat whose type wouldn't clear it is not told to write one", async () => {
        // its iteration holds an item of the collect, not its value
        const [message] = await unreadableMessages(
            group +
                collect +
                cc(
                    `<repeat name="x" for="1 2" valueName="v">$q[1]</repeat>`,
                    `<mathList name="x">1 2</mathList>`,
                ) +
                `<p name="p">$cc.x</p>`,
        );
        expect(message).toContain(
            "Give the `<repeat>` items whose type is known",
        );
        expect(message).not.toContain("`type`");
    });

    it("nor one whose type would make its `for` an error", async () => {
        // the item of the `for` is a group of a math and a text, which
        // `type="math"` makes `doenet-e0081`
        const [message] = await unreadableMessages(
            `<group name="mt"><math>1</math><text>a</text></group>` +
                cc(
                    `<repeat name="x" for="$mt" valueName="v">$v</repeat>`,
                    `<mathList name="x">1 2</mathList>`,
                ) +
                `<p name="p">$cc.x</p>`,
        );
        expect(message).toContain(
            "Give the `<repeat>` items whose type is known",
        );
        expect(message).not.toContain("`type`");
    });

    it(
        "a repeat whose `for` is an error has only that error",
        DIAG4,
        async () => {
            // `doenet-e0081` is shown in place of the iterations (DIAGNOSTICS-2.4)
            await expectBoth(
                `<textList name="tl">a b</textList>` +
                    cc(
                        `<repeat name="x" for="$tl" valueName="v" type="math">$v</repeat>`,
                        `<mathList name="x">1 2</mathList>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
                [],
                { texts: {}, diagnostics: ["error doenet-e0081"] },
            );
        },
    );
});

describe("a bare reference to a collection in a branch", () => {
    // `<group name="x">$ml</group>` holds the items of `ml`
    const lists = `<mathList name="ml">1 2</mathList><sort name="s"><math>2</math><math>1</math></sort>`;

    it("holds its items, alike", async () => {
        for (const reference of ["$ml", "$s"]) {
            await expectBoth(
                lists +
                    cc(
                        `<group name="x">${reference}</group>`,
                        `<mathList name="x">3</mathList>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
                ["p"],
                { texts: { p: "1, 2" }, diagnostics: [] },
            );
        }
    });

    it(
        "holds its items, which differ",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                lists +
                    cc(
                        `<group name="x">$ml</group>`,
                        `<textList name="x">a</textList>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
                ["p"],
                { texts: { p: "" }, diagnostics: ["error doenet-e0094"] },
            );
        },
    );

    it("of a collect with no componentType, suggests it", DIAG4, async () => {
        const messages = await collectMessages(
            group +
                `<collect name="q" from="$g"/>` +
                cc(
                    `<group name="x">$q</group>`,
                    `<mathList name="x">1 2</mathList>`,
                ) +
                `<p name="p">$cc.x</p>`,
        );
        // at the collect, not again at the reference (DIAGNOSTICS-2.4)
        expect(messages).toEqual([
            'doenet-w0252: This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.',
        ]);
    });

    it(
        "of a wrapper stands for what the wrapper stands for",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            // a group of `$ml`, a one-pick select of a `<mathList>`, a
            // `<conditionalContent>` of one, and a reference to a reference
            const wrappers =
                lists +
                `<group name="g">$ml</group><group name="g2">$g</group>` +
                `<select name="s1"><option><mathList>1 2</mathList></option></select>` +
                `<conditionalContent name="c1"><case condition="true"><mathList>1 2</mathList></case></conditionalContent>`;
            for (const reference of ["$g", "$g2", "$s1", "$c1"]) {
                await expectBoth(
                    wrappers +
                        cc(
                            `<group name="x">${reference}</group>`,
                            `<mathList name="x">3</mathList>`,
                        ) +
                        `<p name="p">$cc.x</p><p name="p1"><math extend="$cc.x[1]"/></p>`,
                    ["p", "p1"],
                    { texts: { p: "1, 2", p1: "1" }, diagnostics: [] },
                );
                await expectBoth(
                    wrappers +
                        cc(
                            `<group name="x">${reference}</group>`,
                            `<textList name="x">a</textList>`,
                        ) +
                        `<p name="p">$cc.x</p>`,
                    ["p"],
                    { texts: { p: "" }, diagnostics: ["error doenet-e0094"] },
                );
            }
        },
    );

    it(
        "of a wrapper of a collect with no componentType, suggests it",
        DIAG4,
        async () => {
            const messages = await collectMessages(
                group +
                    `<collect name="q" from="$g"/><group name="gq">$q</group>` +
                    cc(
                        `<group name="x">$gq</group>`,
                        `<mathList name="x">1 2</mathList>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
            );
            // at the collect, not again at the reference (DIAGNOSTICS-2.4)
            expect(messages).toEqual([
                'doenet-w0252: This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.',
            ]);
        },
    );

    it("of a group of one math is that math", async () => {
        await expectBoth(
            `<group name="g"><math>4</math></group>` +
                cc(`<group name="x">$g</group>`, `<math name="x">3</math>`) +
                `<p name="p">$cc.x</p>`,
            ["p"],
            { texts: { p: "4" }, diagnostics: [] },
        );
    });
});

describe("a sort of a property of several values", () => {
    const point = `<point name="P">(1,2)</point>`;

    it("holds items of the property's type, alike with maths", async () => {
        const doenetML = (tag: string) =>
            point +
            cc(
                `<${tag} name="x">$P.xs</${tag}>`,
                `<mathList name="x">3 4</mathList>`,
            ) +
            `<p name="p">$cc.x</p>`;
        await expectBoth(doenetML("sort"), ["p"], {
            texts: { p: "1, 2" },
            diagnostics: [],
        });
        // in an order of its own
        for (const asLists of [true, false]) {
            const { diagnostics } = await load(doenetML("shuffle"), [], {
                asLists,
            });
            expect(diagnostics).toEqual([]);
        }
    });

    it(
        "and different from texts",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                point +
                    cc(
                        `<sort name="x">$P.xs</sort>`,
                        `<textList name="x">a b</textList>`,
                    ) +
                    `<p name="p">$cc.x</p>`,
                ["p"],
                { texts: { p: "" }, diagnostics: ["error doenet-e0094"] },
            );
        },
    );
});

describe("names inside the items of a collection", () => {
    it(
        "a name in the first item, math in one case and text in another",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                cc(
                    `<repeat name="x" for="1 2" valueName="v"><math name="y">$v</math></repeat>`,
                    `<repeat name="x" for="1 2" valueName="v"><text name="y">a</text></repeat>`,
                ) + `<p name="p">$cc.x[1].y</p>`,
                ["p"],
                {
                    texts: { p: "" },
                    diagnostics: ["error doenet-e0094"],
                },
            );
        },
    );

    it("a repeat's value, named by valueName, is no false error", async () => {
        // `y` is the value of each iteration in the first case, which isn't
        // read at load, so it isn't compared: not "case 1 has no `y`"
        await expectBoth(
            cc(
                `<repeat name="x" for="1 2" valueName="y"><math>$y</math></repeat>`,
                `<repeat name="x" for="3 4" valueName="v"><math name="y">$v</math></repeat>`,
            ) + `<p name="p">$cc.x[1].y</p>`,
            ["p"],
            { texts: { p: "1" }, diagnostics: [] },
        );
    });

    it(
        "a name after a repeat in one case and a group of a point in another",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            // `P` is a point in the repeat's template too, so only `r` differs:
            // a repeat and a point (it was `doenet-w0200`, after the repeat)
            await expectBoth(
                cc(
                    `<repeat name="r" for="1 2"><point name="P">(1,2)</point></repeat>`,
                    `<group name="r"><point name="P">(3,4)</point></group>`,
                ) + `<p name="p">$cc.r.P</p>`,
                ["p"],
                {
                    texts: { p: "" },
                    diagnostics: ["error doenet-e0094"],
                },
            );
        },
    );
});

describe("iterations and choosers in branches", () => {
    it(
        "iterations of two components beside picks of one math",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            // two maths, so that tags compared in place of item types would
            // not tell them apart either: a repeat and a select of several
            // were alike, and the list showed
            await expectBoth(
                cc(
                    `<repeat name="x" for="1 2" valueName="v"><math>$v</math><math>2</math></repeat>`,
                    `<select name="x" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select>`,
                ) + `<p name="p">$cc.x</p>`,
                ["p"],
                {
                    texts: { p: "" },
                    diagnostics: ["error doenet-e0094"],
                },
            );
        },
    );

    it(
        "a tag made from an iteration of two components is an error at load",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                cc(
                    `<repeat name="x" for="1 2" valueName="v"><math>$v</math><text>a</text></repeat>`,
                    `<select name="x" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select>`,
                ) + `<math name="m" extend="$cc.x[1]"/>`,
                ["m"],
                {
                    texts: { m: "(error)" },
                    diagnostics: ["error doenet-e0094"],
                },
            );
        },
    );

    it(
        "a select of texts beside a select of numbers is an error",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                cc(
                    `<select name="x"><option><text>a</text></option></select>`,
                    `<select name="x"><option><number>1</number></option></select>`,
                ) + `<p name="p">$cc.x</p>`,
                ["p"],
                {
                    texts: { p: "" },
                    diagnostics: ["error doenet-e0094"],
                },
            );
        },
    );

    it("a select of a math beside a math says nothing", async () => {
        await expectBoth(
            cc(
                `<select name="x"><option><math>1</math></option></select>`,
                `<math name="x">2</math>`,
            ) + `<p name="p">$cc.x</p>`,
            ["p"],
            { texts: { p: "1" }, diagnostics: [] },
        );
    });
});

describe("a property only some branches' collections have", () => {
    it(
        "is an error at load",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                cc(
                    `<sampleRandomNumbers name="x" numSamples="2" from="1" to="1"/>`,
                    `<repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat>`,
                ) + `<p name="p">$cc.x.from</p>`,
                ["p"],
                {
                    texts: { p: "" },
                    diagnostics: ["error doenet-e0093"],
                },
            );
        },
    );
});

describe("the tag form agrees with the bare form", () => {
    it(
        "an item of a collection of maths in one case and texts in another",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                cc(
                    `<mathList name="x">1 2</mathList>`,
                    `<textList name="x">a b</textList>`,
                ) + `<math name="m" extend="$cc.x[1]"/>`,
                ["m"],
                {
                    texts: { m: "(error)" },
                    diagnostics: ["error doenet-e0094"],
                },
            );
        },
    );

    it(
        "a text made from an item of picks of maths or texts",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                cc(
                    `<select name="x" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select>`,
                    `<select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select>`,
                ) + `<text name="t" extend="$cc.x[1]"/>`,
                ["t"],
                {
                    texts: { t: "(error)" },
                    diagnostics: ["error doenet-e0094"],
                },
            );
        },
    );
});

describe("an index into a select with no options", () => {
    it("is an error at load, bare", async () => {
        await expectBoth(`<select name="s"/><p name="p">$s[1]</p>`, ["p"], {
            texts: { p: "" },
            diagnostics: ["error doenet-e0103"],
        });
    });

    it("is an error at load, as a tag", async () => {
        await expectBoth(
            `<select name="s"/><math name="m" extend="$s[1]"/>`,
            ["m"],
            {
                texts: { m: "(error)" },
                diagnostics: ["error doenet-e0103"],
            },
        );
    });

    it("as a function argument", DIAG4, async () => {
        // one cause, one diagnostic (DIAGNOSTICS-2.4): no `w0106` for the function
        // of the `<evaluate>` left unexpanded
        await expectBoth(
            `<function name="f" variables="z">10+z</function><select name="s"/><p name="p">$$f($s[1])</p>`,
            ["p"],
            {
                texts: { p: "" },
                diagnostics: ["error doenet-e0103"],
            },
        );
    });
});

describe("a chooser copy with a count of its own", () => {
    const picksTwo = `<select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option><option><math>3</math></option></select>`;
    const picksOne = `<select name="s"><option><math>1</math></option><option><math>2</math></option></select>`;

    it("a copy picking one of a select picking two makes one math", async () => {
        const { texts, diagnostics } = await load(
            picksTwo +
                `<select name="t" copy="$s" numToSelect="1"/><math name="m" extend="$t"/>`,
            ["m"],
        );
        expect(["1", "2", "3"]).toContain(texts.m);
        expect(diagnostics).toEqual([]);
    });

    it("a copy picking two of a select picking one makes no math", async () => {
        await expectBoth(
            picksOne +
                `<select name="t" copy="$s" numToSelect="2"/><math name="m" extend="$t"/>`,
            ["m"],
            {
                texts: { m: "(error)" },
                diagnostics: ["error doenet-e0064"],
            },
        );
    });

    it("a copy picking one of options of two components makes no math", async () => {
        await expectBoth(
            `<select name="s" numToSelect="2"><option><math>1</math><math>2</math></option><option><math>3</math><math>4</math></option></select>` +
                `<select name="t" copy="$s" numToSelect="1"/><math name="m" extend="$t"/>`,
            ["m"],
            {
                texts: { m: "(error)" },
                diagnostics: ["error doenet-e0064"],
            },
        );
    });
});

describe("a `<setup>` beside what a pick shows", () => {
    it("an option holding a setup and a math makes the math", async () => {
        await expectBoth(
            `<select name="s"><option><setup><number name="n">3</number></setup><math>x+$n</math></option></select><math name="m" extend="$s"/>`,
            ["m"],
            { texts: { m: "x + 3" }, diagnostics: [] },
        );
    });

    it("a case holding a setup and a math makes the math", async () => {
        await expectBoth(
            `<conditionalContent name="s"><case condition="true"><setup><number name="n">3</number></setup><math>x+$n</math></case></conditionalContent><math name="m" extend="$s"/>`,
            ["m"],
            { texts: { m: "x + 3" }, diagnostics: [] },
        );
    });

    it("an iteration holding a setup and a math makes the math", async () => {
        await expectBoth(
            `<repeat name="r" for="1 2" valueName="v"><setup><number name="n">3</number></setup><math>$v+$n</math></repeat><math name="m" extend="$r[1]"/>`,
            ["m"],
            { texts: { m: "1 + 3" }, diagnostics: [] },
        );
    });
});

describe("a name in error as a function argument", DIAG4, () => {
    // One cause, one diagnostic (DIAGNOSTICS-2.4): the `<evaluate>` in error is not
    // expanded, so the reference in its `function` is left unmatched, which
    // is no `w0106` of its own (#2781). A reference in an attribute of a
    // component in error to what wouldn't fit there is still one.
    const f = `<function name="f" variables="z">10+z</function>`;
    const pick = `<select name="cc"><option><text name="x">a</text></option><option><math name="x">3</math></option></select>`;

    it(
        "gives its own error",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(f + pick + `<p name="p">$$f($cc.x)</p>`, ["p"], {
                texts: { p: "" },
                diagnostics: ["error doenet-e0094"],
            });
        },
    );

    it(
        "gives its own error in an `<evaluate>`'s input",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                f + pick + `<evaluate name="e" function="$f" input="$cc.x"/>`,
                ["e"],
                {
                    texts: { e: "(error)" },
                    diagnostics: ["error doenet-e0094"],
                },
            );
        },
    );

    it(
        "a missing name gives its own error",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                f +
                    `<conditionalContent name="cc"><case condition="true"><math name="x">3</math></case><else><math name="y">4</math></else></conditionalContent>` +
                    `<p name="p">$$f($cc.x)</p><evaluate name="e" function="$f" input="$cc.x"/>`,
                ["p"],
                {
                    texts: { p: "" },
                    diagnostics: ["error doenet-e0093", "error doenet-e0093"],
                },
            );
        },
    );

    it(
        "an attribute of a component in error that doesn't fit is still reported",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            await expectBoth(
                pick + `<point name="P"/><graph grid="$P" xMin="$cc.x"/>`,
                [],
                {
                    texts: {},
                    diagnostics: ["error doenet-e0094", "warning doenet-w0106"],
                },
            );
        },
    );
});
