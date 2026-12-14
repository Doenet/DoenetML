import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    clickComponent,
    movePoint,
    updateBooleanInputValue,
    updateMathInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * `fixed` and `fixLocation` describe where a component is, so a reference
 * gets them the same way whatever its form: its own attribute decides;
 * otherwise it is fixed when its source is or where it sits is (its parent,
 * or a `<group>` it sits in). A `false` anywhere only stops that one from
 * fixing it. An unlinked copy is its source's DoenetML pasted where it sits:
 * it takes the attribute written on its source (or, for an entry, on the
 * list) as its own, and a copy of a prop takes none.
 */

const SOURCES = `
    <math name="m" SRC>y</math>
    <number name="n" SRC>2</number>
    <text name="t" SRC>hi</text>
    <boolean name="b" SRC>true</boolean>
    <point name="P" SRC>(1,2)</point>
    <mathList name="ml" SRC>a b</mathList>
    <pointList name="pl" SRC>(1,2) (3,4)</pointList>
    <mathInput name="mi" SRC />
`;

// every form of reference, as `[tag, how, reference]`
const REFERENCES: [string, string, string][] = [
    ["math", "extend", "$m"],
    ["math", "extend", "$m.value"],
    ["math", "copy", "$m"],
    ["math", "copy", "$m.value"],
    ["number", "extend", "$n"],
    ["number", "extend", "$n.value"],
    ["text", "extend", "$t"],
    ["text", "extend", "$t.value"],
    ["boolean", "extend", "$b"],
    ["boolean", "extend", "$b.value"],
    ["boolean", "copy", "$b"],
    ["point", "extend", "$P"],
    ["point", "copy", "$P"],
    ["math", "extend", "$P.x"],
    ["math", "copy", "$P.x"],
    ["mathList", "extend", "$ml"],
    ["mathList", "copy", "$ml"],
    ["math", "extend", "$ml[1]"],
    ["math", "copy", "$ml[1]"],
    ["point", "extend", "$pl[1]"],
    ["point", "copy", "$pl[1]"],
    ["mathInput", "extend", "$mi"],
    ["math", "extend", "$mi"],
    // made as another type (REFERENCES-2.2), still a linked reference (INHERITANCE-1.6)
    ["text", "extend", "$m"],
    ["math", "extend", "$n"],
    ["text", "extend", "$m.value"],
    ["text", "extend", "$P.x"],
    ["text", "extend", "$ml[1]"],
    ["text", "copy", "$m.value"],
    // an unlinked copy made as another type takes the attribute written on
    // its source, as one of the same type does (INHERITANCE-1.7)
    ["text", "copy", "$m"],
    ["math", "copy", "$n"],
    ["text", "copy", "$ml[1]"],
    ["math", "copy", "$P"],
    ["vector", "copy", "$P"],
];

// where the references sit, and whether that fixes them
const CONTAINERS: [string, string, string, boolean][] = [
    ["none", "", "", false],
    ["fixedP", "<p ATTR>", "</p>", true],
    ["unfixedP", '<p ATTR="false">', "</p>", false],
    ["fixedGroup", "<group ATTR>", "</group>", true],
    ["fixedGraph", "<graph ATTR>", "</graph>", true],
];

// how the sources are written, and whether that fixes them
const SOURCE_SETTINGS: [string, string, boolean][] = [
    ["unset", "", false],
    ["fixed", "ATTR", true],
    ["unfixed", 'ATTR="false"', false],
];

async function referenceGrid(attribute: string) {
    const results: Record<string, boolean> = {};
    for (const [settingName, setting] of SOURCE_SETTINGS) {
        let doenetML = SOURCES.replaceAll("SRC", setting);
        for (const [containerName, open, close] of CONTAINERS) {
            doenetML += open;
            REFERENCES.forEach(([tag, how, reference], i) => {
                // a graph holds only what it can draw
                if (
                    containerName === "fixedGraph" &&
                    !["point", "math", "text", "number"].includes(tag)
                ) {
                    return;
                }
                doenetML += `<${tag} ${how}="${reference}" name="r_${containerName}_${i}" />`;
            });
            doenetML += close;
        }
        doenetML = doenetML.replaceAll("ATTR", attribute);

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        for (const [containerName] of CONTAINERS) {
            for (let i = 0; i < REFERENCES.length; i++) {
                const name = `r_${containerName}_${i}`;
                let idx: number;
                try {
                    idx = await resolvePathToNodeIdx(name);
                } catch (e) {
                    continue;
                }
                if (!stateVariables[idx]) {
                    continue;
                }
                results[`${settingName} ${containerName} ${i}`] =
                    stateVariables[idx].stateValues[attribute];
            }
        }
    }
    return results;
}

