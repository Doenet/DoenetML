import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { updateMathInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * An input written as a tag is an input, shown where it is written (REF-1a).
 * Written as a child of a tag that doesn't show its children (a list
 * operator, a value or an operator, a graphical object, a row of a
 * `<matrix>`, …), alone or as the one component of a wrapper there (COLL-3),
 * it is an error at load, `doenet-e0100`, at the input, and nothing else is
 * reported. A tag that shows its children, and a `<setup>`, may hold one.
 * (The collections, `<list>`, `<sort>`, `<shuffle>`, are in
 * `listTypeDiagnostics.test.ts` and `sortShuffleOneType.test.ts`.)
 */
describe("inputs written where they are not shown @group4", async () => {
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        async function component(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)];
        }
        async function textOf(name: string) {
            return (await component(name)).stateValues.text;
        }
        async function typeOf(name: string) {
            return (await component(name)).componentType;
        }
        const diagnostics = getDiagnosticsByType(core);
        return { textOf, typeOf, diagnostics };
    }

    function message(input: string, tag: string) {
        const why = ["label", "title", "shortDescription"].includes(tag)
            ? "names something in a few words, so an input in it has no meaning"
            : tag === "choice"
              ? "is clicked as a whole, so it can't hold an input"
              : "doesn't show its children";
        return `This \`<${input}>\` is an input, which is shown where it is written, but the \`<${tag}>\` it is written in ${why}. Write the \`<${input}>\` outside the \`<${tag}>\` with a name, such as \`<${input} name="x"/>\`, and put \`$x\`, its value, in the \`<${tag}>\`.`;
    }

    /** Each tag of `cases`, holding `<input prefill="7"/>` (or written whole). */
    async function expectErrors(
        cases: {
            tag: string;
            input?: string;
            doenetML?: string;
            /** written as a block, not in a `<p>` */
            block?: boolean;
        }[],
    ) {
        const doenetML = cases
            .map(({ tag, input = "mathInput", doenetML, block }, i) => {
                const written =
                    doenetML ?? `<${tag} name="t${i}"><${input}/></${tag}>`;
                return block ? written : `<p name="p${i}">${written}</p>`;
            })
            .join("\n");
        const { textOf, diagnostics } = await load(doenetML);
        expect(diagnostics.errors.map(({ code }) => code)).eqls(
            Array(cases.length).fill("doenet-e0100"),
        );
        expect(diagnostics.errors.map(({ message }) => message)).eqls(
            cases.map(({ tag, input = "mathInput" }) => message(input, tag)),
        );
        // at the input
        diagnostics.errors.forEach(({ position }, i) => {
            expect(position?.start.line).eq(i + 1);
        });
        expect(diagnostics.warnings).eqls([]);
        expect(diagnostics.infos).eqls([]);
        return { textOf };
    }

    it("an input written in a list operator is an error", async () => {
        const { textOf } = await expectErrors([
            {
                tag: "sortIndices",
                doenetML: `<sortIndices><mathInput prefill="7"/> 3 1</sortIndices>`,
            },
            { tag: "tally", doenetML: `<tally><mathInput/> 3</tally>` },
            { tag: "argMin", doenetML: `<argMin><mathInput/> 3 1</argMin>` },
            { tag: "argMax", doenetML: `<argMax><mathInput/> 3 1</argMax>` },
            {
                tag: "indexOf",
                doenetML: `<indexOf target="3"><mathInput/> 3 1</indexOf>`,
            },
            {
                tag: "searchSorted",
                doenetML: `<searchSorted target="3"><mathInput/> 3 5</searchSorted>`,
            },
            {
                tag: "binCounts",
                doenetML: `<binCounts bins="0 5 10"><mathInput/> 3 6</binCounts>`,
            },
            { tag: "collect", doenetML: `<collect><mathInput/></collect>` },
        ]);
        // the operator is the error
        expect(await textOf("p0")).eq("");
        expect(await textOf("p1")).eq("");
    });

    it("an input written in a row or column of a matrix is an error", async () => {
        await expectErrors([
            {
                tag: "row",
                doenetML: `<matrix><row><mathInput/> 2</row><row>3 4</row></matrix>`,
            },
            {
                tag: "column",
                doenetML: `<matrix><column><mathInput/> 2</column><column>3 4</column></matrix>`,
            },
            // a row a repeat makes is a row of the matrix
            {
                tag: "row",
                doenetML: `<matrix><repeat for="1" valueName="v"><row><mathInput/> $v</row></repeat></matrix>`,
            },
        ]);
        // a `<row>` of a `<tabular>` shows its cells
        const { diagnostics } = await load(
            `<tabular><row><cell><mathInput/></cell></row></tabular>`,
        );
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("an input written in a value, an operator or a graphical object is an error", async () => {
        await expectErrors([
            { tag: "math" },
            { tag: "text", input: "textInput" },
            { tag: "boolean", input: "booleanInput" },
            { tag: "number", input: "slider" },
            { tag: "sum" },
            { tag: "when" },
            { tag: "function" },
            { tag: "point" },
            // inside another such tag: the error is the one holding it
            {
                tag: "math",
                doenetML: `<math>1 + <math><mathInput/></math></math>`,
            },
            {
                tag: "math",
                doenetML: `<tally><math><mathInput/></math> 3</tally>`,
            },
            {
                tag: "point",
                doenetML: `<graph><point><mathInput/></point></graph>`,
            },
            {
                tag: "award",
                doenetML: `<answer><mathInput name="mi"/><award><mathInput/></award></answer>`,
            },
        ]);
    });

    it("an input written in a label, title, short description or choice is an error", async () => {
        await expectErrors([
            { tag: "label", doenetML: `<label><mathInput/></label>` },
            {
                tag: "label",
                doenetML: `<textInput><label>Name <mathInput/></label></textInput>`,
            },
            // through a wrapper of one (COLL-3)
            {
                tag: "label",
                doenetML: `<label><group><mathInput/></group></label>`,
            },
            {
                tag: "title",
                block: true,
                doenetML: `<section><title>Part <mathInput/></title></section>`,
            },
            {
                tag: "shortDescription",
                block: true,
                doenetML: `<graph><shortDescription><mathInput/></shortDescription></graph>`,
            },
            {
                tag: "choice",
                doenetML: `<choiceInput><choice><mathInput/></choice><choice>b</choice></choiceInput>`,
            },
        ]);
        // an input's own label is no error
        const { diagnostics } = await load(
            `<p><mathInput><label>x</label></mathInput></p>`,
        );
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("an input as the one component of a wrapper there is the same error", async () => {
        const { textOf } = await expectErrors([
            {
                tag: "tally",
                doenetML: `<tally><group><mathInput/></group></tally>`,
            },
            {
                tag: "math",
                doenetML: `<math><select><option><mathInput/></option></select></math>`,
            },
            {
                tag: "text",
                input: "textInput",
                doenetML: `<text><conditionalContent><case condition="true"><textInput/></case></conditionalContent></text>`,
            },
            {
                tag: "sum",
                doenetML: `<sum><repeat for="1 2" valueName="v"><mathInput/></repeat></sum>`,
            },
        ]);
        expect(await textOf("p1")).eq("＿");
    });

    it("an input in a tag that shows its children, or in a setup, is no error", async () => {
        const { textOf, diagnostics } = await load(`
    <setup><mathInput name="m" prefill="7"/></setup>
    <p name="p1">$m</p>
    <p name="p2"><mathInput prefill="2"/></p>
    <div><mathInput/></div>
    <section><mathInput/></section>
    <ol><li><mathInput/></li></ol>
    <p><span><mathInput/></span> <em><mathInput/></em> <m><mathInput/></m></p>
    <p name="p3"><group><mathInput prefill="3"/></group></p>
    <p name="p4"><repeat for="1 2" valueName="v"><mathInput prefill="4"/></repeat></p>
    <p><select><option><mathInput/></option></select></p>
    <p><module><mathInput/></module></p>
    <answer><mathInput name="a"/><award><when>$a = x</when></award></answer>
    <graph><shortDescription>a graph</shortDescription><description><mathInput/></description></graph>
    <figure><caption>Enter <mathInput/></caption><p>a</p></figure>
    <graph><mathInput/><point>(1,2)</point></graph>
    <tabular><row><cell><mathInput/></cell></row></tabular>
    <feedback condition="true"><mathInput/></feedback>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
        expect(await textOf("p1")).eq("7");
        expect(await textOf("p2")).eq("2");
        expect(await textOf("p3")).eq("3");
        expect(await textOf("p4")).eq("4, 4");
    });

    it("an input in a setup is no error: \$mi is its value, and extends show it, tied together", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<setup><mathInput name="mi" prefill="1"/></setup>
    <p name="p1"><mathInput name="e1" extend="$mi"/></p>
    <p name="p2"><mathInput name="e2" extend="$mi"/></p>
    <p name="p3">$mi</p>`,
        });
        const diagnostics = getDiagnosticsByType(core);
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
        async function values() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const of = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)];
            return {
                e1: (await of("e1")).stateValues.value.tree,
                e2: (await of("e2")).stateValues.value.tree,
                e1Type: (await of("e1")).componentType,
                p3: (await of("p3")).stateValues.text,
            };
        }
        expect(await values()).eqls({
            e1: 1,
            e2: 1,
            e1Type: "mathInput",
            p3: "1",
        });
        await updateMathInputValue({
            latex: "5",
            componentIdx: await resolvePathToNodeIdx("e1"),
            core,
        });
        expect(await values()).eqls({
            e1: 5,
            e2: 5,
            e1Type: "mathInput",
            p3: "5",
        });
        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("e2"),
            core,
        });
        expect(await values()).eqls({
            e1: "x",
            e2: "x",
            e1Type: "mathInput",
            p3: "x",
        });
    });

    it("a wrapper of several components there is content, and its input no error", async () => {
        const { diagnostics } = await load(
            `<p><tally><group><mathInput/> <math>4</math></group> <math>3</math></tally></p>`,
        );
        expect(diagnostics.errors).eqls([]);
    });

    it("a setup holding a tag that doesn't show its children still errs there", async () => {
        const { textOf, diagnostics } = await load(`
    <setup><math name="m"><mathInput/></math></setup>
    <p name="p">$m</p>
    `);
        expect(diagnostics.errors.map(({ message }) => message)).eqls([
            message("mathInput", "math"),
        ]);
        expect(await textOf("p")).eq("＿");
    });

    it("a reference to, or a repeat over, a tag made an error this way runs", async () => {
        const { textOf, diagnostics } = await load(`
    <tally name="t1"><mathInput/> 3</tally>
    <sortIndices name="t2"><mathInput/> 3 1</sortIndices>
    <indexOf name="t3" target="3"><mathInput/> 3 1</indexOf>
    <list name="l"><math><mathInput/></math> 3</list>
    <matrix name="M"><row><mathInput/> 2</row><row>3 4</row></matrix>
    <p name="p1"><repeat for="$t1" valueName="v"><math>$v</math></repeat></p>
    <p name="p2"><repeat for="$t3" valueName="v"><math>$v</math></repeat></p>
    <p name="p3"><repeat for="$l" valueName="v"><math>$v</math></repeat></p>
    <p name="p4"><list>$t1 4</list></p>
    <p name="p5"><list>$t2 <text>a</text></list></p>
    <p name="p6"><math>$M + 1</math></p>
    `);
        expect(diagnostics.errors.map(({ code }) => code)).eqls(
            Array(5).fill("doenet-e0100"),
        );
        expect(diagnostics.warnings).eqls([]);
        expect(await textOf("p1")).eq("＿");
        expect(await textOf("p2")).eq("＿");
        expect(await textOf("p3")).eq("＿");
        expect(await textOf("p4")).eq("＿, 4");
        expect(await textOf("p5")).eq("＿, a");
        expect(await textOf("p6")).eq("＿ + 1");
    });
});
