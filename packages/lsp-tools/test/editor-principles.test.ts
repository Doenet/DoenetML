/**
 * The examples of the EDITOR principles (`docs/principles/editor.md`), one
 * test each, run through the language server's tools as the editor runs them:
 * an `AutoCompleter` with the Rust name resolver wired in.
 *
 * EDITOR's principles are about what the editor offers and shows, which the
 * principle cases (under the principles in `docs/principles/*.md`, run on the
 * cores) can't check, so
 * its examples are tested here. Where today's editor differs from the
 * principle, the test still asserts the principle and is marked `it.fails`,
 * with the issue that tracks the gap in its name.
 *
 * In a source, `‸` marks the cursor, as in the doc's examples.
 */
import { describe, expect, it } from "vitest";
import { AutoCompleter, RustResolverAdapter } from "../src";
import type { ResolverCore } from "../src";
import { computeContextHelp } from "../src/context-help/computeContextHelp";
import { doenetSchema } from "@doenet/static-assets/schema";
import { principle } from "./principle";

// --------------- WASM bootstrap (skips if unavailable) ---------------

let PublicDoenetMLCore: any;
let wasmAvailable = false;

try {
    const mod = await import("@doenet/doenetml-worker-rust");
    const fs = await import("node:fs");
    const path = await import("node:path");
    const wasmPath = path.resolve(
        import.meta.dirname,
        "../../doenetml-worker-rust/dist/lib_doenetml_worker_bg.wasm",
    );
    mod.initSync({ module: fs.readFileSync(wasmPath) });
    PublicDoenetMLCore = mod.PublicDoenetMLCore;
    wasmAvailable = true;
} catch (e) {
    console.warn(
        "Skipping the EDITOR principle tests — could not load WASM:",
        (e as Error).message,
    );
}

const takesIndexSet = new Set(
    doenetSchema.elements
        .filter((el: any) => el.takesIndex)
        .map((el: any) => el.name as string),
);

function wrapWasmCore(wasm: any): ResolverCore {
    return {
        setSource: async ({ source, dast }) => wasm.set_source(dast, source),
        setFlags: async ({ flags }) => wasm.set_flags(JSON.stringify(flags)),
        returnDast: async () => wasm.return_dast(),
        returnNormalizedDastRoot: async () =>
            wasm.return_normalized_dast_root(),
        resolvePath: async ({ path, origin, skipParentSearch }) =>
            wasm.resolve_path(path, origin, skipParentSearch),
    };
}

/** The source without its cursor mark, and the cursor's offset (the end if
 *  there is no mark). */
function withCursor(marked: string) {
    const offset = marked.indexOf("‸");
    return offset === -1
        ? { source: marked, offset: marked.length }
        : { source: marked.replace("‸", ""), offset };
}

async function buildCompleter(source: string) {
    // The completer and the adapter share one `DoenetSourceObject`, as the
    // language server wires them (`packages/lsp/src/features/validate.ts`).
    const completer = new AutoCompleter(source);
    const adapter = new RustResolverAdapter(completer.sourceObj, {
        core: wrapWasmCore(PublicDoenetMLCore.new()),
        takesIndexComponentTypes: takesIndexSet,
    });
    await adapter.init();
    completer.setRustResolverAdapter(adapter);
    return { completer, adapter };
}

/** The names autocomplete offers at the cursor. */
async function offered(marked: string) {
    const { source, offset } = withCursor(marked);
    const { completer } = await buildCompleter(source);
    return (await completer.getCompletionItems(offset)).map((i) => i.label);
}

/** The help shown at the cursor. */
async function helpAt(marked: string) {
    const { source, offset } = withCursor(marked);
    const { completer } = await buildCompleter(source);
    return computeContextHelp(completer, offset);
}

const twoResponses = `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi=1 and $ti="x"</when></award></answer>`;
const oneResponse = `<answer name="a"><mathInput name="mi"/><award><when>$mi=1</when></award></answer>`;
const declaringModule = `<setup><module name="m"><moduleAttributes><point name="center">(0,0)</point></moduleAttributes></module></setup>`;

