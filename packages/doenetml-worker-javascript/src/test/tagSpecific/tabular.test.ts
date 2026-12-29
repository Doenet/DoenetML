import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";
import { updateBooleanInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Tabular tag tests @group3", async () => {
    it("inHeader attribute", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<tabular>
  <row header>
    <cell>A</cell>
    <cell>B</cell>
  </row>
  <row>
    <cell>🟣</cell>
    <cell>🔴</cell>
  </row>
</tabular>

<p name="p1">Top: <c>inHeader</c> = $_cell1.inHeader</p>
<p name="p2">Bottom: <c>inHeader</c> = $_cell3.inHeader</p>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("Top: inHeader = true");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("Bottom: inHeader = false");
    });

    it("border and alignment attributes take their declared values and inherit", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<tabular name="t" hAlign="end" topBorder="minor" startBorder="major" bottomBorder="medium">
  <row name="r" vAlign="top" startBorder="minor">
    <cell name="c1" hAlign="center" endBorder="major" bottomBorder="minor">A</cell>
    <cell name="c2">B</cell>
  </row>
</tabular>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues.hAlign,
        ).eq("end");
        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues
                .topBorder,
        ).eq("minor");
        expect(
            stateVariables[await resolvePathToNodeIdx("r")].stateValues
                .startBorder,
        ).eq("minor");
        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues.hAlign,
        ).eq("center");
        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues
                .endBorder,
        ).eq("major");

        // A cell with nothing of its own takes the alignment from the
        // `<tabular>` and the bottom border from the `<row>`'s ancestor chain.
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues.hAlign,
        ).eq("end");
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues
                .bottomBorder,
        ).eq("medium");
    });

    it("border and alignment values are read case-insensitively on every component", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<tabular name="t" hAlign="End" topBorder="Minor">
  <row name="r" vAlign="Top" startBorder="Major">
    <cell name="c" hAlign="Center" endBorder="Medium">A</cell>
  </row>
</tabular>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues.hAlign,
        ).eq("end");
        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues
                .topBorder,
        ).eq("minor");
        expect(
            stateVariables[await resolvePathToNodeIdx("r")].stateValues.vAlign,
        ).eq("top");
        expect(
            stateVariables[await resolvePathToNodeIdx("r")].stateValues
                .startBorder,
        ).eq("major");
        expect(
            stateVariables[await resolvePathToNodeIdx("c")].stateValues.hAlign,
        ).eq("center");
        expect(
            stateVariables[await resolvePathToNodeIdx("c")].stateValues
                .endBorder,
        ).eq("medium");
    });

    it("unrecognized values fall back to the default; macro-supplied values are read", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<text name="align">end</text>
<tabular>
  <row name="r1" vAlign="sideways" startBorder="dotted">
    <cell name="c1" hAlign="middle" endBorder="dashed">A</cell>
  </row>
  <row name="r2">
    <cell name="c2" hAlign="$align">B</cell>
  </row>
</tabular>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("r1")].stateValues.vAlign,
        ).eq("middle");
        expect(
            stateVariables[await resolvePathToNodeIdx("r1")].stateValues
                .startBorder,
        ).eq("none");
        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues.hAlign,
        ).eq("start");
        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues
                .endBorder,
        ).eq("none");

        // The value arrives from a macro rather than being written out, so the
        // parser's value migration never sees it and the state variable
        // definition is what reads it against the vocabulary.
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues.hAlign,
        ).eq("end");
    });

    it("a cell that is not a number reports NaN, not null", async () => {
        // `<cell>.number` is public and typed `number`, which has one spelling
        // for "not a number". The engine briefly reported an expression it
        // cannot evaluate as `null`, which is `0` to every arithmetic consumer
        // and which `Number.isNaN` answers `false` for.
        //
        // `c3` is the leg that measures this definition rather than the
        // engine: `sqrt(-4)` *has* a value, and it is a math.js `Complex`, so
        // the engine's own answer is not `NaN` and only `evaluateToNumber`
        // makes it so. Without it a `number`-typed public state variable holds
        // a `{re, im}` object.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <table><tabular>
    <row><cell name="c1">q</cell><cell name="c2">7</cell><cell name="c3">sqrt(-4)</cell></row>
  </tabular></table>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues.number,
        ).eqls(NaN);
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues.number,
        ).eq(7);
        expect(
            stateVariables[await resolvePathToNodeIdx("c3")].stateValues.number,
        ).eqls(NaN);
    });
    it(
        "<column> sets column widths, which reach the renderer as columnSpecs",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="t">
  <column width="25%" topBorder="major" />
  <column width="15%" />
  <row>
    <cell>State</cell>
    <cell>Votes</cell>
    <cell>Context</cell>
  </row>
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const tabular = stateVariables[await resolvePathToNodeIdx("t")];

            expect(tabular.stateValues.numColumns).eq(3);
            // Padded out to one entry per column, so the renderer's `<colgroup>`
            // lines up with the cells even though only two columns were declared.
            expect(tabular.stateValues.columnSpecs).eqls([
                {
                    width: { size: 25, isAbsolute: false },
                    hAlign: null,
                    topBorder: "major",
                    endBorder: null,
                },
                {
                    width: { size: 15, isAbsolute: false },
                    hAlign: null,
                    topBorder: null,
                    endBorder: null,
                },
                {
                    width: null,
                    hAlign: null,
                    topBorder: null,
                    endBorder: null,
                },
            ]);
        },
    );

    it(
        "more <column> than the rows use still count toward numColumns",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="t">
  <column /><column /><column /><column /><column />
  <row><cell>a</cell><cell>b</cell></row>
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const tabular = stateVariables[await resolvePathToNodeIdx("t")];

            // The rows reach only two columns, but five were declared, and a
            // declared column is a column of the table.
            expect(tabular.stateValues.numColumns).eq(5);
            expect(tabular.stateValues.columnSpecs.length).eq(5);
        },
    );

    it(
        "a tabular with no <column> children reports no columnSpecs",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="t">
  <row><cell>A</cell><cell>B</cell></row>
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("t")].stateValues
                    .columnSpecs,
            ).eqls([]);
        },
    );

    it("a cell takes hAlign and endBorder from its <column>", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<tabular name="t">
  <column />
  <column hAlign="end" endBorder="minor" />
  <row>
    <cell name="c1">A</cell>
    <cell name="c2">1</cell>
  </row>
  <row>
    <cell name="c3">B</cell>
    <cell name="c4" hAlign="center" endBorder="none">2</cell>
  </row>
</tabular>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues.hAlign,
        ).eq("start");
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues.hAlign,
        ).eq("end");
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues
                .endBorder,
        ).eq("minor");

        // The column applies down the whole column, not just the first row.
        expect(
            stateVariables[await resolvePathToNodeIdx("c3")].stateValues.hAlign,
        ).eq("start");

        // ... and a cell of its own outranks it, including back down to "none".
        expect(
            stateVariables[await resolvePathToNodeIdx("c4")].stateValues.hAlign,
        ).eq("center");
        expect(
            stateVariables[await resolvePathToNodeIdx("c4")].stateValues
                .endBorder,
        ).eq("none");
    });

    it("hAlign resolves in PreTeXt's cell, row, col, tabular order", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<tabular name="t" hAlign="justify">
  <column hAlign="center" />
  <row name="r1">
    <cell name="c1">A</cell>
  </row>
  <row name="r2" hAlign="end">
    <cell name="c2">B</cell>
    <cell name="c3" hAlign="start">C</cell>
  </row>
</tabular>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        // The column beats the tabular...
        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues.hAlign,
        ).eq("center");
        // ... the row beats the column ...
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues.hAlign,
        ).eq("end");
        // ... and the cell beats the row.
        expect(
            stateVariables[await resolvePathToNodeIdx("c3")].stateValues.hAlign,
        ).eq("start");
    });

    it(
        "a preceding colSpan shifts which <column> a cell belongs to",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="t">
  <column />
  <column />
  <column hAlign="end" />
  <row>
    <cell name="wide" colSpan="2">A</cell>
    <cell name="after">B</cell>
  </row>
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("wide")].stateValues
                    .columnIndex,
            ).eq(0);
            // Not column 1 — the `colSpan="2"` before it covers columns 0 and 1.
            expect(
                stateVariables[await resolvePathToNodeIdx("after")].stateValues
                    .columnIndex,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("after")].stateValues
                    .hAlign,
            ).eq("end");
            expect(
                stateVariables[await resolvePathToNodeIdx("t")].stateValues
                    .numColumns,
            ).eq(3);
        },
    );

    it("a spanning cell aligns with its first column and borders with its last", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<tabular name="t">
  <column hAlign="center" endBorder="minor" />
  <column hAlign="end" endBorder="major" />
  <column />
  <row>
    <cell name="wide" colSpan="2">A</cell>
    <cell name="tail">B</cell>
  </row>
</tabular>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        // The content starts in the first column, so that is the alignment
        // the cell takes.
        expect(
            stateVariables[await resolvePathToNodeIdx("wide")].stateValues
                .hAlign,
        ).eq("center");
        // The trailing edge, though, falls at the right of the *second*
        // column, so that is the rule drawn there. The first column's rule
        // falls inside the cell, where nothing draws it.
        expect(
            stateVariables[await resolvePathToNodeIdx("wide")].stateValues
                .endBorder,
        ).eq("major");
        expect(
            stateVariables[await resolvePathToNodeIdx("tail")].stateValues
                .endBorder,
        ).eq("none");
    });

    it(
        "a degenerate or runaway colSpan still moves the cell on by a sane amount",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="t">
  <column hAlign="center" />
  <row>
    <cell name="zero" colSpan="0">A</cell>
    <cell name="negative" colSpan="-2">B</cell>
    <cell name="unparseable" colSpan="x">C</cell>
    <cell name="runaway" colSpan="2000000">D</cell>
    <cell name="last">E</cell>
  </row>
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const columnIndexOf = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .columnIndex;

            // Zero, negative and unparseable spans each occupy one column rather
            // than collapsing the cells after them onto the same index.
            expect(await columnIndexOf("zero")).eq(0);
            expect(await columnIndexOf("negative")).eq(1);
            expect(await columnIndexOf("unparseable")).eq(2);
            expect(await columnIndexOf("runaway")).eq(3);
            // The runaway span is clamped to the 1000 HTML itself clamps a
            // `colspan` to, so `columnSpecs` stays a list the renderer can draw.
            expect(await columnIndexOf("last")).eq(1003);
            expect(
                stateVariables[await resolvePathToNodeIdx("t")].stateValues
                    .numColumns,
            ).eq(1004);
            expect(
                stateVariables[await resolvePathToNodeIdx("t")].stateValues
                    .columnSpecs.length,
            ).eq(1004);
        },
    );

    it("a runaway colSpan takes its endBorder from the last column it really covers", async () => {
        // The row advances its column cursor by the clamped span, so the
        // cell covers columns 0 through 999 and its trailing edge falls at
        // the right of column 999. Reading the unclamped span instead would
        // look for a column 1999999 that no `<column>` and no cell ever reaches,
        // and silently fall through to the `<tabular>`'s own endBorder.
        const cols = Array.from({ length: 1001 }, (_, i) =>
            i === 999 ? `<column endBorder="major" />` : `<column />`,
        ).join("");
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<tabular name="t">${cols}
  <row><cell name="runaway" colSpan="2000000">A</cell></row>
</tabular>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("runaway")].stateValues
                .endBorder,
        ).eq("major");
    });

    it(
        "<column colNum> lands at that column with no placeholders",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="t">
  <column colNum="3" hAlign="end" />
  <row>
    <cell name="a">A</cell><cell name="b">B</cell><cell name="c">C</cell>
  </row>
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const tabular = stateVariables[await resolvePathToNodeIdx("t")];
            expect(tabular.stateValues.numColumns).eq(3);
            expect(tabular.stateValues.columnSpecs.map((c) => c.hAlign)).eqls([
                null,
                null,
                "end",
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("a")].stateValues
                    .hAlign,
            ).eq("start");
            expect(
                stateVariables[await resolvePathToNodeIdx("c")].stateValues
                    .hAlign,
            ).eq("end");
        },
    );

    it(
        "a <column> without colNum lands one past the previous one",
        { tags: ["internal"] },
        async () => {
            // Written after the rows, and with letters: placement depends only on
            // the `<column>`s, not on where they sit among the rows.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="t">
  <row><cell>A</cell></row>
  <column colNum="B" hAlign="center" />
  <column hAlign="end" />
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const tabular = stateVariables[await resolvePathToNodeIdx("t")];
            expect(tabular.stateValues.numColumns).eq(3);
            expect(tabular.stateValues.columnSpecs.map((c) => c.hAlign)).eqls([
                null,
                "center",
                "end",
            ]);
        },
    );

    it(
        "two <column>s on the same column merge, the later non-null value winning",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="t">
  <column width="20%" hAlign="center" />
  <column colNum="1" hAlign="end" topBorder="major" />
  <column colNum="1" endBorder="minor" />
  <row><cell name="a">A</cell><cell>B</cell></row>
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const tabular = stateVariables[await resolvePathToNodeIdx("t")];
            expect(tabular.stateValues.columnSpecs).eqls([
                {
                    width: { size: 20, isAbsolute: false },
                    hAlign: "end",
                    topBorder: "major",
                    endBorder: "minor",
                },
                {
                    width: null,
                    hAlign: null,
                    topBorder: null,
                    endBorder: null,
                },
            ]);
            const a = stateVariables[await resolvePathToNodeIdx("a")];
            expect(a.stateValues.hAlign).eq("end");
            expect(a.stateValues.endBorder).eq("minor");
        },
    );

    it(
        "a colNum that names no column places nothing",
        { tags: ["internal"] },
        async () => {
            // The `<column>` after one with an unusable `colNum` is still placed
            // one past it, as a spreadsheet places the cells of a `<column>`.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="t">
  <column colNum="0" hAlign="end" />
  <column hAlign="center" />
  <column colNum="-2" hAlign="end" />
  <column colNum="1.5" hAlign="end" />
  <row><cell>A</cell><cell>B</cell></row>
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const tabular = stateVariables[await resolvePathToNodeIdx("t")];
            expect(tabular.stateValues.numColumns).eq(2);
            expect(tabular.stateValues.columnSpecs.map((c) => c.hAlign)).eqls([
                "center",
                null,
            ]);
        },
    );

    it(
        "a <column> past column 1000 places nothing",
        { tags: ["internal"] },
        async () => {
            // Like `colSpan`, which `<row>` clamps to 1000, a stray `colNum`
            // cannot make the table claim millions of columns. Column 1000 itself
            // is placed; the `<column>` after one placed too far out is placed one
            // further out still, so not at all, unless it has its own `colNum`.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<tabular name="huge">
  <column colNum="2000000" hAlign="end" />
  <column hAlign="center" />
  <row><cell>A</cell><cell>B</cell></row>
</tabular>
<tabular name="edge">
  <column colNum="1000" hAlign="end" />
  <column hAlign="center" />
  <column colNum="1001" hAlign="center" />
  <column colNum="1" hAlign="start" />
  <row><cell>A</cell></row>
</tabular>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const huge = stateVariables[await resolvePathToNodeIdx("huge")];
            expect(huge.stateValues.numColumns).eq(2);
            expect(huge.stateValues.columnSpecs).eqls([]);

            const edge = stateVariables[await resolvePathToNodeIdx("edge")];
            expect(edge.stateValues.numColumns).eq(1000);
            expect(edge.stateValues.columnSpecs[0].hAlign).eq("start");
            expect(edge.stateValues.columnSpecs[999].hAlign).eq("end");
        },
    );

    it(
        "a <column> with cells in a tabular warns, and its cells are not rendered",
        { tags: [...principle("DIAGNOSTICS-2.4"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<tabular name="t">
  <column hAlign="end"><cell name="ignored">X</cell></column>
  <row><cell name="a">A</cell></row>
</tabular>
<p name="p">$t.numColumns</p>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const tabular = stateVariables[await resolvePathToNodeIdx("t")];
            // The column's settings still apply.
            expect(tabular.stateValues.numColumns).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("a")].stateValues
                    .hAlign,
            ).eq("end");
            // Only the row is rendered.
            const rendered = tabular.activeChildren.filter((_child, ind) =>
                tabular.stateValues.childIndicesToRender.includes(ind),
            );
            expect(rendered.map((child) => child.componentType)).eqls(["row"]);

            const warnings = getDiagnosticsByType(core).warnings;
            expect(warnings.map((w) => w.code)).eqls(["doenet-w0266"]);
            expect(warnings[0].position.start.line).eq(2);
        },
    );

    it("a <column> without cells in a tabular does not warn", async () => {
        const { core } = await createTestCore({
            doenetML: `
<tabular>
  <column hAlign="end" />
  <row><cell>A</cell></row>
</tabular>
`,
        });
        await core.returnAllStateVariables(false, true);
        expect(getDiagnosticsByType(core).warnings).eqls([]);
    });

    it("the warning about a <column>'s cells follows whether it has any", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<booleanInput name="b" />
<tabular>
  <column><conditionalContent condition="$b"><cell>X</cell></conditionalContent></column>
  <row><cell>A</cell></row>
</tabular>
`,
        });

        async function warningCodes() {
            await core.returnAllStateVariables(false, true);
            return getDiagnosticsByType(core).warnings.map((w) => w.code);
        }

        expect(await warningCodes()).eqls([]);

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        expect(await warningCodes()).eqls(["doenet-w0266"]);

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        expect(await warningCodes()).eqls([]);
    });

    it("<col> is an unknown component", async () => {
        const { core } = await createTestCore({
            doenetML: `
<tabular>
  <col hAlign="end" />
  <row><cell>A</cell></row>
</tabular>
<spreadsheet><col width="20%" /></spreadsheet>
`,
        });
        await core.returnAllStateVariables(false, true);
        const errors = getDiagnosticsByType(core).errors;
        expect(errors.map((e) => e.code)).eqls([
            "doenet-e0002",
            "doenet-e0002",
        ]);
        expect(errors[0].message).toContain("col");
    });
});
