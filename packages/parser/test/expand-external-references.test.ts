import { describe, expect, it } from "vitest";
import util from "util";
import { lezerToDast } from "../src/lezer-to-dast";
import {
    DastRoot,
    expandExternalReferences,
    expandExternalReferencesSync,
    extractDastErrors,
    filterPositionInfo,
    isDastElement,
    normalizeDocumentDast,
} from "../src";

const origLog = console.log;
console.log = (...args) => {
    origLog(...args.map((x) => util.inspect(x, false, 20, true)));
};

const DoenetMLs = {
    abcdef: `<p name="par">hi</p>`,
    ghijkl: `<p copy="doenet:abcdef" name="par2"> there</p>`,
    mnopqr: `<p copy="doenet:ghijkl" name="p1"><p copy="doenet:ghijkl" name="p2"> more</p> text</p>`,
    stuvwx: `<section name="s">$s.creditAchieved<number name="n"/><point name="P" y="$s.creditAchieved"/><math extend="$P[$n]" /></section>`,
    yzabcd: `<number name="which">2</number>`,
    efghij: `<number copy="doenet:yzabcd" />`,
    klmnop: `<math Name="m" simplify="full">x+x</math>`,
    qrstuv: `<math Copy="doenet:klmnop" />`,
};

/**
 * A mock function for retrieving DoenetML source from a URI,
 * using the URI `doenet:[code]`.
 */
function fetchExternalDoenetML(sourceUri: string) {
    return new Promise<string>((resolve, reject) => {
        setTimeout(() => {
            const match = sourceUri.match(/^doenet:(\w+)/);

            if (match) {
                const doenetML = DoenetMLs[match[1]];

                if (doenetML) {
                    return resolve(doenetML);
                }
            }
            reject(`DoenetML for "${sourceUri}" not found.`);
        });
    });
}