(wasmAvailable ? describe : describe.skip)("EDITOR principles", () => {
    describe("EDITOR-2.1: autocomplete offers what the DoenetML accepts there", () => {
        it(
            "offers a point's properties after `$P.`",
            { tags: principle("EDITOR-2.1") },
            async () => {
                const labels = await offered(`<point name="P"/><p>$P.‸</p>`);
                expect(labels).toEqual(
                    expect.arrayContaining(["x", "y", "coords"]),
                );
            },
        );

        it(
            "offers a repeat's valueName and indexName inside it",
            { tags: principle("EDITOR-2.1") },
            async () => {
                const labels = await offered(
                    `<repeat for="1 2" valueName="v" indexName="i"><p>$‸</p></repeat>`,
                );
                expect(labels).toEqual(expect.arrayContaining(["v", "i"]));
            },
        );

        it(
            "offers a module's declared attributes on its copy, spelled as declared",
            { tags: principle("EDITOR-2.1") },
            async () => {
                const labels = await offered(
                    `<setup><module name="m"><moduleAttributes><point name="Center">(0,0)</point></moduleAttributes></module></setup><module copy="$m" ‸/>`,
                );
                expect(labels).toContain("Center");
                expect(labels).not.toContain("center");
            },
        );

        it(
            "offers a name every option of a select declares, and not one only some declare",
            { tags: principle("EDITOR-2.1", "CHOICES-1.5") },
            async () => {
                expect(
                    await offered(
                        `<select name="s"><option><math name="m">1</math></option><option><math name="m">2</math></option></select><p>$s.‸</p>`,
                    ),
                ).toContain("m");
                expect(
                    await offered(
                        `<select name="s"><option><math name="m">1</math></option><option><text name="t">2</text></option></select><p>$s.‸</p>`,
                    ),
                ).not.toContain("m");
            },
        );

        it(
            "offers a list's own properties after `$l.`, not its items' (`text`)",
            { tags: principle("EDITOR-2.1", "LISTS-2.3") },
            async () => {
                const labels = await offered(
                    `<list name="l">x y</list><p>$l.‸</p>`,
                );
                expect(labels).toContain("numItems");
                expect(labels).not.toContain("text");
            },
        );

        it(
            "offers a <list>'s properties after a deprecated typed list tag, read as a <list>",
            { tags: principle("EDITOR-2.1", "LISTS-1.8") },
            async () => {
                const labels = await offered(
                    `<mathList name="l">x y</mathList><p>$l.‸</p>`,
                );
                expect(labels).toContain("numItems");
                expect(labels).not.toContain("numComponents");
                expect(labels).not.toContain("text");
            },
        );

        it(
            "offers the singular `submittedResponse` of an answer with one response",
            { tags: principle("EDITOR-2.1", "ANSWERS-1.2") },
            async () => {
                expect(await offered(`${oneResponse}<p>$a.sub‸</p>`)).toContain(
                    "submittedResponse",
                );
            },
        );

        it.fails(
            "doesn't offer the singular `submittedResponse` of an answer with several responses (#2839)",
            { tags: principle("EDITOR-2.1", "ANSWERS-1.2") },
            async () => {
                const labels = await offered(`${twoResponses}<p>$a.sub‸</p>`);
                expect(labels).toContain("submittedResponses");
                expect(labels).not.toContain("submittedResponse");
            },
        );

        it.fails(
            "offers an answer's response fields after `$a.submittedResponses.` (#2839)",
            { tags: principle("EDITOR-2.1", "ANSWERS-1.2") },
            async () => {
                expect(
                    await offered(
                        `${twoResponses}<p>$a.submittedResponses.‸</p>`,
                    ),
                ).toEqual(expect.arrayContaining(["mi", "ti"]));
            },
        );

        it.fails(
            "offers an item's properties after `$l[1].` (#3239)",
            { tags: principle("EDITOR-2.1", "LISTS-2.3") },
            async () => {
                expect(
                    await offered(
                        `<list name="l" type="point">(1,2) (3,4)</list><p>$l[1].‸</p>`,
                    ),
                ).toEqual(expect.arrayContaining(["x", "y"]));
            },
        );

        it.fails(
            "offers a name written inside a list after `$l.` (#3239)",
            { tags: principle("EDITOR-2.1", "LISTS-2.3") },
            async () => {
                expect(
                    await offered(
                        `<list name="l"><point name="P">(1,2)</point><point>(3,4)</point></list><p>$l.‸</p>`,
                    ),
                ).toContain("P");
            },
        );
    });

    describe("EDITOR-2.2: the editor reads the core's resolution", () => {
        it(
            "accepts a module copy's declared attribute, as the core does, and flags one it doesn't declare",
            { tags: principle("EDITOR-2.2") },
            async () => {
                const { completer } = await buildCompleter(
                    `${declaringModule}<module copy="$m" center="(-5,0)"/>`,
                );
                expect(await completer.getSchemaViolations()).toEqual([]);
                const { completer: other } = await buildCompleter(
                    `${declaringModule}<module copy="$m" radius="3"/>`,
                );
                expect(
                    (await other.getSchemaViolations()).map((d) => [
                        d.severity,
                        d.message,
                    ]),
                ).toEqual([
                    [
                        2,
                        "Element `<module>` doesn't have an attribute called `radius`.",
                    ],
                ]);
            },
        );

        it.fails(
            "help gives the type the core works out at load: a choice input of maths has math values (#2838)",
            { tags: principle("EDITOR-2.2", "TYPES-2.1") },
            async () => {
                const help = await helpAt(
                    `<choiceInput name="c"><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput><p>$c.‸selectedValue</p>`,
                );
                expect(help).toMatchObject({
                    kind: "property",
                    propertyName: "selectedValue",
                    type: "math",
                });
            },
        );
    });

    describe("EDITOR-2.3: help covers everything autocomplete offers, at every depth", () => {
        it(
            "on a property: its tag, type and description",
            { tags: principle("EDITOR-2.3") },
            async () => {
                expect(
                    await helpAt(`<point name="P"/><p>$P.‸x</p>`),
                ).toMatchObject({
                    kind: "property",
                    elementName: "point",
                    propertyName: "x",
                    type: "math",
                    line: 1,
                });
            },
        );

        it(
            "on a named descendant: the component it reaches and its line",
            { tags: principle("EDITOR-2.3") },
            async () => {
                expect(
                    await helpAt(
                        `<p name="p1"><math name="inner">x</math></p>\n<p>$p1.‸inner</p>`,
                    ),
                ).toMatchObject({
                    kind: "refName",
                    targetElementName: "math",
                    line: 1,
                });
            },
        );

        it(
            "on a repeat's valueName: the repeat that declares it",
            { tags: principle("EDITOR-2.3") },
            async () => {
                expect(
                    await helpAt(
                        `<repeat for="1 2" valueName="v"><p>$‸v</p></repeat>`,
                    ),
                ).toMatchObject({
                    kind: "refName",
                    derivedFrom: {
                        role: "valueName",
                        ownerElementName: "repeat",
                    },
                });
            },
        );

        it(
            "on a name that reaches nothing: the reason, not found",
            { tags: principle("EDITOR-2.3") },
            async () => {
                expect(await helpAt(`<point name="P"/><p>$‸Q</p>`)).toEqual({
                    kind: "unresolvedRef",
                    displayPath: "Q",
                    reason: "notFound",
                });
            },
        );

        it(
            "on a module copy's declared attribute: its type and default",
            { tags: principle("EDITOR-2.3") },
            async () => {
                const help = await helpAt(
                    `${declaringModule}<module copy="$m" cen‸ter="(1,1)"/>`,
                );
                expect(help).toMatchObject({
                    kind: "attribute",
                    attributeName: "center",
                    defaultValue: "(0,0)",
                });
                expect((help as any).description).toContain("<point>");
            },
        );

        it.fails(
            "on a response field, three parts deep: the input it comes from, not 'not supported' (#2840)",
            { tags: principle("EDITOR-2.3", "ANSWERS-1.2") },
            async () => {
                const help = await helpAt(
                    `${twoResponses}<p>$a.submittedResponses.m‸i</p>`,
                );
                expect(help.kind).not.toBe("unsupportedRefChain");
                expect(help.kind).not.toBe("none");
                expect(JSON.stringify(help)).toContain("mathInput");
            },
        );

        it.fails(
            "on the one response of an answer: its type (#2839)",
            { tags: principle("EDITOR-2.3", "ANSWERS-1.2") },
            async () => {
                expect(
                    await helpAt(`${oneResponse}<p>$a.‸submittedResponse</p>`),
                ).toMatchObject({
                    kind: "property",
                    propertyName: "submittedResponse",
                    type: "math",
                });
            },
        );

        it.fails(
            "on a list: names its item type (#2840)",
            { tags: principle("EDITOR-2.3", "LISTS-1.8") },
            async () => {
                const help = await helpAt(
                    `<list name="l" type="point">(1,2) (3,4)</list><p>$‸l</p>`,
                );
                expect(help.kind).toBe("refName");
                expect(JSON.stringify(help)).toMatch(/point/);
                expect(JSON.stringify(help)).not.toMatch(
                    /"targetElementName":"list"}$/,
                );
            },
        );
    });

    describe("EDITOR-2.4: help on something with members lists them", () => {
        it.fails(
            "`.submittedResponses` lists the answer's fields (#2839)",
            { tags: principle("EDITOR-2.4", "ANSWERS-1.2") },
            async () => {
                const help = JSON.stringify(
                    await helpAt(
                        `${twoResponses}<p>$a.‸submittedResponses</p>`,
                    ),
                );
                expect(help).toContain('"mi"');
                expect(help).toContain('"ti"');
            },
        );

        it.fails(
            "the tag of a module copy lists its declared attributes with their defaults (#2840)",
            { tags: principle("EDITOR-2.4") },
            async () => {
                const help = JSON.stringify(
                    await helpAt(`${declaringModule}<mod‸ule copy="$m"/>`),
                );
                expect(help).toContain('"center"');
                expect(help).toContain("(0,0)");
            },
        );

        it.fails(
            "a repeat's tag lists its valueName and indexName (#2840)",
            { tags: principle("EDITOR-2.4") },
            async () => {
                const help = JSON.stringify(
                    await helpAt(
                        `<re‸peat for="1 2" valueName="myValue" indexName="myIndex"><p/></repeat>`,
                    ),
                );
                expect(help).toContain("myValue");
                expect(help).toContain("myIndex");
            },
        );
    });

    describe("EDITOR-2.5: editor text uses the author-facing words", () => {
        it.fails(
            "help on a `<repeat>` doesn't call its content a template (#2588)",
            { tags: principle("EDITOR-2.5") },
            async () => {
                const help = await helpAt(
                    `<re‸peat for="1 2" valueName="v"><p>$v</p></repeat>`,
                );
                expect(help.kind).toBe("element");
                expect((help as any).summary).not.toMatch(
                    /template|composite|replacement|state variable/i,
                );
            },
        );
    });

    describe("EDITOR-2.6: the editor follows the text, not the viewer's last update", () => {
        const copyWithDeclared = `<setup><module name="m"><moduleAttributes><number name="a">1</number></moduleAttributes></module></setup><module copy="$m" a="2"/>`;

        function flagsA(diags: { message: string }[]) {
            return diags.filter((d) =>
                /doesn't have an attribute called `a`/.test(d.message),
            );
        }

        it(
            "after an edit, before the resolver answers again, a declared module attribute isn't flagged",
            { tags: principle("EDITOR-2.6") },
            async () => {
                const { completer } = await buildCompleter(copyWithDeclared);
                completer.setSource(`<p>x</p>${copyWithDeclared}`);
                expect(flagsA(await completer.getSchemaViolations())).toEqual(
                    [],
                );
            },
        );

        it.fails(
            "before the resolver first answers, a declared module attribute isn't flagged (#2786)",
            { tags: principle("EDITOR-2.6") },
            async () => {
                // The declaration is in the same text: the editor needs no
                // run to know it, and never falls back to the generic
                // `<module>` attributes for this copy.
                const completer = new AutoCompleter(copyWithDeclared);
                expect(flagsA(await completer.getSchemaViolations())).toEqual(
                    [],
                );
            },
        );

        it(
            "an unfinished tag doesn't take over autocomplete and help for the rest",
            { tags: principle("EDITOR-2.6") },
            async () => {
                expect(
                    await offered(`<point name="P"/><p\n<p>$P.‸</p>`),
                ).toEqual(expect.arrayContaining(["x", "y"]));
                expect(
                    await helpAt(`<point name="P"/><p\n<p>$P.‸x</p>`),
                ).toMatchObject({ kind: "property", propertyName: "x" });
            },
        );

        it.fails(
            "an unfinished tag doesn't make diagnostics for the rest of the document (#2842)",
            { tags: principle("EDITOR-2.6") },
            async () => {
                const { completer } = await buildCompleter(
                    `<point name="P"/>\n<p>$P.x</p>`,
                );
                // The author types `<p` at the end of the first line.
                completer.setSource(`<point name="P"/><p\n<p>$P.x</p>`);
                const elsewhere = (
                    await completer.getSchemaViolations()
                ).filter((d) => d.range.start.line > 0);
                expect(elsewhere).toEqual([]);
            },
        );
    });
});
