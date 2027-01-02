/**
 * The cells bridge against the real cells core (ADR 0020): the flat DAST it
 * builds, the updates a renderer action causes, element ids across a rebuild,
 * and that every cell a contract reads is an output (`CellsBridge.strict`,
 * on under vitest).
 */
import { beforeAll, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { CellsBridge } from "../src/cells/bridge/bridge";
import { loadCore, type DoenetCore } from "../src";
import { loadAsViewer } from "./viewerShim";
import { actionResponse } from "../../doenetml-worker/src/cells/session";
import { vertexCells } from "../src/cells/bridge/items";
type ElementUpdate = any;

const CELLS_CORE = path.resolve(__dirname, "../../cells-core");

let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({
        wasm: fs.readFileSync(
            path.join(CELLS_CORE, "pkg-test/cells_wasm_bg.wasm"),
        ),
    });
});

async function load(source: string): Promise<any> {
    return loadAsViewer(core, source);
}

/** The elements of a flat DAST by their name, in id order. */
function byName(root: any, name: string) {
    return root.elements.filter(
        (e) => e?.type === "element" && e.name === name,
    );
}

/** `children` with a list's or a composite's own span (#4042) looked
 * through, to what it holds: for a test of what a list shows, not of the
 * span ("draws a list or a composite as a span of its own"). */
function through(root: any, children: any[]): any[] {
    return children.flatMap((c: any) => {
        if (typeof c === "string") return [c];
        const el = root.elements[c.id];
        return el?.type === "element" && el.name === "span"
            ? through(root, el.children)
            : [c];
    });
}

/** What a graphical object in a graph sends of a label it doesn't have
 * (#3344): no text, and where its label would sit, its default; with its
 * style and whether a drag may move it (#3292), here one nothing holds. */
const noLabel = (labelPosition?: string) => ({
    labelForGraph: "",
    labelHasLatex: false,
    ...(labelPosition ? { labelPosition } : {}),
    selectedStyle: expect.objectContaining({ lineColor: expect.any(String) }),
    movable: true,
});

describe("flat DAST", () => {
    /** The children of each `<p>`, each element as `<name>` and the text
     * its props show. A list's or a composite's own span (#4042) is looked
     * through, to what it holds; "draws a list or a composite as a span of
     * its own" tests the span. */
    function paragraphs(root: any) {
        const content = (children: any[]): string[] =>
            children.flatMap((c: any) => {
                if (typeof c === "string") return [c];
                const el = root.elements[c.id] as any;
                if (el.name === "span") return content(el.children);
                const props = el.data.props ?? {};
                return [
                    `<${el.name}>${props.text ?? props.value ?? props.latex ?? props.coordsLatex ?? ""}`,
                ];
            });
        return byName(root, "p").map((e: any) => content(e.children));
    }

    it("draws a list or a composite as a span of its own, holding its items and their commas (#4042)", async () => {
        const bridge = await load(`<p><numberList name="nl">1 2</numberList></p>
<p><group name="g">a <text>b</text></group></p>`);
        const root = bridge.flatDast();
        const [p1, p2] = byName(root, "p");
        const span = (p: any) => root.elements[p.children[0].id];
        expect(p1.children).toHaveLength(1);
        expect(span(p1)).toMatchObject({
            name: "span",
            data: { htmlId: "nl" },
        });
        expect(
            span(p1).children.map((c: any) =>
                typeof c === "string" ? c : root.elements[c.id].data.htmlId,
            ),
        ).toEqual(["nl:1", ", ", "nl:2"]);
        expect(span(p2)).toMatchObject({ name: "span", data: { htmlId: "g" } });
    });

    it("draws each entry of a value list by its own renderer, separated by commas (ADR 0041)", async () => {
        const bridge = await load(`<p><list type="number">1 2.5 3</list></p>
<p><list type="text">a b</list></p>
<p><list type="boolean">true false</list></p>
<p><list type="number" asList="false">1 2</list></p>`);
        expect(paragraphs(bridge.flatDast())).toEqual([
            ["<number>1", ", ", "<number>2.5", ", ", "<number>3"],
            ["<text>a", ", ", "<text>b"],
            ["<boolean>true", ", ", "<boolean>false"],
            ["<number>1", "<number>2"],
        ]);
    });

    it("draws a math list's entries as maths, an authored entry as itself (ADR 0041)", async () => {
        const bridge =
            await load(`<p><list type="math" name="ml">x y+1 <number>3</number></list></p>
<p>$ml[2]</p>
<p><list type="number"><number name="a">5</number> 6</list></p>`);
        expect(paragraphs(bridge.flatDast())).toEqual([
            ["<math>x", ", ", "<math>y + 1", ", ", "<math>3"],
            ["<math>y + 1"],
            ["<number>5", ", ", "<number>6"],
        ]);
    });

    it("draws an interval list's entries as maths (ADR 0041)", async () => {
        const bridge = await load(
            `<p><list type="interval">(1, 2) [3, 4]</list></p>`,
        );
        expect(paragraphs(bridge.flatDast())).toEqual([
            [
                "<math>\\left( 1, 2 \\right)",
                ", ",
                "<math>\\left[ 3, 4 \\right]",
            ],
        ]);
    });

    it("draws a slope field and a vector field from their function's formula (ADR 0092)", async () => {
        const bridge = await load(`<graph>
<slopeField name="sf" dx="0.5">y - x</slopeField>
<vectorField name="vf" normalize>(y, -x)</vectorField>
</graph>`);
        const root = bridge.flatDast();
        const [sf] = byName(root, "slopeField").map((e: any) => e.data.props);
        expect(sf).toMatchObject({
            haveFunction: true,
            dx: 0.5,
            dy: 1,
            markLength: 20,
            normalize: false,
        });
        expect(sf.fDefinitions).toEqual([
            {
                functionType: "formula",
                formula: ["+", "y", ["-", "x"]],
                variables: ["x", "y"],
                numInputs: 2,
                numOutputs: 1,
                // One interval per input, as the JS core's (CORE-REQUESTS
                // row 194); an infinite end is written as math reads it.
                domain: [0, 1].map(() => [
                    "interval",
                    ["tuple", { $: "-Inf" }, { $: "Inf" }],
                    ["tuple", false, false],
                ]),
                component: 0,
            },
        ]);
        const [vf] = byName(root, "vectorField").map((e: any) => e.data.props);
        expect(vf.normalize).toBe(true);
        expect(vf.markLength).toBe(24);
        expect(vf.fDefinitions.map((d: any) => d.component)).toEqual([0, 1]);
    });

    it("draws a point list's entries as points, in a graph one by one (ADR 0041)", async () => {
        const bridge = await load(`<point name="P">(9,10)</point>
<graph><list type="point" name="pl"><point name="A">(1,2)</point> (3,4) $P</list></graph>
<p>$pl</p>`);
        const root = bridge.flatDast();
        const [graph] = byName(root, "graph");
        const drawn = (graph as any).children
            .filter((c: any) => typeof c !== "string")
            .map((c: any) => (root.elements[c.id] as any).data.props);
        expect(drawn).toEqual([
            {
                x: { math_object: "1" },
                y: { math_object: "2" },
                selectedStyle: expect.any(Object),
            },
            {
                x: { math_object: "3" },
                y: { math_object: "4" },
                selectedStyle: expect.any(Object),
            },
            {
                x: { math_object: "9" },
                y: { math_object: "10" },
                selectedStyle: expect.any(Object),
            },
        ]);
        expect(paragraphs(root).slice(-1)[0]).toEqual([
            "<point>\\left( 1, 2 \\right)",
            ", ",
            "<point>\\left( 3, 4 \\right)",
            ", ",
            "<point>\\left( 9, 10 \\right)",
        ]);
    });

    it("sends how a graph is laid out and what it shows (#3345)", async () => {
        const props = async (source: string) => {
            const root = (await load(source)).flatDast();
            return (byName(root, "graph")[0] as any).data.props;
        };
        // Its defaults: both axes with ticks and labels, a border and
        // navigation, no grid, a medium square centered.
        expect(await props(`<graph />`)).toMatchObject({
            width: { size: 425, isAbsolute: true },
            aspectRatio: 1,
            horizontalAlign: "center",
            displayMode: "block",
            showBorder: true,
            showNavigation: true,
            fixAxes: false,
            displayXAxis: true,
            displayYAxis: true,
            displayXAxisTicks: true,
            displayYAxisTicks: true,
            displayXAxisTickLabels: true,
            displayYAxisTickLabels: true,
            grid: "none",
        });
        expect(
            await props(`<graph grid="medium" fixAxes displayXAxis="false"
showNavigation="false" size="small" aspectRatio="2" horizontalAlign="right"
showBorder="false" displayMode="inline" />`),
        ).toMatchObject({
            width: { size: 255, isAbsolute: true },
            aspectRatio: 2,
            horizontalAlign: "right",
            displayMode: "inline",
            showBorder: false,
            showNavigation: false,
            fixAxes: true,
            displayXAxis: false,
            grid: "medium",
        });
        // A grid of two spacings is sent as them; a tick label hidden with
        // its axis's ticks.
        expect(
            await props(`<graph grid="2 5" displayYAxisTicks="false" />`),
        ).toMatchObject({
            grid: [2, 5],
            displayYAxisTicks: false,
            displayYAxisTickLabels: false,
            displayXAxisTickLabels: true,
        });
        expect(await props(`<graph grid />`)).toMatchObject({ grid: "medium" });
        // A setting a reference gives is the referent's value.
        expect(
            await props(`<boolean name="b">false</boolean>
<graph fixAxes="$b" displayXAxis="$b" />`),
        ).toMatchObject({ fixAxes: false, displayXAxis: false });
    });

    it("draws a math holding a value with entries, and an interval, as a math (ADR 0041)", async () => {
        const bridge = await load(`<math>{1, x}</math>
<math>[1, 2)</math>
<interval>(1, 2)</interval>`);
        const root = bridge.flatDast();
        expect(
            byName(root, "math").map((e) => (e.data as any).props.latex),
        ).toEqual([
            "\\left\\{ 1, x \\right\\}",
            "\\left[ 1, 2 \\right)",
            "\\left( 1, 2 \\right)",
        ]);
    });

    it("draws a matrix as a math, its rows not drawn (ADR 0041, ADR 0055)", async () => {
        const bridge = await load(
            `<p><matrix><row>a b</row><row>c d</row></matrix></p>`,
        );
        const root = bridge.flatDast();
        const maths = byName(root, "math");
        expect(maths).toHaveLength(1);
        expect((maths[0].data as any).props.latex).toContain("matrix");
        expect(maths[0].children).toEqual([]);
    });

    it("gives each component its renderer's props", async () => {
        const bridge = await load(`<section><title>Intro</title>
<p><text>hello</text> <number>3.25</number> <math>x+1</math> <boolean>true</boolean> <point>(1,2)</point></p>
<graph xmin="-5"><point>(3,4)</point></graph>
<textInput prefill="hi"/><booleanInput/>
<choiceInput><choice>a</choice><choice>b</choice></choiceInput>
</section>`);
        const root = bridge.flatDast();

        const [doc] = byName(root, "document");
        expect(root.children).toEqual([
            { id: doc.data.id, annotation: "original" },
        ]);

        const [division] = byName(root, "division");
        const [title] = byName(root, "title");
        expect(division.data).toMatchObject({
            props: {
                title: title.data.id,
                codeNumber: "1",
                divisionDepth: 1,
                divisionType: "section",
                xrefLabel: { label: "Section" },
            },
        });
        // The title is drawn from the prop, not as a child.
        expect(division.children).not.toContainEqual(
            expect.objectContaining({ id: title.data.id }),
        );

        // What each draws, without the style a selection is drawn in (#3348),
        // which these don't test.
        const props = (name: string) =>
            byName(root, name).map((e) => {
                const { selectedStyle: _style, ...p } = (e.data as any).props;
                return p;
            });
        expect(props("text")).toMatchObject([
            {
                value: "hello",
                clickTarget: false,
            },
        ]);
        expect(props("number")).toMatchObject([
            { text: "3.25", clickTarget: false },
        ]);
        expect(props("math")).toMatchObject([
            {
                latex: "x + 1",
                renderMode: "inline",
            },
        ]);
        expect(props("boolean")).toMatchObject([{ value: true }]);
        // In text a point is its coordinates' LaTeX; in a graph, its
        // coordinates as `Math`.
        expect(props("point")).toMatchObject([
            { coordsLatex: "\\left( 1, 2 \\right)" },
            {
                x: { math_object: "3" },
                y: { math_object: "4" },
            },
        ]);
        expect(props("graph")[0]).toMatchObject({ xMin: -5 });
        expect(props("textInput")[0]).toMatchObject({ immediateValue: "hi" });
        expect(props("booleanInput")[0]).toMatchObject({
            immediateValue: false,
        });
        const [choiceInput] = byName(root, "choiceInput");
        expect((choiceInput.data as any).props).toMatchObject({
            selectedIndices: [],
            choiceOrder: [1, 2],
        });
        expect(choiceInput.children).toHaveLength(2);
    });

    it("splices in what only arranges its children, leaves out what has no view", async () => {
        const bridge = await load(
            `<setup><number name="hidden">1</number></setup><group><text>a</text><text>b</text></group>`,
        );
        const root = bridge.flatDast();
        const [doc] = byName(root, "document");
        const texts = byName(root, "text").map((e) => e.data.id);
        // The group is a span of its own (#4042), holding its texts.
        expect(
            through(root, doc.children).filter((c) => typeof c !== "string"),
        ).toEqual(texts.map((id) => ({ id, annotation: "original" })));
        expect(byName(root, "number")).toEqual([]);
    });

    it("reads only outputs, for every golden document", async () => {
        expect(CellsBridge.strict).toBe(true);
        const golden = path.join(CELLS_CORE, "crates/cells-bench/golden");
        for (const file of fs.readdirSync(golden)) {
            if (!file.endsWith(".doenet")) continue;
            const source = fs.readFileSync(path.join(golden, file), "utf8");
            const bridge = await load(source);
            expect(() => bridge.flatDast(), file).not.toThrow();
        }
    });
});

describe("references and copies", () => {
    it("present a reference as its referent, and append a copy's own children", async () => {
        const bridge =
            await load(`<p name="p">a<text>x</text></p><p name="pe" extend="$p">b</p>
<textInput name="ti"><label>Name</label></textInput><textInput extend="$ti"/>
<textInput extend="$ti"><label>Other</label></textInput>
<p><number name="n" displayDecimals="1">3.14159</number> $n <number extend="$n" displayDecimals="3"/></p>`);
        const root = bridge.flatDast();
        const props = (name: string) =>
            byName(root, name).map((e) => (e.data as any).props);
        // The copy shows the referent's children, then its own (REFERENCES-1.6).
        const texts = (e: any) =>
            e.children.map((c: any) =>
                typeof c === "string"
                    ? c
                    : (root.elements[c.id]?.data as any).props?.value,
            );
        const [p, pe] = byName(root, "p");
        expect(texts(p)).toEqual(["a", "x"]);
        expect(texts(pe)).toEqual(["a", "x", "b"]);
        // A reference has its referent's label unless it gives its own,
        // the last `<label>` written winning (ADR 0024, REFERENCES-1.7).
        expect(props("textInput").map((q) => q.label)).toMatchObject([
            "Name",
            "Name",
            "Other",
        ]);
        // And its referent's display settings.
        expect(props("number").map((q) => q.text)).toMatchObject([
            "3.1",
            "3.1",
            "3.142",
        ]);
    });

    // A label shows math a prop reference holds as LaTeX, as a math it
    // holds (ADR 0104).
    it("labels with the LaTeX of math a prop reference holds", async () => {
        const bridge = await load(
            `<math name="m">x/2</math><textInput><label>Is $m.value</label></textInput>`,
        );
        const labels = byName(bridge.flatDast(), "textInput").map(
            (e) => (e.data as any).props.label,
        );
        expect(labels).toEqual(["Is \\(\\frac{x}{2}\\)"]);
    });

    // `labelIsName` makes a label of the component's name, which the core
    // keeps apart from its literal attributes.
    it("labels a component by its name", async () => {
        const bridge = await load(
            `<textInput name="the_first_input" labelIsName/><textInput name="theSecond" labelIsName/>`,
        );
        const labels = byName(bridge.flatDast(), "textInput").map(
            (e) => (e.data as any).props.label,
        );
        // The name's letter case is kept, so `theSecond` is "the Second"
        // (INHERITANCE-1.9; the JavaScript core lowercases it, #3636).
        expect(labels).toEqual(["the first input", "the Second"]);
    });

    // The input an answer makes shows the answer's label; an input the
    // author wrote keeps its own (ADR 0077).
    it("labels the input an answer makes with the answer's label", async () => {
        const bridge = await load(`<answer><label>Enter x:</label>x</answer>
<answer><label>Enter y:</label><mathInput/>y</answer>`);
        const root = bridge.flatDast();
        const labels = byName(root, "mathInput").map(
            (e) => (e.data as any).props.label,
        );
        // The one input written in an answer, with no label of its own,
        // takes the answer's too, as on the JavaScript core (#4194).
        expect(labels).toEqual(["Enter x:", "Enter y:"]);
    });
});

describe("values and lists", () => {
    it("reads a bare reference to an input as its value, and shows repeated items as a list", async () => {
        const bridge =
            await load(`<mathInput name="mi" prefill="x+1"/><textInput name="ti" prefill="hi"/>
<p name="vals">$mi $ti</p>
<number name="n">3</number><math name="m" extend="$n"/>
<p name="r"><repeatForSequence from="1" to="3" valueName="v">$v</repeatForSequence></p>
<p name="g"><group><number>1</number><number>2</number></group></p>
<p name="gl"><group asList><number>1</number><number>2</number></group></p>
<p name="rn"><repeatForSequence from="1" to="2" valueName="w" asList="false">$w</repeatForSequence></p>`);
        const root = bridge.flatDast();
        const texts = (e: any) =>
            through(root, e.children).map((c: any) => {
                if (typeof c === "string") return c;
                const el = root.elements[c.id] as any;
                return `<${el.name}>${el.data.props?.text ?? el.data.props?.value ?? el.data.props?.latex ?? ""}`;
            });
        const [vals] = byName(root, "p").filter(
            (e) => (e as any).attributes?.name?.children?.[0] === "vals",
        ).length
            ? byName(root, "p")
            : byName(root, "p");
        const ps = byName(root, "p").map(texts);
        // `$mi` is a math showing what was entered; `$ti` a text.
        expect(ps[0]).toEqual(["<math>x + 1", " ", "<text>hi"]);
        // `<math extend="$n"/>` is n's value as a math.
        expect(
            byName(root, "math").map((e) => (e.data as any).props.latex),
        ).toEqual(["x + 1", "3"]);
        // A repeat's items are comma-separated; a group's are not unless
        // it asks; `asList="false"` turns them off.
        expect(ps[1]).toEqual([
            "<number>1",
            ", ",
            "<number>2",
            ", ",
            "<number>3",
        ]);
        expect(ps[2]).toEqual(["<number>1", "<number>2"]);
        expect(ps[3]).toEqual(["<number>1", ", ", "<number>2"]);
        expect(ps[4]).toEqual(["<number>1", "<number>2"]);
        void vals;
    });

    it("lists the items of a list written over several lines, not the whitespace between them", async () => {
        const bridge = await load(`<p><group asList>
    <number>1</number>
    <number>2</number>
</group></p>
<p><repeatForSequence from="1" to="2" valueName="v"> $v </repeatForSequence></p>`);
        const root = bridge.flatDast();
        const ps = byName(root, "p").map((e: any) =>
            through(root, e.children).map((c: any) =>
                typeof c === "string"
                    ? c
                    : `<${(root.elements[c.id] as any).name}>`,
            ),
        );
        // LISTS-1.1: commas between the items, and no whitespace item.
        expect(ps[0]).toEqual(["<number>", ", ", "<number>"]);
        expect(ps[1]).toEqual(["<number>", ", ", "<number>"]);
    });
});