describe("Expand external references", async () => {
    it("makes a copyWithState of a URI as a copy, with a warning", async () => {
        const withState = await expandExternalReferences(
            lezerToDast(`<p copyWithState="doenet:abcdef" />`),
            fetchExternalDoenetML,
        );
        const copy = await expandExternalReferences(
            lezerToDast(`<p copy="doenet:abcdef" />`),
            fetchExternalDoenetML,
        );
        const warnings = extractDastErrors(withState);
        expect(warnings.length).toBe(1);
        expect(warnings[0]).toMatchObject({
            code: "doenet-w0185",
            error_type: "warning",
            args: { uri: "doenet:abcdef" },
        });
        expect(extractDastErrors(copy)).toEqual([]);
        // The warning is not among the element's children (they are its
        // content); apart from it, this is what `copy` makes.
        const paragraph = withState.children.find(isDastElement)!;
        expect(paragraph.children.some((c) => c.type === "error")).toBe(false);
        const withoutWarning = (dast: DastRoot) =>
            filterPositionInfo(dast).children.filter(
                (child: any) => child.type !== "error",
            );
        expect(withoutWarning(withState)).toEqual(withoutWarning(copy));
    });

    it("makes the same options for a copyWithState of a URI making a select from text as for a copy", async () => {
        // The fetched `<select>` makes its options from its text, so a warning
        // among its children would be content the sugar cannot read.
        const fetch = async (uri: string) =>
            uri === "doenet:sel"
                ? `<select>1 2 3</select>`
                : fetchExternalDoenetML(uri);
        const normalized = async (attr: string) =>
            filterPositionInfo(
                normalizeDocumentDast(
                    await expandExternalReferences(
                        lezerToDast(`<select ${attr}="doenet:sel" />`),
                        fetch,
                    ),
                ),
            );
        const withState = await normalized("copyWithState");
        const copy = await normalized("copy");
        const errors = extractDastErrors(withState);
        expect(errors.map((e) => e.code)).toEqual(["doenet-w0185"]);
        expect(extractDastErrors(copy)).toEqual([]);

        const select = (dast: DastRoot) =>
            (dast.children[0] as any).children.find(
                (c: any) => c.type === "element" && c.name === "select",
            );
        const options = (dast: DastRoot) =>
            select(dast).children.filter(
                (c: any) => c.type === "element" && c.name === "option",
            );
        expect(options(copy).length).toBe(3);
        expect(options(withState)).toEqual(options(copy));
        expect(select(withState)).toEqual(select(copy));
    });

    it("fetches an external reference written inside index brackets", async () => {
        // An element written between a reference's brackets is nobody's child,
        // so the scan for `doenet:` attributes walks past it unless it is told
        // to look in index values. Before that, this document simply never
        // fetched, and the index had nothing to resolve to.
        const dast = await expandExternalReferences(
            lezerToDast(
                `<numberList name="list">10 20 30</numberList><p>$list[<number copy="doenet:yzabcd" />]</p>`,
            ),
            fetchExternalDoenetML,
        );
        const paragraph = (dast.children[1] as any).children[0];
        const fetchedIndex = paragraph.path[0].index[0].value[0];
        expect(fetchedIndex.name).toBe("number");
        // The fetched document's content came with it.
        expect(fetchedIndex.children.length).toBeGreaterThan(0);
        expect(extractDastErrors(dast)).toEqual([]);
    });

    it("fetches recursively from content itself fetched into an index", async () => {
        const dast = await expandExternalReferences(
            lezerToDast(
                `<numberList name="list">10 20 30</numberList><p>$list[<number copy="doenet:efghij" />]</p>`,
            ),
            fetchExternalDoenetML,
        );
        // `efghij` copies `yzabcd`, so the second fetch has to happen from
        // inside an index too.
        expect(extractDastErrors(dast)).toEqual([]);
        const paragraph = (dast.children[1] as any).children[0];
        expect(
            paragraph.path[0].index[0].value[0].children.length,
        ).toBeGreaterThan(0);
    });

    it("load in external content via copy", async () => {
        const source = `<p copy="doenet:abcdef" />`;

        const dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(source),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;

        expect(dast.sources).eqls([
            `<p copy="doenet:abcdef" />`,
            `<p name="par">hi</p>`,
        ]);

        expect(dast.children.length).eq(1);
        const p = dast.children[0];

        expect(p).eqls({
            type: "element",
            name: "p",
            attributes: {
                "source-1:name": {
                    type: "attribute",
                    name: "source-1:name",
                    source_doc: 1,
                    children: [{ type: "text", value: "par", source_doc: 1 }],
                },
                "source:sequence": {
                    type: "attribute",
                    name: "source:sequence",
                    children: [
                        { type: "text", value: "0" },
                        { type: "text", value: "1" },
                    ],
                },
            },
            children: [{ type: "text", value: "hi", source_doc: 1 }],
        });
    });

    it("load in external content via extend", async () => {
        const source = `<p extend="doenet:abcdef" />`;

        const dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(source),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;

        expect(dast.sources).eqls([
            `<p extend="doenet:abcdef" />`,
            `<p name="par">hi</p>`,
        ]);

        expect(dast.children.length).eq(1);
        const p = dast.children[0];

        expect(p).eqls({
            type: "element",
            name: "p",
            attributes: {
                "source-1:name": {
                    type: "attribute",
                    name: "source-1:name",
                    source_doc: 1,
                    children: [{ type: "text", value: "par", source_doc: 1 }],
                },
                "source:sequence": {
                    type: "attribute",
                    name: "source:sequence",
                    children: [
                        { type: "text", value: "0" },
                        { type: "text", value: "1" },
                    ],
                },
            },
            children: [{ type: "text", value: "hi", source_doc: 1 }],
        });
    });

    it("load in external content via copy in another case: applied, with a warning, for now (NAMES-1.1)", async () => {
        const source = `<p cOpY="doenet:abcdef" />`;

        const dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(source),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;

        expect(dast.sources).eqls([
            `<p cOpY="doenet:abcdef" />`,
            `<p name="par">hi</p>`,
        ]);

        expect(dast.children.length).eq(2);
        expect(dast.children[1]).toMatchObject({
            type: "error",
            code: "doenet-w0197",
            error_type: "warning",
            args: { attribute: "cOpY", suggestion: "copy", componentType: "p" },
        });
        const p = dast.children[0];
        expect(p).eqls({
            type: "element",
            name: "p",
            attributes: {
                "source-1:name": {
                    type: "attribute",
                    name: "source-1:name",
                    source_doc: 1,
                    children: [{ type: "text", value: "par", source_doc: 1 }],
                },
                "source:sequence": {
                    type: "attribute",
                    name: "source:sequence",
                    children: [
                        { type: "text", value: "0" },
                        { type: "text", value: "1" },
                    ],
                },
            },
            children: [{ type: "text", value: "hi", source_doc: 1 }],
        });
    });

    it("load in external content recursively via copy", async () => {
        const source = `<p copy="doenet:ghijkl" name="p1" />`;

        const dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(source),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;

        expect(dast.sources).eqls([
            `<p copy="doenet:ghijkl" name="p1" />`,
            `<p copy="doenet:abcdef" name="par2"> there</p>`,
            `<p name="par">hi</p>`,
        ]);

        expect(dast.children.length).eq(1);
        const p = dast.children[0];
        expect(p).eqls({
            type: "element",
            name: "p",
            attributes: {
                "source-2:name": {
                    type: "attribute",
                    name: "source-2:name",
                    source_doc: 2,
                    children: [{ type: "text", value: "par", source_doc: 2 }],
                },
                "source-1:name": {
                    type: "attribute",
                    name: "source-1:name",
                    source_doc: 1,
                    children: [{ type: "text", value: "par2", source_doc: 1 }],
                },
                name: {
                    type: "attribute",
                    name: "name",
                    children: [{ type: "text", value: "p1" }],
                },
                "source:sequence": {
                    type: "attribute",
                    name: "source:sequence",
                    children: [
                        { type: "text", value: "0" },
                        { type: "text", value: "1" },
                        { type: "text", value: "2" },
                    ],
                },
            },
            children: [
                { type: "text", value: "hi", source_doc: 2 },
                { type: "text", value: " there", source_doc: 1 },
            ],
        });
    });

    it("load in external content recursively and in parallel", async () => {
        const source = `<p copy="doenet:mnopqr" name="p1"><p copy="doenet:abcdef">ok</p></p>`;

        const dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(source),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;

        expect(dast.sources).eqls([
            '<p copy="doenet:mnopqr" name="p1"><p copy="doenet:abcdef">ok</p></p>',
            '<p name="par">hi</p>',
            '<p copy="doenet:ghijkl" name="p1"><p copy="doenet:ghijkl" name="p2"> more</p> text</p>',
            '<p copy="doenet:abcdef" name="par2"> there</p>',
            '<p name="par">hi</p>',
            '<p copy="doenet:abcdef" name="par2"> there</p>',
            '<p name="par">hi</p>',
        ]);

        expect(dast.children.length).eq(1);
        const p = dast.children[0];
        expect(p).eqls({
            type: "element",
            name: "p",
            attributes: {
                name: {
                    type: "attribute",
                    name: "name",
                    children: [{ type: "text", value: "p1" }],
                },
                "source-2:name": {
                    type: "attribute",
                    name: "source-2:name",
                    source_doc: 2,
                    children: [{ type: "text", value: "p1", source_doc: 2 }],
                },
                "source-5:name": {
                    type: "attribute",
                    name: "source-5:name",
                    source_doc: 5,
                    children: [{ type: "text", value: "par2", source_doc: 5 }],
                },
                "source-6:name": {
                    type: "attribute",
                    name: "source-6:name",
                    source_doc: 6,
                    children: [{ type: "text", value: "par", source_doc: 6 }],
                },
                "source:sequence": {
                    type: "attribute",
                    name: "source:sequence",
                    children: [
                        { type: "text", value: "0" },
                        { type: "text", value: "2" },
                        { type: "text", value: "5" },
                        { type: "text", value: "6" },
                    ],
                },
            },
            children: [
                { type: "text", value: "hi", source_doc: 6 },
                { type: "text", value: " there", source_doc: 5 },
                {
                    type: "element",
                    name: "p",
                    attributes: {
                        name: {
                            type: "attribute",
                            name: "name",
                            source_doc: 2,
                            children: [
                                { type: "text", value: "p2", source_doc: 2 },
                            ],
                        },
                        "source-3:name": {
                            type: "attribute",
                            name: "source-3:name",
                            source_doc: 3,
                            children: [
                                { type: "text", value: "par2", source_doc: 3 },
                            ],
                        },
                        "source-4:name": {
                            type: "attribute",
                            name: "source-4:name",
                            source_doc: 4,
                            children: [
                                { type: "text", value: "par", source_doc: 4 },
                            ],
                        },
                        "source:sequence": {
                            type: "attribute",
                            name: "source:sequence",
                            children: [
                                { type: "text", value: "2" },
                                { type: "text", value: "3" },
                                { type: "text", value: "4" },
                            ],
                        },
                    },
                    children: [
                        { type: "text", value: "hi", source_doc: 4 },
                        { type: "text", value: " there", source_doc: 3 },
                        { type: "text", value: " more", source_doc: 2 },
                    ],
                    source_doc: 2,
                },
                { type: "text", value: " text", source_doc: 2 },
                {
                    type: "element",
                    name: "p",
                    attributes: {
                        "source-1:name": {
                            type: "attribute",
                            name: "source-1:name",
                            source_doc: 1,
                            children: [
                                { type: "text", value: "par", source_doc: 1 },
                            ],
                        },
                        "source:sequence": {
                            type: "attribute",
                            name: "source:sequence",
                            children: [
                                { type: "text", value: "0" },
                                { type: "text", value: "1" },
                            ],
                        },
                    },
                    children: [
                        { type: "text", value: "hi", source_doc: 1 },
                        { type: "text", value: "ok" },
                    ],
                },
            ],
        });
    });

    it("source doc is added to attributes and macro indices", async () => {
        const source = `<section copy="doenet:stuvwx" name="s2">$s2.creditAchieved</section>`;

        const dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(source),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;

        expect(dast.sources).eqls([
            `<section copy="doenet:stuvwx" name="s2">$s2.creditAchieved</section>`,
            `<section name="s">$s.creditAchieved<number name="n"/><point name="P" y="$s.creditAchieved"/><math extend="$P[$n]" /></section>`,
        ]);

        expect(dast.children.length).eq(1);
        const section = dast.children[0];

        const creditAchievedRef = {
            type: "macro",
            attributes: {},
            source_doc: 1,
            path: [
                {
                    type: "pathPart",
                    name: "s",
                    index: [],
                    source_doc: 1,
                },
                {
                    type: "pathPart",
                    name: "creditAchieved",
                    index: [],
                    source_doc: 1,
                },
            ],
        };

        const creditAchievedRef2 = {
            type: "macro",
            attributes: {},
            path: [
                {
                    type: "pathPart",
                    name: "s2",
                    index: [],
                },
                {
                    type: "pathPart",
                    name: "creditAchieved",
                    index: [],
                },
            ],
        };

        const PnRef = {
            type: "macro",
            attributes: {},
            source_doc: 1,
            path: [
                {
                    type: "pathPart",
                    name: "P",
                    source_doc: 1,
                    index: [
                        {
                            type: "index",
                            source_doc: 1,
                            value: [
                                {
                                    type: "macro",
                                    attributes: {},
                                    source_doc: 1,
                                    path: [
                                        {
                                            type: "pathPart",
                                            name: "n",
                                            source_doc: 1,
                                            index: [],
                                        },
                                    ],
                                },
                            ],
                        },
                    ],
                },
            ],
        };

        expect(section).eqls({
            type: "element",
            name: "section",
            attributes: {
                name: {
                    type: "attribute",
                    name: "name",
                    children: [{ type: "text", value: "s2" }],
                },
                "source-1:name": {
                    type: "attribute",
                    name: "source-1:name",
                    source_doc: 1,
                    children: [{ type: "text", value: "s", source_doc: 1 }],
                },
                "source:sequence": {
                    type: "attribute",
                    name: "source:sequence",
                    children: [
                        { type: "text", value: "0" },
                        { type: "text", value: "1" },
                    ],
                },
            },
            children: [
                creditAchievedRef,
                {
                    type: "element",
                    name: "number",
                    attributes: {
                        name: {
                            type: "attribute",
                            name: "name",
                            source_doc: 1,
                            children: [
                                { type: "text", value: "n", source_doc: 1 },
                            ],
                        },
                    },
                    children: [],
                    source_doc: 1,
                },
                {
                    type: "element",
                    name: "point",
                    attributes: {
                        name: {
                            type: "attribute",
                            name: "name",
                            source_doc: 1,
                            children: [
                                { type: "text", value: "P", source_doc: 1 },
                            ],
                        },
                        y: {
                            type: "attribute",
                            name: "y",
                            source_doc: 1,
                            children: [creditAchievedRef],
                        },
                    },
                    children: [],
                    source_doc: 1,
                },
                {
                    type: "element",
                    name: "math",
                    attributes: {
                        extend: {
                            type: "attribute",
                            name: "extend",
                            source_doc: 1,
                            children: [PnRef],
                        },
                    },
                    children: [],
                    source_doc: 1,
                },
                creditAchievedRef2,
            ],
        });
    });

    it("attempt to load non-existing external content", async () => {
        const source = `<p copy="doenet:bad" />`;
        let dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(source),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;

        expect(extractDastErrors(dast)).toMatchObject([
            {
                message: 'Unable to retrieve DoenetML from copy="doenet:bad"',
                type: "error",
            },
        ]);

        expect(dast.children.length).eq(1);
        const p = dast.children[0];
        if (!isDastElement(p)) {
            throw Error("Something went wrong");
        }

        expect(p.children.length).eq(1);
        expect(p.children[0]).toMatchObject({
            message: 'Unable to retrieve DoenetML from copy="doenet:bad"',
            type: "error",
        });
    });

    it("attempt to copy external content that does not match type", async () => {
        const source = `<text copy="doenet:abcdef" />`;
        const dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(source),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;

        expect(extractDastErrors(dast)).toMatchObject([
            {
                message:
                    'Invalid DoenetML retrieved from copy="doenet:abcdef": it did not match the component type "text"',
                type: "error",
            },
        ]);

        expect(dast.children.length).eq(1);
        const p = dast.children[0];
        if (!isDastElement(p)) {
            throw Error("Something went wrong");
        }

        expect(p.children.length).eq(1);
        expect(p.children[0]).toMatchObject({
            message:
                'Invalid DoenetML retrieved from copy="doenet:abcdef": it did not match the component type "text"',
            type: "error",
        });
    });

    it("matches the attributes of external content exactly, giving one in another case its spelling first (NAMES-1.1)", async () => {
        // The external `Name` is the external document's `name`, and the
        // written `Simplify` takes precedence over the external `simplify`,
        // each with `doenet-w0197`, as normalization would give them.
        const dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(`<math copy="doenet:klmnop" Simplify="none" />`),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;
        const math = dast.children.find(isDastElement)!;
        expect(Object.keys(math.attributes).sort()).eqls([
            "simplify",
            "source-1:name",
            "source:sequence",
        ]);
        expect(math.attributes.simplify.children).eqls([
            { type: "text", value: "none" },
        ]);
        const warnings = extractDastErrors(dast);
        expect(
            warnings.map((w) => [
                w.code,
                w.args?.attribute,
                w.args?.suggestion,
            ]),
        ).toEqual(
            expect.arrayContaining([
                ["doenet-w0197", "Simplify", "simplify"],
                ["doenet-w0197", "Name", "name"],
            ]),
        );
        expect(warnings).toHaveLength(2);

        // and normalization warns of neither again
        const normalized = normalizeDocumentDast(dast);
        expect(
            extractDastErrors(normalized).filter(
                (w) => w.code === "doenet-w0197",
            ),
        ).toHaveLength(2);
    });

    it("follows an external reference in another case inside fetched content", async () => {
        const dast = filterPositionInfo(
            await expandExternalReferences(
                lezerToDast(`<math copy="doenet:qrstuv" />`),
                fetchExternalDoenetML,
            ),
        ) as DastRoot;
        const math = dast.children.find(isDastElement)!;
        expect(math.children).eqls([
            { type: "text", value: "x+x", source_doc: 2 },
        ]);
        expect(
            extractDastErrors(dast).map((w) => [w.code, w.args?.attribute]),
        ).toEqual(
            expect.arrayContaining([
                ["doenet-w0197", "Copy"],
                ["doenet-w0197", "Name"],
            ]),
        );
    });
});

