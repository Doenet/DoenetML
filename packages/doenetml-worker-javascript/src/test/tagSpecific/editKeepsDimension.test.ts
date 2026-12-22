import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { besideTypedListTagDeprecations } from "../utils/diagnostics";
import { principle } from "../principles/principle";
import {
    movePoint,
    updateMathInputValue,
    updateMatrixInputNumColumns,
    updateMatrixInputNumRows,
    updateValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * An edit doesn't change an object's dimension (INTERACTION-1.6,
 * Doenet/DoenetML#2734): typing into an input bound to a point, vector or
 * other graphical object a value with more or fewer coordinates than it has
 * snaps back, rather than keeping the first coordinates. An `<updateValue>`
 * doing the same is refused with `doenet-w0223`. The forward direction still
 * changes it (`<point coords="$m"/>` follows `m`), a `<math>` is one value
 * that takes any, and a drag never changes the dimension.
 */
describe("An edit keeps the dimension of a point or vector @group4", async () => {
    async function load(doenetML: string, initialState?: any) {
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML, initialState },
        );
        async function sv(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        }
        /** The value as text: a point's or vector's coordinates. */
        async function text(name: string) {
            const values = await sv(name);
            return (
                values.value ??
                values.coords ??
                values.displacementCoords
            ).toString();
        }
        /** The coordinates of each point of a line, polygon or list. */
        async function points(name: string, variable: string) {
            return (await sv(name))[variable].map((point: any) =>
                Array.isArray(point)
                    ? point.map((x: any) => x.tree)
                    : point.tree.slice(1),
            );
        }
        async function type(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        async function click(name: string) {
            await updateValue({
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        async function drag(name: string, x: number, y: number) {
            await movePoint({
                componentIdx: await resolvePathToNodeIdx(name),
                x,
                y,
                core,
            });
        }
        // the deprecation of each typed list tag written is checked apart
        const diagnostics = () =>
            besideTypedListTagDeprecations(
                core.core!.diagnostics as any[],
                doenetML,
            )
                .filter(
                    (diagnostic: any) => diagnostic.type !== "accessibility",
                )
                .map((diagnostic: any) => ({
                    type: diagnostic.type,
                    code: diagnostic.code,
                }));
        const messages = (code: string) =>
            core
                .core!.diagnostics.filter(
                    (diagnostic: any) => diagnostic.code === code,
                )
                .map((diagnostic: any) => diagnostic.message);
        async function reload() {
            await core.saveImmediately();
            return await load(doenetML, scoreState.state);
        }
        return {
            core,
            resolvePathToNodeIdx,
            sv,
            text,
            points,
            type,
            click,
            drag,
            diagnostics,
            messages,
            reload,
        };
    }

    /** The rows of the issue's table, each with a bound `<mathInput>`. */
    function table(coords: string) {
        return `
    <math name="t">${coords}</math>
    <point name="P">${coords}</point>
    <math name="m">${coords}</math>
    <point name="Pm" coords="$m"/>
    <vector name="V">${coords}</vector>
    <mathInput name="it">$t</mathInput>
    <mathInput name="iP">$P</mathInput>
    <mathInput name="iPm">$Pm</mathInput>
    <mathInput name="iV">$V</mathInput>
    `;
    }

    for (const [description, doenetML, before, typed] of [
        [
            "2D to 3D",
            `${table("(1,2)")}
    <point name="Pxy" x="1" y="2"/>
    <mathInput name="iPxy">$Pxy</mathInput>`,
            "(1, 2)",
            "(4,5,6)",
        ],
        [
            "3D to 2D",
            `${table("(1,2,3)")}
    <point name="Pxy" x="1" y="2" z="3"/>
    <mathInput name="iPxy">$Pxy</mathInput>`,
            "(1, 2, 3)",
            "(4,5)",
        ],
        [
            "2D to 1D",
            `${table("(1,2)")}
    <point name="Pxy" x="1" y="2"/>
    <mathInput name="iPxy">$Pxy</mathInput>`,
            "(1, 2)",
            "4",
        ],
    ]) {
        it(
            `a bound mathInput, ${description}: the point or vector snaps back, the math changes`,
            { tags: [...principle("INTERACTION-1.6"), "internal"] },
            async () => {
                const loaded = await load(doenetML);
                for (const name of ["it", "iP", "iPm", "iPxy", "iV"]) {
                    await loaded.type(name, typed);
                }
                const typedText = (await loaded.sv("it")).value.toString();
                expect(typedText).not.eq(before);

                // a math is one value: it takes any number of coordinates
                expect(await loaded.text("t")).eq(typedText);

                // a point or vector keeps its value, its source too, and the
                // input shows it again (INTERACTION-1.1)
                for (const name of ["P", "Pm", "m", "Pxy", "V"]) {
                    expect(await loaded.text(name), name).eq(before);
                }
                for (const name of ["iP", "iPm", "iPxy", "iV"]) {
                    expect((await loaded.sv(name)).value.toString(), name).eq(
                        before,
                    );
                }
                // a bound input snaps back with no message
                expect(loaded.diagnostics()).eqls([]);

                // a value of the same dimension is still written, also to the
                // source of the coordinates
                const same = before.replace(/[0-9]/g, "9");
                for (const name of ["iP", "iPm", "iPxy", "iV"]) {
                    await loaded.type(name, same);
                }
                for (const name of ["P", "Pm", "m", "Pxy", "V"]) {
                    expect(await loaded.text(name), name).eq(same);
                }
            },
        );
    }

    it(
        "a point following m still changes dimension when m is typed into",
        { tags: principle("INTERACTION-1.6") },
        async () => {
            const loaded = await load(`
    <math name="m">(1,2)</math>
    <point name="Pm" coords="$m"/>
    <point name="Pc"><math>$m</math></point>
    <mathInput name="im">$m</mathInput>
    <mathInput name="iPm">$Pm</mathInput>
    `);
            await loaded.type("im", "(4,5,6)");
            expect(await loaded.text("m")).eq("(4, 5, 6)");
            expect(await loaded.text("Pm")).eq("(4, 5, 6)");
            expect((await loaded.sv("Pm")).numDimensions).eq(3);
            expect(await loaded.text("Pc")).eq("(4, 5, 6)");

            // and the point, now 3D, takes 3D edits, not 2D ones
            await loaded.type("iPm", "(7,8,9)");
            expect(await loaded.text("m")).eq("(7, 8, 9)");
            await loaded.type("iPm", "(1,2)");
            expect(await loaded.text("m")).eq("(7, 8, 9)");
            expect(await loaded.text("Pm")).eq("(7, 8, 9)");

            await loaded.type("im", "(1,2)");
            expect(await loaded.text("Pm")).eq("(1, 2)");
            expect((await loaded.sv("Pm")).numDimensions).eq(2);
        },
    );

    it(
        "a line's points, a polygon's vertices, a pointList's items and a vector's head snap back",
        { tags: principle("INTERACTION-1.6") },
        async () => {
            const loaded = await load(`
    <graph>
      <line name="l" through="(1,2) (3,4)"/>
      <polygon name="poly" vertices="(1,2) (3,4) (5,7)"/>
      <pointList name="pl">(1,2) (3,4)</pointList>
      <vector name="V" tail="(0,0)" head="(1,2)"/>
    </graph>
    <mathInput name="il">$l.points[1]</mathInput>
    <mathInput name="ipoly">$poly.vertices[1]</mathInput>
    <mathInput name="ipl">$pl[1]</mathInput>
    <mathInput name="ihead">$V.head</mathInput>
    <mathInput name="itail">$V.tail</mathInput>
    `);
            for (const name of ["il", "ipoly", "ipl", "ihead", "itail"]) {
                await loaded.type(name, "(8,9,10)");
            }
            expect(await loaded.points("l", "points")).eqls([
                [1, 2],
                [3, 4],
            ]);
            expect(await loaded.points("poly", "vertices")).eqls([
                [1, 2],
                [3, 4],
                [5, 7],
            ]);
            expect(await loaded.points("pl", "points")).eqls([
                [1, 2],
                [3, 4],
            ]);
            expect((await loaded.sv("V")).head.map((x: any) => x.tree)).eqls([
                1, 2,
            ]);
            expect((await loaded.sv("V")).tail.map((x: any) => x.tree)).eqls([
                0, 0,
            ]);
            for (const name of ["il", "ipoly", "ipl", "ihead"]) {
                expect((await loaded.sv(name)).value.toString(), name).eq(
                    "(1, 2)",
                );
            }

            // the same dimension is written
            for (const name of ["il", "ipoly", "ipl", "ihead"]) {
                await loaded.type(name, "(8,9)");
            }
            expect((await loaded.points("l", "points"))[0]).eqls([8, 9]);
            expect((await loaded.points("poly", "vertices"))[0]).eqls([8, 9]);
            expect((await loaded.points("pl", "points"))[0]).eqls([8, 9]);
            expect((await loaded.sv("V")).head.map((x: any) => x.tree)).eqls([
                8, 9,
            ]);
            expect(loaded.diagnostics()).eqls([]);
        },
    );

    it(
        "an updateValue giving another dimension is refused, with a warning",
        { tags: [...principle("DIAGNOSTICS-2.2"), "internal"] },
        async () => {
            const loaded = await load(`
    <math name="t">(1,2)</math>
    <point name="P">(1,2)</point>
    <math name="m">(1,2)</math>
    <point name="Pm" coords="$m"/>
    <point name="Pxy" x="1" y="2"/>
    <vector name="V">(1,2)</vector>
    <point name="P3">(1,2,3)</point>
    <graph>
      <line name="l" through="(1,2) (3,4)"/>
      <polygon name="poly" vertices="(1,2) (3,4) (5,7)"/>
      <pointList name="pl">(1,2) (3,4)</pointList>
    </graph>
    <updateValue name="ut" target="$t" newValue="(4,5,6)"/>
    <updateValue name="uP" target="$P" newValue="(4,5,6)"/>
    <updateValue name="uPm" target="$Pm" newValue="(4,5,6)"/>
    <updateValue name="uPxy" target="$Pxy" newValue="(4,5,6)"/>
    <updateValue name="uV" target="$V" newValue="(4,5,6)"/>
    <updateValue name="uP3" target="$P3" newValue="(4,5)"/>
    <updateValue name="uPOne" target="$P" newValue="4"/>
    <updateValue name="ul" target="$l.points[2]" newValue="(4,5,6)"/>
    <updateValue name="upoly" target="$poly.vertices[2]" newValue="(4,5,6)"/>
    <updateValue name="upl" target="$pl[2]" newValue="(4,5,6)"/>
    <updateValue name="utail" target="$V.tail" newValue="(4,5,6)"/>
    <updateValue name="uPSame" target="$P" newValue="(7,8)"/>
    `);
            for (const name of [
                "ut",
                "uP",
                "uPm",
                "uPxy",
                "uV",
                "uP3",
                "uPOne",
                "ul",
                "upoly",
                "upl",
                "utail",
            ]) {
                await loaded.click(name);
            }
            expect(await loaded.text("t")).eq("(4, 5, 6)");
            for (const name of ["P", "Pm", "m", "Pxy", "V"]) {
                expect(await loaded.text(name), name).eq("(1, 2)");
            }
            expect(await loaded.text("P3")).eq("(1, 2, 3)");
            expect(await loaded.points("l", "points")).eqls([
                [1, 2],
                [3, 4],
            ]);
            expect(await loaded.points("poly", "vertices")).eqls([
                [1, 2],
                [3, 4],
                [5, 7],
            ]);
            expect(await loaded.points("pl", "points")).eqls([
                [1, 2],
                [3, 4],
            ]);
            expect((await loaded.sv("V")).tail.map((x: any) => x.tree)).eqls([
                0, 0,
            ]);

            // `$Pm` takes its coordinates from `m`, a `<math>` a reader can
            // write to (an action writes to it through `$Pm`), which counts as a
            // value whose dimension can change, though only `$Pm`, which keeps
            // its dimension, writes to it: an info (DIAGNOSTICS-2.2)
            expect(loaded.diagnostics()).eqls([
                { type: "warning", code: "doenet-w0223" },
                { type: "info", code: "doenet-w0223" },
                ...Array(8).fill({ type: "warning", code: "doenet-w0223" }),
            ]);
            const advice = (n: number) =>
                `An action doesn't change the dimension of a point, vector or other graphical object: give the new value ${n} coordinates.`;
            const has = (n: number, k: number) =>
                `it has ${n} coordinates, and the new value has ${k}. ${advice(n)}`;
            expect(loaded.messages("doenet-w0223")).eqls([
                `This \`<updateValue>\` can't set \`$P\`: ${has(2, 3)}`,
                `This \`<updateValue>\` can't set \`$Pm\`: ${has(2, 3)}`,
                `This \`<updateValue>\` can't set \`$Pxy\`: ${has(2, 3)}`,
                `This \`<updateValue>\` can't set \`$V\`: ${has(2, 3)}`,
                `This \`<updateValue>\` can't set \`$P3\`: ${has(3, 2)}`,
                `This \`<updateValue>\` can't set \`$P\`: ${has(2, 1)}`,
                `This \`<updateValue>\` can't set \`$l.points[2]\`: ${has(2, 3)}`,
                `This \`<updateValue>\` can't set \`$poly.vertices[2]\`: ${has(2, 3)}`,
                `This \`<updateValue>\` can't set \`$pl[2]\`: ${has(2, 3)}`,
                `This \`<updateValue>\` can't set \`$V.tail\`: ${has(2, 3)}`,
            ]);

            // the same dimension is written, with no message
            await loaded.click("uPSame");
            expect(await loaded.text("P")).eq("(7, 8)");
            expect(loaded.diagnostics().length).eq(10);
        },
    );

    // The level of a refusal follows where the two dimensions come from
    // (DIAGNOSTICS-2.2), not whether the point's value can change: a warning when
    // the DoenetML decides both the object's dimension and the new value's,
    // though a reader drags `P`, `V` and `Q` (no edit changes a point's or
    // vector's dimension); an info when either depends on a value, an input
    // the object's coordinates come from or one `newValue` reads.
    it(
        "a refused write of another dimension is a warning when the DoenetML decides both dimensions",
        { tags: [...principle("DIAGNOSTICS-2.2"), "internal"] },
        async () => {
            const loaded = await load(`
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q">(1,2,3)</point>
      <vector name="V">(1,2)</vector>
      <point name="Pc" coords="$P"/>
      <point name="Pe" extend="$P"/>
      <vector name="W" displacement="$V"/>
    </graph>
    <mathInput name="mi">(1,2)</mathInput>
    <point name="Pmi" coords="$mi"/>
    <mathInput name="nv">(4,5,6)</mathInput>
    <updateValue name="uPc" target="$Pc" newValue="(4,5,6)"/>
    <updateValue name="uPe" target="$Pe" newValue="(4,5,6)"/>
    <updateValue name="uW" target="$W" newValue="(4,5,6)"/>
    <updateValue name="uQ" target="$P" newValue="$Q"/>
    <updateValue name="uPmi" target="$Pmi" newValue="(4,5,6)"/>
    <updateValue name="uNv" target="$P" newValue="$nv"/>
    `);
            for (const name of ["uPc", "uPe", "uW", "uQ", "uPmi", "uNv"]) {
                await loaded.click(name);
            }
            for (const name of ["P", "Pc", "Pe", "V", "W", "Pmi"]) {
                expect(await loaded.text(name), name).eq("(1, 2)");
            }
            expect(loaded.diagnostics()).eqls([
                ...Array(4).fill({ type: "warning", code: "doenet-w0223" }),
                ...Array(2).fill({ type: "info", code: "doenet-w0223" }),
            ]);
            const has = `it has 2 coordinates, and the new value has 3. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.`;
            expect(loaded.messages("doenet-w0223")).eqls(
                ["$Pc", "$Pe", "$W", "$P", "$Pmi", "$P"].map(
                    (target) =>
                        `This \`<updateValue>\` can't set \`${target}\`: ${has}`,
                ),
            );
        },
    );

    // A refused whole-list write is a warning when the refusal of any
    // offending entry is decided by the DoenetML, and it names that entry,
    // though an earlier one depends on a value; it is an info, naming the
    // first offending entry, only when every one depends on a value
    // (DIAGNOSTICS-2.2).
    for (const [list, newValue, level, entry] of [
        ["$Pmi $P", "(1,2,3) (5,6,7)", "warning", 2],
        ["$Pmi $Pc", "(1,2,3) (5,6,7)", "warning", 2],
        ["$Pmi $Pe", "(1,2,3) (5,6,7)", "warning", 2],
        ["$Pmi $Pmi2", "(1,2,3) (5,6,7)", "info", 1],
        // points a reader drags keep their dimension, so `newValue`'s is
        // decided by the DoenetML
        ["$P $Pc", "$Q $Q3", "warning", 1],
        ["$P $Pc", "$nvl", "info", 1],
    ] as const) {
        it(
            `a refused whole-list write names the entry the DoenetML decides: ${list}, newValue ${newValue} (DIAGNOSTICS-2.2)`,
            {
                tags: [...principle("DIAGNOSTICS-2.2"), "internal"],
            },
            async () => {
                const loaded = await load(`
    <graph>
      <point name="P">(1,2)</point>
      <point name="Pc" coords="$P"/>
      <point name="Pe" extend="$P"/>
      <point name="Q">(1,2,3)</point>
      <point name="Q3">(5,6,7)</point>
    </graph>
    <mathInput name="mi">(1,2)</mathInput>
    <point name="Pmi" coords="$mi"/>
    <mathInput name="mi2">(3,4)</mathInput>
    <point name="Pmi2" coords="$mi2"/>
    <mathInput list name="nvl">(1,2,3),(5,6,7)</mathInput>
    <pointList name="l">${list}</pointList>
    <updateValue name="u" target="$l" newValue="${newValue}"/>
    `);
                const before = await loaded.points("l", "pointCoords");
                await loaded.click("u");
                expect(await loaded.points("l", "pointCoords")).eqls(before);
                expect(loaded.diagnostics()).eqls([
                    { type: level, code: "doenet-w0223" },
                ]);
                expect(loaded.messages("doenet-w0223")).eqls([
                    `This \`<updateValue>\` can't set \`$l\`: its entries come from elsewhere, and each keeps its own dimension: entry ${entry} has 2 coordinates, and the new value's entry ${entry} has 3, so no entry is set. An action doesn't change the dimension of a point, vector or other graphical object.`,
                ]);
            },
        );
    }

    // `newValue` is not simplified by default, and a typed value isn't
    // either: vector arithmetic (`$P+(1,1)`, `2(3,4)`) is a tuple once
    // evaluated, so it is counted, and written, as the coordinates it
    // evaluates to, as `simplify` gives, not as one coordinate (#2775).
    it(
        "vector arithmetic is written as the coordinates it evaluates to",
        { tags: ["internal"] },
        async () => {
            const loaded = await load(`
    <point name="P">(1,2)</point>
    <vector name="V">(1,2)</vector>
    <graph>
      <polygon name="poly" vertices="(1,2) (3,4) (5,7)"/>
      <pointList name="pl">(1,2) (3,4)</pointList>
      <vectorList name="vl">(1,2) (3,4,5)</vectorList>
    </graph>
    <updateValue name="uP" target="$P" newValue="$P+(1,1)"/>
    <updateValue name="uV" target="$V" newValue="2$V"/>
    <updateValue name="uHead" target="$V.head" newValue="$V.head+(1,1)"/>
    <updateValue name="uPoly" target="$poly.vertices[2]" newValue="$poly.vertices[2]+(1,1)"/>
    <updateValue name="uPl" target="$pl[1]" newValue="$pl[1]+(1,1)"/>
    <updateValue name="uVl" target="$vl[1]" newValue="(1,1)+(2,2)"/>
    <updateValue name="uPlWhole" target="$pl" newValue="(1,1)+(2,2) (1,2,3)"/>
    <updateValue name="uThree" target="$P" newValue="$P+(1,1,1)"/>
    <mathInput name="iP">$P</mathInput>
    <mathInput name="iV">$V</mathInput>
    <mathInput name="iPl">$pl[2]</mathInput>
    <mathInput name="iTail">$V.tail</mathInput>
    <mathInput name="iVlTail">$vl[1].tail</mathInput>
    <point name="One">3</point>
    <mathInput name="iOne">$One</mathInput>
    <mathInput list name="iVlList">$vl</mathInput>
    <vectorList name="vlc"><vector>(1,2)</vector><vector>(3,4,5)</vector></vectorList>
    <mathInput list name="iVlcList">$vlc</mathInput>
    `);
            for (const name of ["uP", "uV", "uHead", "uPoly", "uPl", "uVl"]) {
                await loaded.click(name);
            }
            expect(await loaded.text("P")).eq("(2, 3)");
            expect(await loaded.text("V")).eq("(3, 5)");
            expect(await loaded.points("poly", "vertices")).eqls([
                [1, 2],
                [4, 5],
                [5, 7],
            ]);
            expect(await loaded.points("pl", "points")).eqls([
                [2, 3],
                [3, 4],
            ]);
            expect(await loaded.points("vl", "vectorDisplacements")).eqls([
                [3, 3],
                [3, 4, 5],
            ]);
            expect(loaded.diagnostics()).eqls([]);

            await loaded.type("iP", "2(3,4)");
            expect(await loaded.text("P")).eq("(6, 8)");
            await loaded.type("iP", "x(1,2)");
            expect(await loaded.text("P")).eq("(x, 2 x)");
            await loaded.type("iV", "(1,1)+(2,2)");
            expect(await loaded.text("V")).eq("(3, 3)");
            await loaded.type("iPl", "2(1,1)");
            expect(await loaded.points("pl", "points")).eqls([
                [2, 3],
                [2, 2],
            ]);
            await loaded.type("iTail", "(1,1)-(1,0)");
            expect((await loaded.sv("V")).tail.map((x: any) => x.tree)).eqls([
                0, 1,
            ]);
            // the tail of a two-dimensional item of a vector list
            await loaded.type("iVlTail", "(1,1)+(2,2)");
            expect(
                (await loaded.sv("vl")).entryTails.map((x: any) =>
                    x.toString(),
                ),
            ).eqls(["(3, 3)", "(0, 0, 0)"]);

            // a whole-list write takes each entry as it evaluates
            await loaded.click("uPlWhole");
            expect(
                (await loaded.sv("pl")).pointCoords.map((x: any) =>
                    x.toString(),
                ),
            ).eqls(["(3, 3)", "(1, 2, 3)"]);

            // a sum of another dimension still snaps back, as do three
            // coordinates typed for a point of two
            await loaded.type("iP", "(1,2)+(1,2,3)");
            await loaded.type("iP", "3(1,1,1)");
            expect(await loaded.text("P")).eq("(x, 2 x)");
            await loaded.click("uThree");
            expect(await loaded.text("P")).eq("(x, 2 x)");
            expect(loaded.diagnostics().map((d: any) => d.code)).eqls([
                "doenet-w0223",
            ]);

            // a point of one coordinate, which took a sum of tuples as that
            // coordinate, counts the two it evaluates to and snaps back
            await loaded.type("iOne", "(1,2)+(3,4)");
            expect(await loaded.text("One")).eq("3");
            await loaded.type("iOne", "4");
            expect(await loaded.text("One")).eq("4");

            // a list input bound to a vector list, of its own pieces or from
            // `<vector>` children, takes each entry as it evaluates, so its
            // dimension stays two, not one coordinate
            await loaded.type("iVlList", "2(1,1),(3,4,5)");
            expect((await loaded.sv("vl")).entryNumDimensions).eqls([2, 3]);
            expect(await loaded.points("vl", "vectorDisplacements")).eqls([
                [2, 2],
                [3, 4, 5],
            ]);
            await loaded.type("iVlcList", "(1,1)+(2,2),(3,4,5)");
            expect(await loaded.points("vlc", "vectorDisplacements")).eqls([
                [3, 3],
                [3, 4, 5],
            ]);
        },
    );

    it(
        "a matrixInput bound to a vector keeps its size; bound to a math it changes",
        { tags: [...principle("INTERACTION-1.6"), "internal"] },
        async () => {
            const loaded = await load(`
    <vector name="V">(1,2)</vector>
    <math name="mm">(1,2)</math>
    <matrixInput name="miV">$V</matrixInput>
    <matrixInput name="mim">$mm</matrixInput>
    `);
            await updateMatrixInputNumRows({
                numRows: 3,
                componentIdx: await loaded.resolvePathToNodeIdx("miV"),
                core: loaded.core,
            });
            await updateMatrixInputNumColumns({
                numColumns: 2,
                componentIdx: await loaded.resolvePathToNodeIdx("miV"),
                core: loaded.core,
            });
            await updateMatrixInputNumRows({
                numRows: 1,
                componentIdx: await loaded.resolvePathToNodeIdx("miV"),
                core: loaded.core,
            });
            expect(await loaded.text("V")).eq("(1, 2)");
            expect((await loaded.sv("miV")).value.toString()).eq("[[1], [2]]");

            await updateMatrixInputNumRows({
                numRows: 3,
                componentIdx: await loaded.resolvePathToNodeIdx("mim"),
                core: loaded.core,
            });
            expect(await loaded.text("mm")).eq("(1, 2, ＿)");
        },
    );

    it(
        "an edit is refused after a reload too, and one of the same dimension is kept",
        { tags: [...principle("INTERACTION-1.6"), "internal"] },
        async () => {
            let loaded = await load(table("(1,2)"));
            await loaded.type("iP", "(4,5)");
            await loaded.type("iV", "(6,7,8)");
            await loaded.type("iPm", "(6,7,8)");
            expect(await loaded.text("P")).eq("(4, 5)");
            expect(await loaded.text("V")).eq("(1, 2)");

            loaded = await loaded.reload();
            expect(await loaded.text("P")).eq("(4, 5)");
            expect(await loaded.text("V")).eq("(1, 2)");
            expect(await loaded.text("m")).eq("(1, 2)");
            expect((await loaded.sv("iV")).value.toString()).eq("(1, 2)");

            for (const name of ["iP", "iPm", "iV"]) {
                await loaded.type(name, "(9,9,9)");
            }
            expect(await loaded.text("P")).eq("(4, 5)");
            expect(await loaded.text("Pm")).eq("(1, 2)");
            expect(await loaded.text("m")).eq("(1, 2)");
            expect(await loaded.text("V")).eq("(1, 2)");
        },
    );

    // An entry of a list of points has its source's own dimension (LISTS-2.2): an edit through the entry is judged against it, and a drag
    // writes to the source only its own coordinates, however many the
    // list's other entries have.
    for (const list of [
        `<pointList name="l">$P $Q</pointList>`,
        `<collect name="l" componentType="point" from="$g"/>`,
    ]) {
        it(`an entry of a list with points of two dimensions keeps its source's: ${list}`, async () => {
            const loaded = await load(`
    <graph name="g">
      <point name="P">(1,2)</point>
      <point name="Q">(3,4,5)</point>
    </graph>
    ${list}
    <graph><point name="A">$l[1]</point></graph>
    <mathInput name="i1">$l[1]</mathInput>
    <mathInput name="i2">$l[2]</mathInput>
    <updateValue name="u1" target="$l[1]" newValue="(9,9)"/>
    <updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>
    <updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>
    `);
            await loaded.type("i1", "(7,8)");
            expect(await loaded.text("P")).eq("(7, 8)");
            await loaded.type("i1", "(6,6,0)");
            expect(await loaded.text("P")).eq("(7, 8)");
            await loaded.type("i2", "(6,6)");
            expect(await loaded.text("Q")).eq("(3, 4, 5)");
            await loaded.type("i2", "(6,6,6)");
            expect(await loaded.text("Q")).eq("(6, 6, 6)");

            for (const name of ["u1Three", "u2Two", "u1"]) {
                await loaded.click(name);
            }
            expect(await loaded.text("P")).eq("(9, 9)");
            expect(await loaded.text("Q")).eq("(6, 6, 6)");
            const advice = (n: number) =>
                `An action doesn't change the dimension of a point, vector or other graphical object: give the new value ${n} coordinates.`;
            expect(loaded.messages("doenet-w0223")).eqls([
                `This \`<updateValue>\` can't set \`$l[1]\`: it has 2 coordinates, and the new value has 3. ${advice(2)}`,
                `This \`<updateValue>\` can't set \`$l[2]\`: it has 3 coordinates, and the new value has 2. ${advice(3)}`,
            ]);

            // a drag keeps the dimension
            await loaded.drag("A", -5, -6);
            expect(await loaded.text("P")).eq("(-5, -6)");
            expect((await loaded.sv("P")).numDimensions).eq(2);
        });
    }

    it("a drag of an entry of a pointList with points of two dimensions keeps its source's", async () => {
        const loaded = await load(`
    <point name="P">(1,2)</point>
    <point name="Q">(3,4,5)</point>
    <graph><pointList name="pl">$P $Q</pointList></graph>
    `);
        for (const [listEntryIndex, x] of [
            [0, -5],
            [1, -7],
        ]) {
            await loaded.core.requestAction({
                componentIdx: await loaded.resolvePathToNodeIdx("pl"),
                actionName: "movePoint",
                args: { x, y: x - 1, listEntryIndex },
            });
        }
        expect(await loaded.text("P")).eq("(-5, -6)");
        expect(await loaded.text("Q")).eq("(-7, -8, 5)");
    });

    // An entry of a `<vectorList>` keeps the dimension of the `<vector>` it
    // comes from (LISTS-2.2), as an entry of a `<pointList>` does: it is
    // shown with it, and an edit through the entry is judged against it.
    it(
        "an entry of a vectorList with vectors of two dimensions keeps its source's",
        { tags: ["internal"] },
        async () => {
            const loaded = await load(`
    <graph>
      <vector name="V">(1,2)</vector>
      <vector name="W">(3,4,5)</vector>
    </graph>
    <graph><vectorList name="vl">$V $W</vectorList></graph>
    <graph><vector name="A">$vl[1]</vector></graph>
    <mathInput name="i1">$vl[1]</mathInput>
    <mathInput name="i2">$vl[2]</mathInput>
    <updateValue name="u1" target="$vl[1]" newValue="(9,9)"/>
    <updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>
    `);
            expect((await loaded.sv("i1")).value.toString()).eq("(1, 2)");
            await loaded.type("i1", "(7,8)");
            expect(await loaded.text("V")).eq("(7, 8)");
            // a third coordinate V does not have snaps back, 0 or not, rather
            // than being dropped
            await loaded.type("i1", "(6,6,0)");
            expect(await loaded.text("V")).eq("(7, 8)");
            await loaded.type("i1", "(5,5,3)");
            expect(await loaded.text("V")).eq("(7, 8)");
            expect((await loaded.sv("i1")).value.toString()).eq("(7, 8)");
            await loaded.type("i2", "(6,6)");
            expect(await loaded.text("W")).eq("(3, 4, 5)");

            await loaded.click("u1Three");
            await loaded.click("u1");
            expect(await loaded.text("V")).eq("(9, 9)");
            expect(loaded.messages("doenet-w0223")).eqls([
                "This `<updateValue>` can't set `$vl[1]`: it has 2 coordinates, and the new value has 3. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.",
            ]);

            // a drag keeps the dimension
            await loaded.core.requestAction({
                componentIdx: await loaded.resolvePathToNodeIdx("vl"),
                actionName: "moveVector",
                args: { headcoords: [-5, -6], listEntryIndex: 0 },
            });
            expect(await loaded.text("V")).eq("(-5, -6)");
            await loaded.core.requestAction({
                componentIdx: await loaded.resolvePathToNodeIdx("A"),
                actionName: "moveVector",
                args: { headcoords: [-2, -3] },
            });
            expect(await loaded.text("V")).eq("(-2, -3)");
            expect((await loaded.sv("V")).numDimensions).eq(2);

            // and so after a reload
            const reloaded = await loaded.reload();
            expect(await reloaded.text("V")).eq("(-2, -3)");
            await reloaded.type("i1", "(1,1)");
            expect(await reloaded.text("V")).eq("(1, 1)");
        },
    );

    it(
        "an item of a pointList of its own pieces keeps its own dimension",
        { tags: ["internal"] },
        async () => {
            const loaded = await load(`
    <pointList name="pl">(1,2) (3,4,5)</pointList>
    <mathInput name="i1">$pl[1]</mathInput>
    `);
            expect((await loaded.sv("i1")).value.toString()).eq("(1, 2)");
            await loaded.type("i1", "(7,8)");
            expect(await loaded.points("pl", "pointCoords")).eqls([
                [7, 8],
                [3, 4, 5],
            ]);
            await loaded.type("i1", "(6,6,0)");
            expect(await loaded.points("pl", "pointCoords")).eqls([
                [7, 8],
                [3, 4, 5],
            ]);
            expect((await loaded.sv("i1")).value.toString()).eq("(7, 8)");
        },
    );

    // A list of its own pieces takes any value set as a whole (ACTIONS-1.4):
    // its entries are values written in it, replaced as text is, so a
    // whole-list write may change their dimension, as their count. An edit
    // of one entry still keeps its dimension (INTERACTION-1.6).
    for (const [tag, variable] of [
        ["pointList", "pointCoords"],
        ["vectorList", "vectorDisplacements"],
    ]) {
        it(
            `a whole-list write to a ${tag} of its own pieces may change its entries' dimensions`,
            { tags: ["internal"] },
            async () => {
                const loaded = await load(`
    <${tag} name="l">(1,2) (3,4)</${tag}>
    <updateValue name="u3" target="$l" newValue="(1,2,3) (4,5,6)"/>
    <updateValue name="uMixed" target="$l" newValue="(7,8,9) (1,1) 2"/>
    <updateValue name="u1Two" target="$l[1]" newValue="(5,5)"/>
    <mathInput list name="mi">$l</mathInput>
    <mathInput name="i1">$l[1]</mathInput>
    `);
                const entries = () => loaded.points("l", variable);
                await loaded.click("u3");
                expect(await entries()).eqls([
                    [1, 2, 3],
                    [4, 5, 6],
                ]);
                expect((await loaded.sv("l")).numDimensions).eq(3);

                // one entry keeps its dimension
                await loaded.click("u1Two");
                await loaded.type("i1", "(5,5)");
                expect(await entries()).eqls([
                    [1, 2, 3],
                    [4, 5, 6],
                ]);
                expect(loaded.messages("doenet-w0223")).eqls([
                    "This `<updateValue>` can't set `$l[1]`: it has 3 coordinates, and the new value has 2. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 3 coordinates.",
                ]);

                // a bound list input is the same write (INTERACTION-1.7)
                await loaded.type("mi", "(1,2),(3,4)");
                expect(await entries()).eqls([
                    [1, 2],
                    [3, 4],
                ]);
                expect((await loaded.sv("l")).numDimensions).eq(2);
                // each entry is shown with its own dimension (LISTS-2.2)
                await loaded.click("uMixed");
                expect((await loaded.sv("l")).entryTexts).eqls([
                    "(7, 8, 9)",
                    "(1, 1)",
                    "2",
                ]);
                expect(loaded.messages("doenet-w0223").length).eq(1);

                // the entries keep the dimensions written, through a reload
                const reloaded = await loaded.reload();
                expect((await reloaded.sv("l")).entryNumDimensions).eqls([
                    3, 2, 1,
                ]);
                await reloaded.type("i1", "(4,4)");
                await reloaded.type("mi", "(1,2,3),(3,4,5)");
                expect(await reloaded.points("l", variable)).eqls([
                    [1, 2, 3],
                    [3, 4, 5],
                ]);
            },
        );
    }

    // A list whose entries come from elsewhere writes each through its
    // source (ACTIONS-1.4), which keeps its dimension (INTERACTION-1.6): a
    // whole-list write giving one of them another dimension snaps back
    // whole, with `doenet-w0223` naming the entry. Its level is the one a
    // write to that entry's source alone gives (DIAGNOSTICS-2.2): a warning for a
    // point written with a literal, reached by a reference or not (`$P` here
    // as for `target="$P"`), and an info for one whose coordinates come from
    // an input (`$Pmi`), so whose dimension can change.
    for (const [tag, variable, list, levels] of [
        ["pointList", "pointCoords", "$P $Q", ["warning", "warning"]],
        ["pointList", "pointCoords", "$P (3,4)", ["warning", "warning"]],
        [
            "pointList",
            "pointCoords",
            "<point>(1,2)</point><point>(3,4)</point>",
            ["warning", "warning"],
        ],
        ["pointList", "pointCoords", "$Pmi $Q", ["info", "warning"]],
        [
            "vectorList",
            "vectorDisplacements",
            "$V (3,4)",
            ["warning", "warning"],
        ],
        // an item of a list or a property is asked of the component it is
        // of, as `target="$vl0[1]"` and `target="$P.coords"` are
        [
            "vectorList",
            "vectorDisplacements",
            "$vl0[1] (3,4)",
            ["warning", "warning"],
        ],
        ["pointList", "pointCoords", "$P.coords $Q", ["warning", "warning"]],
        // a `<list>` of points is a `<pointList>`
        ["list", "pointCoords", "$P $Q", ["warning", "warning"]],
    ] as const) {
        it(
            `a whole-list write to a ${tag} from elsewhere keeps each entry's dimension: ${list}`,
            { tags: [...principle("DIAGNOSTICS-2.2"), "internal"] },
            async () => {
                const loaded = await load(`
    <point name="P">(1,2)</point>
    <point name="Q">(3,4)</point>
    <vector name="V">(1,2)</vector>
    <mathInput name="mPmi">(1,2)</mathInput>
    <point name="Pmi" coords="$mPmi"/>
    <vectorList name="vl0">(1,2) (9,9)</vectorList>
    <${tag} name="l">${list}</${tag}>
    <updateValue name="u12" target="$l" newValue="(1,2,3) (5,6)"/>
    <updateValue name="u2" target="$l" newValue="(5,6) (1,2,3)"/>
    <updateValue name="uSame" target="$l" newValue="(7,8) (5,6)"/>
    <mathInput list name="mi">$l</mathInput>
    `);
                const entries = () => loaded.points("l", variable);
                await loaded.click("u12");
                await loaded.click("u2");
                await loaded.type("mi", "(9,9,9),(8,8)");
                expect(await entries()).eqls([
                    [1, 2],
                    [3, 4],
                ]);
                const message = (entry: number) =>
                    `This \`<updateValue>\` can't set \`$l\`: its entries come from elsewhere, and each keeps its own dimension: entry ${entry} has 2 coordinates, and the new value's entry ${entry} has 3, so no entry is set. An action doesn't change the dimension of a point, vector or other graphical object.`;
                expect(loaded.messages("doenet-w0223")).eqls([
                    message(1),
                    message(2),
                ]);
                expect(loaded.diagnostics()).eqls(
                    levels.map((type) => ({ type, code: "doenet-w0223" })),
                );

                await loaded.click("uSame");
                expect(await entries()).eqls([
                    [7, 8],
                    [5, 6],
                ]);
                expect(loaded.messages("doenet-w0223").length).eq(2);
            },
        );
    }

    // An item of a `<vectorList>` written as text keeps its own dimension
    // (LISTS-2.2), as one from a `<vector>` does and as an item of a
    // `<pointList>` does: `(1,2)` beside `(3,4,5)` is two-dimensional, and
    // shown so.
    it(
        "an item of a vectorList of its own pieces keeps its own dimension",
        { tags: ["internal"] },
        async () => {
            const loaded = await load(`
    <math name="m">(3,4,5)</math>
    <vectorList name="vl">(1,2) $m</vectorList>
    <mathInput name="i1">$vl[1]</mathInput>
    <mathInput name="im">$m</mathInput>
    <updateValue name="u1" target="$vl[1]" newValue="(9,9)"/>
    <updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>
    `);
            const vectors = () => loaded.points("vl", "vectorDisplacements");
            expect(await vectors()).eqls([
                [1, 2],
                [3, 4, 5],
            ]);
            expect((await loaded.sv("i1")).value.toString()).eq("(1, 2)");
            await loaded.type("i1", "(7,8)");
            expect(await vectors()).eqls([
                [7, 8],
                [3, 4, 5],
            ]);
            // a third coordinate the item does not have snaps back, 0 or not
            await loaded.type("i1", "(6,6,0)");
            await loaded.type("i1", "(5,5,3)");
            expect(await vectors()).eqls([
                [7, 8],
                [3, 4, 5],
            ]);
            expect((await loaded.sv("i1")).value.toString()).eq("(7, 8)");

            await loaded.click("u1Three");
            expect(await vectors()).eqls([
                [7, 8],
                [3, 4, 5],
            ]);
            await loaded.click("u1");
            expect(await vectors()).eqls([
                [9, 9],
                [3, 4, 5],
            ]);
            expect(loaded.messages("doenet-w0223")).eqls([
                "This `<updateValue>` can't set `$vl[1]`: it has 2 coordinates, and the new value has 3. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.",
            ]);

            // the item is still two-dimensional: with `m` two-dimensional, so
            // is the list
            await loaded.type("im", "(3,4)");
            expect(await vectors()).eqls([
                [9, 9],
                [3, 4],
            ]);

            // and so after a reload
            const reloaded = await loaded.reload();
            await reloaded.type("i1", "(1,1,1)");
            await reloaded.type("i1", "(2,2)");
            expect(await reloaded.points("vl", "vectorDisplacements")).eqls([
                [2, 2],
                [3, 4],
            ]);
        },
    );

    // A vector copying a two-dimensional item of a `<vectorList>` beside a
    // three-dimensional one has the item's dimension, and is written as
    // the item is. A write through `$S.displacement`, which writes each
    // coordinate on its own, of another dimension is refused whole.
    for (const [description, items] of [
        ["text", "(1,2) (3,4,5)"],
        ["a vector", "$V (3,4,5)"],
    ]) {
        it(
            `a vector copying an item of a vectorList from ${description} keeps the item's dimension`,
            { tags: ["internal"] },
            async () => {
                const loaded = await load(`
    <vector name="V">(1,2)</vector>
    <vectorList name="vl">${items}</vectorList>
    <vector name="S" extend="$vl[1]"/>
    <vector name="S2" extend="$S"/>
    <mathInput name="iS">$S</mathInput>
    <mathInput name="iSd">$S.displacement</mathInput>
    <updateValue name="u3" target="$S2" newValue="(7,8,9)"/>
    <updateValue name="u2" target="$S2" newValue="(7,8)"/>
    `);
                const vectors = () =>
                    loaded.points("vl", "vectorDisplacements");
                expect(await loaded.text("S")).eq("(1, 2)");
                await loaded.type("iSd", "(3,3,3)");
                expect(await vectors()).eqls([
                    [1, 2],
                    [3, 4, 5],
                ]);
                await loaded.type("iS", "(4,4,4)");
                expect(await vectors()).eqls([
                    [1, 2],
                    [3, 4, 5],
                ]);
                await loaded.type("iSd", "(3,3,0)");
                expect(await vectors()).eqls([
                    [1, 2],
                    [3, 4, 5],
                ]);
                await loaded.type("iSd", "(3,3)");
                expect(await vectors()).eqls([
                    [3, 3],
                    [3, 4, 5],
                ]);

                await loaded.click("u3");
                expect(await vectors()).eqls([
                    [3, 3],
                    [3, 4, 5],
                ]);
                expect(loaded.messages("doenet-w0223")).eqls([
                    "This `<updateValue>` can't set `$S2`: it has 2 coordinates, and the new value has 3. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.",
                ]);
                await loaded.click("u2");
                expect(await vectors()).eqls([
                    [7, 8],
                    [3, 4, 5],
                ]);
                expect(loaded.messages("doenet-w0223").length).eq(1);
            },
        );
    }

    // A vector whose displacement is an item of a `<vectorList>`, written
    // whole as its content or `displacement`, has the item's own dimension
    // and judges an edit by it, as `<vector extend="$vl[1]"/>` does (LISTS-2.2, #2775): `(7,8)` is the 2D item's, `(7,8,9)` and `(6,6,0)` are
    // refused with `doenet-w0223`.
    for (const vector of [
        `<vector name="A">$vl[1]</vector>`,
        `<vector name="A" displacement="$vl[1]"/>`,
    ]) {
        it(
            `a vector reading an item of a vectorList keeps the item's dimension: ${vector}`,
            { tags: ["internal"] },
            async () => {
                const loaded = await load(`
    <vectorList name="vl">(1,2) (3,4,5)</vectorList>
    ${vector}
    <vector name="L" displacement="(1,2,0)"/>
    <mathInput name="iA">$A</mathInput>
    <updateValue name="u3" target="$A" newValue="(7,8,9)"/>
    <updateValue name="u2" target="$A" newValue="(7,8)"/>
    <updateValue name="u20" target="$A" newValue="(6,6,0)"/>
    <updateValue name="uL" target="$L" newValue="(7,8)"/>
    `);
                const vectors = () =>
                    loaded.points("vl", "vectorDisplacements");
                expect(await loaded.text("A")).eq("(1, 2)");
                await loaded.click("u3");
                expect(await vectors()).eqls([
                    [1, 2],
                    [3, 4, 5],
                ]);
                await loaded.click("u2");
                expect(await vectors()).eqls([
                    [7, 8],
                    [3, 4, 5],
                ]);
                expect(await loaded.text("A")).eq("(7, 8)");
                await loaded.click("u20");
                expect(await vectors()).eqls([
                    [7, 8],
                    [3, 4, 5],
                ]);

                await loaded.type("iA", "(4,4,4)");
                expect(await loaded.text("A")).eq("(7, 8)");
                await loaded.type("iA", "(4,4)");
                expect(await vectors()).eqls([
                    [4, 4],
                    [3, 4, 5],
                ]);

                // a vector whose displacement is written as text keeps its own
                await loaded.click("uL");
                expect(await loaded.text("L")).eq("(1, 2, 0)");

                expect(loaded.messages("doenet-w0223")).eqls([
                    "This `<updateValue>` can't set `$A`: it has 2 coordinates, and the new value has 3. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.",
                    "This `<updateValue>` can't set `$A`: it has 2 coordinates, and the new value has 3. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.",
                    "This `<updateValue>` can't set `$L`: it has 3 coordinates, and the new value has 2. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 3 coordinates.",
                ]);
            },
        );
    }

    // The tail of an item of a `<vectorList>` keeps the item's dimension:
    // another snaps back whole, rather than being cut to the `<vector>` the
    // item comes from (INTERACTION-1.6, #2775).
    it(
        "the tail of an item of a vectorList keeps the item's dimension",
        { tags: ["internal"] },
        async () => {
            const loaded = await load(`
    <vector name="V">(1,2)</vector>
    <vectorList name="vl">$V (3,4,5) (6,7)</vectorList>
    <updateValue name="u1Three" target="$vl[1].tail" newValue="(1,2,3)"/>
    <updateValue name="u1" target="$vl[1].tail" newValue="(1,2)"/>
    <updateValue name="u1Zero" target="$vl[1].tail" newValue="(2,2,0)"/>
    <updateValue name="u3Three" target="$vl[3].tail" newValue="(1,1,1)"/>
    <updateValue name="u3" target="$vl[3].tail" newValue="(1,1)"/>
    <updateValue name="u2" target="$vl[2].tail" newValue="(1,1,1)"/>
    <mathInput name="iTail">$vl[1].tail</mathInput>
    `);
            const tails = async () =>
                (await loaded.sv("vl")).entryTails.map((x: any) =>
                    x.toString(),
                );
            const tailV = async () =>
                (await loaded.sv("V")).tail.map((x: any) => x.tree);
            await loaded.click("u1Three");
            expect(await tailV()).eqls([0, 0]);
            await loaded.click("u1");
            expect(await tailV()).eqls([1, 2]);
            expect(await loaded.text("V")).eq("(1, 2)");
            // a third coordinate, 0 or not, is refused
            await loaded.click("u1Zero");
            expect(await tailV()).eqls([1, 2]);
            for (const name of ["u3Three", "u3", "u2"]) {
                await loaded.click(name);
            }
            // each tail has its item's own dimension (LISTS-2.2)
            expect(await tails()).eqls(["(1, 2)", "(1, 1, 1)", "(1, 1)"]);

            await loaded.type("iTail", "(5,5,5)");
            expect(await tailV()).eqls([1, 2]);
            await loaded.type("iTail", "(5,5)");
            expect(await tailV()).eqls([5, 5]);

            const message = (reference: string) =>
                `This \`<updateValue>\` can't set \`${reference}\`: it has 2 coordinates, and the new value has 3. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.`;
            expect(loaded.messages("doenet-w0223")).eqls([
                message("$vl[1].tail"),
                message("$vl[1].tail"),
                message("$vl[3].tail"),
            ]);
        },
    );

    // So does its head: an `<updateValue>` giving it another dimension is
    // refused saying why (DIAGNOSTICS-2.1, INTERACTION-1.6), as one of the item or its
    // tail is, and vector arithmetic is the coordinates it evaluates to.
    it(
        "the head of an item of a vectorList keeps the item's dimension",
        { tags: ["internal"] },
        async () => {
            const loaded = await load(`
    <vector name="V">(1,2)</vector>
    <vectorList name="vl">$V (3,4,5) (6,7)</vectorList>
    <vectorList name="two">(1,2) (3,4)</vectorList>
    <updateValue name="u1Three" target="$vl[1].head" newValue="(1,2,3)"/>
    <updateValue name="u1" target="$vl[1].head" newValue="(1,1)+(2,2)"/>
    <updateValue name="u1Zero" target="$vl[1].head" newValue="(4,4,0)"/>
    <updateValue name="u2" target="$vl[2].head" newValue="(1,1)"/>
    <updateValue name="u3Three" target="$vl[3].head" newValue="(1,1,1)"/>
    <updateValue name="uTwoZero" target="$two[1].head" newValue="(5,5,0)"/>
    `);
            for (const name of ["u1Three", "u2", "u3Three", "uTwoZero"]) {
                await loaded.click(name);
            }
            expect(await loaded.text("V")).eq("(1, 2)");
            expect(await loaded.points("vl", "vectorDisplacements")).eqls([
                [1, 2],
                [3, 4, 5],
                [6, 7],
            ]);
            expect(await loaded.points("two", "vectorDisplacements")).eqls([
                [1, 2],
                [3, 4],
            ]);
            await loaded.click("u1");
            expect(await loaded.text("V")).eq("(3, 3)");
            await loaded.click("u1Zero");
            expect(await loaded.text("V")).eq("(3, 3)");

            const message = (reference: string, has: number, needs: number) =>
                `This \`<updateValue>\` can't set \`${reference}\`: it has ${has} coordinates, and the new value has ${needs}. An action doesn't change the dimension of a point, vector or other graphical object: give the new value ${has} coordinates.`;
            expect(loaded.messages("doenet-w0223")).eqls([
                message("$vl[1].head", 2, 3),
                message("$vl[2].head", 3, 2),
                message("$vl[3].head", 2, 3),
                message("$two[1].head", 2, 3),
                message("$vl[1].head", 2, 3),
            ]);
        },
    );

    // An entry of a `<collect>` of a `<vectorList>` keeps its source's
    // dimension (LISTS-2.2, #2775): a 2D edit of a 2D item is taken.
    it(
        "an entry of a collect of a vectorList keeps the item's dimension",
        { tags: ["internal"] },
        async () => {
            const loaded = await load(`
    <vectorList name="vl">(1,2) (3,4,5)</vectorList>
    <collect componentType="vector" name="c" from="$vl"/>
    <mathInput name="i1">$c[1]</mathInput>
    <mathInput name="i2">$c[2]</mathInput>
    <updateValue name="u1" target="$c[1]" newValue="(6,6)"/>
    <updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/>
    `);
            const vectors = () => loaded.points("vl", "vectorDisplacements");
            await loaded.type("i1", "(1,3)");
            expect(await vectors()).eqls([
                [1, 3],
                [3, 4, 5],
            ]);
            await loaded.type("i1", "(1,3,4)");
            await loaded.type("i2", "(1,1)");
            expect(await vectors()).eqls([
                [1, 3],
                [3, 4, 5],
            ]);
            await loaded.type("i1", "(2,3,0)");
            await loaded.type("i2", "(1,1,1)");
            expect(await vectors()).eqls([
                [1, 3],
                [1, 1, 1],
            ]);

            await loaded.click("u1");
            await loaded.click("u1Three");
            expect(await vectors()).eqls([
                [6, 6],
                [1, 1, 1],
            ]);
            expect(loaded.messages("doenet-w0223")).eqls([
                "This `<updateValue>` can't set `$c[1]`: it has 2 coordinates, and the new value has 3. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.",
            ]);
        },
    );

    // A vector holding its own displacement, as a copy of an item of a
    // `<vectorList>` does, keeps its dimension.
    it(
        "a vector holding its displacement keeps its dimension",
        { tags: ["internal"] },
        async () => {
            const loaded = await load(`
    <vectorList name="vl">(1,2)</vectorList>
    <vector name="S" copy="$vl[1]"/>
    <mathInput name="iS">$S</mathInput>
    `);
            await loaded.type("iS", "(7,8,9)");
            expect(await loaded.text("S")).eq("(1, 2)");
            await loaded.type("iS", "(7,8)");
            expect(await loaded.text("S")).eq("(7, 8)");
        },
    );

    // `<point z="7">$Q</point>` shows `(3, 0, 7)` before a drag, as
    // `<point z="7">(3)</point>` does: `Q` gives the first coordinate, `z`
    // the third, and the one in between, which nothing gives, is the
    // point's own (VALUES-2.6). A drag writes to `Q` only the
    // coordinate it gives, and keeps the middle one as the point's own, so
    // `Q` keeps its dimension (INTERACTION-1.6).
    it("a drag writes to the source only the coordinates it gives", async () => {
        const loaded = await load(`
    <graph>
      <point name="Q">(3)</point>
      <math name="Qm">3</math>
      <point name="A" z="7">$Q</point>
      <point name="B" z="7">$Qm</point>
      <point name="C" z="7">(3)</point>
    </graph>
    `);
        for (const name of ["A", "B", "C"]) {
            expect(await loaded.text(name), name).eq("(3, 0, 7)");
        }
        for (const name of ["A", "B", "C"]) {
            await loaded.drag(name, -1, -2);
        }
        for (const name of ["A", "B", "C"]) {
            expect(await loaded.text(name), name).eq("(-1, -2, 7)");
        }
        expect(await loaded.text("Q")).eq("-1");
        expect(await loaded.text("Qm")).eq("-1");
        expect((await loaded.sv("Q")).numDimensions).eq(1);

        // and the middle coordinate, the point's own, is kept through a
        // reload
        const reloaded = await loaded.reload();
        expect(await reloaded.text("A")).eq("(-1, -2, 7)");
        expect(await reloaded.text("Q")).eq("-1");

        // a drag never changes the dimension
        await reloaded.drag("Q", 4, 5);
        expect(await reloaded.text("Q")).eq("4");
        expect(await reloaded.text("A")).eq("(4, -2, 7)");
    });
    // Lists of points and of vectors behave identically (lists are being
    // unified): an entry keeps its own dimension beside entries of another
    // (LISTS-2.2), in what is shown, in a reference to it and in what a
    // write to it may do. The same for a `<list>` of either type, of its
    // own pieces or of `<point>`/`<vector>` children.
    // (a bare `2` among the pieces makes the list's entries count as from
    // elsewhere, for a whole write's count; `(2)` is one coordinate too)
    const ownPieces = "(7,8,9) (1,1) (2)";
    for (const [description, type, list, refs] of [
        [
            "<pointList>",
            "point",
            `<pointList name="l">${ownPieces}</pointList>`,
            `<pointList name="r">$A $B $C</pointList>`,
        ],
        [
            "<vectorList>",
            "vector",
            `<vectorList name="l">${ownPieces}</vectorList>`,
            `<vectorList name="r">$A $B $C</vectorList>`,
        ],
        [
            `<list type="point">`,
            "point",
            `<list type="point" name="l">${ownPieces}</list>`,
            `<list type="point" name="r">$A $B $C</list>`,
        ],
        [
            `<list type="vector">`,
            "vector",
            `<list type="vector" name="l">${ownPieces}</list>`,
            `<list type="vector" name="r">$A $B $C</list>`,
        ],
        [
            "<list> of <point> children",
            "point",
            `<list name="l"><point>(7,8,9)</point><point>(1,1)</point><point>2</point></list>`,
            null,
        ],
        [
            "<list> of <vector> children",
            "vector",
            `<list name="l"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list>`,
            null,
        ],
    ] as const) {
        it(
            `a list of points or vectors keeps each entry's own dimension: ${description}`,
            { tags: ["internal"] },
            async () => {
                // a list of `<point>` or `<vector>` children has its entries
                // from elsewhere itself
                const fromElsewhere = refs === null ? "l" : "r";
                const loaded = await load(`
    <${type} name="A">(7,8,9)</${type}>
    <${type} name="B">(1,1)</${type}>
    <${type} name="C">2</${type}>
    <graph>${list}<point name="K">(1.1,1.4)<constrainTo>$l</constrainTo></point></graph>
    ${refs ?? ""}
    <${type} name="X" extend="$l[2]"/>
    <updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>
    <updateValue name="uRefs" target="$${fromElsewhere}" newValue="(1,1) (2,2,2) 3"/>
    <updateValue name="uWhole" target="$l" newValue="(1,2) (3,4,5)"/>
    `);
                const shown = async (name: string) => ({
                    texts: (await loaded.sv(name)).entryTexts,
                    numDimensions: (await loaded.sv(name)).entryNumDimensions,
                });
                const mixed = {
                    texts: ["(7, 8, 9)", "(1, 1)", "2"],
                    numDimensions: [3, 2, 1],
                };
                expect(await shown("l")).eqls(mixed);
                expect(await shown(fromElsewhere)).eqls(mixed);

                // a reference to an entry has its dimension
                expect(await loaded.text("X")).eq("(1, 1)");
                expect((await loaded.sv("X")).numDimensions).eq(2);

                // each entry is drawn with its own coordinates, as a `<point>`
                // or `<vector>` of its dimension is: the two-dimensional one in
                // the graph's plane
                const l = await loaded.sv("l");
                expect(
                    type === "point"
                        ? l.entryNumericalXs
                        : l.entryNumericalEndpoints,
                ).eqls(
                    type === "point"
                        ? [[7, 8, 9], [1, 1], [2]]
                        : [
                              [
                                  [0, 0, 0],
                                  [7, 8, 9],
                              ],
                              [
                                  [0, 0],
                                  [1, 1],
                              ],
                              [0, 2],
                          ],
                );
                // a point constrained to the list goes to the two-dimensional
                // entry, nearest in the graph's plane
                expect(await loaded.text("K")).eq("(1, 1)");
                // and a drag of it keeps its dimension
                const drag = async (x: number, y: number) =>
                    loaded.core.requestAction({
                        componentIdx: await loaded.resolvePathToNodeIdx("l"),
                        actionName:
                            type === "point" ? "movePoint" : "moveVector",
                        args:
                            type === "point"
                                ? { x, y, listEntryIndex: 1 }
                                : { headcoords: [x, y], listEntryIndex: 1 },
                    });
                await drag(4, 5);
                expect(await shown("l")).eqls({
                    texts: ["(7, 8, 9)", "(4, 5)", "2"],
                    numDimensions: [3, 2, 1],
                });
                expect(await loaded.text("X")).eq("(4, 5)");
                await drag(1, 1);
                expect(await shown("l")).eqls(mixed);

                // one entry keeps its dimension (INTERACTION-1.6)
                await loaded.click("uOne");
                expect(await shown("l")).eqls(mixed);
                expect(loaded.messages("doenet-w0223")).eqls([
                    "This `<updateValue>` can't set `$l[2]`: it has 2 coordinates, and the new value has 3. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.",
                ]);

                // entries from elsewhere each keep theirs (ACTIONS-1.4)
                await loaded.click("uRefs");
                expect(await shown(fromElsewhere)).eqls(mixed);
                expect(loaded.messages("doenet-w0223")[1]).eq(
                    `This \`<updateValue>\` can't set \`$${fromElsewhere}\`: its entries come from elsewhere, and each keeps its own dimension: entry 1 has 3 coordinates, and the new value's entry 1 has 2, so no entry is set. An action doesn't change the dimension of a point, vector or other graphical object.`,
                );

                // a list of its own pieces takes a whole write of any count and
                // dimension (ACTIONS-1.4); one of children can't change its count
                await loaded.click("uWhole");
                const messages = loaded.messages("doenet-w0223");
                if (refs === null) {
                    expect(await shown("l")).eqls(mixed);
                    expect(messages.length).eq(3);
                    expect(messages[2]).contains(
                        "so it can't change how many it has (3), and the new value has 2",
                    );
                } else {
                    expect(await shown("l")).eqls({
                        texts: ["(1, 2)", "(3, 4, 5)"],
                        numDimensions: [2, 3],
                    });
                    expect(messages.length).eq(2);
                }
            },
        );
    }

    // The tail of an entry of a vector list is by default the origin of the
    // entry's own dimension, and its head and displacement have that
    // dimension too, as the entry does.
    for (const list of [
        `<vectorList name="l">${ownPieces}</vectorList>`,
        `<list type="vector" name="l">${ownPieces}</list>`,
        `<list name="l"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list>`,
    ]) {
        it(
            `the tail, head and displacement of a vector-list entry have its dimension: ${list}`,
            { tags: ["internal"] },
            async () => {
                const loaded = await load(`
    <graph>${list}</graph>
    <math name="t2">$l[2].tail</math>
    <math name="h2">$l[2].head</math>
    <math name="d2">$l[2].displacement</math>
    <math name="t3">$l[3].tail</math>
    <math name="h3">$l[3].head</math>
    <vector name="X" extend="$l[2]"/>
    `);
                expect(await loaded.text("t2")).eq("(0, 0)");
                expect(await loaded.text("h2")).eq("(1, 1)");
                expect(await loaded.text("d2")).eq("(1, 1)");
                expect(await loaded.text("t3")).eq("0");
                expect(await loaded.text("h3")).eq("2");
                expect(
                    (await loaded.sv("X")).tail.map((x: any) => x.tree),
                ).eqls([0, 0]);
                expect(
                    (await loaded.sv("l")).entryTails.map((x: any) =>
                        x.toString(),
                    ),
                ).eqls(["(0, 0, 0)", "(0, 0)", "0"]);
            },
        );
    }
});