describe("missing values", () => {
    it("shows a reference that names nothing, and what is made from it, as a blank, and keeps NaN for a computation", async () => {
        const bridge =
            await load(`<setup><list type="number" name="l">1 2</list>
<list type="boolean" name="bl">true</list></setup>
<p><number>$l[5]</number> <number>$l[5] + 3</number> <number>0/0</number></p>
<p><text extend="$nope"/> <boolean>$bl[3]</boolean> <boolean>$l[5] > 0</boolean></p>
<p><math>x + $nope</math> <point>($l[5], 1)</point> <math>1 + $l[5]</math> <math>floor($l[5] + 1)</math></p>
<p><list type="number">$l[5] 2</list></p>`);
        const root = bridge.flatDast();
        const props = (name: string) =>
            byName(root, name).map((e) => (e.data as any).props);
        // VALUES-1.2, VALUES-2.3: missing is the blank; NaN stays for 0/0 (ADR 0046).
        // The last list's entries are drawn one by one (ADR 0041).
        expect(props("number").map((p) => p.text)).toMatchObject([
            "＿",
            "＿",
            "NaN",
            "＿",
            "2",
        ]);
        expect(props("text").map((p) => p.value)).toContain("＿");
        // A boolean of what names nothing is false (#4455), as is a
        // comparison with a missing side (VALUES-2.3).
        expect(props("boolean").map((p) => p.value)).toMatchObject([
            false,
            false,
        ]);
        // A lowered math (ADR 0005) shows the blank in its expression.
        expect(props("math").map((p) => p.latex)).toMatchObject([
            "x + ＿",
            "1 + ＿",
            "\\left\\lfloor ＿ + 1 \\right\\rfloor",
        ]);
        expect(props("point")).toMatchObject([
            { coordsLatex: "\\left( ＿, 1 \\right)" },
        ]);
        // The element that names nothing still builds: a warning, no box.
        expect(byName(root, "_error")).toEqual([]);
    });

    it("sends a box made for a parser error with the children it keeps (ADR 0096)", async () => {
        // `</grap` is no closing tag. The math shows the parser's error, so
        // it is a box that keeps its children; a graph leaves out its
        // children's errors (the current core's `leavesOutChildErrors`,
        // CORE-REQUESTS row 61), so it is drawn with its point.
        const bridge = await load(
            `<p><math name="m">x+1</p>\n<graph name="g"><point name="P">(1,2)</point></grap\n`,
        );
        const root = bridge.flatDast();
        const errors = root.elements.filter(
            (e: any) => e?.type === "error",
        ) as any[];
        const kept = errors.filter((e) => e.children !== undefined);
        // The math, with no message of its own; the parser's error node
        // among its children says what is wrong.
        expect(kept.map((e) => e.message)).toEqual([""]);
        const shown = kept.map((e) =>
            e.children.map((c: any) =>
                typeof c === "string"
                    ? c
                    : (root.elements[c.id] as any).type === "error"
                      ? "<error>"
                      : `<${(root.elements[c.id] as any).name}>`,
            ),
        );
        expect(shown[0]).toEqual(["<error>", "x+1"]);
        const graphs = byName(root, "graph") as any[];
        expect(graphs).toHaveLength(1);
        expect(
            graphs[0].children
                .filter((c: any) => typeof c !== "string")
                .map((c: any) => (root.elements[c.id] as any).name),
        ).toContain("point");
        expect(
            errors
                .filter((e) => e.children === undefined)
                .every((e) => e.message.startsWith("Invalid DoenetML")),
        ).toBe(true);
    });
});

describe("error boxes (DIAGNOSTICS-1.2)", () => {
    /** The messages of the error elements the renderer reaches, in
     * document order. */
    function boxes(root: any): string[] {
        const out: string[] = [];
        const walk = (id: number) => {
            const e = root.elements[id] as any;
            if (!e) return;
            if (e.type === "error") out.push(e.message);
            for (const c of e.children ?? []) {
                if (typeof c !== "string") walk(c.id);
            }
        };
        for (const c of root.children) {
            if (typeof c !== "string") walk(c.id);
        }
        return out;
    }

    const SOURCE =
        `<p name="p">a $zz b</p>` +
        `<p>c <math foo="1">x</math> d</p>` +
        `<setup><number bar="2">1</number></setup>` +
        `<graph><point x="$nope"/></graph>`;

    it("shows every error: in place of a reference, after a tag, where unshown content is, after a graph", async () => {
        const root = (await load(SOURCE)).flatDast();
        expect(boxes(root)).toEqual([
            expect.stringMatching(/\$zz/),
            expect.stringMatching(/'foo'/),
            expect.stringMatching(/'bar'/),
            expect.stringMatching(/\$nope/),
        ]);
        // The reference's box stands in its place in the paragraph.
        const [p] = byName(root, "p");
        const kids = p.children.map((c) =>
            typeof c === "string" ? c : (root.elements[c.id] as any).type,
        );
        expect(kids).toEqual(["a ", "error", " b"]);
        // The attribute's box follows the math, in the second paragraph.
        const second = byName(root, "p")[1];
        const names = second.children.map((c) =>
            typeof c === "string"
                ? c
                : ((root.elements[c.id] as any).name ?? "error"),
        );
        expect(names).toEqual(["c ", "math", "error", " d"]);
    });

    it("keeps its boxes, with their ids, across a rebuild", async () => {
        const bridge = await load(
            `<numberInput name="n" value="1"/>` +
                `<repeatForSequence length="$n" valueName="v"><number>$v</number></repeatForSequence>` +
                `<p>a $zz b</p>`,
        );
        const root = bridge.flatDast();
        const ids = root.elements
            .filter((e: any) => e?.type === "error")
            .map((e) => e.data.id);
        expect(ids).toHaveLength(1);
        let input = -1;
        for (let k = 0; k < bridge.table.length; k++) {
            if (bridge.table.componentType(k) === "numberInput") input = k;
        }
        const changed = bridge.core.request(
            Uint32Array.of(bridge.table.cell(input, "value")!),
            Float64Array.of(2),
        );
        expect(bridge.core.last_rebuilt()).toBe(true);
        bridge._afterTick(changed);
        const after = bridge.flatDast();
        expect(boxes(after)).toEqual([expect.stringMatching(/\$zz/)]);
        expect(
            after.elements
                .filter((e: any) => e?.type === "error")
                .map((e) => e.data.id),
        ).toEqual(ids);
    });
});