describe("Expand external references synchronously", () => {
    /** Every source by its URI, as a caller that fetched them gives them. */
    const sources = Object.fromEntries(
        Object.entries(DoenetMLs).map(([code, doenetML]) => [
            `doenet:${code}`,
            doenetML,
        ]),
    );

    it("expands as the async expansion does, nested references included", async () => {
        for (const source of [
            `<p copy="doenet:mnopqr" />`,
            `<section copy="doenet:stuvwx" />`,
            `<math Copy="doenet:klmnop" />`,
            `<p copyWithState="doenet:abcdef" />`,
        ]) {
            const expected = await expandExternalReferences(
                lezerToDast(source),
                fetchExternalDoenetML,
            );
            const { dast, missing } = expandExternalReferencesSync(
                lezerToDast(source),
                sources,
            );
            expect(missing).toEqual([]);
            expect(dast).toEqual(expected);
        }
    });

    it("lists what it was not given, with where it is written, and leaves it", () => {
        const source = `<p copy="doenet:ghijkl" /><p copy="doenet:nowhere" /><p copy="doenet:nowhere" />`;
        const { dast, missing } = expandExternalReferencesSync(
            lezerToDast(source),
            { "doenet:ghijkl": DoenetMLs.ghijkl },
        );
        // A reference the given source makes is needed too.
        expect(missing.map((m) => m.uri)).toEqual([
            "doenet:nowhere",
            "doenet:abcdef",
        ]);
        expect(missing[0].position?.start.offset).toBe(
            source.lastIndexOf("doenet:nowhere") - 'copy="'.length,
        );
        const unexpanded = dast.children.filter(
            (n) => isDastElement(n) && n.attributes.copy !== undefined,
        );
        expect(unexpanded).toHaveLength(3);
    });
});