describe("Fixed and fixLocation of references @group4", () => {
    for (const attribute of ["fixed", "fixLocation"]) {
        it(
            `every form of reference has the ${attribute} of its source or where it sits`,
            { tags: principle("INHERITANCE-1.6", "INHERITANCE-1.7") },
            async () => {
                const results = await referenceGrid(attribute);
                for (const [settingName, , sourceFixed] of SOURCE_SETTINGS) {
                    for (const [
                        containerName,
                        ,
                        ,
                        containerFixes,
                    ] of CONTAINERS) {
                        REFERENCES.forEach(([tag, how, reference], i) => {
                            const key = `${settingName} ${containerName} ${i}`;
                            if (!(key in results)) {
                                return;
                            }
                            // an unlinked copy has the source's attribute as
                            // its own, which decides; of a prop, none
                            const copyOfProp =
                                how === "copy" && reference.includes(".");
                            const expected =
                                how !== "copy"
                                    ? sourceFixed || containerFixes
                                    : copyOfProp || settingName === "unset"
                                      ? containerFixes
                                      : sourceFixed;
                            expect(
                                results[key],
                                `<${tag} ${how}="${reference}"/>, source ${settingName}, in ${containerName}`,
                            ).eq(expected);
                        });
                    }
                }
            },
        );
    }

    it(
        "a tag made as another type from a point fixed by its graph is fixed (INHERITANCE-1.6)",
        { tags: principle("INHERITANCE-1.6") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph fixed><point name="P">(1,2)</point></graph>
    <vector extend="$P" name="v" />
    <math extend="$P" name="m" />
    <text extend="$P.x" name="t" />
    <text extend="$m" name="u" />
    <text copy="$u" name="w" />
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["v", "m", "t", "u", "w"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .fixed,
                    name,
                ).eq(true);
            }
        },
    );

    it(
        "a tag made as another type from a list entry is fixed as the entry's source is (INHERITANCE-1.6, #2239)",
        { tags: principle("INHERITANCE-1.6") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathList name="ml"><math fixed>a</math><math>b</math></mathList>
    <pointList name="pl"><point fixLocation>(1,2)</point><point>(3,4)</point></pointList>
    <group name="g"><math fixed>c</math><math>d</math></group>
    <collect from="$g" componentType="math" name="c" />
    <text extend="$ml[1]" name="t1" />
    <text extend="$ml[2]" name="t2" />
    <text extend="$c[1]" name="c1" />
    <text extend="$c[2]" name="c2" />
    <text extend="$pl[1].x" name="x1" />
    <text extend="$pl[2].x" name="x2" />
    <math extend="$pl[1]" name="p1" />
    <math extend="$pl[2]" name="p2" />
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const value = async (name: string, attribute: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues[
                    attribute
                ];
            for (const [name, fixed] of [
                ["t1", true],
                ["t2", false],
                ["c1", true],
                ["c2", false],
            ] as const) {
                expect(await value(name, "fixed"), name).eq(fixed);
            }
            for (const [name, fixLocation] of [
                ["x1", true],
                ["x2", false],
                ["p1", true],
                ["p2", false],
            ] as const) {
                expect(await value(name, "fixLocation"), name).eq(fixLocation);
                expect(await value(name, "fixed"), name).eq(false);
            }
        },
    );

    it("a reference's own attribute decides, as a component's does", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="m">y</math>
    <math name="mf" fixed>y</math>
    <p fixed>
        <math extend="$m" fixed="false" name="a" />
        <math extend="$m.value" fixed="false" name="b" />
        <math copy="$mf" fixed="false" name="c" />
    </p>
    <math extend="$mf" fixed="false" name="d" />
    <math extend="$m" fixed name="e" />
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        for (const [name, fixed] of [
            ["a", false],
            ["b", false],
            ["c", false],
            ["d", false],
            ["e", true],
        ] as const) {
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .fixed,
                name,
            ).eq(fixed);
        }
    });

    it("a reference reads the fixed of a reference it extends, not its attribute", async () => {
        // `c` is not fixed by its own attribute; `d` and `e` read that, and
        // `d` is fixed by its paragraph
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="m" fixed>y</math>
    <math extend="$m" fixed="false" name="c" />
    <p fixed><math extend="$c" name="d" /></p>
    <math extend="$c" name="e" />
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const fixed = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.fixed;
        expect(await fixed("c")).eq(false);
        expect(await fixed("d")).eq(true);
        expect(await fixed("e")).eq(false);
    });

    it("a component inside a copied one keeps the attribute written on it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p" fixed><math name="inner" fixed="false">y</math> <math name="other">z</math></p>
    <p extend="$p" name="q" />
    <p copy="$p" name="r" />
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const fixed = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.fixed;
        for (const p of ["p", "q", "r"]) {
            expect(await fixed(p), p).eq(true);
            expect(await fixed(`${p}.inner`), `${p}.inner`).eq(false);
            expect(await fixed(`${p}.other`), `${p}.other`).eq(true);
        }
    });

    it("a reference inside a copied component is fixed with what it references, whatever the copy's container sets", async () => {
        // `s.i` is a reference to the fixed `mf`; the `i` of an extend or
        // a copy of `s` stands for that reference too, so a fixed="false"
        // on the extend only stops it from fixing `i`
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="mf" fixed>y</math>
    <math name="m">y</math>
    <section name="s"><math extend="$mf" name="i" /><math extend="$m" name="j" /></section>
    <section extend="$s" fixed="false" name="s2" />
    <section copy="$s" fixed="false" name="s3" />
    <section extend="$s" name="s4" fixed />
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const fixed = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.fixed;
        for (const s of ["s", "s2", "s3", "s4"]) {
            expect(await fixed(`${s}.i`), `${s}.i`).eq(true);
        }
        expect(await fixed("s.j")).eq(false);
        expect(await fixed("s2.j")).eq(false);
        expect(await fixed("s3.j")).eq(false);
        expect(await fixed("s4.j")).eq(true);
    });

    it("a reference to fixed itself can change it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="m" fixed>y</math>
    <booleanInput name="bi" bindValueTo="$m.fixed" />
    `,
        });
        const biIdx = await resolvePathToNodeIdx("bi");
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[biIdx].stateValues.value).eq(true);
        expect(stateVariables[biIdx].stateValues.fixed).eq(false);

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: biIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.fixed,
        ).eq(false);
    });

    it(
        "a write to a reference's fixed reaches its source, so the reference can turn it on and off",
        { tags: principle("ATTRIBUTES-2.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <math name="m">y</math>
    <math extend="$m" name="r" />
    <p fixed><math extend="$m" name="rp" /></p>
    <booleanInput name="bi" bindValueTo="$r.fixed" />
    <math extend="$m" name="own" fixed="false" />
    <booleanInput name="bo" bindValueTo="$own.fixed" />
    `,
            });
            async function check(expected: Record<string, boolean>) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (const name in expected) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.fixed,
                        name,
                    ).eq(expected[name]);
                }
            }
            const set = async (name: string, value: boolean) =>
                updateBooleanInputValue({
                    boolean: value,
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });

            await check({ m: false, r: false, rp: true, own: false });

            await set("bi", true);
            await check({ m: true, r: true, rp: true, own: false });

            await set("bi", false);
            await check({ m: false, r: false, rp: true, own: false });

            // a reference with its own attribute changes only that
            await set("bo", true);
            await check({ m: false, r: false, own: true });
        },
    );

    /**
     * A write to `fixed` through each form of reference (ATTRIBUTES-2.4,
     * #2235): a reference to a component with no `fixed` of its own passes
     * it to its source, a `copy` keeps its own, and one through a property or
     * a list entry is refused. Each row binds an input to `target`, sets it
     * to true and then back to false, and gives what is fixed after each.
     */
    it(
        "a write to fixed goes to the source of a component reference, and is refused through a property or a list entry",
        { tags: principle("ATTRIBUTES-2.4") },
        async () => {
            const rows: {
                doenetML: string;
                target: string;
                names: string[];
                afterTrue: boolean[];
                afterFalse: boolean[];
            }[] = [
                // an extend shares its source's fixed
                {
                    doenetML: `<math name="m">1</math><math extend="$m" name="r" />`,
                    target: "$r.fixed",
                    names: ["m", "r"],
                    afterTrue: [true, true],
                    afterFalse: [false, false],
                },
                {
                    doenetML: `<mathList name="ml">1 2</mathList><mathList extend="$ml" name="r" />`,
                    target: "$r.fixed",
                    names: ["ml", "r"],
                    afterTrue: [true, true],
                    afterFalse: [false, false],
                },
                // and so does one made of another type
                {
                    doenetML: `<math name="m">1</math><number extend="$m" name="r" />`,
                    target: "$r.fixed",
                    names: ["m", "r"],
                    afterTrue: [true, true],
                    afterFalse: [false, false],
                },
                // a reference with fixed written on it, here as a reference,
                // changes only that
                {
                    doenetML: `<boolean name="b">false</boolean><math name="m">1</math><math extend="$m.value" fixed="$b" name="r" />`,
                    target: "$r.fixed",
                    names: ["m", "r"],
                    afterTrue: [false, true],
                    afterFalse: [false, false],
                },
                // a copy has its own
                {
                    doenetML: `<math name="m">1</math><math copy="$m" name="r" />`,
                    target: "$r.fixed",
                    names: ["m", "r"],
                    afterTrue: [false, true],
                    afterFalse: [false, false],
                },
                // a property: refused, where it fixed the source
                {
                    doenetML: `<math name="m">1</math><math extend="$m.value" name="r" />`,
                    target: "$r.fixed",
                    names: ["m", "r"],
                    afterTrue: [false, false],
                    afterFalse: [false, false],
                },
                {
                    doenetML: `<point name="P">(1,2)</point><math extend="$P.x" name="r" />`,
                    target: "$r.fixed",
                    names: ["P", "r"],
                    afterTrue: [false, false],
                    afterFalse: [false, false],
                },
                // a bare reference to an input is its value (REFERENCES-1.3): refused
                {
                    doenetML: `<mathInput name="m" /><math extend="$m" name="r" />`,
                    target: "$r.fixed",
                    names: ["m", "r"],
                    afterTrue: [false, false],
                    afterFalse: [false, false],
                },
                // made of another type, or a list made of a property: refused
                {
                    doenetML: `<math name="m">1</math><number extend="$m.value" name="r" />`,
                    target: "$r.fixed",
                    names: ["m", "r"],
                    afterTrue: [false, false],
                    afterFalse: [false, false],
                },
                {
                    doenetML: `<point name="P">(1,2)</point><mathList extend="$P.xs" name="r" />`,
                    target: "$r.fixed",
                    names: ["P", "r"],
                    afterTrue: [false, false],
                    afterFalse: [false, false],
                },
                {
                    doenetML: `<polygon name="pg" vertices="(1,2) (3,4) (5,6)" /><pointList extend="$pg.vertices" name="r" />`,
                    target: "$r.fixed",
                    names: ["pg", "r"],
                    afterTrue: [false, false],
                    afterFalse: [false, false],
                },
                // through a reference to a property reference: refused
                {
                    doenetML: `<point name="P">(1,2)</point><math extend="$P.x" name="r1" /><math extend="$r1" name="r" />`,
                    target: "$r.fixed",
                    names: ["P", "r1", "r"],
                    afterTrue: [false, false, false],
                    afterFalse: [false, false, false],
                },
                // a list entry: refused
                {
                    doenetML: `<mathList name="ml">1 2</mathList><number extend="$ml[1]" name="r" />`,
                    target: "$r.fixed",
                    names: ["ml", "r"],
                    afterTrue: [false, false],
                    afterFalse: [false, false],
                },
                {
                    doenetML: `<mathList name="ml">1 2</mathList><math extend="$ml[1]" name="r" />`,
                    target: "$r.fixed",
                    names: ["ml", "r"],
                    afterTrue: [false, false],
                    afterFalse: [false, false],
                },
                {
                    doenetML: `<pointList name="pl">(1,2) (3,4)</pointList><point extend="$pl[1]" name="r" />`,
                    target: "$r.fixed",
                    names: ["pl", "r"],
                    afterTrue: [false, false],
                    afterFalse: [false, false],
                },
                // an entry a sequence fixes can't be unfixed
                {
                    doenetML: `<sequence name="s" length="2" /><number extend="$s[1]" name="r" />`,
                    target: "$r.fixed",
                    names: ["s", "r"],
                    afterTrue: [false, true],
                    afterFalse: [false, true],
                },
            ];
            for (const {
                doenetML,
                target,
                names,
                afterTrue,
                afterFalse,
            } of rows) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `${doenetML}<booleanInput name="bi" bindValueTo="${target}" />`,
                });
                const fixed = async () => {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const values: boolean[] = [];
                    for (const name of names) {
                        values.push(
                            stateVariables[await resolvePathToNodeIdx(name)]
                                .stateValues.fixed,
                        );
                    }
                    return values;
                };
                const biIdx = await resolvePathToNodeIdx("bi");
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: biIdx,
                    core,
                });
                expect(await fixed(), `${doenetML}, set true`).eqls(afterTrue);
                await updateBooleanInputValue({
                    boolean: false,
                    componentIdx: biIdx,
                    core,
                });
                expect(await fixed(), `${doenetML}, set false`).eqls(
                    afterFalse,
                );
            }
        },
    );

    // A property is a value, not the component, so a write to `fixLocation`
    // through one is refused, as one to `fixed` is (ATTRIBUTES-2.4, #2750
    // item 2). A reference to the component passes it to its source.
    it(
        "a write to fixLocation goes to the source of a component reference, and is refused through a property or a list entry",
        { tags: principle("ATTRIBUTES-2.4") },
        async () => {
            const rows: {
                doenetML: string;
                names: string[];
                afterTrue: boolean[];
            }[] = [
                // a component reference: to its source
                {
                    doenetML: `<point name="P">(1,2)</point><point extend="$P" name="r" />`,
                    names: ["P", "r"],
                    afterTrue: [true, true],
                },
                {
                    doenetML: `<math name="m">1</math><number extend="$m" name="r" />`,
                    names: ["m", "r"],
                    afterTrue: [true, true],
                },
                // a property: refused
                {
                    doenetML: `<math name="m">1</math><math extend="$m.value" name="r" />`,
                    names: ["m", "r"],
                    afterTrue: [false, false],
                },
                {
                    doenetML: `<point name="P">(1,2)</point><math extend="$P.x" name="r" />`,
                    names: ["P", "r"],
                    afterTrue: [false, false],
                },
                {
                    doenetML: `<math name="m">1</math><number extend="$m.value" name="r" />`,
                    names: ["m", "r"],
                    afterTrue: [false, false],
                },
                {
                    doenetML: `<point name="P">(1,2)</point><mathList extend="$P.xs" name="r" />`,
                    names: ["P", "r"],
                    afterTrue: [false, false],
                },
                {
                    doenetML: `<polygon name="pg" vertices="(1,2) (3,4) (5,6)" /><pointList extend="$pg.vertices" name="r" />`,
                    names: ["pg", "r"],
                    afterTrue: [false, false],
                },
                {
                    doenetML: `<point name="P">(1,2)</point><math extend="$P.x" name="r1" /><math extend="$r1" name="r" />`,
                    names: ["P", "r1", "r"],
                    afterTrue: [false, false, false],
                },
                // a list entry: refused
                {
                    doenetML: `<pointList name="pl">(1,2) (3,4)</pointList><point extend="$pl[1]" name="r" />`,
                    names: ["pl", "r"],
                    afterTrue: [false, false],
                },
                {
                    doenetML: `<mathList name="ml">1 2</mathList><math extend="$ml[1]" name="r" />`,
                    names: ["ml", "r"],
                    afterTrue: [false, false],
                },
            ];
            for (const { doenetML, names, afterTrue } of rows) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `${doenetML}<booleanInput name="bi" bindValueTo="$r.fixLocation" />`,
                });
                const fixLocation = async () => {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const values: boolean[] = [];
                    for (const name of names) {
                        values.push(
                            stateVariables[await resolvePathToNodeIdx(name)]
                                .stateValues.fixLocation,
                        );
                    }
                    return values;
                };
                const biIdx = await resolvePathToNodeIdx("bi");
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: biIdx,
                    core,
                });
                expect(await fixLocation(), `${doenetML}, set true`).eqls(
                    afterTrue,
                );
                await updateBooleanInputValue({
                    boolean: false,
                    componentIdx: biIdx,
                    core,
                });
                expect(await fixLocation(), `${doenetML}, set false`).eqls(
                    names.map(() => false),
                );
            }
        },
    );

    // An `extend` made of another type shares its source's `fixLocation` as
    // it does its `fixed`, so a write to it goes to the source, as one
    // through a same-type `extend` does.
    it(
        "a write to the fixLocation of an extend made of another type goes to its source",
        { tags: principle("ATTRIBUTES-2.4") },
        async () => {
            for (const { doenetML, source } of [
                {
                    doenetML: `<math name="s">1</math><number extend="$s" name="r" />`,
                    source: "s",
                },
                {
                    doenetML: `<point name="s">(1,2)</point><vector extend="$s" name="r" />`,
                    source: "s",
                },
                {
                    doenetML: `<polygon name="s" vertices="(1,2) (3,4) (5,1)" /><polyline extend="$s" name="r" />`,
                    source: "s",
                },
                {
                    doenetML: `<rectangle name="s" /><polygon extend="$s" name="r" />`,
                    source: "s",
                },
                // a same-type extend, for comparison
                {
                    doenetML: `<point name="s">(1,2)</point><point extend="$s" name="r" />`,
                    source: "s",
                },
            ]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `${doenetML}<booleanInput name="bi" bindValueTo="$r.fixLocation" />`,
                });
                const fixLocation = async () => {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    return [
                        stateVariables[await resolvePathToNodeIdx(source)]
                            .stateValues.fixLocation,
                        stateVariables[await resolvePathToNodeIdx("r")]
                            .stateValues.fixLocation,
                    ];
                };
                const biIdx = await resolvePathToNodeIdx("bi");
                expect(await fixLocation(), doenetML).eqls([false, false]);
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: biIdx,
                    core,
                });
                expect(await fixLocation(), `${doenetML}, set true`).eqls([
                    true,
                    true,
                ]);
                await updateBooleanInputValue({
                    boolean: false,
                    componentIdx: biIdx,
                    core,
                });
                expect(await fixLocation(), `${doenetML}, set false`).eqls([
                    false,
                    false,
                ]);
            }
        },
    );

    it("a write to a source's fixed does not decide over where a later or reloaded reference sits", async () => {
        const doenetML = `
    <math name="m">y</math>
    <booleanInput name="bm" bindValueTo="$m.fixed" />
    <booleanInput name="show" />
    <p fixed><math extend="$m" name="early" /></p>
    <conditionalContent condition="$show" name="cc"><p fixed><math extend="$m" name="late" /></p></conditionalContent>
    <booleanInput name="showCopy" />
    <conditionalContent condition="$showCopy" name="cc2"><section copyWithState="$s" name="sc" /></conditionalContent>
    <section name="s"><math name="x">y</math></section>
    <section extend="$s" fixed="false" name="s2" />
    <booleanInput name="bx" bindValueTo="$s2.x.fixed" />
    <booleanInput name="bsx" bindValueTo="$s.x.fixed" />
    `;
        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });
        async function check(expected: Record<string, boolean>) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name in expected) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .fixed,
                    name,
                ).eq(expected[name]);
            }
        }
        const set = async (name: string, value: boolean) =>
            updateBooleanInputValue({
                boolean: value,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });

        await set("bm", true);
        await set("bm", false);
        await set("show", true);
        await check({ m: false, early: true, "cc.late": true });

        // a write to a component inside a copy changes it, wherever it sits
        await set("bx", true);
        await check({ "s.x": true, "s2.x": true });
        await set("bx", false);
        await check({ "s.x": false, "s2.x": false });
        await set("bx", true);
        // and a write to its source changes it after that
        await set("bsx", false);
        await check({ "s.x": false, "s2.x": false });
        await set("bsx", true);
        await check({ "s.x": true, "s2.x": true });

        // a component inside a `copyWithState` made after the write has it
        await set("showCopy", true);
        await check({ "cc2.sc.x": true });

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        await check({
            m: false,
            early: true,
            "cc.late": true,
            "s.x": true,
            "s2.x": true,
            "cc2.sc.x": true,
        });
    });

    it("a container's fixed=false does not unfix a reference to a fixed source", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph fixed><point name="P">(1,2)</point></graph>
    <graph fixed="false"><point extend="$P" name="Q" /></graph>
    <graph fixed="false"><point extend="$P" fixed="false" name="R" /></graph>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("Q")].stateValues.fixed,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R")].stateValues.fixed,
        ).eq(false);
    });

    it(
        "a reference drawn in a fixed paragraph is fixed, so a click on it does not fire",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <setup><text name="t">hello</text></setup>
    <p name="p1" fixed>$t</p>
    <p name="p2">$t</p>
    <number name="n">0</number>
    <updateValue name="uv" target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t" />
    `,
            });
            const rendererState = (core as any).core.rendererInstructionBuilder
                .rendererState;
            const nIdx = await resolvePathToNodeIdx("n");

            for (const [p, fires] of [
                ["p1", false],
                ["p2", true],
            ] as const) {
                const drawn = rendererState[
                    await resolvePathToNodeIdx(p)
                ].childrenInstructions.find(
                    (child: any) => child?.componentType,
                );
                expect(
                    rendererState[drawn.componentIdx].stateValues.fixed,
                    p,
                ).eq(!fires);
                const before = (
                    await core.returnAllStateVariables(false, true)
                )[nIdx].stateValues.value;
                await clickComponent({
                    componentIdx: drawn.actions.textClicked.componentIdx,
                    actionName: "textClicked",
                    core,
                });
                const after = (await core.returnAllStateVariables(false, true))[
                    nIdx
                ].stateValues.value;
                expect(after - before, p).eq(fires ? 1 : 0);
            }
        },
    );

    it("an unlinked copy is its source pasted: it keeps the source's attributes, not where the source sits", async () => {
        const doenetML = `
    <booleanInput name="bi" />
    <math name="m" fixed="$bi" fixLocation="$bi">x</math>
    <math copy="$m" name="c" />
    <p fixed><math copy="$m" name="d" /></p>
    <booleanInput name="bi2" prefill="true" />
    <math name="m2" fixed="$bi2">x</math>
    <math copy="$m2" name="c2" />
    <p fixed="false"><math copy="$m2" name="d2" /></p>
    <p fixed><math name="m3">x</math></p>
    <math copy="$m3" name="c3" />
    <math name="m4" fixed="false">x</math>
    <p fixed><math copy="$m4" name="d4" /></p>
    <booleanInput name="bf" bindValueTo="$m5.fixed" />
    <math name="m5" fixed>x</math>
    <math extend="$m5" name="r5" />
    <math copy="$r5" name="c5" />
    `;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        async function check(expected: Record<string, boolean>) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name in expected) {
                const stateValues =
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect(stateValues.fixed, name).eq(expected[name]);
                // `m` has fixLocation as it has fixed, and so does `c`
                if (name === "m" || name === "c") {
                    expect(stateValues.fixLocation, name).eq(expected[name]);
                }
            }
        }

        // `c3` is not in the fixed paragraph `m3` is in, and `d` and `d4`
        // have the `fixed` written on `m` and `m4`, which decides over their
        // paragraph. `c5` is a copy of what `r5` is a reference to.
        await check({
            m: false,
            c: false,
            d: false,
            m2: true,
            c2: true,
            d2: true,
            c3: false,
            d4: false,
            c5: true,
        });

        // a copy keeps following what its source's attributes reference,
        // but not a change to its source
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("bi"),
            core,
        });
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("bi2"),
            core,
        });
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("bf"),
            core,
        });
        await check({
            m: true,
            c: true,
            d: true,
            m2: false,
            c2: false,
            d2: false,
            m5: false,
            r5: false,
            c5: true,
        });
    });

    it("an unlinked copy of a prop or list entry does not take what fixed its source's container", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p fixed>
        <math name="m">x</math>
        <point name="P">(1,2)</point>
        <mathList name="ml">a b</mathList>
        <sequence name="s" length="2" />
    </p>
    <math copy="$m.value" name="a" />
    <math copy="$P.x" name="b" />
    <math copy="$ml[1]" name="c" />
    <number copy="$s[1]" name="d" />
    <booleanInput name="bi" />
    <mathList name="ml2" fixed="$bi">a b</mathList>
    <math copy="$ml2[1]" name="e" />
    `,
        });
        async function fixed(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .fixed;
        }
        for (const name of ["a", "b", "c", "d", "e"]) {
            expect(await fixed(name), name).eq(false);
        }
        // a copy of an entry takes the attribute written on the list
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("bi"),
            core,
        });
        expect(await fixed("e")).eq(true);
    });

    it("an unlinked copy of what a composite fixed is not fixed", async () => {
        // the entries of a sequence and a repeat's value are fixed by what
        // made them; a reference to one is, an unlinked copy is not
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <sequence name="s" length="2" />
    <number extend="$s[1]" name="e" />
    <number copy="$s[1]" name="c" />
    <number copy="$e" name="ce" />
    <graph>
        <repeatForSequence name="r" length="1" valueName="i">
            <point name="A" x="1" y="2" />
            <number extend="$i" name="ei" />
            <number copy="$i" name="ci" />
        </repeatForSequence>
    </graph>
    <sequence name="sf" length="2" fixed="false" />
    <number extend="$sf[1]" name="ef" />
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const fixed = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.fixed;
        expect(await fixed("e")).eq(true);
        expect(await fixed("c")).eq(false);
        expect(await fixed("ce")).eq(false);
        expect(await fixed("r[1].ei")).eq(true);
        expect(await fixed("r[1].ci")).eq(false);
        expect(await fixed("ef")).eq(false);
    });

    it("an unlinked copy made after a write to its source's fixed or fixLocation does not take the write", async () => {
        // the write is not written DoenetML, so the copy, its source pasted,
        // does not have it
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <booleanInput name="bf" bindValueTo="$m.fixed" />
    <math name="m">x</math>
    <booleanInput name="bfl" bindValueTo="$P.fixLocation" />
    <graph><point name="P">(1,2)</point></graph>
    <booleanInput name="show" />
    <conditionalContent condition="$show" name="cc">
      <math copy="$m" name="c" />
      <graph><point copy="$P" name="Q" /></graph>
    </conditionalContent>
    `,
        });
        for (const name of ["bf", "bfl", "show"]) {
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        const stateVariables = await core.returnAllStateVariables(false, true);
        const stateValues = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        expect((await stateValues("m")).fixed).eq(true);
        expect((await stateValues("P")).fixLocation).eq(true);
        expect((await stateValues("cc.c")).fixed).eq(false);
        expect((await stateValues("cc.Q")).fixLocation).eq(false);
    });

    it("a point extended into a fixed group cannot be dragged", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
        <point name="P">(1,2)</point>
        <group fixed><point extend="$P" name="Q" /></group>
    </graph>
    `,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("Q"),
            x: 5,
            y: 6,
            core,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("P")].stateValues.xs.map(
                (x: any) => x.tree,
            ),
        ).eqls([1, 2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("Q")].stateValues.fixed,
        ).eq(true);
    });
    it(
        "a reference to one entry of a list is fixed as the entry's source is (#2239)",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="g">
      <math name="a" fixed fixLocation>1</math>
      <math name="b">2</math>
      <point name="P" fixed fixLocation>(1,2)</point>
    </graph>
    <collect name="c" componentType="math" from="$g" />
    <collect name="cp" componentType="point" from="$g" />
    <pointList name="pl"><point fixed fixLocation>(1,2)</point><point>(3,4)</point></pointList>
    <mathList name="ml"><math fixed>1</math><math>2</math></mathList>
    <math name="e1" extend="$c[1]"/><math name="e2" copy="$c[1]"/><math name="e3" extend="$c[2]"/>
    <math name="e4" extend="$cp[1].x"/><math name="e5" extend="$pl[1].x"/><math name="e6" extend="$pl[2].x"/>
    <math name="e7" extend="$ml[1]"/><math name="e8" extend="$ml[2]"/>
    <point name="e9" extend="$cp[1]"/><point name="e10" extend="$pl[1]"/>
    <graph name="g2">$c[1] $cp[1].x $pl[1].x $pl[2].x $ml[1] $ml[2]</graph>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const fixedOf = async (name: string) => {
                const sv =
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                return [sv.fixed, sv.fixLocation];
            };
            const expected: Record<string, boolean[]> = {
                e1: [true, true],
                e2: [true, true],
                e3: [false, false],
                e4: [true, true],
                e5: [true, true],
                e6: [false, false],
                e7: [true, false],
                e8: [false, false],
                e9: [true, true],
                e10: [true, true],
            };
            for (const [name, value] of Object.entries(expected)) {
                expect(await fixedOf(name), name).eqls(value);
            }
            // the references drawn in a graph, in order
            const g2 = (core as any).core._components[
                await resolvePathToNodeIdx("g2")
            ];
            const drawn = [];
            for (const child of g2.activeChildren) {
                if (
                    typeof child === "object" &&
                    child.componentType === "math"
                ) {
                    drawn.push([
                        await child.stateValues.fixed,
                        await child.stateValues.fixLocation,
                    ]);
                }
            }
            expect(drawn).eqls([
                [true, true],
                [true, true],
                [true, true],
                [false, false],
                [true, false],
                [false, false],
            ]);
        },
    );
    it(
        "a reference to one entry of a booleanList is fixed as the entry's source is (#2526)",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanList name="bl"><boolean fixed>true</boolean><boolean>false</boolean></booleanList>
    <group fixed><booleanList name="gl"><boolean>true</boolean></booleanList></group>
    <group fixed><mathList name="gm"><math>1</math></mathList></group>
    <math name="m5" extend="$gm[1]"/><math name="m6" copy="$gm[1]"/>
    <group name="g0"><boolean name="b0" fixed>true</boolean><boolean>false</boolean></group>
    <collect name="c" componentType="boolean" from="$bl" />
    <collect name="c0" componentType="boolean" from="$g0" />
    <sort name="s">$bl</sort>
    <shuffle name="sh">$bl</shuffle>
    <booleanList name="bl2">$bl</booleanList>
    <p name="p">$bl[1].fixed $bl[2].fixed $gl[1].fixed</p>
    <graph name="g">$bl[1] $bl[2] $gl[1]</graph>
    <boolean name="e1" extend="$bl[1]"/><boolean name="e2" copy="$bl[1]"/>
    <boolean name="e3" extend="$bl[2]"/><boolean name="e4" copy="$bl[2]"/>
    <boolean name="e5" extend="$gl[1]"/><boolean name="e6" copy="$gl[1]"/>
    <boolean name="e7" extend="$c[1]"/><boolean name="e8" extend="$c[2]"/>
    <boolean name="e9" extend="$c0[1]"/><boolean name="e11" extend="$c0[2]"/>
    <boolean name="e10" extend="$s[2]"/><boolean name="e12" extend="$bl2[1]"/>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const fixedOf = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .fixed;
            const expected: Record<string, boolean> = {
                e1: true,
                e2: true,
                e3: false,
                e4: false,
                e5: true,
                // an unlinked copy takes only what is written on the list or
                // the entry's source, not the group's, as of a `<mathList>`
                e6: false,
                m5: true,
                m6: false,
                e7: true,
                e8: false,
                e9: true,
                e10: true,
                e11: false,
                e12: true,
            };
            for (const [name, value] of Object.entries(expected)) {
                expect(await fixedOf(name), name).eq(value);
            }
            // a bare reference to an entry's `fixed`, and a bare reference to
            // an entry drawn in a graph, in order
            for (const [name, variable] of [
                ["p", "value"],
                ["g", "fixed"],
            ]) {
                const parent = (core as any).core._components[
                    await resolvePathToNodeIdx(name)
                ];
                const values = [];
                for (const child of parent.activeChildren) {
                    if (typeof child === "object") {
                        values.push(await child.stateValues[variable]);
                    }
                }
                expect(values, name).eqls([true, false, true]);
            }
            // a sort and a shuffle of the list keep each entry's own: the
            // `true` entry is the fixed one
            for (const name of ["s", "sh"]) {
                const list = (core as any).core._components[
                    await resolvePathToNodeIdx(name)
                ];
                expect(await list.stateValues.entryFixed, name).eqls(
                    await list.stateValues.booleans,
                );
            }
        },
    );

    // `$ml[1].fixed` made a component (an input's child, an `extend`)
    // stopped the document: "Cannot read properties of undefined (reading
    // 'length')". It reads the entry's `fixed`, as a value reference to it
    // does, and a write to it is refused, as one through the entry is
    // (ATTRIBUTES-2.4).
    it("a component made from one entry's fixed or fixLocation reads it, and a write to it is refused", async () => {
        for (const list of [
            `<mathList name="ml"><math fixed="$f">1</math><math>2</math></mathList>`,
            `<numberList name="ml"><number fixed="$f">1</number><number>2</number></numberList>`,
            `<textList name="ml"><text fixed="$f">a</text><text>b</text></textList>`,
            `<booleanList name="ml"><boolean fixed="$f">true</boolean><boolean>false</boolean></booleanList>`,
        ]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="f" />
    ${list}
    <boolean name="v1">$ml[1].fixed</boolean>
    <boolean name="v2">$ml[2].fixed</boolean>
    <boolean name="e1" extend="$ml[1].fixed" />
    <boolean name="e2" extend="$ml[2].fixed" />
    <booleanInput name="i1">$ml[1].fixed</booleanInput>
    <booleanInput name="i2">$ml[2].fixed</booleanInput>
    <booleanInput name="b1" bindValueTo="$ml[1].fixed" />
    <booleanInput name="l1">$ml[1].fixLocation</booleanInput>
    <boolean name="l2" extend="$ml[1].fixLocation" />
    `,
            });
            const values = async () => {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const result: Record<string, boolean> = {};
                for (const name of [
                    "f",
                    "v1",
                    "v2",
                    "e1",
                    "e2",
                    "i1",
                    "i2",
                    "b1",
                    "l1",
                    "l2",
                ]) {
                    result[name] =
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.value;
                }
                return result;
            };
            const unfixed = {
                f: false,
                v1: false,
                v2: false,
                e1: false,
                e2: false,
                i1: false,
                i2: false,
                b1: false,
                l1: false,
                l2: false,
            };
            const fixed = {
                ...unfixed,
                f: true,
                v1: true,
                e1: true,
                i1: true,
                b1: true,
            };
            expect(await values(), list).eqls(unfixed);

            // the entry's source fixed: each form of the first entry's
            // `fixed` follows it, and nothing else does
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("f"),
                core,
            });
            expect(await values(), list).eqls(fixed);

            // a write through either input is refused: it snaps back
            for (const name of ["i1", "b1"]) {
                await updateBooleanInputValue({
                    boolean: false,
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
                expect(await values(), `${list}, ${name}`).eqls(fixed);
            }
            for (const name of ["i2", "l1"]) {
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
                expect(await values(), `${list}, ${name}`).eqls(fixed);
            }
        }
    });

    // A reference to one entry, written among the children of a list or a
    // `<sort>`, is an entry of it that is fixed, and fixed in place, as the
    // entry's source is (INHERITANCE-1.6, #2538), for every list type, and so is an
    // entry of a list holding that list in turn.
    describe(
        "a reference to one list entry among a list's children is fixed as the entry's source is (#2538)",
        { tags: principle("INHERITANCE-1.6") },
        () => {
            for (const [list, tag, a, b] of [
                ["mathList", "math", "1", "2"],
                ["numberList", "number", "1", "2"],
                ["textList", "text", "a", "b"],
                ["booleanList", "boolean", "true", "false"],
                ["pointList", "point", "(1,2)", "(3,4)"],
            ]) {
                it(list, { tags: ["internal"] }, async () => {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `
    <${list} name="l"><${tag} fixed fixLocation>${a}</${tag}><${tag}>${b}</${tag}></${list}>
    <${list} name="l2">$l[1] $l[2]</${list}>
    <sort name="s">$l[1] $l[2]</sort>
    <${list} name="l3">$l2[1] $l2[2]</${list}>
    <${list} name="l4">$l2</${list}>
    <sort name="s2">$l2</sort>
    <${list} name="l5" extend="$l2"/>
    <${list} name="l6" copy="$l2"/>
    <${tag} name="e1" extend="$l2[1]"/><${tag} name="e2" extend="$l2[2]"/>
    <${tag} name="e3" extend="$s[1]"/>
    `,
                        },
                    );
                    const components = (core as any).core._components;
                    // A `<booleanList>` sorts `false` first; the others keep
                    // the order written.
                    const sorted =
                        list === "booleanList" ? [false, true] : [true, false];
                    const expected: Record<string, boolean[]> = {
                        l2: [true, false],
                        s: sorted,
                        l3: [true, false],
                        l4: [true, false],
                        s2: sorted,
                        l5: [true, false],
                        // an unlinked copy pastes the references
                        l6: [true, false],
                    };
                    for (const [name, value] of Object.entries(expected)) {
                        const sv =
                            components[await resolvePathToNodeIdx(name)]
                                .stateValues;
                        expect(await sv.entryFixed, name).eqls(value);
                        expect(await sv.entryFixLocation, name).eqls(value);
                    }
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    for (const [name, value] of Object.entries({
                        e1: true,
                        e2: false,
                        e3: sorted[0],
                    })) {
                        const sv =
                            stateVariables[await resolvePathToNodeIdx(name)]
                                .stateValues;
                        expect([sv.fixed, sv.fixLocation], name).eqls([
                            value,
                            value,
                        ]);
                    }
                });
            }

            it(
                "follows the source's fixed, and which entry is referenced, as they change",
                { tags: ["internal"] },
                async () => {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `
    <booleanInput name="b" prefill="true" />
    <mathInput name="i" prefill="1" />
    <mathList name="l"><math fixed="$b">1</math><math>2</math></mathList>
    <mathList name="l2">$l[1] $l[2]</mathList>
    <sort name="s">$l2</sort>
    <mathList name="l3">$l[$i]</mathList>
    `,
                        },
                    );
                    const components = (core as any).core._components;
                    async function check(expected: Record<string, boolean[]>) {
                        for (const [name, value] of Object.entries(expected)) {
                            const sv =
                                components[await resolvePathToNodeIdx(name)]
                                    .stateValues;
                            expect(await sv.entryFixed, name).eqls(value);
                        }
                    }
                    await check({
                        l2: [true, false],
                        s: [true, false],
                        l3: [true],
                    });

                    await updateBooleanInputValue({
                        boolean: false,
                        componentIdx: await resolvePathToNodeIdx("b"),
                        core,
                    });
                    await check({
                        l2: [false, false],
                        s: [false, false],
                        l3: [false],
                    });

                    await updateBooleanInputValue({
                        boolean: true,
                        componentIdx: await resolvePathToNodeIdx("b"),
                        core,
                    });
                    await check({
                        l2: [true, false],
                        s: [true, false],
                        l3: [true],
                    });

                    for (const [latex, fixed] of [
                        ["2", false],
                        ["3", false],
                        ["1", true],
                    ] as const) {
                        await updateMathInputValue({
                            latex,
                            componentIdx: await resolvePathToNodeIdx("i"),
                            core,
                        });
                        expect(
                            await components[await resolvePathToNodeIdx("l3")]
                                .stateValues.entryFixed,
                            latex,
                        ).eqls([fixed]);
                    }
                },
            );

            it(
                "a property, an entry of a sequence and an entry of a fixed list",
                { tags: ["internal"] },
                async () => {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `
    <point name="P" fixed>(1,2)</point>
    <point name="Q" fixLocation>(3,4)</point>
    <sequence name="seq" from="1" to="3"/>
    <mathList name="ml" fixed>a b</mathList>
    <numberList name="nl" fixed>1 2</numberList>
    <mathList name="l">$P.x $Q.y $seq[1] $ml[2] $P.y</mathList>
    <sort name="s">$nl</sort>
    <mathList name="m">x $ml</mathList>
    `,
                        },
                    );
                    const components = (core as any).core._components;
                    const expected: Record<string, [boolean[], boolean[]]> = {
                        l: [
                            [true, false, true, true, true],
                            [false, true, false, false, false],
                        ],
                        s: [
                            [true, true],
                            [false, false],
                        ],
                        m: [
                            [false, true, true],
                            [false, false, false],
                        ],
                    };
                    for (const [name, [fixed, fixLocation]] of Object.entries(
                        expected,
                    )) {
                        const sv =
                            components[await resolvePathToNodeIdx(name)]
                                .stateValues;
                        expect(await sv.entryFixed, name).eqls(fixed);
                        expect(await sv.entryFixLocation, name).eqls(
                            fixLocation,
                        );
                    }
                },
            );
        },
    );
});