describe("renderer actions", () => {
    it("reads what is typed across keystrokes without keeping each one (ADR 0121)", async () => {
        const bridge = await load(
            `<textInput name="ti"/><p><text name="echo">$ti</text></p>`,
        );
        const root = bridge.flatDast();
        const [input] = byName(root, "textInput");
        const echo = () =>
            (byName(bridge.flatDast(), "text")[0].data as any).props.value;
        const type = (text: string) =>
            bridge.dispatch({
                component: "textInput",
                actionName: "updateImmediateValue",
                componentIdx: input.data.id,
                args: { text },
            });
        // The echo's text before typing, read (and cached) first: what
        // follows counts only what is typed.
        expect(echo()).toBe("");
        const cached = bridge.table._strings.size;
        const interned = bridge.table.core.n_strings();
        // Typing, deleting and typing again: the input shows each
        // keystroke, its value moves when the edit is entered (#3277).
        for (const typed of ["a", "ab", "abc", "ab", "a", "ad", "ade"]) {
            const { payload } = type(typed);
            expect(Object.keys(payload).length).toBeGreaterThan(0);
            expect(echo()).toBe("");
            expect(
                (byName(bridge.flatDast(), "textInput")[0].data as any).props
                    .immediateValue,
            ).toBe(typed);
        }
        // No keystroke was interned in the core or cached here.
        expect(bridge.table.core.n_strings()).toBe(interned);
        expect(bridge.table._strings.size).toBe(cached);
        bridge.dispatch({
            component: "textInput",
            actionName: "updateValue",
            componentIdx: input.data.id,
            args: {},
        });
        expect(echo()).toBe("ade");
        // Entering copies the edit into the input's value, a second
        // essential cell, which interns it (`Document::settle_typed`):
        // once per edit entered, never per keystroke.
        expect(bridge.table.core.n_strings()).toBe(interned + 1);
        expect(bridge.table.core.typed_bytes()).toBe(
            "ade".length + "ad".length,
        );
    });

    it("takes what is typed in the input it is typed in, after a select that a text reads (#6039)", async () => {
        const bridge =
            await load(`<p><select name="s"><option><math>1</math> and <text>two</text></option></select> <text>$s</text></p>
<p><textInput name="a"/><textInput name="b"/><textInput name="c"/><textInput name="d"/><textInput name="e"/></p>`);
        const inputs = () => byName(bridge.flatDast(), "textInput");
        for (const input of inputs()) {
            const { id, htmlId } = input.data;
            expect(bridge.resolveName(htmlId)).toBe(id);
            bridge.dispatch({
                component: "textInput",
                actionName: "updateImmediateValue",
                componentIdx: id,
                args: { text: `in ${htmlId}` },
            });
        }
        expect(inputs().map((e: any) => e.data.props.immediateValue)).toEqual([
            "in a",
            "in b",
            "in c",
            "in d",
            "in e",
        ]);
    });

    it("moves a point and sends only what changed", async () => {
        const bridge = await load(
            `<graph><point name="P">(1,2)</point></graph><p><number>$P.x</number></p>`,
        );
        const root = bridge.flatDast();
        const [point] = byName(root, "point");
        const [number] = byName(root, "number");
        const { payload } = bridge.dispatch({
            component: "point",
            actionName: "move",
            componentIdx: point.data.id,
            args: { x: 5, y: 2 },
        });
        expect(payload).toEqual({
            [point.data.id]: {
                type: "elementUpdate",
                changedState: { x: { math_object: "5" } },
            },
            [number.data.id]: {
                type: "elementUpdate",
                changedState: { text: "5" },
            },
        });
    });

    it("draws a sort or a shuffle of points as points; a drag of either moves the point it shows (ADR 0053, #3859)", async () => {
        const bridge =
            await load(`<graph><point name="A">(1,2)</point><point name="B">(-3,4)</point></graph>
<graph><sort name="s">$A $B</sort></graph>
<graph><shuffle name="h">$A $B</shuffle></graph>
<p><number>$A.x</number> <number>$B.x</number></p>`);
        const root = bridge.flatDast();
        const points = () =>
            byName(bridge.flatDast(), "point").map(
                (e) => (e.data as any).props,
            );
        const xs = () =>
            byName(bridge.flatDast(), "number").map(
                (e) => (e.data as any).props.text,
            );
        // A, B, then the sort's rows in order, then the shuffle's.
        const drawn = points();
        expect(drawn).toHaveLength(6);
        expect(drawn.slice(2, 4)).toEqual([
            {
                x: { math_object: "-3" },
                y: { math_object: "4" },
                selectedStyle: expect.any(Object),
            },
            {
                x: { math_object: "1" },
                y: { math_object: "2" },
                selectedStyle: expect.any(Object),
            },
        ]);
        const ids = byName(root, "point").map((e) => e.data.id);
        const move = (id: number, x: number, y: number) =>
            bridge.dispatch({
                component: "point",
                actionName: "move",
                componentIdx: id,
                args: { x, y },
            });
        // The sort's first row shows B: the drag moves B, and the sort
        // sorts again (#3859, ADR 0053 decision 8 as amended).
        move(ids[2], 7, 7);
        expect(xs()).toEqual(["1", "7"]);
        const shuffled = drawn.slice(4).map((p: any) => p.x.math_object);
        expect([...shuffled].sort()).toEqual(["-3", "1"]);
        move(ids[4], 8, 0);
        expect(xs()).toEqual(shuffled[0] === "1" ? ["8", "7"] : ["1", "8"]);
    });

    // A shuffled choice input's choices are sent in the order drawn, with
    // their ids assigned in that order (#3307): what is sent does not tell
    // the order the author wrote them in, and `choiceOrder` draws them as
    // sent.
    it("sends a shuffled choice input's choices in the order drawn, the same on every load (ADR 0053, #3307)", async () => {
        const source = `<choiceInput name="ci" shuffleOrder><choice>a</choice><choice>b</choice><choice>c</choice><choice>d</choice></choiceInput>
<choiceInput shuffleOrder preserveLastChoice><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
<choiceInput><choice>a</choice><choice>b</choice></choiceInput>
<p><text>$ci</text></p>`;
        const sent = async () => {
            const bridge = await load(source);
            const root = bridge.flatDast();
            const inputs = byName(root, "choiceInput").map((e: any) => {
                const ids = e.children
                    .filter((c: any) => typeof c !== "string")
                    .map((c: any) => c.id);
                return {
                    id: e.data.id,
                    order: e.data.props.choiceOrder,
                    ids,
                    texts: ids.map(
                        (id: number) => (root.elements[id] as any).children[0],
                    ),
                };
            });
            return { bridge, inputs };
        };
        const { bridge, inputs } = await sent();
        const [shuffled, last, plain] = inputs;
        expect(shuffled.order).toEqual([1, 2, 3, 4]);
        expect([...shuffled.texts].sort()).toEqual(["a", "b", "c", "d"]);
        expect(shuffled.ids).toEqual([...shuffled.ids].sort((a, b) => a - b));
        expect(last.texts[2]).toBe("c");
        expect(plain.texts).toEqual(["a", "b"]);
        expect((await sent()).inputs.map((i) => i.texts)).toEqual(
            inputs.map((i) => i.texts),
        );
        // Place 1 is the choice sent first.
        bridge.dispatch({
            component: "choiceInput",
            actionName: "updateSelectedIndices",
            componentIdx: shuffled.id,
            args: { selectedIndices: [1] },
        });
        const [text] = byName(bridge.flatDast(), "text") as any[];
        expect(text.data.props.value).toBe(shuffled.texts[0]);
    });

    // A Parsons problem's blocks too: sent as its source column shows them,
    // and a block named by its place there (#3307).
    it("sends a Parsons problem's blocks in the order drawn, and places the block the renderer names (#3307)", async () => {
        const bridge = await load(
            `<parsons name="pz"><block>one</block><block>two</block><block>three</block><block>four</block></parsons>`,
        );
        const [parsons] = byName(bridge.flatDast(), "parsons") as any[];
        const { blocks, initialOrder } = parsons.data.props;
        expect(initialOrder).toEqual([1, 2, 3, 4]);
        expect(blocks).toEqual([...blocks].sort((a, b) => a - b));
        bridge.dispatch({
            component: "parsons",
            actionName: "updateArrangement",
            componentIdx: parsons.data.id,
            args: { order: [1], indents: [0] },
        });
        const [after] = byName(bridge.flatDast(), "parsons") as any[];
        expect(after.data.props.allSolutionOrder).toEqual([1]);
        // The block placed is the one shown first.
        const first = bridge._componentById.get(blocks[0])!;
        expect(
            bridge.table.value(bridge.table.cell(first, "solutionRow")!),
        ).toBe(1);
    });

    it("moves an entry of a point list to its source, and a click on it presses what names it (ADR 0041)", async () => {
        const bridge = await load(`<point name="P">(9,10)</point>
<graph><list type="point" name="pl">(1,2) $P</list></graph>
<number name="n">0</number>
<updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$pl[1]"/>
<p><number>$P.x</number> <number>$pl[1].x</number> <number>$n</number></p>`);
        const root = bridge.flatDast();
        const [graph] = byName(root, "graph") as any[];
        const [first, second] = graph.children.filter(
            (c: any) => typeof c !== "string",
        );
        const texts = () =>
            byName(bridge.flatDast(), "number")
                .slice(1)
                .map((e) => (e.data as any).props.text);
        const move = (id: number, x: number, y: number) =>
            bridge.dispatch({
                component: "point",
                actionName: "move",
                componentIdx: id,
                args: { x, y },
            });
        move(second.id, -9, -10);
        move(first.id, 5, 6);
        expect(texts()).toEqual(["-9", "5", "0"]);
        bridge.dispatch({
            component: "point",
            actionName: "pointClicked",
            componentIdx: first.id,
            args: {},
        });
        bridge.dispatch({
            component: "point",
            actionName: "pointClicked",
            componentIdx: second.id,
            args: {},
        });
        expect(texts()).toEqual(["-9", "5", "1"]);
    });

    it("types text, checks a box and picks a choice", async () => {
        const bridge = await load(`<textInput name="ti"/><text>$ti</text>
<booleanInput name="bi"/><boolean>$bi</boolean>
<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>`);
        const root = bridge.flatDast();
        const id = (name: string) => byName(root, name)[0].data.id;
        const send = (component: string, actionName: string, args: object) =>
            bridge.dispatch({
                component,
                actionName,
                componentIdx: id(component),
                args,
            }).payload as Record<number, ElementUpdate>;

        let payload = send("textInput", "updateImmediateValue", {
            text: "abc",
        });
        // Typing shows in the input; entering moves its value (#3277).
        expect(payload[id("text")]).toBeUndefined();
        expect(payload[id("textInput")].changedState).toEqual({
            immediateValue: "abc",
        });
        payload = send("textInput", "updateValue", {});
        expect(payload[id("text")].changedState).toEqual({ value: "abc" });

        payload = send("booleanInput", "updateBoolean", { boolean: true });
        expect(payload[id("boolean")].changedState).toEqual({ value: true });

        payload = send("choiceInput", "updateSelectedIndices", {
            selectedIndices: [2],
        });
        expect(payload[id("choiceInput")].changedState).toEqual({
            selectedIndices: [2],
        });
    });

    // An answer's `<choice>`s are the choice input it makes (ADR 0088):
    // drawn as one, labelled with the answer's label, nothing chosen until
    // a choice is picked, and none again when the selection is cleared.
    it("draws an answer's choices as the choice input it makes", async () => {
        const bridge = await load(
            `<answer name="a"><label>Pick:</label><choice>a</choice><choice credit="1">b</choice></answer>`,
        );
        const root = bridge.flatDast();
        const [choiceInput] = byName(root, "choiceInput");
        expect((choiceInput.data as any).props).toMatchObject({
            label: "Pick:",
            selectedIndices: [],
            choiceOrder: [1, 2],
        });
        expect(choiceInput.children).toHaveLength(2);
        const send = (selectedIndices: number[]) =>
            bridge.dispatch({
                component: "choiceInput",
                actionName: "updateSelectedIndices",
                componentIdx: choiceInput.data.id,
                args: { selectedIndices },
            }).payload as Record<number, ElementUpdate>;
        expect(send([2])[choiceInput.data.id].changedState).toEqual({
            selectedIndices: [2],
        });
        expect(send([])[choiceInput.data.id].changedState).toEqual({
            selectedIndices: [],
        });
        // A short description is the answer's too.
        const described = await load(
            `<answer><shortDescription>Which?</shortDescription><choice>a</choice><choice>b</choice></answer>`,
        );
        const [input] = byName(described.flatDast(), "choiceInput");
        expect((input.data as any).props.shortDescription).toBe("Which?");
    });

    // ADR 0077, amended: an input that selects several sends the places
    // chosen, as shown and in the order chosen; the core's action sets each
    // choice's rank, and the answer grades the set.
    it("picks several choices of an input that selects several", async () => {
        const bridge = await load(
            `<answer name="a" selectMultiple><choice credit="1">a</choice><choice>b</choice><choice credit="1">c</choice></answer>
<p name="p">$a.creditAchieved</p>`,
        );
        const root = bridge.flatDast();
        const [choiceInput] = byName(root, "choiceInput");
        expect((choiceInput.data as any).props).toMatchObject({
            selectMultiple: true,
            selectedIndices: [],
            choiceOrder: [1, 2, 3],
        });
        const send = (selectedIndices: number[]) =>
            bridge.dispatch({
                component: "choiceInput",
                actionName: "updateSelectedIndices",
                componentIdx: choiceInput.data.id,
                args: { selectedIndices },
            }).payload as Record<number, ElementUpdate>;
        expect(send([3, 1])[choiceInput.data.id].changedState).toEqual({
            selectedIndices: [3, 1],
        });
        expect(send([2])[choiceInput.data.id].changedState).toEqual({
            selectedIndices: [2],
        });
        expect(send([])[choiceInput.data.id].changedState).toEqual({
            selectedIndices: [],
        });
    });

    // The document refuses it in the call's update and changes nothing, as
    // for an action on no element: a renderer may send one the cells core
    // doesn't carry out (step D: a refused request, never a diagnostic).
    it("refuses a renderer action it does not know, and changes nothing", async () => {
        const bridge = await load(`<text>a</text>`);
        const [text] = byName(bridge.flatDast(), "text");
        const result = bridge.dispatch({
            component: "text",
            actionName: "explode",
            componentIdx: text.data.id,
        });
        expect(result).toMatchObject({
            ok: true,
            snapshotChanged: false,
            payload: {},
        });
        expect(result.refusedRequests).toEqual([
            expect.objectContaining({
                component: text.data.id,
                reason: "notAllowedNow",
                code: "cells-action-unknown",
            }),
        ]);
    });

    it("refuses an action for no element (a rebuild removed it), and changes nothing", async () => {
        const bridge = await load(`<text>a</text>`);
        bridge.flatDast();
        const result = bridge.dispatch({
            component: "text",
            actionName: "updateValue",
            componentIdx: 99999,
        });
        expect(result).toMatchObject({
            ok: true,
            snapshotChanged: false,
            payload: {},
        });
        expect(result.refusedRequests).toEqual([
            expect.objectContaining({
                component: 99999,
                reason: "notAllowedNow",
                code: "cells-action-no-element",
            }),
        ]);
    });

    it("shows a case's children when it becomes active", async () => {
        const bridge = await load(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><text>shown</text></case></conditionalContent>`);
        const root = bridge.flatDast();
        // The named conditional content is a span of its own (#4042),
        // which takes the case's children.
        const [content] = byName(root, "span");
        const [input] = byName(root, "booleanInput");
        const { payload } = bridge.dispatch({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: input.data.id,
            args: { boolean: true },
        }) as { payload: Record<number, ElementUpdate> };
        const children = payload[content.data.id].newChildren!;
        const added = children.find(
            (c) => typeof c !== "string" && c.id !== input.data.id,
        ) as { id: number };
        expect(payload[added.id].newFlatDastElement).toMatchObject({
            name: "text",
            data: { props: { value: "shown" } },
        });
    });
});

describe("rebuilds", () => {
    it("keeps element ids and sends the new iterations as new elements", async () => {
        const bridge = await load(`<numberInput name="n" value="2"/>
<repeatForSequence name="rp" length="$n" valueName="v"><number>$v</number></repeatForSequence>`);
        const root = bridge.flatDast();
        // The named repeat is a span of its own (#4042), holding the
        // iterations.
        const [doc] = byName(root, "span");
        const before = byName(root, "number").map((e) => e.data.id);
        expect(before).toHaveLength(2);

        // No renderer draws a numberInput yet (step 3), so the request is
        // sent to the core directly.
        const c = bridge.table.length;
        let input = -1;
        for (let k = 0; k < c; k++) {
            if (bridge.table.componentType(k) === "numberInput") input = k;
        }
        const cell = bridge.table.cell(input, "value")!;
        // The request and its tick, as a renderer action's are, and the
        // view's diff as the worker sends it.
        const result =
            bridge.doc._run(() => {
                const changed = bridge.core.request(
                    Uint32Array.of(cell),
                    Float64Array.of(3),
                );
                expect(bridge.core.last_rebuilt()).toBe(true);
                bridge.doc._tick(bridge, changed);
            }) ?? bridge.doc._result({ snapshotChanged: true });
        const { payload } = actionResponse(result);

        const children = payload[doc.data.id].newChildren!.filter(
            (c) => typeof c !== "string",
        ) as { id: number }[];
        const after = children
            .map((c) => c.id)
            .filter((id) => id !== doc.data.id);
        expect(after.slice(0, 2)).toEqual(before);
        const added = after[2];
        expect(payload[added].newFlatDastElement).toMatchObject({
            name: "number",
            data: { props: { text: "3" } },
        });
        // The iterations that stayed changed nothing.
        expect(payload[before[0]]).toBeUndefined();
    });
});

describe("step 3 components", () => {
    /** Load, then find elements by name and send renderer actions. */
    async function open(source: string) {
        const bridge = await load(source);
        const root = bridge.flatDast();
        const all = (name: string) => byName(root, name);
        const props = (name: string, i = 0) => (all(name)[i].data as any).props;
        const send = (
            component: string,
            actionName: string,
            args: object,
            i = 0,
        ) =>
            bridge.dispatch({
                component,
                actionName,
                componentIdx: all(component)[i].data.id,
                args,
            }).payload as Record<number, ElementUpdate>;
        const changed = (
            payload: Record<number, ElementUpdate>,
            name: string,
            i = 0,
        ) => payload[all(name)[i].data.id]?.changedState as Record<string, any>;
        return { bridge, root, all, props, send, changed };
    }

    // #3344: each graphical object's label.
    it("sends a graph's objects' labels", async () => {
        const { props } = await open(`<graph>
<line through="(0,0) (1,1)" labelPosition="upperLeft"><label>ℓ</label></line>
<circle center="(1,2)" radius="3" applyStyleToLabel><label>C</label></circle>
<polygon vertices="(0,0) (1,0) (0,1)"><label><m>\\triangle</m></label></polygon>
</graph>`);
        expect(props("line")).toMatchObject({
            labelForGraph: "ℓ",
            labelHasLatex: false,
            labelPosition: "upperleft",
        });
        expect(props("circle")).toMatchObject({
            labelForGraph: "C",
            applyStyleToLabel: true,
        });
        expect(props("polygon")).toMatchObject({
            labelForGraph: "\\(\\triangle\\)",
            labelHasLatex: true,
        });
    });

    it("draws and moves lines, segments, circles and polygons", async () => {
        const { props, send, changed } = await open(`<graph>
<line through="(0,0) (1,1)"/>
<lineSegment endpoints="(0,0) (2,0)"/>
<circle center="(1,2)" radius="3"/>
<polygon vertices="(0,0) (1,0) (0,1)"/>
</graph>`);
        expect(props("line")).toMatchObject({
            ...noLabel("center"),
            numericalPoints: [
                [0, 0],
                [1, 1],
            ],
        });
        expect(props("lineSegment").numericalEndpoints).toEqual([
            [0, 0],
            [2, 0],
        ]);
        expect(props("circle")).toMatchObject({
            ...noLabel(),
            numericalCenter: [1, 2],
            numericalRadius: 3,
        });
        expect(props("polygon").numericalVertices).toEqual([
            [0, 0],
            [1, 0],
            [0, 1],
        ]);

        let payload = send("line", "moveLine", {
            point1coords: [1, 0],
            point2coords: [2, 1],
        });
        expect(changed(payload, "line")).toEqual({
            numericalPoints: [
                [1, 0],
                [2, 1],
            ],
        });
        payload = send("lineSegment", "moveLineSegment", {
            point2coords: [3, 3],
        });
        expect(changed(payload, "lineSegment")).toEqual({
            numericalEndpoints: [
                [0, 0],
                [3, 3],
            ],
        });
        payload = send("circle", "moveCircle", { center: [-1, -1] });
        expect(changed(payload, "circle")).toEqual({
            numericalCenter: [-1, -1],
        });
        payload = send("polygon", "movePolygon", {
            pointCoords: { 2: [0, 5] },
        });
        expect(changed(payload, "polygon")).toEqual({
            numericalVertices: [
                [0, 0],
                [1, 0],
                [0, 5],
            ],
        });
    });

    // The core's own reflect action, not each vertex asked for: a mirror
    // is no rigid motion, so a rigid shape's drag would fit one instead
    // (polygon.reflect, polyline.reflect).
    it("reflects a shape by the core's action, rigid or not", async () => {
        const L = `vertices="(0,0) (6,0) (6,2) (0,6)"`;
        const flipped = [
            [6, 0],
            [0, 0],
            [0, 2],
            [6, 6],
        ];
        for (const [tag, action, how] of [
            ["polygon", "reflectPolygon", ""],
            ["polygon", "reflectPolygon", "rigid"],
            ["polyline", "reflectPolyline", "rigid"],
        ]) {
            const { send, changed } = await open(
                `<graph><${tag} ${how} ${L}/></graph>`,
            );
            const payload = send(tag, action, {});
            expect(changed(payload, tag), `${tag} ${how}`).toEqual({
                numericalVertices: flipped,
            });
        }
        const { send, changed } = await open(
            `<graph><triangle rigid vertices="(0,0) (3,0) (0,6)"/></graph>`,
        );
        expect(
            changed(send("triangle", "reflectPolygon", {}), "triangle"),
        ).toEqual({
            numericalVertices: [
                [2, 0],
                [-1, 0],
                [2, 6],
            ],
        });
        // One written not to reflect takes nothing.
        const refused = await open(
            `<graph><polygon allowReflection="false" ${L}/></graph>`,
        );
        expect(
            refused.changed(
                refused.send("polygon", "reflectPolygon", {}),
                "polygon",
            ),
        ).toBeUndefined();
    });

    it("drags a polygon only as far as its draggable flags allow (ADR 0070)", async () => {
        const { props, send, changed } = await open(`<booleanInput name="d"/>
<graph>
<rectangle vertices="(0,0) (2,1)" draggable="$d" verticesDraggable="true"/>
</graph>`);
        expect(props("rectangle")).toMatchObject({
            draggable: false,
            verticesDraggable: true,
        });
        // A whole drag needs `draggable`: refused, nothing changes.
        let payload = send("rectangle", "movePolygon", {
            pointCoords: { 0: [1, 1], 1: [3, 1], 2: [3, 2], 3: [1, 2] },
        });
        expect(changed(payload, "rectangle")).toBeUndefined();
        // A vertex's drag needs `verticesDraggable`.
        payload = send("rectangle", "movePolygon", {
            pointCoords: { 2: [4, 3] },
        });
        expect(changed(payload, "rectangle")).toEqual({
            numericalVertices: [
                [0, 0],
                [4, 0],
                [4, 3],
                [0, 3],
            ],
        });
    });

    it("drags a point and a vector only as their draggable flags allow (ADR 0070)", async () => {
        const { props, send, changed } = await open(`<graph>
<point draggable="false">(1,2)</point>
<vector tail="(0,0)" head="(1,2)" draggable="false" headDraggable/>
</graph>`);
        expect(props("point")).toMatchObject({ draggable: false });
        let payload = send("point", "move", { x: 5, y: 5 });
        expect(changed(payload, "point")).toBeUndefined();
        // The whole vector stays; its head alone moves.
        payload = send("vector", "moveVector", {
            tailcoords: [1, 1],
            headcoords: [2, 3],
        });
        expect(changed(payload, "vector")).toBeUndefined();
        payload = send("vector", "moveVector", { headcoords: [2, 3] });
        expect(changed(payload, "vector")).toMatchObject({
            numericalEndpoints: [
                [0, 0],
                [2, 3],
            ],
        });
    });

    it("drags a segment's end alone, holding the other when a slope places it", async () => {
        const { send, changed, all } = await open(`<graph>
<lineSegment slope="0" length="2"/>
<lineSegment endpoints="(0,0) (1,1)" endpointsDraggable="false"/>
</graph>`);
        // The first end dragged: the second held, the slope and length follow.
        let payload = send("lineSegment", "moveLineSegment", {
            point1coords: [2, 2],
        });
        expect(changed(payload, "lineSegment")).toEqual({
            numericalEndpoints: [
                [2, 2],
                [2, 0],
            ],
        });
        // An end of a segment whose ends are not draggable stays put.
        payload = send(
            "lineSegment",
            "moveLineSegment",
            { point2coords: [3, 3] },
            1,
        );
        expect(changed(payload, "lineSegment", 1)).toBeUndefined();
        expect(all("lineSegment")).toHaveLength(2);
    });

    it("draws a polyline through a repeat's points, and a legend (ADR 0075)", async () => {
        const { all, props, send, changed } = await open(`<graph>
<repeat name="r" hide for="0 1" valueName="v"><point x="$v" y="0"/></repeat>
<polyline name="pl" vertices="$r"/>
<legend><label>Path</label></legend>
</graph>
<graph><polyline vertices="(0,0) (3,4)"/></graph>`);
        expect(props("polyline").numericalVertices).toEqual([
            [0, 0],
            [1, 0],
        ]);
        expect(props("polyline", 1).numericalVertices).toEqual([
            [0, 0],
            [3, 4],
        ]);
        expect(all("polyline")[0].children).toEqual([]);
        // The repeat is hidden; its points are drawn only as the vertices.
        expect(all("point")).toHaveLength(0);
        // Its label stands for the polyline, the one object drawn: a line
        // swatch in the polyline's style.
        expect(props("legend").legendElements).toEqual([
            {
                swatchType: "line",
                label: { value: "Path", hasLatex: false },
                lineColor: props("polyline").selectedStyle.lineColor,
                lineColorDarkMode:
                    props("polyline").selectedStyle.lineColorDarkMode,
                lineWidth: props("polyline").selectedStyle.lineWidth,
                lineStyle: props("polyline").selectedStyle.lineStyle,
                lineOpacity: props("polyline").selectedStyle.lineOpacity,
            },
        ]);
        // A vertex's drag writes the point it is.
        const payload = send("polyline", "movePolyline", {
            pointCoords: { 1: [1, 5] },
        });
        expect(changed(payload, "polyline").numericalVertices).toEqual([
            [0, 0],
            [1, 5],
        ]);
    });

    it("draws a function's curve through its samples", async () => {
        const { all, props } = await open(`<graph xmin="-1" xmax="1">
<function name="f">x^2</function>
<derivative>$f</derivative>
<function variables="x y">(x, y)</function>
</graph>
<p><function>x</function></p>`);
        // In a graph, a polyline through the samples over the x-range; a
        // function of several variables has none.
        const curves = all("polyline");
        expect(curves).toHaveLength(3);
        const [f, df, vector] = curves.map(
            (e) => (e.data as any).props.numericalVertices,
        );
        expect(f).toHaveLength(200);
        expect(f[0]).toEqual([-1.2, 1.44]);
        expect(f[199]).toEqual([1.2, 1.44]);
        expect(df[0]).toEqual([-1.2, -2.4]);
        expect(df[199]).toEqual([1.2, 2.4]);
        expect(vector).toEqual([]);
        expect(curves[0].children).toEqual([]);
        // In text it is drawn as its formula, inline (function.text,
        // CORE-REQUESTS row 123).
        expect(props("function").renderMode).toBe("inline");
    });

    // #3645, CORE-REQUESTS row 130: a function nothing else reads is
    // drawn in text as its value, so its formula is live there.
    it("#3645: a function in text that nothing reads shows its formula", async () => {
        const { props } = await open(`<p><function>x</function></p>`);
        expect(props("function")).toEqual({
            latex: "x",
            renderMode: "inline",
        });
    });

    it("draws a curve whose samples are folded into constants", async () => {
        // `fixAxes` holds the graph's bounds, so the samples read only
        // constants and fold (ADR 0028); the curve is drawn all the same.
        const { all } = await open(`<graph xmin="-1" xmax="1" fixAxes>
<function name="f">x^2</function>
<derivative>$f</derivative>
<function variables="x y">(x, y)</function>
</graph>`);
        const [f, df, vector] = all("polyline").map(
            (e) => (e.data as any).props.numericalVertices,
        );
        expect(f).toHaveLength(200);
        expect(f[0]).toEqual([-1.2, 1.44]);
        expect(f[199]).toEqual([1.2, 1.44]);
        expect(df[0]).toEqual([-1.2, -2.4]);
        expect(df[199]).toEqual([1.2, 2.4]);
        expect(vector).toEqual([]);
    });

    it("takes numbers, expressions and slider values", async () => {
        const { props, send, changed } = await open(`
<numberInput name="n"/><number>$n</number>
<mathInput name="m"/>
<slider name="s" from="0" to="10" step="2"/><number>$s</number>`);
        let payload = send("numberInput", "updateValue", { value: 4 });
        expect(changed(payload, "number")).toEqual({ text: "4" });

        payload = send("mathInput", "updateValue", { text: "x+x" });
        expect(changed(payload, "mathInput")?.text).toMatch(/x/);
        // Text that does not parse changes nothing.
        expect(send("mathInput", "updateValue", { text: "(" })).toEqual({});

        expect(props("slider")).toMatchObject({ from: 0, to: 10, step: 2 });
        payload = send("slider", "changeValue", { value: 5 });
        // The core snaps to the slider's steps.
        expect([4, 6]).toContain(changed(payload, "slider")?.value);
    });

    // A math input bound to a cell holding an expression writes an
    // expression there, a number included (ADR 0041).
    it("types an expression into an input bound to a math list's entry or a subset", async () => {
        const { props, send, changed } = await open(`
<list name="ml">x y</list>
<mathInput name="mi" bindValueTo="$ml[1]"/>
<mathInput name="m0" prefill="(0, 1) union [1, 2]"/>
<subsetOfReals name="s">$m0</subsetOfReals>
<mathInput name="ms" bindValueTo="$s"/>`);
        expect(props("mathInput", 0).text).toBe("x");
        expect(props("mathInput", 2).text).toBe("(0, 2]");
        let payload = send("mathInput", "updateValue", { text: "5" }, 0);
        expect(changed(payload, "mathInput", 0)?.text).toBe("5");
        // Written to what the subset reads, as the subset writes it.
        payload = send("mathInput", "updateValue", { text: "x > 3" }, 2);
        expect(changed(payload, "mathInput", 2)?.text).toBe("(3, ∞)");
        expect(changed(payload, "mathInput", 1)?.text).toBe("(3, ∞)");
        // Drawn as a math, after the list's two entries.
        expect(changed(payload, "math", 2)?.latex).toBe(
            "\\left( 3, \\infty \\right)",
        );
    });

    // A fraction input has its label, and as its children the two math
    // inputs it owns (ADR 0045), typed into as any math input.
    it("draws a fraction input over its numerator and denominator inputs", async () => {
        const { all, props, send, changed } = await open(`
<answer><fractionInput prefillNumerator="1"><label>Ratio</label></fractionInput><award><math>2/3</math></award></answer>`);
        const [fraction] = all("fractionInput");
        expect((fraction.data as any).props).toMatchObject({ label: "Ratio" });
        const boxes = all("mathInput");
        expect(boxes).toHaveLength(2);
        // Its children are the two boxes, its label no text among them.
        expect(fraction.type === "element" && fraction.children).toEqual(
            boxes.map((b) => ({ id: b.data.id, annotation: "original" })),
        );
        expect(props("mathInput", 0).text).toBe("1");
        expect(props("mathInput", 1).text).toBe("");
        let payload = send("mathInput", "updateValue", { text: "2" }, 0);
        expect(changed(payload, "mathInput", 0)?.text).toBe("2");
        send("mathInput", "updateValue", { text: "3" }, 1);
        payload = send("answer", "submitAnswer", {});
        expect(changed(payload, "answer")).toMatchObject({ creditAchieved: 1 });
    });

    // An input shows its answer's credit, or with colorInputsSeparately
    // its own (ADR 0077), as the current core's `creditAchievedPerInput`.
    it("sends each input the credit it shows", async () => {
        const { props, send, changed } = await open(`
<mathInput name="m1" forAnswer="$ans"/>
<mathInput name="m2" forAnswer="$ans"/>
<answer name="ans" numAwardsCredited="2" colorInputsSeparately>
  <award credit="0.5"><when>$m1 = x</when></award>
  <award credit="0.5"><when>$m2 = y</when></award>
</answer>
<mathInput name="m3"/>
<answer><award><when>$m3 = z</when></award></answer>`);
        expect(props("mathInput", 0).creditAchieved).toBe(0);
        // An input an answer only reads shows no credit (ANSWERS-1.2).
        expect(props("mathInput", 2).creditAchieved).toBeUndefined();
        send("mathInput", "updateValue", { text: "x" }, 0);
        send("mathInput", "updateValue", { text: "w" }, 1);
        const payload = send("answer", "submitAnswer", {}, 0);
        expect(changed(payload, "answer", 0)).toMatchObject({
            creditAchieved: 0.5,
        });
        expect(changed(payload, "mathInput", 0)).toMatchObject({
            creditAchieved: 1,
        });
        expect(props("mathInput", 1).creditAchieved).toBe(0);
        send("mathInput", "updateValue", { text: "z" }, 2);
        expect(
            changed(send("answer", "submitAnswer", {}, 1), "answer", 1),
        ).toMatchObject({ creditAchieved: 1 });
        expect(props("mathInput", 2).creditAchieved).toBeUndefined();
    });

    // A text answer with no input types into one it makes (ADR 0067),
    // compared as the current core compares texts.
    it("draws a text answer's own text input and scores what is typed", async () => {
        const { all, send, changed } = await open(
            `<answer type="text">hello there</answer>`,
        );
        const [answer] = all("answer");
        const [input] = all("textInput");
        expect(answer.type === "element" && answer.children).toContainEqual({
            id: input.data.id,
            annotation: "original",
        });
        send("textInput", "updateImmediateValue", { text: " hello  there" });
        send("textInput", "updateValue", {});
        const payload = send("answer", "submitAnswer", {});
        expect(changed(payload, "answer")).toMatchObject({ creditAchieved: 1 });
    });

    // After a submit, the first keystroke in the answer's input makes it
    // not just submitted, before the edit is entered, as the JS core's
    // comparison of `immediateValue` does (ANSWERS-1.1).
    it("an answer is not just submitted once its input is typed in", async () => {
        const { send, changed } = await open(
            `<answer type="text"><textInput/><award><text>hi</text></award></answer>`,
        );
        send("textInput", "updateImmediateValue", { text: "hi" });
        send("textInput", "updateValue", {});
        let payload = send("answer", "submitAnswer", {});
        expect(changed(payload, "answer")).toMatchObject({
            creditAchieved: 1,
            justSubmitted: true,
        });
        // Entering the same text again changes nothing.
        payload = send("textInput", "updateValue", {});
        expect(changed(payload, "answer")?.justSubmitted).toBeUndefined();
        payload = send("textInput", "updateImmediateValue", { text: "hiz" });
        expect(changed(payload, "answer")).toMatchObject({
            justSubmitted: false,
        });
    });

    // A matrix input (ADR 0045): its label and size, and its rows of math
    // inputs, typed into as any math input; its size controls rebuild the
    // grid.
    it("draws a matrix input as rows of math inputs", async () => {
        const { bridge, all, props, send, changed } = await open(`
<matrix name="A"><row>1</row><row>3</row></matrix>
<answer><matrixInput prefill="(1,2)" showSizeControls label="M"/><award>$A</award></answer>`);
        expect(props("matrixInput")).toMatchObject({
            label: "M",
            numRows: 2,
            numColumns: 1,
            showSizeControls: true,
        });
        const [input] = all("matrixInput");
        const rows = all("span");
        expect(input.type === "element" && input.children).toEqual(
            rows.map((r) => ({ id: r.data.id, annotation: "original" })),
        );
        expect(rows).toHaveLength(2);
        expect(all("mathInput")).toHaveLength(2);
        expect(props("mathInput", 0).text).toBe("1");
        expect(props("mathInput", 1).text).toBe("2");
        let payload = send("mathInput", "updateValue", { text: "3" }, 1);
        expect(changed(payload, "mathInput", 1)?.text).toBe("3");
        payload = send("answer", "submitAnswer", {});
        expect(changed(payload, "answer")).toMatchObject({ creditAchieved: 1 });
        // Its size controls: a third row, a rebuild of the grid.
        bridge.dispatch({
            component: "matrixInput",
            actionName: "updateNumRows",
            componentIdx: input.data.id,
            args: { numRows: 3 },
        });
        expect(byName(bridge.flatDast(), "mathInput")).toHaveLength(3);
    });

    it("opens a hint and scores a submitted answer", async () => {
        const { props, send, changed } = await open(`
<hint><p>Try harder</p></hint>
<answer><mathInput name="mi"/><award><when>$mi = x</when></award></answer>`);
        expect(props("hint")).toMatchObject({ open: false, title: "Hint" });
        let payload = send("hint", "toggle", { open: true });
        expect(changed(payload, "hint")).toEqual({ open: true });

        send("mathInput", "updateValue", { text: "x" });
        payload = send("answer", "submitAnswer", {});
        expect(changed(payload, "answer")).toEqual({
            creditAchieved: 1,
            numSubmissions: 1,
            justSubmitted: true,
        });
    });

    // A page sends Enter without knowing the verdict it shows is of what the
    // input holds: an entry may still be on its way. So the core is asked.
    it("submits an answer pressed again only once its response changed (answer.resubmit)", async () => {
        const { send, changed } = await open(
            `<answer maxNumAttempts="5"><mathInput name="mi"/><award><math>x</math></award></answer>`,
        );
        const submit = () =>
            changed(
                send("answer", "submitAnswer", { ifChanged: true }),
                "answer",
            );
        // One with nothing in it is submitted, once.
        expect(submit()).toMatchObject({ numSubmissions: 1 });
        expect(submit()).toBeUndefined();
        send("mathInput", "updateValue", { text: "y" });
        expect(submit()).toMatchObject({ numSubmissions: 2 });
        expect(submit()).toBeUndefined();
        // Changed and changed back, it is submitted.
        send("mathInput", "updateValue", { text: "z" });
        send("mathInput", "updateValue", { text: "y" });
        expect(submit()).toMatchObject({
            numSubmissions: 3,
            numAttemptsLeft: 2,
        });
        expect(submit()).toBeUndefined();
        // A host's submission is one, changed or not.
        expect(
            changed(send("answer", "submitAnswer", {}), "answer"),
        ).toMatchObject({ numSubmissions: 4 });
    });

    it("presses a call action, which submits the answer it names", async () => {
        const { props, send, changed } = await open(`
<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
<callAction target="$a" actionName="submitAnswer"><label>Check it</label></callAction>`);
        expect(props("callAction")).toMatchObject({
            clickAction: "callAction",
            label: "Check it",
            labelHasLatex: false,
            selectedStyle: expect.any(Object),
            disabled: false,
            // The style DoenetViewer fills it with (#3348).
            selectedStyle: expect.objectContaining({
                highContrastColor: expect.any(String),
            }),
        });
        send("mathInput", "updateValue", { text: "x" });
        const payload = send("callAction", "callAction", {});
        expect(changed(payload, "answer")).toEqual({
            creditAchieved: 1,
            numSubmissions: 1,
            justSubmitted: true,
        });
    });

    it("submits every answer of a section-wide check work at once", async () => {
        const { props, send, changed } = await open(`
<section sectionWideCheckWork maxNumAttempts="2">
<answer><mathInput name="m1"/><award><when>$m1 = x</when></award></answer>
<answer><mathInput name="m2"/><award><when>$m2 = y</when></award></answer>
</section>`);
        expect(props("division")).toMatchObject({
            createSubmitAllButton: true,
            suppressAnswerSubmitButtons: true,
            justSubmitted: false,
            numSubmissions: 0,
            numAttemptsLeft: 2,
            submitLabel: "Check Work",
        });
        expect(props("answer")).toMatchObject({
            delegateCheckWork: true,
            numAttemptsLeft: 2,
        });
        send("mathInput", "updateValue", { text: "x" });
        const payload = send("division", "submitAllAnswers", {});
        expect(changed(payload, "division")).toMatchObject({
            justSubmitted: true,
            numSubmissions: 1,
            numAttemptsLeft: 1,
        });
        expect(changed(payload, "answer")).toMatchObject({
            creditAchieved: 1,
            numSubmissions: 1,
            justSubmitted: true,
        });
    });

    it("presses an update value, and one waiting on a click or a condition", async () => {
        const { all, props, send, changed } = await open(`
<graph><point name="P">(1,2)</point></graph>
<number name="n">0</number><number name="n1">$n + 1</number>
<number name="m">0</number><number name="m1">$m + 1</number>
<updateValue target="$n" newValue="$n1"><label>Add</label></updateValue>
<updateValue target="$m" newValue="$m1" triggerWhenObjectsClicked="$P"/>
<updateValue target="$m" newValue="$m1" triggerWhen="$n > 1"/>
<p name="out">$n $m</p>`);
        // The two pressed otherwise are hidden: one button is sent.
        expect(all("updateValue")).toHaveLength(1);
        expect(props("updateValue")).toMatchObject({
            clickAction: "updateValue",
            label: "Add",
            labelHasLatex: false,
            selectedStyle: expect.any(Object),
            disabled: false,
            // The style DoenetViewer fills it with (#3348).
            selectedStyle: expect.objectContaining({
                highContrastColor: expect.any(String),
            }),
        });
        let payload = send("updateValue", "updateValue", {});
        expect(changed(payload, "number")).toEqual({ text: "1" });
        payload = send("point", "pointClicked", {});
        expect(changed(payload, "number", 2)).toEqual({ text: "1" });
        // `n` rises past 1: the condition's button presses as a follow-up.
        payload = send("updateValue", "updateValue", {});
        expect(changed(payload, "number")).toEqual({ text: "2" });
        expect(changed(payload, "number", 2)).toEqual({ text: "2" });
    });

    it("draws operators as math notation and booleans, without their operands", async () => {
        const { all, props, send, changed } = await open(`
<numberInput name="n" value="-4"/>
<abs>$n</abs> <round numDecimals="1">2.25</round> <sum>1 2 $n</sum>
<mean>2 3 5 7</mean> <max>$n 3</max>
<and>true false</and> <or>true $b</or> <not>true</not>
<isBetween limits="1 5">3</isBetween> <booleanInput name="b"/>
<count name="c">x y</count><m>k = $c</m>`);
        expect(props("abs")).toMatchObject({
            latex: "4",
            renderMode: "inline",
        });
        expect(props("round").latex).toBe("2.3");
        expect(props("sum").latex).toBe("-1");
        expect(props("mean").latex).toBe("4.25");
        expect(props("max").latex).toBe("3");
        for (const name of ["abs", "sum", "and"]) {
            expect(all(name)[0].children).toEqual([]);
        }
        expect(props("and")).toMatchObject({ value: false });
        expect(props("or")).toMatchObject({ value: true });
        expect(props("not")).toMatchObject({ value: false });
        expect(props("isBetween")).toMatchObject({ value: true });
        // Math notation refers to an operator by its value.
        expect(props("m").latex).toBe("k = 2");

        const payload = send("numberInput", "updateValue", { value: 6 });
        expect(changed(payload, "abs")).toEqual({ latex: "6" });
        expect(changed(payload, "sum")).toEqual({ latex: "9" });
        expect(changed(payload, "max")).toEqual({ latex: "6" });
    });

    it("draws an operator over math as its expression, which follows its operands", async () => {
        const { all, props, send, changed } = await open(`
<mathInput name="mi" prefill="x"/>
<abs>$mi</abs> <sum name="s" simplify>$mi 2x</sum> <sum forceSymbolic>1 2</sum>
<angle radians="alpha" inDegrees/> <angle>pi/2</angle>
<m>k = $s</m>`);
        expect(props("abs")).toMatchObject({
            latex: "\\left|x\\right|",
            renderMode: "inline",
        });
        expect(props("sum").latex).toBe("3 x");
        expect((all("sum")[1].data as any).props.latex).toBe("1 + 2");
        expect(all("angle").map((e) => (e.data as any).props.latex)).toEqual([
            "\\frac{180 \\alpha}{\\pi}^\\circ",
            "\\frac{\\pi}{2}",
        ]);
        // Math notation refers to an operator by its expression.
        expect(props("m").latex).toBe("k = 3 x");

        const payload = send("mathInput", "updateValue", { text: "-2" });
        expect(changed(payload, "abs")).toEqual({ latex: "2" });
        expect(changed(payload, "sum")).toEqual({ latex: "2 x - 2" });
    });

    it("writes math notation with the values it refers to", async () => {
        const { all, props } = await open(`<number name="n">3</number>
<m>x^{$n}</m><md><mrow>a</mrow><mrow>b</mrow></md>
<math>(1, 2, 3)</math>`);
        // As written, a value in place of its reference (#4048), each row of a display after
        // `\\notag`, as the current core writes them.
        expect(props("m").latex).toBe("x^{3}");
        expect(all("m")[0].children).toEqual([]);
        expect(props("md")).toMatchObject({
            latex: "\\notag a\\\\\\notag b",
            renderMode: "align",
        });
        // A tuple is a math holding its entries (ADR 0064 §1).
        expect(props("math").latex).toBe("\\left( 1, 2, 3 \\right)");
    });

    it("writes a function in math notation as its formula, a piecewise function as its cases (ADR 0104)", async () => {
        const { all } = await open(`<function name="f">x^2+1</function>
<piecewiseFunction name="g">
  <function domain="(0,Infinity)">1</function>
  <function>0</function>
</piecewiseFunction>
<me>f(x)=$f</me><me>g(x)=$g</me>`);
        // An `<me>` is sent by its own name, as the current core sends it.
        const me = all("me").map((e) => (e.data as any).props.latex);
        expect(me[0]).toBe("f(x)=x^{2} + 1");
        expect(me[1]).toBe(
            "g(x)=\\begin{cases}\n    1 & \\text{if } x > 0\\\\\n    0 & \\text{otherwise}\n\\end{cases}",
        );
    });

    it("draws text markup, characters and plain blocks by their tags", async () => {
        const { root, all, props } =
            await open(`<p><em>a</em><alert>b</alert><term>c</term><q>d</q><sq>e</sq><c>f</c><attr>g</attr><span>h</span><tag>i</tag><tagc>j</tagc><tage>k</tage></p>
<p>1<ndash/>2<mdash/>3<nbsp/><ellipsis/><lq/><rq/><lsq/><rsq/><br/></p>
<hr/><div>x</div><pre>  y  z</pre><blockQuote>w</blockQuote>
<ol><li>one</li><li>two</li></ol>`);
        const names = (id: number): string[] => {
            const e = root.elements[id] as any;
            return [
                e.name,
                ...e.children.flatMap((c: any) =>
                    typeof c === "string" ? [] : names(c.id),
                ),
            ];
        };
        const [doc] = all("document");
        expect(names(doc.data.id).slice(1)).toEqual([
            "p",
            "em",
            "alert",
            "alert",
            "q",
            "sq",
            "c",
            "attr",
            "span",
            "tag",
            "tagc",
            "tag",
            "p",
            "ndash",
            "mdash",
            "nbsp",
            "ellipsis",
            "lq",
            "rq",
            "lsq",
            "rsq",
            "br",
            "hr",
            "div",
            "pre",
            "blockQuote",
            "ol",
            "li",
            "li",
        ]);
        // An element with no props has none; a `<tage>` is a self-closed tag.
        expect(props("em")).toEqual({});
        expect(all("tag").map((e) => (e.data as any).props)).toMatchObject([
            {},
            { selfClosed: true },
        ]);
        expect(all("tag")[1].children).toEqual(["k"]);
        expect(all("ndash")[0].children).toEqual([]);
        // Preformatted text keeps its whitespace.
        expect(all("pre")[0].children).toEqual(["  y  z"]);
        // The items of an `<ol>` are numbered.
        expect(all("li").map((e) => (e.data as any).props)).toMatchObject([
            { label: "1.", firstChildListItemAlignment: "none" },
            { label: "2.", firstChildListItemAlignment: "none" },
        ]);
        expect(props("ol")).toMatchObject({
            level: 1,
            marker: "",
        });
    });

    it("sends a spline's Bézier controls, which a drag and a direction change move (ADR 0091)", async () => {
        const { props, send, changed } = await open(`<graph>
<curve through="(1,2) (3,4)"><bezierControls>(3,1)</bezierControls></curve>
</graph>`);
        const curve = props("polyline");
        expect(curve.vectorControlDirections).toEqual(["symmetric", "none"]);
        expect(curve.numericalControlPoints[0]).toEqual([
            [4, 3],
            [-2, 1],
        ]);
        // The next side dragged: the previous side its opposite.
        let payload = send("polyline", "moveControlVector", {
            controlVectorInds: [0, 1],
            controlVector: [1, 1],
        });
        expect(changed(payload, "polyline").numericalControlPoints[0]).toEqual([
            [0, 1],
            [2, 3],
        ]);
        // The second point made `next`: its next side its own.
        payload = send("polyline", "changeVectorControlDirection", {
            throughPointInd: 1,
            direction: "next",
        });
        expect(changed(payload, "polyline").vectorControlDirections).toEqual([
            "symmetric",
            "next",
        ]);
        payload = send("polyline", "moveControlVector", {
            controlVectorInds: [1, 1],
            controlVector: [2, -1],
        });
        expect(
            changed(payload, "polyline").numericalControlPoints[1][1],
        ).toEqual([5, 3]);
    });

    it("draws and moves rays, vectors, rectangles and regular polygons, and shows angles", async () => {
        const { all, props, send, changed } = await open(`<graph>
<ray endpoint="(1,2)" through="(3,2)"/>
<vector tail="(0,0)" head="(1,2)" headDraggable="false"/>
<rectangle width="2" height="1"/>
<regularPolygon numVertices="4" circumradius="2"/>
</graph>
<p><ray/><vector>(3, 4)</vector></p>
<p><angle through="(1,0) (0,0) (0,1)"/> <angle degrees="45" inDegrees/></p>`);
        expect(props("ray")).toMatchObject({
            ...noLabel("center"),
            numericalEndpoint: [1, 2],
            numericalThroughpoint: [3, 2],
        });
        // Outside a graph a ray sends nothing, a vector its displacement.
        expect(props("ray", 1)).toEqual({});
        expect(props("vector")).toMatchObject({
            ...noLabel("center"),
            numericalEndpoints: [
                [0, 0],
                [1, 2],
            ],
            draggable: true,
            headDraggable: false,
            tailDraggable: true,
        });
        expect(props("vector", 1)).toMatchObject({
            latex: "\\left( 3, 4 \\right)",
            renderMode: "inline",
        });
        expect(props("rectangle").numericalVertices).toEqual([
            [0, 0],
            [2, 0],
            [2, 1],
            [0, 1],
        ]);
        const square = props("regularPolygon").numericalVertices;
        expect(square).toHaveLength(4);
        expect(square[0]).toEqual([2, 0]);
        expect(all("angle").map((e) => (e.data as any).props)).toMatchObject([
            { latex: "1.57" },
            { latex: "45^\\circ" },
        ]);

        // A ray's drag moves both points.
        let payload = send("ray", "moveRay", {
            endpointcoords: [0, 0],
            throughcoords: [1, 1],
        });
        expect(changed(payload, "ray")).toEqual({
            numericalEndpoint: [0, 0],
            numericalThroughpoint: [1, 1],
        });
        // A vector's tail dragged alone: its head stays.
        payload = send("vector", "moveVector", { tailcoords: [-1, -1] });
        expect(changed(payload, "vector")).toEqual({
            numericalEndpoints: [
                [-1, -1],
                [1, 2],
            ],
        });
        // A rectangle's corner dragged: the opposite corner holds.
        payload = send("rectangle", "movePolygon", {
            pointCoords: { 1: [5, -1] },
        });
        expect(changed(payload, "rectangle")).toEqual({
            numericalVertices: [
                [0, -1],
                [5, -1],
                [5, 1],
                [0, 1],
            ],
        });
        // A regular polygon's vertex dragged turns it about its center.
        payload = send("regularPolygon", "movePolygon", {
            pointCoords: { 0: [0, 3] },
        });
        const turned = changed(payload, "regularPolygon").numericalVertices;
        const near = (got: number[], want: number[]) =>
            want.forEach((v, j) => expect(got[j]).toBeCloseTo(v));
        near(turned[0], [0, 3]);
        near(turned[1], [-3, 0]);
        // A whole drag moves it, its turn and size kept (ADR 0091).
        payload = send("regularPolygon", "movePolygon", {
            pointCoords: [
                [1, 4],
                [-2, 1],
                [1, -2],
                [4, 1],
            ],
        });
        const moved = changed(payload, "regularPolygon").numericalVertices;
        near(moved[0], [1, 4]);
        near(moved[2], [1, -2]);
    });
});

describe("sectioning and document-structure blocks", () => {
    async function open(source: string) {
        const bridge = await load(source);
        const root = bridge.flatDast();
        const all = (name: string) => byName(root, name);
        const props = (name: string, i = 0) => (all(name)[i].data as any).props;
        const ids = (name: string) => all(name).map((e) => e.data.id);
        const childIds = (name: string, i = 0) =>
            (all(name)[i].children as any[])
                .filter((c) => typeof c !== "string")
                .map((c) => c.id);
        return { bridge, all, props, ids, childIds };
    }

    it("draws every division as a division of its kind, numbered among its siblings", async () => {
        const { all } = await open(`<section><title>S</title>
<theorem><title>Pythagoras</title><statement><p>a</p></statement></theorem>
<introduction><subsection/></introduction>
<objectives><p>learn</p></objectives>
<problems><problem><part><p>a</p></part><part><p>b</p></part></problem></problems>
<question/><definition/><note/><paragraphs/><activity/><exercises/>
</section>`);
        const divisions = all("division").map((e) => {
            const p = (e.data as any).props;
            return [p.divisionType, p.xrefLabel.label, p.codeNumber, p.boxed];
        });
        expect(divisions).toEqual([
            // Sections and titled blocks on two counters (PROPERTIES-2.2).
            ["section", "Section", "1", false],
            ["theorem", "Theorem", "1", false],
            ["subsection", "Section", "1.1", false],
            ["objectives", "Objectives", "2", true],
            ["problems", "Problems", "2", false],
            ["problem", "Problem", "1", false],
            ["part", "Part", "1", false],
            ["part", "Part", "2", false],
            ["question", "Question", "3", false],
            ["definition", "Definition", "4", false],
            ["note", "Note", "5", false],
            ["paragraphs", "Paragraphs", "3", false],
            ["activity", "Activity", "6", false],
            ["exercises", "Exercises", "4", false],
        ]);
        // A statement and an introduction are elements of their own.
        expect(all("statement")).toHaveLength(1);
        expect(all("introduction")).toHaveLength(1);
    });

    it("numbers the divisions through a div, and the parts among the list items (ADR 0054)", async () => {
        const { all } =
            await open(`<section><subsection/><div><subsection/></div>
<problem><part><p>a</p></part><proof><p>Clear.</p></proof><part includeParentNumber><p>b</p></part></problem>
</section><div><section/></div>`);
        expect(
            all("division").map((e) => (e.data as any).props.codeNumber),
        ).toEqual(["1", "1.1", "1.2", "1", "1", "3", "2"]);
    });

    it("draws a proof as an unnumbered division that starts closed", async () => {
        const { props, ids, childIds } = await open(`<theorem/>
<proof><p>Clear.</p></proof>
<proof startOpen boxed><title>Why</title><p>Because.</p></proof>
<theorem/>`);
        expect(props("proof")).toMatchObject({
            title: null,
            codeNumber: "",
            divisionType: "proof",
            xrefLabel: { label: "Proof" },
            collapsible: true,
            boxed: false,
            open: false,
        });
        const [title] = ids("title");
        expect(props("proof", 1)).toMatchObject({
            title,
            xrefLabel: { label: "" },
            boxed: true,
            open: true,
        });
        expect(childIds("proof", 1)).not.toContain(title);
        expect(props("division", 1).codeNumber).toBe("2");
    });

    it("reveals and closes a solution", async () => {
        const { bridge, all, props, ids, childIds } = await open(
            `<solution><p>It is 2.</p></solution>`,
        );
        expect(props("solution")).toMatchObject({
            open: false,
            canBeClosed: true,
            sectionName: "Solution",
            hide: false,
        });
        // The parser's wrapper around its content is spliced away.
        expect(childIds("solution")).toEqual(ids("p"));
        const id = all("solution")[0].data.id;
        const send = (actionName: string) =>
            (
                bridge.dispatch({
                    component: "solution",
                    actionName,
                    componentIdx: id,
                    args: {},
                }).payload as Record<number, ElementUpdate>
            )[id]?.changedState;
        expect(send("revealSolution")).toEqual({ open: true });
        expect(send("closeSolution")).toEqual({ open: false });
    });

    it("draws a figure's caption from a prop, and a footnote's text", async () => {
        const { props, ids, childIds } = await open(`<figure>
<caption>A graph</caption><graph/></figure>
<figure suppressFigureNameInCaption><graph/></figure>
<p>Claim.<footnote>See page 3.</footnote></p>`);
        const [caption] = ids("caption");
        expect(props("figure")).toMatchObject({
            listItemInlineAlignment: "none",
            renderInlineForListItem: false,
            caption: "",
            captionChild: caption,
            figureName: "Figure 1",
            figureNamePrefix: "Figure 1: ",
            suppressFigureNameInCaption: false,
            listItemInlineAlignment: "none",
            renderInlineForListItem: false,
        });
        expect(childIds("figure")).not.toContain(caption);
        expect(props("figure", 1)).toMatchObject({
            captionChild: null,
            figureName: "Figure 2",
            figureNamePrefix: "Figure 2",
            suppressFigureNameInCaption: true,
        });
        expect(props("footnote")).toMatchObject({
            footnoteTag: "1",
            text: "See page 3.",
        });
        expect(childIds("footnote")).toEqual([]);
    });
});

describe("the document-wide counters (ADR 0044)", () => {
    it("numbers figures and tables in one sequence and footnotes in another, through the active case", async () => {
        const bridge = await load(`<booleanInput name="b"/>
<figure name="f1"/>
<conditionalContent><case condition="$b"><table name="t"><title>T</title></table></case></conditionalContent>
<figure name="f3" number="false"/>
<p>a<footnote>one</footnote><figure name="f4"/><footnote>two</footnote></p>
<section name="s"/><aside name="a"><title>More</title></aside><section name="s3"/>`);
        const root = bridge.flatDast();
        const names = (r: typeof root) =>
            byName(r, "figure").map((e) => (e.data as any).props.figureName);
        expect(names(root)).toEqual(["Figure 1", "Figure", "Figure 2"]);
        expect(
            byName(root, "footnote").map(
                (e) => (e.data as any).props.footnoteTag,
            ),
        ).toEqual(["1", "2"]);
        // The aside is numbered among the titled blocks, the sections
        // among themselves (PROPERTIES-2.2).
        expect(
            byName(root, "aside").map((e) => (e.data as any).props.codeNumber),
        ).toEqual(["1"]);
        expect(
            byName(root, "division").map(
                (e) => (e.data as any).props.codeNumber,
            ),
        ).toEqual(["1", "2"]);

        // The case opens: the table takes a number, and the figure after
        // it, which read the case's `active` cell, follows.
        const input = byName(root, "booleanInput")[0];
        const updates = bridge.dispatch({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: input.data.id,
            args: { boolean: true },
        }).payload as Record<number, ElementUpdate>;
        const f4 = byName(root, "figure")[2].data.id;
        expect(updates[f4]?.changedState).toMatchObject({
            figureName: "Figure 3",
        });
        const after = bridge.flatDast();
        expect(
            byName(after, "table").map(
                (e) => (e.data as any).props.titlePrefix,
            ),
        ).toEqual(["Table 2: "]);
    });
});

describe("the layout containers and the formatted values", () => {
    async function open(source: string) {
        const bridge = await load(source);
        const root = bridge.flatDast();
        const all = (name: string) => byName(root, name);
        // What each draws, without the style a selection is drawn in (#3348),
        // which these don't test.
        const props = (name: string) =>
            all(name).map((e) => {
                const { selectedStyle: _style, ...p } = (e.data as any).props;
                return p;
            });
        /** An element's children: text as written, an element as
         * `<name>` and its text or value prop. */
        const children = (e: any) =>
            through(root, e.children).map((c: any) => {
                if (typeof c === "string") return c;
                const el = root.elements[c.id] as any;
                return `<${el.name}>${el.data.props?.text ?? el.data.props?.value ?? ""}`;
            });
        return { root, all, props, children };
    }

    it("draws the formatted values as their text", async () => {
        const { props } = await open(`<p><integer>2.6</integer>
<intComma>25236501.35</intComma> <intComma>-1234</intComma>
<pluralize>two mouse</pluralize> <pluralize basedOnNumber="1">dog</pluralize>
<pluralize>goose</pluralize>
<latex>\\frac{<number>3</number>}{2}</latex></p>`);
        expect(props("integer")).toMatchObject([{ text: "3" }]);
        expect(props("intComma")).toMatchObject([
            { text: "25,236,501.35" },
            { text: "-1,234" },
        ]);
        expect(props("pluralize")).toMatchObject([
            { text: "two mice" },
            { text: "dog" },
            { text: "geese" },
        ]);
        expect(props("latex")).toMatchObject([{ text: "\\frac{ 3 }{2}" }]);
    });

    it("shows a displayWithCommas group's children separated by commas", async () => {
        const { all, children } = await open(
            `<p><group displayWithCommas><number>1</number> <number>2</number><text>c</text></group></p>`,
        );
        expect(all("group")).toEqual([]);
        expect(children(all("p")[0])).toEqual([
            "<number>1",
            ", ",
            "<number>2",
            ", ",
            "<text>c",
        ]);
    });

    it("draws a table's title from a prop", async () => {
        const { all, props } = await open(`<section>
<table><title>Data</title><tabular><row><cell>1</cell></row></tabular></table>
<table suppressTableNameInTitle><tabular><row><cell>2</cell></row></tabular></table>
</section>`);
        const [title] = all("title");
        const [table] = all("table");
        expect(props("table")).toMatchObject([
            {
                title: title.data.id,
                titlePrefix: "Table 1: ",
                codeNumber: "1",
                divisionDepth: 2,
                divisionType: "table",
                xrefLabel: {
                    label: "Table",
                    global_ident: "1",
                    local_ident: "1",
                    preferred_form: "Global",
                },
            },
            expect.objectContaining({ title: null, titlePrefix: "" }),
        ]);
        expect(table.children).not.toContainEqual(
            expect.objectContaining({ id: title.data.id }),
        );
        expect(all("tabular")).toHaveLength(2);
    });

    it("draws an sbsGroup as a stack whose side-by-sides share its widths", async () => {
        const { all, props } = await open(`<sbsGroup widths="30% 70%">
<sideBySide><p>a</p><p>b</p></sideBySide>
<sideBySide widths="50% 50%"><p>c</p><p>d</p></sideBySide>
</sbsGroup>`);
        expect(all("sbsGroup")).toEqual([]);
        expect(all("stack")).toHaveLength(1);
        const top = ["top", "top"];
        // Not the lead of a list item (#3348).
        const lead = {
            listItemInlineAlignment: "none",
            renderInlineForListItem: false,
        };
        expect(props("sideBySide")).toMatchObject([
            {
                widths: [30, 70],
                margins: [0, 0],
                gapWidth: 0,
                valigns: top,
                ...lead,
            },
            {
                widths: [50, 50],
                margins: [0, 0],
                gapWidth: 0,
                valigns: top,
                ...lead,
            },
        ]);
    });

    it("hands a side-by-side's layout attributes to the renderer, resolved (ADR 0089)", async () => {
        const { props } = await open(`<sbsGroup margins="5%" valigns="bottom">
<sideBySide width="20%"><p>a</p><p>b</p></sideBySide>
<sideBySide widths="30% 40%" margins="2% 3%" valign="Middle"><p>c</p><p>d</p></sideBySide>
</sbsGroup>
<sideBySide widths="25% 25%" margins="5% 5%"><p>e</p><p>f</p></sideBySide>`);
        const [first, second, third] = props("sideBySide") as any[];
        // Each panel 20%, between the group's margins; what is left of the
        // row, the gap between the two.
        expect(first.widths).toEqual([20, 20]);
        expect(first.margins).toEqual([5, 5]);
        expect(first.gapWidth).toBeCloseTo(40);
        expect(first.valigns).toEqual(["bottom", "top"]);
        expect(second.widths).toEqual([30, 40]);
        expect(second.margins).toEqual([2, 3]);
        expect(second.gapWidth).toBeCloseTo(20);
        expect(second.valigns).toEqual(["middle", "middle"]);
        // 25 + 25 + 2 × (5 + 5) is 70: what is left goes between them.
        expect(third.gapWidth).toBeCloseTo(30);
    });

    it("hands a tabular's alignment and borders to its rows and cells, inherited (ADR 0089)", async () => {
        const { props } =
            await open(`<tabular width="80%" halign="end" topBorder="minor" bottomBorder="medium">
<column width="25%"/><column halign="center" endBorder="major"/>
<row header valign="top" startBorder="minor">
  <cell>A</cell><cell>B</cell>
</row>
<row halign="start"><cell colSpan="2" bottomBorder="none">C</cell><cell>D</cell></row>
</tabular>`);
        expect(props("tabular")).toMatchObject([
            {
                listItemInlineAlignment: "none",
                renderInlineForListItem: false,
                width: { size: 80, isAbsolute: false },
                height: null,
                topBorder: "minor",
                // Its own settings, as written or the default, for the
                // PreTeXt export to write where they were set.
                hAlign: "end",
                vAlign: "middle",
                startBorder: "none",
                bottomBorder: "medium",
                endBorder: "none",
                numColumns: 3,
                renderInlineForListItem: false,
                listItemInlineAlignment: "none",
                columnSpecs: [
                    {
                        width: { size: 25, isAbsolute: false },
                        halign: null,
                        topBorder: null,
                        endBorder: null,
                    },
                    {
                        width: null,
                        halign: "center",
                        topBorder: null,
                        endBorder: "major",
                    },
                    {
                        width: null,
                        halign: null,
                        topBorder: null,
                        endBorder: null,
                    },
                ],
            },
        ]);
        expect(props("row")).toMatchObject([
            {
                startBorder: "minor",
                hAlign: "end",
                bottomBorder: "medium",
                header: true,
                vAlign: "top",
            },
            {
                startBorder: "none",
                hAlign: "start",
                bottomBorder: "medium",
                header: false,
                vAlign: "center",
            },
        ]);
        expect(props("cell")).toMatchObject([
            {
                bottomBorder: "medium",
                endBorder: "none",
                colspan: 1,
                columnIndex: 0,
                hAlign: "end",
                header: true,
            },
            {
                bottomBorder: "medium",
                endBorder: "major",
                colspan: 1,
                columnIndex: 1,
                hAlign: "center",
                header: true,
            },
            // Spanning both columns: the last one's end border.
            {
                bottomBorder: "none",
                endBorder: "major",
                colspan: 2,
                columnIndex: 0,
                hAlign: "start",
                header: false,
            },
            {
                bottomBorder: "medium",
                endBorder: "none",
                colspan: 1,
                columnIndex: 2,
                hAlign: "start",
                header: false,
            },
        ]);
    });

    it("draws the PreTeXt wrappers and leaves the axis labels out", async () => {
        const { all, root } = await open(`<pretext><article>
<p>x</p>
<graph><xLabel>t</xLabel><yLabel>y</yLabel><point>(1,2)</point></graph>
</article></pretext>`);
        expect(all("pretext")).toHaveLength(1);
        expect(all("article")).toHaveLength(1);
        expect(all("xLabel")).toEqual([]);
        expect(all("yLabel")).toEqual([]);
        const [graph] = all("graph");
        expect(
            graph.children
                .filter((c: any) => typeof c !== "string")
                .map((c: any) => (root.elements[c.id] as any).name),
        ).toEqual(["point"]);
    });
});

describe("random selections, sequences, reordering and list operators", () => {
    async function open(source: string) {
        const bridge = await load(source);
        const root = bridge.flatDast();
        const all = (name: string) => byName(root, name);
        // Each paragraph's text: a list's entries are drawn one by one,
        // separated by commas (ADR 0041, decision 4).
        const texts = () =>
            all("p").map((p: any) =>
                through(root, p.children)
                    .map((c: any) => {
                        if (typeof c === "string") return c;
                        const props = (root.elements[c.id] as any).data.props;
                        return props.text ?? props.value ?? props.latex;
                    })
                    .join(""),
            );
        const send = (component: string, actionName: string, args: object) =>
            bridge.dispatch({
                component,
                actionName,
                componentIdx: all(component)[0].data.id,
                args,
            }).payload as Record<number, ElementUpdate>;
        return { bridge, all, texts, send };
    }

    it("draws computed lists of numbers as the text of their entries, without their operands", async () => {
        const { bridge, all, texts, send } = await open(`
<numberInput name="a" value="5"/>
<p><cumulativeSum>1 $a 2</cumulativeSum></p>
<p><cumulativeProduct>1 2 3</cumulativeProduct></p>
<p><cumulativeMin>3 1 4</cumulativeMin></p>
<p><cumulativeMax>3 1 4</cumulativeMax></p>
<p><differences>30 75 87</differences></p>
<p><sort>5 3 1</sort></p>
<p><sequence from="2" to="10" step="4"/></p>
<p><selectPrimeNumbers to="5" numToSelect="3" sort/></p>
<argMax>3 9 2</argMax> <indexOf target="2">3 9 2</indexOf>`);
        expect(texts()).toEqual([
            "1, 6, 8",
            "1, 2, 6",
            "3, 1, 1",
            "3, 3, 4",
            "45, 12",
            "1, 3, 5",
            "2, 6, 10",
            "2, 3, 5",
        ]);
        expect(all("text")).toEqual([]);
        expect((all("argMax")[0].data as any).props).toEqual({
            latex: "2",
            renderMode: "inline",
        });
        expect((all("indexOf")[0].data as any).props.latex).toBe("3");

        // A scan's entries are math values (ADR 0075): numbers here, drawn
        // as math, as the current core's math renderer draws them.
        const payload = send("numberInput", "updateValue", { value: 10 });
        const [sum] = all("p") as any[];
        expect(
            through(bridge.flatDast(), sum.children)
                .filter((c: any) => typeof c !== "string")
                .map((c: any) => payload[c.id]?.changedState),
        ).toEqual([undefined, { latex: "11" }, { latex: "13" }]);
    });

    // What the variant decides is the same on every load; a sampler without
    // `variantDeterminesSeed` draws again on a new load (#3011,
    // selectPrimeNumbers.md): five primes up to 10000, so the same draw by
    // chance is negligible.
    it("draws the numbers a sampler or a shuffle drew: a selection and a shuffle the same on every load, a sample again", async () => {
        const source = `<p><selectRandomNumbers type="discreteUniform" from="1" to="6" numToSelect="4"/></p>
<p><sampleRandomNumbers numSamples="2"/></p>
<p><samplePrimeNumbers numSamples="5" to="10000"/></p>
<p><shuffle>1 2 3 4</shuffle></p>`;
        const first = (await open(source)).texts();
        expect(first).toHaveLength(4);
        const dice = first[0].split(", ").map(Number);
        expect(dice).toHaveLength(4);
        for (const x of dice) {
            expect(Number.isInteger(x) && x >= 1 && x <= 6).toBe(true);
        }
        expect(first[3].split(", ").map(Number).sort()).toEqual([1, 2, 3, 4]);
        const again = (await open(source)).texts();
        expect([again[0], again[3]]).toEqual([first[0], first[3]]);
        expect(again[2]).not.toEqual(first[2]);
    });

    // A multivariate sample stands as its numbers, one per category, which
    // sum to the draws (ADR 0067).
    it("draws a multivariate sample's numbers, one per category", async () => {
        const source = `<p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2" numDraws="4"/></p>
<p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2" numDraws="10"/></p>`;
        const [some, all] = (await open(source)).texts();
        const counts = some.split(", ").map(Number);
        expect(counts).toHaveLength(3);
        expect(counts.reduce((a: number, c: number) => a + c, 0)).toBe(4);
        expect(all).toBe("5, 3, 2");
    });

    // The positions a sort puts its operands in, and counts (ADR 0078),
    // stand as their numbers.
    it("draws sortIndices, tally and binCounts as their numbers", async () => {
        const { texts, all } =
            await open(`<p><sortIndices>30 10 20</sortIndices></p>
<p><tally categories="4 3 2 1">1 4 1 2 2 2 4</tally></p>
<p><binCounts bins="0 1 2">0 0.5 1 1.5 2</binCounts></p>`);
        expect(texts()).toEqual(["2, 3, 1", "2, 0, 3, 2", "2, 3"]);
        expect(all("text")).toEqual([]);
    });

    // An image and a video draw their box by the size the core settled
    // (ADR 0078).
    it("draws an image and a video by their settled layout", async () => {
        const { all } =
            await open(`<image source="a.png" width="30%" horizontalAlign="left" decorative rotate="1" />
<video youtube="abc" displayMode="inline"><shortDescription>v</shortDescription></video>`);
        expect((all("image")[0].data as any).props).toMatchObject({
            width: { size: 255, isAbsolute: true },
            horizontalAlign: "left",
            displayMode: "block",
            decorative: true,
            rotate: 1,
            source: "a.png",
            aspectRatio: null,
            // Where it came from, none written (#2920).
            authorName: null,
            authorUrl: null,
            imageName: null,
            originalUrl: null,
            licenseCodes: null,
            licenseVersion: "4.0",
        });
        expect((all("video")[0].data as any).props).toMatchObject({
            width: { size: 850, isAbsolute: true },
            horizontalAlign: "center",
            displayMode: "inline",
            youtube: "abc",
            // Its <shortDescription> child, as the current core reads it.
            shortDescription: "v",
        });
    });

    it("draws a selectFromSequence's picks, and a copy showing them differently draws the same (ADR 0059)", async () => {
        const source = `<p><selectFromSequence name="s" from="1" to="1000" numToSelect="3"/></p>
<p><selectFromSequence extend="$s" asList="false"/></p>
<p><shuffle name="h">1 2 3 4 5 6</shuffle></p>
<p><shuffle extend="$h" asList="false"/></p>
<p><selectFromSequence from="5" to="5"/></p>`;
        const [picks, joined, order, orderJoined, one] = (
            await open(source)
        ).texts();
        const values = picks.split(", ");
        expect(values).toHaveLength(3);
        expect(new Set(values).size).toBe(3);
        expect(joined).toBe(values.join(""));
        expect(orderJoined).toBe(order.split(", ").join(""));
        expect(one).toBe("5");
    });

    it("draws a sort of texts and of maths as the text of its entries, and a joined text", async () => {
        const { texts } = await open(`
<p><sort type="text">pear apple fig</sort></p>
<p><sort type="math">z b a</sort></p>
<p><sort asList="false" type="math">z b a</sort></p>
<p><list type="text" name="tl">kiwi plum</list></p>
<p><text>$tl</text></p>`);
        expect(texts()).toEqual([
            "apple, fig, pear",
            "a, b, z",
            "abz",
            "kiwi, plum",
            "kiwi, plum",
        ]);
    });
});

describe("function operators and triangles", () => {
    async function open(source: string) {
        const bridge = await load(source);
        const root = bridge.flatDast();
        const all = (name: string) => byName(root, name);
        const send = (component: string, actionName: string, args: object) =>
            bridge.dispatch({
                component,
                actionName,
                componentIdx: all(component)[0].data.id,
                args,
            }).payload as Record<number, ElementUpdate>;
        return { bridge, all, send };
    }

    it("draws a clamped and a wrapped function as curves through their samples", async () => {
        const { all, send } = await open(`<graph xmin="-2" xmax="2">
<function name="f">x^3</function>
<clampFunction lowerValue="-3" upperValue="$n">$f</clampFunction>
<wrapFunctionPeriodic lowerValue="-2" upperValue="3">$f</wrapFunctionPeriodic>
</graph>
<numberInput name="n" value="5"/>`);
        const curves = all("polyline");
        expect(curves).toHaveLength(3);
        const [, clamped, wrapped] = curves.map(
            (e) => (e.data as any).props.numericalVertices,
        );
        expect(clamped).toHaveLength(200);
        expect(clamped[0][0]).toBe(-2.4);
        expect(clamped[0][1]).toBeCloseTo(-3);
        expect(clamped[199][0]).toBe(2.4);
        expect(clamped[199][1]).toBeCloseTo(5);
        // -2 + mod(f(x) + 2, 5): 1.176 at x = -2.4, -1.176 at x = 2.4.
        expect(wrapped[0][0]).toBe(-2.4);
        expect(wrapped[0][1]).toBeCloseTo(1.176);
        expect(wrapped.at(-1)![1]).toBeCloseTo(-1.176);
        expect(curves[1].children).toEqual([]);

        // A bound that follows an input resamples the curve.
        const payload = send("numberInput", "updateValue", { value: 1 });
        const resampled = payload[curves[1].data.id]?.changedState as any;
        expect(resampled.numericalVertices[199][0]).toBe(2.4);
        expect(resampled.numericalVertices[199][1]).toBeCloseTo(1);
    });

    it("draws a function through points as a curve through its samples, which follow the points", async () => {
        // A spline (ADR 0061): through P, (8,4) and a maximum at (5,6).
        const { all, send } = await open(`<graph xmin="0" xmax="8">
<point name="P">(0,5)</point>
<function name="f" through="$P (8,4)" maxima="(5,6)"/>
</graph>`);
        const [curve] = all("polyline");
        const samples = (curve.data as any).props.numericalVertices;
        expect(samples).toHaveLength(200);
        // Sampled a tenth past each side of the graph's 0 to 8, so
        // through P and (8,4) between two samples.
        expect(samples[0][0]).toBe(-0.8);
        expect(samples[199][0]).toBeCloseTo(8.8);
        const at = (vs: number[][], x: number) => {
            const k = vs.findIndex((v) => v[0] > x);
            const [[x0, y0], [x1, y1]] = [vs[k - 1], vs[k]];
            return y0 + ((x - x0) / (x1 - x0)) * (y1 - y0);
        };
        expect(at(samples, 0)).toBeCloseTo(5);
        expect(at(samples, 8)).toBeCloseTo(4);
        // A drag of a point it passes through resamples it.
        const payload = send("point", "move", { x: 0, y: 3 });
        const moved = payload[curve.data.id]?.changedState as any;
        expect(at(moved.numericalVertices, 0)).toBeCloseTo(3);
    });

    it("draws a triangle as a polygon and moves its vertices", async () => {
        const { all, send } = await open(`<graph>
<triangle vertices="(1,1) (3,1)"/>
</graph>`);
        const [triangle] = all("triangle");
        expect((triangle.data as any).props).toEqual({
            ...noLabel(),
            numericalVertices: [
                [1, 1],
                [3, 1],
                [0, 0],
            ],
            draggable: true,
            verticesDraggable: true,
            vertexIndicesDraggable: [0, 1, 2],
        });
        let payload = send("triangle", "movePolygon", {
            pointCoords: { 2: [2, 4] },
        });
        expect(payload[triangle.data.id]?.changedState).toEqual({
            numericalVertices: [
                [1, 1],
                [3, 1],
                [2, 4],
            ],
        });
        // A whole drag moves the three together.
        payload = send("triangle", "movePolygon", {
            pointCoords: { 0: [2, 2], 1: [4, 2], 2: [3, 5] },
        });
        expect(payload[triangle.data.id]?.changedState).toEqual({
            numericalVertices: [
                [2, 2],
                [4, 2],
                [3, 5],
            ],
        });
    });
});

describe("derived geometry", () => {
    async function open(source: string) {
        const bridge = await load(source);
        const root = bridge.flatDast();
        const all = (name: string) => byName(root, name);
        const send = (
            id: number,
            component: string,
            actionName: string,
            args: object,
        ) =>
            bridge.dispatch({ component, actionName, componentIdx: id, args })
                .payload as Record<number, ElementUpdate>;
        return { bridge, all, send };
    }
    const props = (e: { data: unknown }) => (e.data as any).props;
    const childIds = (children: unknown[]) =>
        children.flatMap((c) =>
            c !== null && typeof c === "object" && "id" in c
                ? [(c as { id: number }).id]
                : [],
        );

    it("draws a best-fit line as a line that follows its data and does not move", async () => {
        const { all, send } = await open(`<graph>
<point name="P1">(1,2)</point><point name="P2">(1,6)</point>
<point name="P3">(7,3)</point><point name="P4">(7,-1)</point>
<bestFitLine data="$P1 $P2 $P3 $P4"/>
</graph>`);
        const [fit] = all("line");
        // y = -0.5x + 4.5, through two of its points.
        const [[x1, y1], [x2, y2]] = props(fit).numericalPoints;
        expect(y1).toBeCloseTo(-0.5 * x1 + 4.5);
        expect(y2).toBeCloseTo(-0.5 * x2 + 4.5);
        expect(x1).not.toBeCloseTo(x2);
        expect(
            send(fit.data.id, "line", "moveLine", {
                point1coords: [0, 0],
                point2coords: [1, 1],
            }),
        ).toEqual({});
        // A data point moved refits it: through (1,-2), (1,6), (7,3) and
        // (7,-1), the line through the means at each x, (1, 2) and (7, 1).
        const [p1] = all("point");
        const payload = send(p1.data.id, "point", "move", { x: 1, y: -2 });
        const [[a, b], [c, d]] = (payload[fit.data.id]?.changedState as any)
            .numericalPoints;
        expect(b).toBeCloseTo((13 - a) / 6);
        expect(d).toBeCloseTo((13 - c) / 6);
    });

    it("draws an intersection as a point, left out while the lines do not cross", async () => {
        const { all, send } = await open(`<graph>
<point name="A">(0,0)</point>
<line name="l1" through="$A (1,1)"/>
<line name="l2" through="(0,2) (1,1)"/>
<intersection>$l1 $l2</intersection>
</graph>`);
        const [graph] = all("graph");
        const [a, crossing] = all("point");
        expect(props(crossing)).toMatchObject({
            x: { math_object: "1" },
            y: { math_object: "1" },
            selectedStyle: expect.any(Object),
        });
        expect(childIds(graph.children)).toContain(crossing.data.id);
        // The same line: no crossing.
        let payload = send(a.data.id, "point", "move", { x: 0, y: 2 });
        expect(childIds(payload[graph.data.id].newChildren!)).not.toContain(
            crossing.data.id,
        );
        payload = send(a.data.id, "point", "move", { x: 0, y: 1 });
        expect(childIds(payload[graph.data.id].newChildren!)).toContain(
            crossing.data.id,
        );
        // It does not move.
        expect(send(crossing.data.id, "point", "move", { x: 5, y: 5 })).toEqual(
            {},
        );
    });

    it("draws an intersection's points up to its live length (ADR 0041)", async () => {
        const { all, send } = await open(`<graph>
<point name="P">(3,4)</point>
<circle name="c" center="$P" radius="1"/>
<line name="l" through="(4,1) (4,-4)"/>
<intersection name="int">$l $c</intersection>
</graph>`);
        const [graph] = all("graph");
        // Tangent: one point, the second row hidden and not sent.
        const [p, first, ...rest] = all("point");
        expect(rest).toEqual([]);
        expect(props(first)).toMatchObject({
            x: { math_object: "4" },
            y: { math_object: "4" },
            selectedStyle: expect.any(Object),
        });
        const before = childIds(graph.children);
        expect(before).toContain(first.data.id);
        // Moved right: two points.
        const payload = send(p.data.id, "point", "move", { x: 4, y: 5 });
        const after = childIds(payload[graph.data.id].newChildren!);
        expect(after.length).toBe(before.length + 1);
        // Moved away: none.
        const none = send(p.data.id, "point", "move", { x: 8, y: 5 });
        expect(childIds(none[graph.data.id].newChildren!).length).toBe(
            before.length - 1,
        );
    });

    it("draws a parabola as a curve through its samples", async () => {
        const { all } = await open(`<graph xmin="-2" xmax="2">
<parabola through="(1,2) (3,4)"/>
</graph>`);
        const [curve] = all("polyline");
        const vertices = props(curve).numericalVertices;
        expect(vertices).toHaveLength(200);
        // y = x² - 3x + 4.
        expect(vertices[0][0]).toBe(-2.4);
        expect(vertices[0][1]).toBeCloseTo(16.96);
        expect(vertices[199][0]).toBe(2.4);
        expect(vertices[199][1]).toBeCloseTo(2.56);
    });

    it("draws a function on its domain, a piecewise function and the curves (ADR 0049)", async () => {
        const { all, send } = await open(`<graph xmin="-2" xmax="2">
<function domain="[0, 5]">x^2</function>
<piecewiseFunction><function domain="(0, Infinity)">1</function><function>0</function></piecewiseFunction>
<curve parMin="0" parMax="1" variable="t">(2t, t)</curve>
<curve through="(1,2) (3,4)"/>
<equilibriumCurve stable="false" through="(0,0) (1,1)" switchable/>
</graph>`);
        const [f, pw, par, spline] = all("polyline");
        // Named for its own type, as DoenetViewer's renderer is.
        const [eq] = all("equilibriumCurve");
        // Cut to the domain: from 0 to a tenth past the graph's 2.
        expect(props(f).numericalVertices[0]).toEqual([0, 0]);
        expect(props(f).numericalVertices[199][0]).toBe(2.4);
        expect(props(f).numericalVertices[199][1]).toBeCloseTo(5.76);
        expect(props(pw).numericalVertices[0]).toEqual([-2.4, 0]);
        expect(props(pw).numericalVertices.at(-1)).toEqual([2.4, 1]);
        expect(props(par).numericalVertices[199]).toEqual([2, 1]);
        expect(props(spline).numericalVertices[0]).toEqual([1, 2]);
        expect(props(spline).numericalThroughPoints).toEqual([
            [1, 2],
            [3, 4],
        ]);
        expect(props(eq)).toMatchObject({ dashed: true, switchable: true });
        let payload = send(spline.data.id, "polyline", "moveThroughPoint", {
            throughPointInd: 0,
            throughPoint: [0, 0],
        });
        expect(
            (payload[spline.data.id]?.changedState as Record<string, any>)
                ?.numericalVertices[0],
        ).toEqual([0, 0]);
        payload = send(eq.data.id, "polyline", "switchCurve", {});
        expect(payload[eq.data.id]?.changedState).toMatchObject({
            dashed: false,
        });
    });

    it("switches one whose switchable is a reference only while what it names is true (#5536)", async () => {
        const { all, send } = await open(`<booleanInput name="b"/><graph>
<equilibriumPoint name="A" switchable="$b">(4,0)</equilibriumPoint>
<equilibriumCurve switchable="$b" through="(0,0) (1,1)"/>
</graph><graph>$A</graph>`);
        const [input] = all("booleanInput");
        const [point, copy] = all("point");
        const [curve] = all("equilibriumCurve");
        const click = () => [
            send(point.data.id, "point", "switchPoint", {})[point.data.id]
                ?.changedState,
            send(copy.data.id, "point", "switchPoint", {})[point.data.id]
                ?.changedState,
            send(curve.data.id, "polyline", "switchCurve", {})[curve.data.id]
                ?.changedState,
        ];
        expect(click()).toEqual([undefined, undefined, undefined]);
        send(input.data.id, "booleanInput", "updateBoolean", { boolean: true });
        expect(click()).toMatchObject([
            { open: true },
            { open: false },
            { dashed: true },
        ]);
        send(input.data.id, "booleanInput", "updateBoolean", {
            boolean: false,
        });
        expect(click()).toEqual([undefined, undefined, undefined]);
    });

    it("draws equilibrium points and lines and endpoints with their flags, and switches them", async () => {
        const { all, send } = await open(`<graph>
<equilibriumPoint switchable>(4,0)</equilibriumPoint>
<equilibriumPoint stable="false">(7,0)</equilibriumPoint>
<endpoint open>(1,0)</endpoint>
<equilibriumLine through="(0,1) (1,2)" switchAble/>
</graph>`);
        const [stable, unstable, end] = all("point");
        expect(props(stable)).toMatchObject({
            x: { math_object: "4" },
            y: { math_object: "0" },
            selectedStyle: expect.any(Object),
            open: false,
            switchable: true,
        });
        expect(props(unstable)).toMatchObject({
            open: true,
            switchable: false,
        });
        expect(props(end)).toMatchObject({ open: true, switchable: false });
        // Named for its own type, as DoenetViewer's renderer is.
        const [line] = all("equilibriumLine");
        expect(props(line)).toMatchObject({
            labelForGraph: "",
            labelHasLatex: false,
            movable: true,
            selectedStyle: expect.any(Object),
            numericalPoints: [
                [0, 1],
                [1, 2],
            ],
            dashed: false,
            switchable: true,
            // Its label and style, as a line's (#2921).
            ...noLabel(),
        });

        let payload = send(stable.data.id, "point", "switchPoint", {});
        expect(payload[stable.data.id]?.changedState).toEqual({ open: true });
        // Not switchable: nothing.
        expect(send(unstable.data.id, "point", "switchPoint", {})).toEqual({});
        expect(send(end.data.id, "point", "switchPoint", {})).toEqual({});
        payload = send(line.data.id, "line", "switchLine", {});
        expect(payload[line.data.id]?.changedState).toEqual({ dashed: true });
        // They move as a point and a line do.
        payload = send(stable.data.id, "point", "move", { x: 3, y: 1 });
        expect(payload[stable.data.id]?.changedState).toEqual({
            x: { math_object: "3" },
            y: { math_object: "1" },
        });
    });
});

describe("a line in text", () => {
    it("is its equation, as the current core writes it from two points", async () => {
        const cases: [string, string][] = [
            [`through="(1,2) (3,5)"`, "0 = -3 x + 2 y - 1"],
            [`through="(0,0) (1,1)"`, "0 = -x + y"],
            [`through="(0,1) (1,0)"`, "0 = x + y - 1"],
            [`through="(2,0) (2,5)"`, "0 = -5 x + 10"],
            [`through="(0,3) (4,3)"`, "0 = 4 y - 12"],
            [`through="(1.5,2) (3,5.25)"`, "0 = -3.25 x + 1.5 y + 1.88"],
            [`through="(0,0) (1,1)" variables="s t"`, "0 = -s + t"],
            [`through="(1,1) (1,1)"`, "＿"],
        ];
        const bridge = await load(
            cases.map(([attrs]) => `<p><line ${attrs}/></p>`).join("\n"),
        );
        const lines = byName(bridge.flatDast(), "line");
        expect(lines.map((e) => (e.data as any).props.latex)).toEqual(
            cases.map(([, latex]) => latex),
        );
    });

    it("sends its equation, which follows its points", async () => {
        const bridge = await load(
            `<point name="P">(1,2)</point><p><line name="l" through="$P (3,5)"/> <bestFitLine data="(0,0) (1,1)"/></p>`,
        );
        const root = bridge.flatDast();
        const lines = byName(root, "line");
        expect(lines.map((e) => (e.data as any).props.latex)).toEqual([
            "0 = -3 x + 2 y - 1",
            // Its fitted equation, as the current core writes it.
            "y = x",
        ]);
        const p = bridge._idByComponent.get(bridge.core.resolve_path("P"))!;
        const updates = bridge.dispatch({
            component: "point",
            actionName: "move",
            componentIdx: p,
            args: { x: 0, y: 0 },
        }).payload as Record<number, ElementUpdate>;
        const l = lines[0].data.id;
        expect((updates[l].changedState as any).latex).toBe("0 = -5 x + 3 y");
    });
});

describe("a page", () => {
    it("is a block around its children, and the sections in it are numbered as beside it", async () => {
        const bridge = await load(
            `<page><section><title>A</title></section></page><section><title>B</title></section>`,
        );
        const root = bridge.flatDast();
        const [page] = byName(root, "div");
        const divisions = byName(root, "division");
        expect(page.children).toContainEqual(
            expect.objectContaining({ id: divisions[0].data.id }),
        );
        expect(divisions.map((d) => (d.data as any).props.codeNumber)).toEqual([
            "1",
            "2",
        ]);
    });
});

describe("number display settings", () => {
    it("follow a setting given by a reference", async () => {
        const bridge = await load(
            `<booleanInput name="b" label="b"/><number name="n">2</number>
<p><math displayDecimals="3" padZeros="$b">1.5</math> <number displayDecimals="$n">1.23456</number></p>`,
        );
        const root = bridge.flatDast();
        const [math] = byName(root, "math");
        const numbers = byName(root, "number");
        expect((math.data as any).props.latex).toBe("1.5");
        expect((numbers[1].data as any).props.text).toBe("1.23");
        const [b] = byName(root, "booleanInput");
        const payload = bridge.dispatch({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: b.data.id,
            args: { boolean: true },
        }).payload as Record<number, ElementUpdate>;
        expect((payload[math.data.id]?.changedState as any).latex).toBe(
            "1.500",
        );
    });

    it("draw a number rounded by them, and leave out a hidden value (ADR 0071)", async () => {
        const bridge = await load(
            `<number name="n" displayDigits="5">5.123456</number>
<p name="p"><number>5.123456</number> $n <number>$n</number> <math hide>x</math><text name="t" hide>s</text><text extend="$t" hide="false"/></p>`,
        );
        const root = bridge.flatDast();
        expect(
            byName(root, "number").map((e) => (e.data as any).props.text),
        ).toEqual(["5.1235", "5.12", "5.1235", "5.1235"]);
        const [p] = byName(root, "p");
        const shown = (p as any).children
            .filter((c: any) => typeof c !== "string")
            .map((c: any) => (root.elements[c.id] as any).name);
        expect(shown).toEqual(["number", "number", "number", "text"]);
    });

    it("draw a list's entries rounded by the list's settings, an entry's own first, and leave out a hidden list", async () => {
        const bridge = await load(
            `<p><list type="number" displayDecimals="1">3.14159 <number displayDigits="6">2.718281828</number> 1.23456</list></p>
<p><list type="number" hide>7 8</list>after</p>`,
        );
        const root = bridge.flatDast();
        expect(
            byName(root, "number").map((e) => (e.data as any).props.text),
        ).toEqual(["3.1", "2.71828", "1.2"]);
    });

    it("keep the whitespace after a group's last item (LISTS-1.1)", async () => {
        const bridge = await load(
            `<p><group asList><group><number>1</number> </group><group><number>2</number> </group></group></p>`,
        );
        const root = bridge.flatDast();
        const [p] = byName(root, "p");
        expect(
            through(root, (p as any).children).map((c: any) =>
                typeof c === "string" ? c : "<n>",
            ),
        ).toEqual(["<n>", ", ", "<n>", " "]);
    });
});

describe("a cascade (ADR 0062)", () => {
    it("shows a held-back step's heading alone, and one message for the gap", async () => {
        const bridge = await load(`<cascade boxAll>
<section><title>One</title><answer><mathInput name="mi"><label>x</label></mathInput><award><when>$mi = 1</when></award></answer></section>
<cascadeMessage><p>Finish the first part.</p></cascadeMessage>
<section boxed="false"><title>Two</title><p>Revealed</p></section>
</cascade>`);
        let root = bridge.flatDast();
        // The message is drawn as a paragraph, as the current core's is.
        const [cascade] = byName(root, "div");
        const message = byName(root, "p").find((p: any) =>
            (cascade.children as any[]).some((c) => c?.id === p.data.id),
        );
        expect(message).toBeDefined();
        const divisions = byName(root, "division");
        expect(divisions.map((d) => (d.data as any).props.boxed)).toEqual([
            true,
            false,
        ]);
        // The held-back step keeps its heading and shows nothing it holds.
        const kids = (e: (typeof divisions)[number]) =>
            (e.children as any[]).filter(
                (c) => typeof c !== "string" || c.trim(),
            );
        expect(kids(divisions[1])).toEqual([]);
        expect(
            (cascade.children as any[]).map((c) => c.id).filter(Boolean),
        ).toContain(message.data.id);
        const [mi] = byName(root, "mathInput");
        const [answer] = byName(root, "answer");
        bridge.dispatch({
            component: "mathInput",
            actionName: "updateValue",
            componentIdx: mi.data.id,
            args: { text: "1" },
        });
        bridge.dispatch({
            component: "answer",
            actionName: "submitAnswer",
            componentIdx: answer.data.id,
            args: {},
        });
        root = bridge.flatDast();
        // Revealed: the step draws what it holds, and the message is gone.
        const ids = (id: number) =>
            ((root.elements[id] as any).children as any[])
                .filter((c) => typeof c !== "string")
                .map((c) => c.id);
        expect(ids(cascade.data.id)).not.toContain(message.data.id);
        expect(ids(divisions[1].data.id)).toHaveLength(1);
    });
});

describe("a list over a math value (ADR 0063, LISTS-1.7)", () => {
    it("draws a list input's items as entries, and a list prop an entry per entry", async () => {
        const bridge = await load(`<mathInput name="mi" list prefill="1, x, 3"/>
<p><list>$mi</list></p>
<p><sum>$mi</sum></p>
<graph><function name="f">x^4-8x^2+8</function><list extend="$f.minima"/></graph>`);
        let root = bridge.flatDast();
        // Each paragraph's drawn values, in order.
        const drawn = () => {
            root = bridge.flatDast();
            return byName(root, "p").map((p: any) =>
                through(root, p.children)
                    .filter((c) => typeof c !== "string")
                    .map((c) => (root.elements[c.id] as any).data.props.latex),
            );
        };
        // A `<mathInput list>`'s value is a list, whose items a list takes
        // (LISTS-1.7), rebuilt as their count changes.
        expect(drawn()).toEqual([["1", "x", "3"], ["1 + x + 3"]]);
        expect(byName(root, "point")).toHaveLength(2);
        const [mi] = byName(root, "mathInput");
        bridge.dispatch({
            component: "mathInput",
            actionName: "updateValue",
            componentIdx: mi.data.id,
            args: { text: "a, b" },
        });
        expect(drawn()).toEqual([["a", "b"], ["a + b"]]);
    });
});

describe("sequences of letters and math, a literal repeat, a point list of an entry (ADR 0074)", () => {
    /** Each paragraph's drawn children as `<name>value`. */
    function drawn(root: any) {
        return byName(root, "p").map((p: any) =>
            through(root, p.children)
                .filter((c) => typeof c !== "string")
                .map((c) => {
                    const el = root.elements[c.id] as any;
                    const props = el.data.props ?? {};
                    return `<${el.name}>${props.text ?? props.latex ?? props.value ?? ""}`;
                }),
        );
    }

    it("draws letters as texts and math as maths", async () => {
        const bridge =
            await load(`<p><sequence type="letters" from="x" to="z"/></p>
<p><sequence type="math" from="x" step="y" length="2"/></p>
<p><selectFromSequence type="letters" from="q" to="q"/></p>`);
        expect(drawn(bridge.flatDast())).toEqual([
            ["<text>x", "<text>y", "<text>z"],
            ["<math>x", "<math>x + y"],
            ["<text>q"],
        ]);
    });

    it("draws a repeat over a literal list, an iteration per piece", async () => {
        const bridge = await load(
            `<p><repeat for="hello there" type="text" valueName="w"><text>$w</text></repeat></p>`,
        );
        expect(drawn(bridge.flatDast())).toEqual([
            ["<text>hello", "<text>there"],
        ]);
    });

    it("draws a point list of the entry an index names, none past the list, rebuilt as it moves", async () => {
        const bridge = await load(`<mathInput name="n" prefill="2"/>
<graph><line name="l" through="(2,-3) (3,4)"/><list extend="$l.points[$n]"/></graph>`);
        let root = bridge.flatDast();
        // The line's two points are its own; the list's is a third.
        expect(byName(root, "point")).toHaveLength(1);
        const [n] = byName(root, "mathInput");
        bridge.dispatch({
            component: "mathInput",
            actionName: "updateValue",
            componentIdx: n.data.id,
            args: { text: "3" },
        });
        root = bridge.flatDast();
        expect(byName(root, "point")).toHaveLength(0);
    });
});

describe("summary statistics", () => {
    it("sends the statistics it shows, by name", async () => {
        const bridge = await load(
            `<summaryStatistics statisticsToDisplay="median mean count">2 4 9</summaryStatistics>`,
        );
        const [table] = byName(bridge.flatDast(), "summaryStatistics");
        const { summaryStatistics } = (table.data as any).props;
        // Its renderer draws them in the core's order, whatever order the
        // object holds them in.
        expect(summaryStatistics).toEqual({
            mean: "5",
            count: "3",
            median: "4",
        });
    });
});

describe("images and videos", () => {
    it("send their layout and their short description, a child (#4221)", async () => {
        const bridge = await load(
            `<image source="a.png" width="120"><shortDescription>A box</shortDescription></image>
<video youtube="abc"><shortDescription>A clip</shortDescription></video>`,
        );
        const root = bridge.flatDast();
        const [image] = byName(root, "image");
        const [video] = byName(root, "video");
        expect((image.data as any).props).toMatchObject({
            source: "a.png",
            shortDescription: "A box",
            width: { isAbsolute: true },
        });
        expect((video.data as any).props).toMatchObject({
            youtube: "abc",
            shortDescription: "A clip",
        });
    });
});

describe("a sort or shuffle of components (LISTS-2.5)", () => {
    it("draws its components in its order", async () => {
        const bridge = await load(`<graph name="g"><sort sortByProp="slope">
<line name="steep" through="(0,0) (1,3)"/><line name="flat" through="(0,0) (1,1)"/>
</sort></graph>`);
        const root = bridge.flatDast();
        const [g] = byName(root, "graph") as any[];
        // The lines in the order they are written, the steep one first.
        const [steep, flat] = byName(root, "line") as any[];
        const drawn = (g.children as any[])
            .filter((c) => typeof c !== "string")
            .map((c) => c.id);
        expect(drawn).toEqual([flat.data.id, steep.data.id]);
    });
});

describe("a sort of a list of components given by reference (LISTS-2.5)", () => {
    it("draws the list's items in its order", async () => {
        const bridge =
            await load(`<graph name="g"><list name="l"><line name="steep" through="(0,0) (1,3)"/><line name="flat" through="(0,0) (1,1)"/></list>
<sort sortByProp="slope">$l</sort></graph>`);
        const root = bridge.flatDast();
        const [g] = byName(root, "graph") as any[];
        const kids = (g.children as any[]).filter((c) => typeof c !== "string");
        // The list, then the sort's copies of its lines, the flat one first.
        const lines = byName(root, "line") as any[];
        expect(lines).toHaveLength(4);
        const sorted = kids.slice(-2).map((c) => c.id);
        const [, , copySteep, copyFlat] = lines;
        expect(sorted).toEqual([copyFlat.data.id, copySteep.data.id]);
    });
});

describe("content and display (sweep 6)", () => {
    it("takes a visibility report from any component and changes nothing", async () => {
        const bridge = await load(
            `<section name="s"><p name="p">Hi</p></section>`,
        );
        const root = bridge.flatDast();
        // A section is drawn as a division.
        for (const [tag, drawn] of [
            ["section", "division"],
            ["p", "p"],
        ]) {
            const [el] = byName(root, drawn);
            const { payload } = bridge.dispatch({
                component: tag,
                actionName: "recordVisibilityChange",
                componentIdx: el.data.id,
                args: { isVisible: true },
            });
            expect(payload).toEqual({});
        }
    });
});

// inputs viewer group
describe("a number line and a code editor", () => {
    it("shows a number line's points and intervals and carries out its actions", async () => {
        const bridge = await load(
            `<subsetOfRealsInput name="s" prefill="(0, 5)" xMin="-4" xMax="6"><label>Draw</label></subsetOfRealsInput>`,
        );
        const element = () =>
            byName(bridge.flatDast(), "subsetOfRealsInput")[0] as any;
        const act = (actionName: string, args: Record<string, unknown> = {}) =>
            bridge.dispatch({
                component: "subsetOfRealsInput",
                actionName,
                componentIdx: element().data.id,
                args,
            });
        const value = () =>
            bridge.table.core.expr_text(
                bridge.table.cell(
                    bridge.core.resolve_path("s"),
                    "subsetValue",
                )!,
            );
        expect(element().data.props).toMatchObject({
            label: "Draw",
            xMin: -4,
            xMax: 6,
            fixed: false,
            pointsDisplayed: [
                { value: 0, inSubset: false },
                { value: 5, inSubset: false },
            ],
            intervalsDisplayed: [
                { left: -Infinity, right: 0, inSubset: false },
                { left: 0, right: 5, inSubset: true },
                { left: 5, right: Infinity, inSubset: false },
            ],
            // The line as the core holds it, for `numberLineEdit`.
            line: {
                points: [
                    { value: 0, inSubset: false },
                    { value: 5, inSubset: false },
                ],
                intervals: [[0, 5]],
                additionalPoints: [],
                dx: 0.5,
                xMin: -4,
                xMax: 6,
            },
        });
        // A point inside the interval is an additional point, shown.
        act("addPoint", { value: 2.2 });
        expect(element().data.props.pointsDisplayed).toEqual([
            { value: 0, inSubset: false },
            { value: 2, inSubset: true },
            { value: 5, inSubset: false },
        ]);
        expect(element().data.props.line.additionalPoints).toEqual([2]);
        // Toggled out, it splits the interval.
        act("togglePoint", { pointInd: 1 });
        expect(value()).toBe("(0, 2) ∪ (2, 5)");
        expect(element().data.props.intervalsDisplayed).toEqual([
            { left: -Infinity, right: 0, inSubset: false },
            { left: 0, right: 2, inSubset: true },
            { left: 2, right: 5, inSubset: true },
            { left: 5, right: Infinity, inSubset: false },
        ]);
        act("togglePoint", { pointInd: 0 });
        act("movePoint", { pointInd: 2, value: 3.6 });
        act("toggleInterval", { intervalInd: 3 });
        expect(value()).toBe("[0, 2) ∪ (2, 3.5) ∪ (3.5, ∞)");
        // Taken in, the point joins the intervals and stays shown.
        act("togglePoint", { pointInd: 2 });
        expect(value()).toBe("[0, 2) ∪ (2, ∞)");
        expect(element().data.props.pointsDisplayed).toEqual([
            { value: 0, inSubset: true },
            { value: 2, inSubset: false },
            { value: 3.5, inSubset: true },
        ]);
        act("deletePoint", { pointInd: 1 });
        expect(value()).toBe("[0, ∞)");
        act("setToR");
        expect(value()).toBe("R");
        expect(element().data.props.intervalsDisplayed).toEqual([
            { left: -Infinity, right: Infinity, inSubset: true },
        ]);
        act("clear");
        expect(value()).toBe("∅");
        expect(element().data.props.pointsDisplayed).toEqual([]);
    });

    it("holds a code editor's edit until it is committed", async () => {
        const bridge = await load(
            `<codeEditor name="ce" prefill="&lt;p>a&lt;/p>" height="200" showResults/>`,
        );
        const element = () => byName(bridge.flatDast(), "codeEditor")[0] as any;
        const edit = (actionName: string, args: Record<string, unknown>) =>
            bridge.dispatch({
                component: "codeEditor",
                actionName,
                componentIdx: element().data.id,
                args,
            });
        expect(element().data.props).toMatchObject({
            immediateValue: "<p>a</p>",
            value: "<p>a</p>",
            width: "100%",
            height: "200px",
            readOnly: false,
            showResults: true,
            resultsLocation: "bottom",
        });
        edit("updateImmediateValue", { text: "<p>b</p>" });
        expect(element().data.props).toMatchObject({
            immediateValue: "<p>b</p>",
            value: "<p>a</p>",
        });
        edit("updateValue", {});
        expect(element().data.props).toMatchObject({
            immediateValue: "<p>b</p>",
            value: "<p>b</p>",
        });
    });
});
// parsons viewer group
describe("a Parsons problem", () => {
    it("sends its blocks and columns, and takes an arrangement", async () => {
        const bridge =
            await load(`<parsons name="pz" shuffle="false" horizontalAlign="center">
<block>a</block>
<anyOrder><block indent="1">b</block><block indent="1">c</block></anyOrder>
<block distractor>d</block>
</parsons>
<answer name="ans"><award><when>$pz.correct</when></award></answer>`);
        const root = bridge.flatDast();
        const [pz] = byName(root, "parsons") as any[];
        const blocks = byName(root, "block") as any[];
        expect(blocks).toHaveLength(4);
        expect(pz.data.props).toMatchObject({
            blocks: blocks.map((b) => b.data.id),
            initialOrder: [1, 2, 3, 4],
            allSolutionOrder: [],
            allSolutionIndents: [],
            indentationGraded: true,
            maxIndent: 2,
            layout: "vertical",
            horizontalAlign: "center",
            disabled: false,
        });
        expect(pz.children).toEqual([]);
        const arrange = (order: number[], indents: number[]) =>
            bridge.dispatch({
                component: "parsons",
                actionName: "updateArrangement",
                componentIdx: pz.data.id,
                args: { order, indents },
            });
        const props = () =>
            (bridge.flatDast().elements[pz.data.id] as any).data.props;
        const correct = () =>
            bridge.table.value(
                bridge.table.cell(bridge.core.resolve_path("pz"), "correct")!,
            );
        // An empty row is kept between blocks; an indent past `maxIndent`
        // is held to it.
        arrange([1, 0, 3, 2], [0, 0, 5, 1]);
        expect(props().allSolutionOrder).toEqual([1, 0, 3, 2]);
        expect(props().allSolutionIndents).toEqual([0, 0, 2, 1]);
        arrange([1, 3, 2], [0, 1, 1]);
        expect(props().allSolutionOrder).toEqual([1, 3, 2]);
        expect(props().allSolutionIndents).toEqual([0, 1, 1]);
        expect(correct()).toBe(1);
        // Rows and indents of different lengths change nothing.
        arrange([1], []);
        expect(props().allSolutionOrder).toEqual([1, 3, 2]);
        arrange([], []);
        expect(props().allSolutionOrder).toEqual([]);
    });
});
// graph-regions viewer group
describe("regions, a pegboard and a cobweb in a graph", () => {
    async function open(source: string) {
        const bridge = await load(source);
        const root = bridge.flatDast();
        const all = (name: string) => byName(root, name);
        const props = (name: string, i = 0) => (all(name)[i].data as any).props;
        const send = (
            component: string,
            actionName: string,
            args: object,
            i = 0,
        ) =>
            bridge.dispatch({
                component,
                actionName,
                componentIdx: all(component)[i].data.id,
                args,
            }).payload as Record<number, ElementUpdate>;
        const changed = (
            payload: Record<number, ElementUpdate>,
            name: string,
            i = 0,
        ) => payload[all(name)[i].data.id]?.changedState as Record<string, any>;
        return { root, all, props, send, changed };
    }

    it("draws a region as its outline, along one function and back along the other", async () => {
        const { root, all, props } = await open(`<graph>
<function name="f">x</function>
<function name="g">0</function>
<mathInput name="b" prefill="2"/>
<regionBetweenCurves boundaryValues="$b 0">$f $g</regionBetweenCurves>
<regionBetweenCurves boundaryValues="0 2" flipFunctions>$f $g</regionBetweenCurves>
<regionBetweenCurveXAxis function="$f" boundaryValues="1 3"/>
<regionBetweenCurveXAxis/>
</graph>
<p><regionBetweenCurves>$f $g</regionBetweenCurves></p>`);
        const outline = props("regionBetweenCurves").numericalOutline;
        // Forward along f from the lesser end, back along g, closed.
        expect(outline).toHaveLength(401);
        expect(outline[0]).toEqual([0, 0]);
        expect(outline[199]).toEqual([2, 2]);
        expect(outline[200]).toEqual([2, 0]);
        expect(outline[399]).toEqual([0, 0]);
        expect(outline[400]).toEqual([0, 0]);
        // Flipped: the functions of y.
        const flipped = props("regionBetweenCurves", 1).numericalOutline;
        expect(flipped[199]).toEqual([2, 2]);
        expect(flipped[200]).toEqual([0, 2]);
        // Down to the axis; nothing without a function.
        const axis = props("regionBetweenCurveXAxis").numericalOutline;
        expect(axis[0]).toEqual([1, 1]);
        expect(axis[199]).toEqual([3, 3]);
        expect(axis[200]).toEqual([3, 0]);
        // One without a function is an error box in its place (#5235):
        // with no function there is no region.
        expect(all("regionBetweenCurveXAxis")).toHaveLength(1);
        expect(
            root.elements.filter(
                (e: any) =>
                    e?.type === "error" &&
                    /<regionBetweenCurveXAxis> needs `function`/.test(
                        e.message,
                    ),
            ),
        ).toHaveLength(1);
        // Outside a graph it is drawn nowhere.
        expect(all("regionBetweenCurves")).toHaveLength(3);
        expect(props("regionBetweenCurves", 2)).toEqual({});
    });

    it("follows a region's interval and functions", async () => {
        const bridge = await load(`<graph>
<function name="f">x</function>
<function name="g">0</function>
<regionBetweenCurves boundaryValues="0 $n">$f $g</regionBetweenCurves>
</graph>
<numberInput name="n" value="2"/>`);
        const root = bridge.flatDast();
        const region = byName(root, "regionBetweenCurves")[0];
        const input = byName(root, "numberInput")[0];
        const { payload } = bridge.dispatch({
            component: "numberInput",
            actionName: "updateValue",
            componentIdx: input.data.id,
            args: { value: 4 },
        });
        const outline = (payload[region.data.id] as any).changedState
            .numericalOutline;
        expect(outline[199]).toEqual([4, 4]);
    });

    it("sends a pegboard's lattice", async () => {
        const { props } = await open(`<graph>
<pegboard dx="1" dy="2" xOffset="0.5"/>
</graph>`);
        expect(props("pegboard")).toMatchObject({
            dx: 1,
            dy: 2,
            xOffset: 0.5,
            yOffset: 0,
        });
    });

    it("draws a cobweb with its function's curve, and drags a vertex to where it belongs", async () => {
        const { props, send, changed } = await open(`<graph>
<function name="f">x/2</function>
<cobwebPolyline function="$f" initialPoint="(2,0)" numPoints="$n"/>
</graph>
<graph><cobwebPolyline function="$f" initialPoint="(2,0)" numPoints="2" draggable="false"/></graph>
<graph><cobwebPolyline function="$f" initialPoint="(2,0)" numPoints="2" verticesDraggable="false"/></graph>
<numberInput name="n" value="2"/>`);
        const cobweb = props("cobwebPolyline");
        expect(cobweb.numericalVertices).toEqual([
            [2, 0],
            [0, 0],
        ]);
        expect(cobweb.draggable).toBe(true);
        expect(cobweb.vertexLabels).toEqual(["(x_0,0)", "(x_{0}, x_{1})"]);
        expect(cobweb.numericalCurve).toHaveLength(200);
        expect(cobweb.numericalCurve[0]).toEqual([-10, -5]);
        // Dropped near where it belongs: attracted there.
        let payload = send("cobwebPolyline", "movePolyline", {
            pointCoords: { 1: [2.1, 1.2] },
        });
        expect(changed(payload, "cobwebPolyline").numericalVertices).toEqual([
            [2, 0],
            [2, 1],
        ]);
        // Far from it: where it was dropped.
        payload = send("cobwebPolyline", "movePolyline", {
            pointCoords: { 1: [4, 4] },
        });
        expect(changed(payload, "cobwebPolyline").numericalVertices).toEqual([
            [2, 0],
            [4, 4],
        ]);
        // One that may not be dragged stays.
        expect(props("cobwebPolyline", 1).draggable).toBe(false);
        payload = send(
            "cobwebPolyline",
            "movePolyline",
            { pointCoords: { 1: [2, 1] } },
            1,
        );
        expect(changed(payload, "cobwebPolyline", 1)).toBeUndefined();
        // Nor one whose vertices may not be, and it has no handle
        // (cobwebPolyline.drag, #5559).
        expect(props("cobwebPolyline", 2).draggable).toBe(false);
        payload = send(
            "cobwebPolyline",
            "movePolyline",
            { pointCoords: { 1: [2, 1] } },
            2,
        );
        expect(changed(payload, "cobwebPolyline", 2)).toBeUndefined();
    });

    it("drags a point attracted to a union of constraints, and one held in a region or a half-plane", async () => {
        const { props, send, changed, all } = await open(`<graph>
<line name="l">x=y</line>
<point xs="7 3">
  <attractToConstraint threshold="0.5">
    <constraintUnion>
      <constrainTo>$l</constrainTo>
      <constrainToGrid dx="2" dy="2"/>
    </constraintUnion>
  </attractToConstraint>
</point>
<function name="f">4</function>
<regionBetweenCurveXAxis name="r" function="$f" boundaryValues="1 3"/>
<point xs="2 9"><constrainTo>$r</constrainTo></point>
<regionHalfPlane name="h" boundaryValue="1"/>
<point xs="0 5"><constrainTo>$h</constrainTo></point>
</graph>`);
        const coords = (p: any) => [
            Number(p.x.math_object),
            Number(p.y.math_object),
        ];
        expect(coords(props("point"))).toEqual([7, 3]);
        // Near the grid point (0, -2): attracted to it.
        let payload = send("point", "move", { x: 0.2, y: -1.8 });
        expect(coords(changed(payload, "point"))).toEqual([0, -2]);
        // Far from every member: where it was dropped.
        payload = send("point", "move", { x: 5.1, y: 3.1 });
        expect(coords(changed(payload, "point"))).toEqual([5.1, 3.1]);
        // Held between the graph and the axis over the interval.
        expect(coords(props("point", 1))).toEqual([2, 4]);
        payload = send("point", "move", { x: 9, y: -3 }, 1);
        expect(coords(changed(payload, "point", 1))).toEqual([3, 0]);
        // Moved onto the half-plane's edge from outside; the half-plane
        // itself is drawn nowhere.
        expect(coords(props("point", 2))).toEqual([1, 5]);
        expect(all("regionHalfPlane")).toHaveLength(0);
    });
});
// values viewer group
describe("values, chemistry, markup and math operators", () => {
    /** What `root` shows under element `id`, compactly: an element as
     * `<name>` and what its props show, followed by its children, text
     * as written (blank text left out). */
    function shown(root: any, id = 0): unknown[] {
        const e = root.elements[id] as any;
        return (e.children ?? []).flatMap((c: any) => {
            if (typeof c === "string") return c.trim() ? [c.trim()] : [];
            const el = root.elements[c.id] as any;
            if (el.type !== "element") return [`[${el.type}] ${el.message}`];
            const p = el.data.props ?? {};
            const value = p.text ?? p.value ?? p.latex;
            const head = `<${el.name}>${
                typeof value === "string"
                    ? value
                    : value === undefined
                      ? ""
                      : JSON.stringify(value)
            }`;
            const kids = shown(root, c.id);
            return [kids.length ? [head, ...kids] : head];
        });
    }

    it("draws an orbital diagram input and carries out its actions", async () => {
        const bridge =
            await load(`<orbitalDiagramInput name="o" prefill="(u,d) (u)" prefillLabel="1s 2s"><label>Diagram</label></orbitalDiagramInput>
<orbitalDiagram name="od" extend="$o"/>`);
        const element = () =>
            byName(bridge.flatDast(), "orbitalDiagramInput")[0] as any;
        const props = () => element().data.props;
        // Its rows as drawn, the top one first.
        expect(props()).toMatchObject({
            label: "Diagram",
            rows: [
                { orbitalText: "2s", boxes: ["U"] },
                { orbitalText: "1s", boxes: ["U", "D"] },
            ],
            selectedRowIndex: 0,
            selectedBoxIndex: 0,
        });
        const act = (actionName: string, args: Record<string, unknown> = {}) =>
            bridge.dispatch({
                component: "orbitalDiagramInput",
                actionName,
                componentIdx: element().data.id,
                args,
            });
        act("selectRow", { index: 1 });
        act("selectBox", { index: 2 });
        act("addUpArrow");
        act("updateRowText", { newValue: "2p" });
        expect(props()).toMatchObject({
            rows: [
                { orbitalText: "2s", boxes: ["U"] },
                { orbitalText: "2p", boxes: ["U", "DU"] },
            ],
            selectedRowIndex: 1,
            selectedBoxIndex: 2,
        });
        act("selectRow", { index: 0 });
        act("addRow");
        act("addBox");
        act("removeArrow");
        expect(props().rows).toEqual([
            { orbitalText: "", boxes: [""] },
            { orbitalText: "2s", boxes: ["U"] },
            { orbitalText: "2p", boxes: ["U", "DU"] },
        ]);
        // The diagram it is, drawn read-only, the first row first.
        expect(
            (byName(bridge.flatDast(), "orbitalDiagram")[0] as any).data.props
                .value,
        ).toEqual([
            { orbitalText: "2p", boxes: ["U", "DU"] },
            { orbitalText: "2s", boxes: ["U"] },
            { orbitalText: "", boxes: [""] },
        ]);
    });

    it("draws an ODE system as display math; solvers, series and periodic sets draw nothing, their references do", async () => {
        const bridge =
            await load(`<odeSystem name="ode" variables="x y" initialConditions="1 2"><rightHandSide>y</rightHandSide><rightHandSide>-x</rightHandSide></odeSystem>
<p><solveEquations name="s" variables="y" minVar="-5" maxVar="5">y^3 = y</solveEquations>$s.solutions; $s.numSolutions</p>
<p><eigenDecomposition name="e"><matrix><row>2 0</row><row>0 3</row></matrix></eigenDecomposition>$e.eigenvalues; $e.eigenvectors</p>
<p><series name="sr">41 63 18</series>$sr.median</p>
<p><periodicSet name="ps" offsets="pi/4 3pi/4" period="pi"/>$ps</p>`);
        const root = bridge.flatDast();
        const [ode] = byName(root, "math") as any[];
        expect(ode.data.props.renderMode).toBe("align");
        expect(ode.data.props.latex).toMatch(
            /^\\frac\{dx\}\{dt\} &= +y\\notag\\\\\\frac\{dy\}\{dt\} &= +-x\\notag\\\\x\(0\) &= 1\\notag\\\\y\(0\) &= 2\\notag$/,
        );
        // Its right-hand sides are what it is made of, not drawn.
        expect(ode.children).toEqual([]);
        expect(shown(root).slice(1)).toEqual([
            ["<p>", "<math>-1, 0, 1", ";", "<number>3"],
            [
                "<p>",
                "<math>2, 3",
                ";",
                "<math>\\left( 1, 0 \\right), \\left( 0, 1 \\right)",
            ],
            ["<p>", "<number>41"],
            // As the current viewer, which has no renderer for it.
            "<p>",
        ]);
    });

    it("draws a chart of a type as its values; of none, nothing", async () => {
        const bridge =
            await load(`<chart type=" Bar " categories="A B C"><shortDescription>Counts</shortDescription>4 9 2</chart>
<chart>4 9</chart>`);
        const root = bridge.flatDast();
        expect(
            (byName(root, "chart") as any[]).map((c) => c.data.props),
        ).toEqual([
            // A chart sends its values for its PreFigure drawing (#2925),
            // and its decorative flag, as a graph does (#4220).
            {
                chartType: "bar",
                categories: ["A", "B", "C"],
                shortDescription: "Counts",
                decorative: false,
                values: [4, 9, 2],
                // The style it draws in, and its frame, as a graph's.
                selectedStyle: expect.objectContaining({
                    lineColor: expect.any(String),
                }),
                width: { size: 425, isAbsolute: true },
                aspectRatio: 1.5,
                showBorder: true,
                displayMode: "block",
                horizontalAlign: "center",
            },
        ]);
        // A chart of no type is an error box in its place (#5235): nothing
        // says how to draw its values.
        expect(
            root.elements.filter(
                (e: any) =>
                    e?.type === "error" &&
                    /<chart> needs `type`/.test(e.message),
            ),
        ).toHaveLength(1);
        expect(shown(root)[0]).toEqual([
            "<chart>",
            "<number>4",
            "<number>9",
            "<number>2",
        ]);
    });

    it("draws text markup, a given answer, placeholder text and DoenetML as the current viewer does", async () => {
        const bridge =
            await load(`<p>Old <delete>gone</delete> new <insert>added</insert>.</p>
<givenAnswer><p>3</p></givenAnswer>
<graph><shortDescription>a point</shortDescription><description><p>long</p></description><annotations><annotation ref="$P" text="a point"/></annotations><point name="P">(1,2)</point></graph>
<spreadsheet><cellBlock><row><cell>a</cell><cell>b</cell></row></cellBlock></spreadsheet>
<p><lorem generateWords="2"/></p>
<lorem generateParagraphs="1"/>
<p><displayDoenetML><math>x+1</math></displayDoenetML></p>`);
        const root = bridge.flatDast();
        const [p, answer, graph, sheet, words, paragraphs, source] = shown(
            root,
        ) as any[];
        expect(p).toEqual([
            "<p>",
            "Old",
            ["<delete>", "gone"],
            "new",
            ["<insert>", "added"],
            ".",
        ]);
        // Closed, it holds nothing yet: what it holds is sent once it is
        // opened, as a solution's is (#3307).
        expect(answer).toBe("<solution>");
        expect((byName(root, "solution")[0] as any).data.props).toMatchObject({
            sectionName: "Answer",
            open: false,
        });
        // Neither the description nor the annotations are drawn.
        expect(graph).toEqual(["<graph>", "<point>"]);
        // A spreadsheet is a grid of its cells' texts (ADR 0131), drawn
        // from its props, not its children.
        expect(sheet).toEqual("<spreadsheet>");
        expect(
            (byName(root, "spreadsheet")[0] as any).data.props.cells[0],
        ).toEqual(["a", "b", "", ""]);
        expect(words[1][0]).toBe("<lorem>");
        expect(words[1]).toHaveLength(3);
        expect(paragraphs[0]).toBe("<lorem>");
        expect(
            (byName(root, "lorem") as any[]).map((e) => e.data.props),
        ).toEqual([{ paragraphs: false }, { paragraphs: true }]);
        expect(source).toEqual(["<p>", "<text><math>x+1</math>"]);
    });

    it("draws chemistry as math and orbital diagrams, an atom's props as the current core's copies", async () => {
        const bridge = await load(`<atom name="o" atomicNumber="8"/>
<p><atom symbol="H"/>, <ion name="i" symbol="Na"/>, <ion symbol="O" charge="-2"/>, $i.name, $o.atomicMass</p>
<p><ionicCompound><ion symbol="Na"/><ion symbol="Cl"/></ionicCompound></p>
<p><electronConfiguration>1s^2 2s^2 2p^4</electronConfiguration> $o.electronConfiguration</p>
<p>$o.orbitalDiagram</p>
<orbitalDiagram labels="a">(ud, u d, uuu, x) u</orbitalDiagram>`);
        // An orbital diagram's rows hold their keys as the view's JSON
        // writes them, sorted; its renderer reads them by name.
        expect(shown(bridge.flatDast())).toEqual([
            "<math>\\text{O}",
            [
                "<p>",
                "<math>\\text{H}",
                ",",
                "<math>\\text{Na}^+",
                ",",
                "<math>\\text{O}^{2-}",
                ",",
                "<text>Sodium",
                ",",
                "<number>16",
            ],
            ["<p>", "<math>\\text{Na} \\text{Cl}"],
            [
                "<p>",
                "<math>1 s^{2} ~ 2 s^{2} ~ 2 p^{4}",
                "<math>1 s^{2} ~ 2 s^{2} ~ 2 p^{4}",
            ],
            [
                "<p>",
                '<orbitalDiagram>[{"boxes":["UD"],"orbitalText":"1s"},{"boxes":["UD"],"orbitalText":"2s"},{"boxes":["UD","U","U"],"orbitalText":"2p"}]',
            ],
            '<orbitalDiagram>[{"boxes":["UD","UD","",""],"orbitalText":"a"},{"boxes":["U"],"orbitalText":""}]',
        ]);
    });

    it("draws the math operators: a substitute over math or text, a set's list, two tests, a split", async () => {
        const bridge =
            await load(`<p><substitute match="x" replacement="y">x^2+x</substitute>; <substitute type="text" match="cat" replacement="dog">a cat</substitute></p>
<p><convertSetToList>{1,2,2,3}</convertSetToList></p>
<p><matchesPattern pattern="()^2">y^2</matchesPattern>, <hasSameFactoring>(x+1)(x+2) <math>(x+2)(x+1)</math></hasSameFactoring></p>
<p><split name="sp" splitBy="word">one two</split>; $sp[2]</p>`);
        expect(shown(bridge.flatDast())).toEqual([
            ["<p>", "<substitute>y^{2} + y", ";", "<text>a dog"],
            ["<p>", "<convertSetToList>1, 2, 3"],
            ["<p>", "<matchesPattern>true", ",", "<hasSameFactoring>true"],
            // The split is a span of its own (#4042).
            [
                "<p>",
                ["<span>", "<text>one", ",", "<text>two"],
                ";",
                "<text>two",
            ],
        ]);
    });
});

describe("refs and navigation (#2947)", () => {
    it("links each ref to the element the core resolved it to", async () => {
        const bridge =
            await load(`<repeatForSequence name="r" length="3" valueName="v">
<section name="sec"><title>Part $v</title><p>body</p></section>
<p><ref to="$sec"/></p></repeatForSequence>
<men name="e1">x</men>
<p><ref to="$r[2].sec"/> <ref to="$e1"/> <ref to="https://doenet.org">site</ref> <ref to="$nope">none</ref></p>`);
        const root = bridge.flatDast();
        const sections = byName(root, "division").map((e) => e.data.id);
        const refs = byName(root, "ref");
        const target = (i: number) => (refs[i].data as any).props.targetId;
        expect(sections).toHaveLength(3);
        expect(new Set(sections).size).toBe(3);
        // A ref in a repeat's iteration links to that iteration's section
        // (the core's `tests/ref_target.rs` checks it is the one whose
        // title it shows).
        expect([0, 1, 2].map(target)).toEqual(sections);
        // An indexed path names that iteration's section; a numbered
        // equation is linked to as itself.
        expect(target(3)).toBe(sections[1]);
        expect(target(4)).toBe(bridge.resolveName("e1"));
        // The worker's `resolvePath` with an origin resolves as the ref
        // does.
        [0, 1, 2].forEach((i) => {
            expect(bridge.resolveName("sec", refs[i].data.id)).toBe(
                sections[i],
            );
        });
        // An address links out; a name that names nothing links nowhere.
        expect((refs[5].data as any).props).toMatchObject({
            url: "https://doenet.org",
            targetId: null,
        });
        expect(target(6)).toBeNull();
    });
});

// The graph's controls (the panel that moves each object by its numbers)
// name their moves their own way; each is the same object's drag.
describe("the graph's controls", () => {
    async function open(source: string) {
        const bridge = await load(source);
        const root = bridge.flatDast();
        const c = (name: string) => bridge.core.resolve_path(name);
        const value = (name: string, prop: string) =>
            bridge.table.value(bridge.table.cell(c(name), prop)!);
        const vertices = (name: string) =>
            vertexCells(bridge.table, c(name)).map(([x, y]) => [
                bridge.table.value(x),
                bridge.table.value(y),
            ]);
        const send = (name: string, actionName: string, args: object) =>
            bridge.dispatch({
                component: "graph",
                actionName,
                componentIdx: bridge._idByComponent.get(c(name)),
                args,
            });
        void root;
        return { value, vertices, send };
    }
    const center = (vs: number[][]) => [
        vs.reduce((a, v) => a + v[0], 0) / vs.length,
        vs.reduce((a, v) => a + v[1], 0) / vs.length,
    ];

    it("moves a point, a segment's endpoint and a vector's head, tail or displacement", async () => {
        const { value, send } = await open(`<graph>
<point name="P">(0,0)</point>
<lineSegment name="s" endpoints="(0,0) (1,1)"/>
<vector name="v" tail="(1,1)" head="(2,2)"/>
</graph>`);
        send("P", "movePoint", { x: 1, y: 2, pointRole: "point" });
        expect([value("P", "x"), value("P", "y")]).toEqual([1, 2]);
        send("s", "moveLineSegmentSinglePoint", {
            x: 3,
            y: 4,
            pointRole: "endpoint2",
        });
        expect(["x1", "y1", "x2", "y2"].map((p) => value("s", p))).toEqual([
            0, 0, 3, 4,
        ]);
        send("v", "moveVectorSinglePoint", { x: 5, y: 5, pointRole: "head" });
        expect([value("v", "headX"), value("v", "headY")]).toEqual([5, 5]);
        send("v", "moveVectorSinglePoint", {
            x: 2,
            y: -1,
            pointRole: "displacement",
        });
        // The head where the tail plus the displacement is.
        expect(
            ["tailX", "tailY", "headX", "headY"].map((p) => value("v", p)),
        ).toEqual([1, 1, 3, 0]);
    });

    it("moves a polygon's center and sizes a rectangle and a regular polygon about theirs", async () => {
        const { vertices, send } = await open(`<graph>
<polygon name="g" vertices="(0,0) (2,0) (2,2)"/>
<rectangle name="r" vertices="(0,0) (4,2)"/>
<regularPolygon name="h" center="(0,0)" numSides="6" radius="1"/>
</graph>`);
        send("g", "movePolygonCenter", { center: [10, 10] });
        const [gx, gy] = center(vertices("g"));
        expect(gx).toBeCloseTo(10);
        expect(gy).toBeCloseTo(10);
        // The triangle keeps its shape.
        expect(vertices("g")[1][0] - vertices("g")[0][0]).toBeCloseTo(2);

        send("r", "changeWidth", { width: 6 });
        const xs = vertices("r").map((v) => v[0]);
        expect(Math.max(...xs) - Math.min(...xs)).toBeCloseTo(6);
        expect(center(vertices("r"))[0]).toBeCloseTo(2);

        send("h", "changeRadius", { radius: 3 });
        const [hx, hy] = center(vertices("h"));
        for (const [x, y] of vertices("h")) {
            expect(Math.hypot(x - hx, y - hy)).toBeCloseTo(3);
        }
    });

    // CORE-REQUESTS row 30: the graph controls' radius field.
    it("sizes a circle from its radius control, a negative radius 0, one not a number nothing", async () => {
        const { value, send } = await open(`<graph>
<circle name="c" center="(1,2)" radius="2"/>
</graph>
<p name="d">$c.diameter</p>`);
        send("c", "changeRadius", { radius: 3 });
        expect(value("c", "radius")).toBe(3);
        expect(value("c", "diameter")).toBe(6);
        expect([value("c", "cx"), value("c", "cy")]).toEqual([1, 2]);
        send("c", "changeRadius", { radius: NaN });
        expect(value("c", "radius")).toBe(3);
        send("c", "changeRadius", { radius: -1 });
        expect(value("c", "radius")).toBe(0);
    });

    // CORE-REQUESTS row 66: what a video's player reports is the video's.
    it("keeps what a video's player reports: its duration, time, state and the seconds watched", async () => {
        const { value, send } = await open(
            `<video name="v" youtube="tJ4ypc5L6uU"/>`,
        );
        send("v", "recordVideoReady", { duration: 100 });
        expect(value("v", "duration")).toBe(100);
        send("v", "recordVideoStarted", {
            beginTime: 0,
            duration: 100,
            rate: 1,
        });
        send("v", "recordVideoWatched", {
            beginTime: 0,
            endTime: 30,
            duration: 100,
            rates: [],
        });
        send("v", "setTime", { time: 30 });
        send("v", "recordVideoPaused", { endTime: 30, duration: 100 });
        expect(value("v", "time")).toBe(30);
        expect(value("v", "secondsWatched")).toBe(30);
        expect(value("v", "fractionWatched")).toBeCloseTo(0.3);
        send("v", "recordVideoSourceChanged", {});
        expect(value("v", "time")).toBe(0);
        expect(value("v", "secondsWatched")).toBeCloseTo(0);
    });
});
