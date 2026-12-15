import { describe, expect, it } from "vitest";
import util from "util";
import { doenetSchema } from "@doenet/static-assets/schema";
import { extractDastErrors } from "@doenet/parser";

import { AutoCompleter } from "../src";

/**
 * Aggregate parser-layer error messages plus LSP schema-violation
 * messages — what the LSP server actually surfaces to the editor.  Used
 * by the unquoted-attribute-value tests since the unified diagnostic
 * lives on the parser side (#1197) while the rest of the schema checks
 * fire here.  Severity isn't compared (parser errors are LSP `Error`,
 * schema violations are mostly `Warning`); the messages alone are
 * enough to pin the contract.
 */
async function getAllDiagnosticMessages(ac: AutoCompleter): Promise<string[]> {
    const parserErrors = extractDastErrors(ac.sourceObj.dast).map(
        (e) => e.message,
    );
    const schemaWarnings = (await ac.getSchemaViolations()).map(
        (d) => d.message,
    );
    return [...parserErrors, ...schemaWarnings];
}

const origLog = console.log;
console.log = (...args) => {
    origLog(...args.map((x) => util.inspect(x, false, 10, true)));
};

const schema = {
    elements: [
        {
            name: "a",
            children: ["b", "c", "d"],
            attributes: [
                { name: "x" },
                { name: "y" },
                { name: "xyx", values: ["a", "B"] },
                {
                    name: "aligns",
                    values: ["top", "middle", "bottom"],
                    isList: true,
                },
            ],
            top: true,
            acceptsStringChildren: false,
        },
        {
            name: "b",
            children: ["www"],
            attributes: [
                { name: "foo", values: ["true", "false"] },
                {
                    name: "mode",
                    values: ["none", "full", "true", "false"],
                    autocompleteValues: [
                        { value: "none", description: "None." },
                        { value: "full", description: "Full." },
                    ],
                },
                {
                    name: "modeOneSided",
                    values: ["none", "full", "true"],
                    autocompleteValues: [
                        { value: "none", description: "None." },
                        { value: "full", description: "Full." },
                    ],
                },
            ],
            top: true,
            acceptsStringChildren: false,
        },
        {
            name: "c",
            children: [],
            attributes: [],
            top: false,
            acceptsStringChildren: true,
        },
    ],
};

describe("AutoCompleter", () => {
    it("Can detect schema violations for elements", async () => {
        let source: string;
        let autoCompleter: AutoCompleter;

        source = `<a>
            <b  foo="true">
            </b>
            <c>hi</c>
        </a>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toHaveLength(0);

        source = `<c></c>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations())
            .toMatchInlineSnapshot(`
          [
            {
              "code": "doenet-w0113",
              "data": {
                "args": {
                  "tag": "c",
                },
              },
              "message": "Element \`<c>\` is not allowed at the root of the document.",
              "range": {
                "end": {
                  "character": 7,
                  "line": 0,
                },
                "start": {
                  "character": 0,
                  "line": 0,
                },
              },
              "severity": 2,
            },
          ]
        `);

        source = `<c>xxx</c>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations())
            .toMatchInlineSnapshot(`
          [
            {
              "code": "doenet-w0113",
              "data": {
                "args": {
                  "tag": "c",
                },
              },
              "message": "Element \`<c>\` is not allowed at the root of the document.",
              "range": {
                "end": {
                  "character": 3,
                  "line": 0,
                },
                "start": {
                  "character": 0,
                  "line": 0,
                },
              },
              "severity": 2,
            },
          ]
        `);

        source = `<b><c></c></b>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations())
            .toMatchInlineSnapshot(`
          [
            {
              "code": "doenet-w0114",
              "data": {
                "args": {
                  "parent": "b",
                  "tag": "c",
                },
              },
              "message": "Element \`<c>\` is not allowed inside of \`<b>\`.",
              "range": {
                "end": {
                  "character": 10,
                  "line": 0,
                },
                "start": {
                  "character": 3,
                  "line": 0,
                },
              },
              "severity": 2,
            },
          ]
        `);
    });

    it("Can detect schema violations for elements not in the schema", async () => {
        let source: string;
        let autoCompleter: AutoCompleter;

        source = `<e>xxx</e>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations())
            .toMatchInlineSnapshot(`
          [
            {
              "code": "doenet-w0112",
              "data": {
                "args": {
                  "hasSuggestion": "false",
                  "suggestion": "",
                  "tag": "e",
                },
              },
              "message": "Element \`<e>\` is not a recognized Doenet element.",
              "range": {
                "end": {
                  "character": 3,
                  "line": 0,
                },
                "start": {
                  "character": 0,
                  "line": 0,
                },
              },
              "severity": 2,
            },
          ]
        `);
    });

    it("Reports a tag in another case as no element, suggesting the right spelling", async () => {
        // Tag names are matched exactly (NAMES-1.1), as the core matches
        // them (`<A>` is `doenet-e0002` there, suggesting `<a>`). So each tag
        // below is no element, and its attributes and children are not
        // checked against the element it differs from only in case.
        const messagesOf = async (source: string) =>
            (
                await new AutoCompleter(
                    source,
                    schema.elements,
                ).getSchemaViolations()
            ).map((d) => [d.code, d.message]);

        expect(
            await messagesOf(`<A>
            <B  foo="true">
            </B>
            <C>hi</C>
        </A>`),
        ).toEqual([
            [
                "doenet-w0112",
                "Element `<A>` is not a recognized Doenet element. Did you mean `<a>`?",
            ],
            [
                "doenet-w0112",
                "Element `<B>` is not a recognized Doenet element. Did you mean `<b>`?",
            ],
            [
                "doenet-w0112",
                "Element `<C>` is not a recognized Doenet element. Did you mean `<c>`?",
            ],
        ]);

        // No "not allowed at the root" for `<C>`, and no check of `<c>`
        // inside `<B>`: neither is the element it would be in its own case.
        expect(await messagesOf(`<C></C>`)).toEqual([
            [
                "doenet-w0112",
                "Element `<C>` is not a recognized Doenet element. Did you mean `<c>`?",
            ],
        ]);
        expect(await messagesOf(`<B><c></c></B>`)).toEqual([
            [
                "doenet-w0112",
                "Element `<B>` is not a recognized Doenet element. Did you mean `<b>`?",
            ],
        ]);

        const [diagnostic] = await new AutoCompleter(
            `<C></C>`,
            schema.elements,
        ).getSchemaViolations();
        expect(diagnostic.data).toEqual({
            args: { tag: "C", suggestion: "c", hasSuggestion: "true" },
        });
    });

    it("Suggests no spelling when a tag matches several in another case", async () => {
        const ac = new AutoCompleter(`<ab />`, [
            { ...schema.elements[0], name: "aB" },
            { ...schema.elements[0], name: "Ab" },
        ]);
        expect((await ac.getSchemaViolations()).map((d) => d.message)).toEqual([
            "Element `<ab>` is not a recognized Doenet element.",
        ]);
    });

    it("Applies an attribute in another case, for now, with the parser's warning", async () => {
        // Attribute names are matched exactly, but for one release one
        // written in another case is still applied, under the element's
        // spelling, with `doenet-w0197` (`dast-normalize/attribute-name-case.ts`
        // in the parser, which the LSP's unnormalized DAST has not run). So
        // the LSP reports that warning, not an unknown attribute, and checks
        // the value under the element's spelling.
        const violations = async (source: string) =>
            new AutoCompleter(source, schema.elements).getSchemaViolations();

        const [caseWarning, ...rest] = await violations(`<a X="1" />`);
        expect(rest).toEqual([]);
        expect(caseWarning).toMatchObject({
            code: "doenet-w0197",
            message:
                "Attribute names are case-sensitive: write `x`, not `X`, on a `<a>`. It is applied for now, but will be an error in a later release.",
            data: {
                args: { attribute: "X", suggestion: "x", componentType: "a" },
            },
            severity: 2,
            range: {
                start: { line: 0, character: 3 },
                end: { line: 0, character: 8 },
            },
        });

        // Checked under the element's spelling: an allowed value passes, and
        // one that isn't is reported with the attribute as the element
        // spells it.
        expect((await violations(`<a XYX="B" />`)).map((d) => d.code)).toEqual([
            "doenet-w0197",
        ]);
        expect(
            (await violations(`<a XYX="c" />`)).map((d) => [d.code, d.message]),
        ).toEqual([
            ["doenet-w0197", expect.stringContaining("write `xyx`, not `XYX`")],
            [
                "doenet-w0116",
                'Attribute `xyx` of element `<a>` must be one of: "a", "B"',
            ],
        ]);

        // Left as written, an unknown attribute, when the element's own
        // spelling is written too, as the parser leaves it.
        expect(
            (await violations(`<a x="1" X="2" />`)).map((d) => [
                d.code,
                d.message,
            ]),
        ).toEqual([
            [
                "doenet-w0115",
                "Element `<a>` doesn't have an attribute called `X`.",
            ],
        ]);

        // An attribute exact as written is no matter of case.
        expect(await violations(`<a x="1" />`)).toEqual([]);
    });

    it("Can detect schema violations for attributes", async () => {
        let source: string;
        let autoCompleter: AutoCompleter;

        source = `<a>
            <b  food="true">
            </b>
            <c>hi</c>
        </a>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations())
            .toMatchInlineSnapshot(`
          [
            {
              "code": "doenet-w0115",
              "data": {
                "args": {
                  "attribute": "food",
                  "tag": "b",
                },
              },
              "message": "Element \`<b>\` doesn't have an attribute called \`food\`.",
              "range": {
                "end": {
                  "character": 27,
                  "line": 1,
                },
                "start": {
                  "character": 16,
                  "line": 1,
                },
              },
              "severity": 2,
            },
          ]
        `);

        source = `<a foo="true">
            <b >
            </b>
            <c>hi</c>
        </a>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations())
            .toMatchInlineSnapshot(`
          [
            {
              "code": "doenet-w0115",
              "data": {
                "args": {
                  "attribute": "foo",
                  "tag": "a",
                },
              },
              "message": "Element \`<a>\` doesn't have an attribute called \`foo\`.",
              "range": {
                "end": {
                  "character": 13,
                  "line": 0,
                },
                "start": {
                  "character": 3,
                  "line": 0,
                },
              },
              "severity": 2,
            },
          ]
        `);
    });

    it("Can detect schema violations for attribute values", async () => {
        let source: string;
        let autoCompleter: AutoCompleter;

        // No error for correct values
        source = `<a>
            <b  foo="true">
            </b>
            <c>hi</c>
        </a>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        // No error if an explicit list of attribute values is NOT values is given
        source = `<a x="77">
            <b>
            </b>
            <c>hi</c>
        </a>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        // No error if a function or macro is used in the attribute value
        source = `<a><b  foo="true $x that"></b></a>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        source = `<a><b  foo="true $$f(1) that"></b></a>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        // Error if an explicit list is given and the attribute value is plain text and not on the list
        source = `<a>
            <b  foo="tru">
            </b>
            <c>hi</c>
        </a>`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations())
            .toMatchInlineSnapshot(`
          [
            {
              "code": "doenet-w0116",
              "data": {
                "args": {
                  "allowed": {
                    "list": [
                      ""true"",
                      ""false"",
                    ],
                    "type": "unit",
                  },
                  "attribute": "foo",
                  "isList": false,
                  "tag": "b",
                },
              },
              "message": "Attribute \`foo\` of element \`<b>\` must be one of: "true", "false"",
              "range": {
                "end": {
                  "character": 25,
                  "line": 1,
                },
                "start": {
                  "character": 20,
                  "line": 1,
                },
              },
              "severity": 2,
            },
          ]
        `);
    });

    it(
        "Can detect schema violations for attribute values while ignoring case " +
            "but still suggests the correct case if a value is wrong",
        async () => {
            let source: string;
            let autoCompleter: AutoCompleter;

            // No error for correct values
            source = `<a>
            <b  foo="True">
            </b>
            <c>hi</c>
        </a>`;
            autoCompleter = new AutoCompleter(source, schema.elements);
            expect(
                await autoCompleter.getSchemaViolations(),
            ).toMatchInlineSnapshot("[]");

            // Error if an explicit list is given and the attribute value is plain text and not on the list
            source = `<a xyx="z" />`;
            autoCompleter = new AutoCompleter(source, schema.elements);
            expect(await autoCompleter.getSchemaViolations())
                .toMatchInlineSnapshot(`
          [
            {
              "code": "doenet-w0116",
              "data": {
                "args": {
                  "allowed": {
                    "list": [
                      ""a"",
                      ""B"",
                    ],
                    "type": "unit",
                  },
                  "attribute": "xyx",
                  "isList": false,
                  "tag": "a",
                },
              },
              "message": "Attribute \`xyx\` of element \`<a>\` must be one of: "a", "B"",
              "range": {
                "end": {
                  "character": 10,
                  "line": 0,
                },
                "start": {
                  "character": 7,
                  "line": 0,
                },
              },
              "severity": 2,
            },
          ]
        `);
        },
    );

    it("validates each item of a list-valued enumerated attribute", async () => {
        let source: string;
        let autoCompleter: AutoCompleter;

        // A multi-item list whose items are all allowed produces no warning.
        source = `<a aligns="top middle bottom" />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        // Separated by commas, as any list can be (Doenet/DoenetML#2492).
        source = `<a aligns="top, middle, bottom" />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        // A single allowed item is fine too.
        source = `<a aligns="middle" />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        // An invalid item is flagged with the per-item wording, even when
        // other items in the list are valid.
        source = `<a aligns="top sideways" />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        const violations = await autoCompleter.getSchemaViolations();
        expect(violations).toHaveLength(1);
        expect(violations[0].message).toBe(
            'Attribute `aligns` of element `<a>` must be a list whose items are each one of: "top", "middle", "bottom"',
        );
    });

    it("substitutes `true` in for the value of an attribute that is not specified", async () => {
        let source: string;
        let autoCompleter: AutoCompleter;

        // No error for correct values
        source = `<b  foo />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        source = `<b mode />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        source = `<b mode="true" />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        source = `<b mode="false" />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        source = `<b modeOneSided />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        source = `<b modeOneSided="true" />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations()).toMatchInlineSnapshot(
            "[]",
        );

        source = `<b modeOneSided="false" />`;
        autoCompleter = new AutoCompleter(source, schema.elements);
        expect(await autoCompleter.getSchemaViolations())
            .toMatchInlineSnapshot(`
          [
            {
              "code": "doenet-w0116",
              "data": {
                "args": {
                  "allowed": {
                    "list": [
                      ""none"",
                      ""full"",
                      ""true"",
                    ],
                    "type": "unit",
                  },
                  "attribute": "modeOneSided",
                  "isList": false,
                  "tag": "b",
                },
              },
              "message": "Attribute \`modeOneSided\` of element \`<b>\` must be one of: "none", "full", "true"",
              "range": {
                "end": {
                  "character": 23,
                  "line": 0,
                },
                "start": {
                  "character": 16,
                  "line": 0,
                },
              },
              "severity": 2,
            },
          ]
        `);
    });

    it("allows styleDefinition and feedbackDefinition at the root with Doenet schema", async () => {
        const source = `<styleDefinition /><feedbackDefinition />`;
        const autoCompleter = new AutoCompleter(source, doenetSchema.elements);

        const diagnostics = await autoCompleter.getSchemaViolations();
        expect(diagnostics).toMatchInlineSnapshot("[]");
    });

    it("reports a value naming a tag in another case as the core's w0197, and names a type as the core reads it (#2731 item 24)", async () => {
        const violations = async (source: string) =>
            (
                await new AutoCompleter(
                    source,
                    doenetSchema.elements,
                ).getSchemaViolations()
            ).map((d) => [d.code, d.message]);
        const caseWarning = (
            attribute: string,
            value: string,
            suggestion: string,
            tag: string,
        ) => [
            "doenet-w0197",
            `Names are case-sensitive: write \`${attribute}="${suggestion}"\`, not \`${attribute}="${value}"\`, on a \`<${tag}>\`. It is applied for now, but will be an error in a later release.`,
        ];
        // as the core's `correctValueNameCase`, for any attribute naming a
        // tag (`valueNamesComponentType`)
        expect(await violations(`<list type="Math">1 2</list>`)).toEqual([
            caseWarning("type", "Math", "math", "list"),
        ]);
        expect(
            await violations(
                `<point name="P"/><collect componentType="Point" from="$P"/>`,
            ),
        ).toEqual([caseWarning("componentType", "Point", "point", "collect")]);
        // a content tag in another case: the warning, then the error for
        // the tag it is read as
        const p = await violations(`<list type="P"><p/></list>`);
        expect(p.map(([code]) => code)).toEqual([
            "doenet-w0197",
            "doenet-e0099",
        ]);
        expect(p[1][1]).toContain('`type="p"` names no type of list');
        // the type as the core names it, entities decoded
        const [[code, message]] = await violations(
            `<list type="&amp;">1</list>`,
        );
        expect(code).toEqual("doenet-e0099");
        expect(message).toContain('`type="&"` names no type of list');
    });

    it("reports a `<list>` type naming no type of list as the core's error, not a warning", async () => {
        const violations = async (source: string) =>
            (
                await new AutoCompleter(
                    source,
                    doenetSchema.elements,
                ).getSchemaViolations()
            ).map((d) => [d.code, d.severity, d.message, d.range]);
        const allowed = '"math", "number", "text", "boolean", "content"';
        // as the core's `doenet-e0099`, at the attribute, with its args
        expect(await violations(`<list type="banana">1 2</list>`)).toEqual([
            [
                "doenet-e0099",
                1,
                `\`type="banana"\` names no type of list: a \`<list>\`'s \`type\` is one of ${allowed}, or the tag of an object, such as \`point\` or \`atom\`. It is ignored, and the list's type is decided from what it holds.`,
                {
                    start: { line: 0, character: 6 },
                    end: { line: 0, character: 19 },
                },
            ],
        ]);
        const [diagnostic] = await new AutoCompleter(
            `<list type="banana">1 2</list>`,
            doenetSchema.elements,
        ).getSchemaViolations();
        expect(diagnostic.data).toEqual({
            args: { type: "banana", allowed, suggestion: "none" },
        });
        // `integer` suggests `number`, a content tag `content` (LISTS-2.8)
        expect(await violations(`<list type="integer">1</list>`)).toEqual([
            [
                "doenet-e0099",
                1,
                `\`type="integer"\` names no type of list: a \`<list>\`'s \`type\` is one of ${allowed}, or the tag of an object, such as \`point\` or \`atom\`. Write \`type="number"\`: integers, numbers and maths are one type. It is ignored, and the list's type is decided from what it holds.`,
                {
                    start: { line: 0, character: 6 },
                    end: { line: 0, character: 20 },
                },
            ],
        ]);
        for (const tag of ["p", "section", "P"]) {
            const found = await violations(`<list type="${tag}"><p/></list>`);
            // `P` is first the core's `doenet-w0197`, then read as `p`
            const [code, , message] = found[found.length - 1];
            expect(found.map(([code]) => code)).toEqual(
                tag === "P"
                    ? ["doenet-w0197", "doenet-e0099"]
                    : ["doenet-e0099"],
            );
            expect(code).toEqual("doenet-e0099");
            expect(message).toContain(
                'Write `type="content"`: all content is one type.',
            );
        }
        // a tag that is neither a value type, an object nor content, with no
        // suggestion
        for (const tag of ["group", "mathInput", "repeat", "sum", "textList"]) {
            const found = await violations(`<list type="${tag}">1</list>`);
            expect(
                found.map(([code]) => code),
                tag,
            ).toEqual(["doenet-e0099"]);
            expect(found[0][2], tag).not.toContain("Write `type=");
        }
        // a name matched exactly: spaces around it, or an empty value, name
        // no type, as in the core
        for (const value of [" math ", "math ", " ", ""]) {
            expect(
                (await violations(`<list type="${value}">1</list>`)).map(
                    ([code]) => code,
                ),
            ).toEqual(["doenet-e0099"]);
        }
        // each type a list may be, with none
        for (const type of [
            "math",
            "number",
            "text",
            "boolean",
            "content",
            "point",
            "vector",
            "interval",
            "polygon",
            "triangle",
            "atom",
            "line",
        ]) {
            expect(await violations(`<list type="${type}">1</list>`)).toEqual(
                [],
            );
        }
        // a value in another case is the core's `doenet-w0197`, not this
        // error (#2731 item 24); a reference (`doenet-e0090`) and no value
        // (`doenet-e0072`) are the core's other diagnostics, not reported
        // here
        for (const type of ["Math", "MATH", "Atom"]) {
            expect(
                (await violations(`<list type="${type}">1</list>`)).map(
                    ([code]) => code,
                ),
                type,
            ).toEqual(["doenet-w0197"]);
        }
        expect(await violations(`<list type="$t">1</list>`)).toEqual([]);
        expect(await violations(`<list type>1</list>`)).toEqual([]);
        // another tag's enumerated attribute is still `doenet-w0116`
        expect(
            (await violations(`<p hide="maybe">hi</p>`)).map(([code]) => code),
        ).toEqual(["doenet-w0116"]);
    });

    describe("childContextHelp alias-aware validation (#1174, #1092)", () => {
        // Schema with the same `<matrix>` / `<row>` / `<matrixRow>` shape as
        // the runtime: `<row>` inside `<matrix>` is the `matrixRow` alias,
        // whose children are `<math>` and whose attributes include
        // `unordered` (with an enumerated value set). The non-alias-aware
        // path (`<row>` at the top of the doc) still validates against the
        // tabular `<row>` schema (children `cell`, no `unordered`).
        const aliasSchema = [
            {
                name: "doc",
                children: ["matrix", "row"],
                attributes: [],
                top: true,
                acceptsStringChildren: true,
            },
            {
                name: "matrix",
                children: ["row"],
                attributes: [],
                top: false,
                acceptsStringChildren: false,
                childContextHelp: { row: "matrixRow" },
            },
            {
                name: "row",
                children: ["cell"],
                attributes: [{ name: "rowNum", values: ["1", "2"] }],
                top: false,
                acceptsStringChildren: false,
            },
            {
                name: "cell",
                children: [],
                attributes: [],
                top: false,
                acceptsStringChildren: true,
            },
            {
                name: "math",
                children: [],
                attributes: [],
                top: false,
                acceptsStringChildren: true,
            },
        ];
        const aliasedElements = {
            matrixRow: {
                name: "matrixRow",
                attributes: [
                    {
                        name: "unordered",
                        values: ["true", "false"],
                    },
                ],
                children: ["math"],
                acceptsStringChildren: false,
            },
        };

        function createAliasAutoCompleter(source: string) {
            const ac = new AutoCompleter(source, aliasSchema);
            ac.setSchema(aliasSchema, aliasedElements);
            return ac;
        }

        it("Accepts alias-permitted children that the canonical entry forbids (#1174)", async () => {
            // `<math>` inside `<row>` inside `<matrix>` is allowed by the
            // `matrixRow` alias (`children: ["math"]`), even though the
            // tabular `<row>`'s canonical entry only accepts `<cell>`.
            const source = `<doc><matrix><row><math></math></row></matrix></doc>`;
            const ac = createAliasAutoCompleter(source);
            expect(await ac.getSchemaViolations()).toMatchInlineSnapshot("[]");
        });

        it("Accepts alias-permitted attributes that the canonical entry forbids (#1174)", async () => {
            // `unordered` only exists on `matrixRow`; the tabular `<row>`'s
            // canonical entry doesn't declare it.  An explicit value from
            // the alias's values list passes through clean.
            const source = `<doc><matrix><row unordered="true"></row></matrix></doc>`;
            const ac = createAliasAutoCompleter(source);
            expect(await ac.getSchemaViolations()).toMatchInlineSnapshot("[]");
        });

        it("Flags alias-attribute values that aren't in the alias's enumeration (#1092)", async () => {
            // `unordered`'s enumeration is "true" / "false" — `"maybe"`
            // must trip the value diagnostic via the alias-aware path,
            // not silently fall back to a permissive canonical lookup.
            const source = `<doc><matrix><row unordered="maybe"></row></matrix></doc>`;
            const ac = createAliasAutoCompleter(source);
            const diags = await ac.getSchemaViolations();
            expect(diags).toHaveLength(1);
            expect(diags[0].message).toBe(
                'Attribute `unordered` of element `<row>` must be one of: "true", "false"',
            );
        });

        it("Still flags children invalid for both canonical and alias entries", async () => {
            // `<cell>` is fine inside the tabular `<row>` but NOT inside
            // `<row>` when nested in `<matrix>` (the alias's children are
            // `["math"]`).  This pins the alias's child set as
            // authoritative — the canonical fallback must not leak in.
            const source = `<doc><matrix><row><cell></cell></row></matrix></doc>`;
            const ac = createAliasAutoCompleter(source);
            const diags = await ac.getSchemaViolations();
            expect(diags).toHaveLength(1);
            expect(diags[0].message).toBe(
                "Element `<cell>` is not allowed inside of `<row>`.",
            );
        });

        it("Falls back to the canonical entry when no alias applies", async () => {
            // `<row>` at the top of the doc has no `<matrix>` parent, so
            // the canonical `row` entry validates it: `<cell>` is OK,
            // `<math>` is not.
            const source = `<doc><row><cell></cell><math></math></row></doc>`;
            const ac = createAliasAutoCompleter(source);
            const diags = await ac.getSchemaViolations();
            expect(diags).toHaveLength(1);
            expect(diags[0].message).toBe(
                "Element `<math>` is not allowed inside of `<row>`.",
            );
        });

        it("Falls back to the canonical entry's attribute set when no alias applies", async () => {
            // `<row unordered>` outside `<matrix>` is invalid — the tabular
            // `<row>`'s canonical attribute set excludes `unordered`.
            const source = `<doc><row unordered="true"></row></doc>`;
            const ac = createAliasAutoCompleter(source);
            const diags = await ac.getSchemaViolations();
            expect(diags).toHaveLength(1);
            expect(diags[0].message).toBe(
                "Element `<row>` doesn't have an attribute called `unordered`.",
            );
        });
    });

    describe("Bundled Doenet schema: matrix/row/column alias validation (#1174)", () => {
        // The end-to-end version of the focused tests above: drive the
        // bundled `doenetSchema` (with `matrix`/`row`/`column` carrying
        // real `childContextHelp` redirects) against the exact authoring
        // shape from the row_matrix.mdx / column_matrix.mdx docs that
        // motivated #1174, and confirm no spurious diagnostics fire.
        it("Accepts <math> children inside <row>/<column> inside <matrix>", async () => {
            const source = `<matrix><row><math>x</math></row><column><math>y</math></column></matrix>`;
            const ac = new AutoCompleter(source, doenetSchema.elements);
            const diags = await ac.getSchemaViolations();
            const messages = diags.map((d) => d.message);
            // No "not allowed inside" or "doesn't have an attribute"
            // diagnostics on the row/column/math triplets.
            expect(
                messages.filter(
                    (m) =>
                        m.includes("<row>") ||
                        m.includes("<column>") ||
                        m.includes("<math>"),
                ),
            ).toEqual([]);
        });

        it("Accepts matrix-flavored attributes on <row>/<column> inside <matrix>", async () => {
            const source = `<matrix><row unordered="true" maxNumber="3"><math>x</math></row></matrix>`;
            const ac = new AutoCompleter(source, doenetSchema.elements);
            const diags = await ac.getSchemaViolations();
            expect(
                diags
                    .map((d) => d.message)
                    .filter(
                        (m) =>
                            m.includes("unordered") || m.includes("maxNumber"),
                    ),
            ).toEqual([]);
        });
    });

    describe("Unquoted attribute values (#1104, #1197)", () => {
        // Catches authors who type `<math name=foo>` and never open the
        // autocomplete menu (which would have offered the quoted form).
        // The parser splits the unquoted assignment into two value-less
        // attributes; `lezer-to-dast` detects the pair, strips both
        // halves from `node.attributes`, and emits a single unified
        // error naming the corrected form (#1197).  Schema-violation
        // tests therefore aggregate parser-layer errors + LSP
        // schema-violation warnings, mirroring what the LSP server
        // actually surfaces to the editor.

        it("emits a single diagnostic naming the corrected form for a bare attribute value", async () => {
            const source = `<a x=bar />`;
            const ac = new AutoCompleter(source, schema.elements);
            const messages = await getAllDiagnosticMessages(ac);
            // Exactly one diagnostic — the parser-emitted unified
            // error.  The "unknown attribute" warning that would
            // otherwise fire on the bare-value half is suppressed by
            // stripping both halves from `node.attributes`.
            expect(messages).toEqual([
                'Attribute values must be enclosed in quotes: `x="bar"`',
            ]);
            // Range covers the bare token `bar` (offset 5-8 in the
            // source `<a x=bar />`).
            const errs = extractDastErrors(ac.sourceObj.dast);
            expect(errs[0].position).toMatchObject({
                start: { offset: 5 },
                end: { offset: 8 },
            });
        });

        it("does not warn when the value is quoted", async () => {
            const source = `<a x="bar" />`;
            const ac = new AutoCompleter(source, schema.elements);
            expect(await getAllDiagnosticMessages(ac)).toEqual([]);
        });

        it("flags a bare value with whitespace between `=` and the token", async () => {
            // `<a x=   bar />`: the parser absorbs the trailing spaces
            // into `x`'s source range (so it ends `x=   `), and `bar`
            // becomes the value-less follower. Detection must tolerate
            // the whitespace and still emit the warning.
            const source = `<a x=   bar />`;
            const ac = new AutoCompleter(source, schema.elements);
            expect(await getAllDiagnosticMessages(ac)).toEqual([
                'Attribute values must be enclosed in quotes: `x="bar"`',
            ]);
        });

        it("flags only the unquoted attribute when mixed with a quoted one", async () => {
            // The quoted `y="bar"` parses cleanly and stays quiet; only
            // the unquoted `x=foo` half fires the unified error.
            const source = `<a x=foo y="bar" />`;
            const ac = new AutoCompleter(source, schema.elements);
            expect(await getAllDiagnosticMessages(ac)).toEqual([
                'Attribute values must be enclosed in quotes: `x="foo"`',
            ]);
            // The bare `foo` is offset 5-8 in `<a x=foo y="bar" />`.
            const errs = extractDastErrors(ac.sourceObj.dast);
            expect(errs[0].position).toMatchObject({
                start: { offset: 5 },
                end: { offset: 8 },
            });
        });

        it("does not flag two attributes separated by whitespace", async () => {
            // `<a x foo />` — two value-less boolean attributes, NOT an
            // unquoted assignment. The `x` half doesn't end in `=`, so
            // no pair forms; only the standard "unknown attribute"
            // warning on `foo` survives (and `x` itself is a known
            // attribute on the test `<a>` element).
            const source = `<a x foo />`;
            const ac = new AutoCompleter(source, schema.elements);
            const messages = await getAllDiagnosticMessages(ac);
            expect(messages).not.toContain(
                'Attribute values must be enclosed in quotes: `x="foo"`',
            );
            // Standard unknown-attribute warning still fires on `foo`.
            expect(messages).toContain(
                "Element `<a>` doesn't have an attribute called `foo`.",
            );
        });

        it("collapses to one diagnostic when the assignment half itself is an unknown attribute", async () => {
            // `<a foo=bar />` — `foo` is not on `<a>`'s attribute list.
            // Both halves are stripped from `node.attributes`, so the
            // standard "unknown attribute" warning on `foo` doesn't fire
            // anymore — the unified bare-value error covers the whole
            // mistake on its own.  This is the intended behavior: a
            // single, accurate diagnostic instead of two overlapping
            // ones.
            const source = `<a foo=bar />`;
            const ac = new AutoCompleter(source, schema.elements);
            expect(await getAllDiagnosticMessages(ac)).toEqual([
                'Attribute values must be enclosed in quotes: `foo="bar"`',
            ]);
        });

        it("does not flag the next attribute when the assignment half is empty", async () => {
            // `<a x= y="bar" />` — `x`'s source is `x= ` (ends in `=`
            // plus whitespace), but `y="bar"` is a real attribute with
            // its own quoted value, not a bare token. Flagging the
            // pair would emit a misleading `x="y"` suggestion; the
            // value-half-also-empty guard in
            // `findBareAttributeValuePairs` prevents that.
            const source = `<a x= y="bar" />`;
            const ac = new AutoCompleter(source, schema.elements);
            const messages = await getAllDiagnosticMessages(ac);
            expect(messages).not.toContain(
                'Attribute values must be enclosed in quotes: `x="y"`',
            );
        });

        it("stays silent on macro-valued unquoted assignments", async () => {
            // `<a x=$y z=foo />` — the lezer parser absorbs `$y` as an
            // element child and drops `z`/`foo` out of the attribute
            // list entirely, leaving only `x` as a lone assignment half
            // with no sibling to pair with.  No bare-value warning
            // fires, even on the visually-bare `z=foo` portion —
            // documenting that the pre-pass relies on the parser
            // surfacing the second half as an attribute slot.
            const source = `<a x=$y z=foo />`;
            const ac = new AutoCompleter(source, schema.elements);
            const messages = await getAllDiagnosticMessages(ac);
            expect(
                messages.filter((m) =>
                    m.includes("must be enclosed in quotes"),
                ),
            ).toEqual([]);
        });

        it("does not emit a misleading `name=''` error on the assignment half", async () => {
            // `<math name=foo />` — the actual #1104 target.  Stripping
            // both halves means `enforce-valid-names` doesn't see a
            // `name=''` attribute to flag, and only the unified error
            // fires.
            const source = `<math name=foo />`;
            const ac = new AutoCompleter(source, doenetSchema.elements);
            const messages = await getAllDiagnosticMessages(ac);
            expect(messages).toContain(
                'Attribute values must be enclosed in quotes: `name="foo"`',
            );
            expect(messages).not.toContain(
                "Invalid attribute name=''. Names must start with a letter.",
            );
        });

        it("tolerates the no-space self-closing form `name=foo/>`", async () => {
            // `<math name=foo/>` (no space before `/>`) — the form an
            // author is most likely to type. Lezer tokenizes this
            // identically to the space-separated `<math name=foo />`
            // case: the bare token is still `foo`, the assignment half
            // is still `name=`. Pin the behavior so a future grammar
            // tweak that absorbs `/` into the token surfaces here
            // instead of as a garbled hover.
            const source = `<math name=foo/>`;
            const ac = new AutoCompleter(source, doenetSchema.elements);
            const messages = await getAllDiagnosticMessages(ac);
            expect(messages).toContain(
                'Attribute values must be enclosed in quotes: `name="foo"`',
            );
        });

        it("does not emit a bare-value diagnostic for two consecutive unquoted values", async () => {
            // `<a x=foo y=bar />` — the parser greedily reads through
            // the second `=` and reports its own quote-mismatch error
            // covering the whole run; emitting a bare-value error
            // here would either misattribute the suggestion
            // (`x="foo"`? `x="y"`? neither is right) or duplicate the
            // parser's error.  Documented as out-of-scope on
            // `findBareAttributeValuePairs`; pin it with a test so a
            // future grammar change that surfaces clean attribute
            // slots for this case surfaces here instead of in the
            // wild.
            const source = `<a x=foo y=bar />`;
            const ac = new AutoCompleter(source, schema.elements);
            const messages = await getAllDiagnosticMessages(ac);
            expect(
                messages.filter((m) =>
                    m.includes("must be enclosed in quotes"),
                ),
            ).toEqual([]);
        });

        it("does not emit a misleading enum-mismatch on a paired assignment half", async () => {
            // `<a kind=foo />` — `kind` has allowedValues `["one", "two"]`.
            // The standard enum-mismatch check defaults an empty value
            // to `"true"`, which is not in `["one", "two"]` — without
            // stripping the assign half, the LSP would emit a spurious
            // "must be one of: …" warning alongside the unified
            // error.  With the parser stripping both halves, only
            // the unified error fires.
            const localSchema = {
                elements: [
                    {
                        name: "a",
                        children: [],
                        attributes: [
                            { name: "kind", values: ["one", "two"] },
                            { name: "k" },
                        ],
                        top: true,
                        acceptsStringChildren: false,
                    },
                ],
            };
            const source = `<a kind=foo />`;
            const ac = new AutoCompleter(source, localSchema.elements);
            const messages = await getAllDiagnosticMessages(ac);
            // The bare-value error is the only diagnostic — no
            // "must be one of: ..." warning on the assignment half.
            expect(messages).toContain(
                'Attribute values must be enclosed in quotes: `kind="foo"`',
            );
            expect(
                messages.filter((m) => m.includes("must be one of")),
            ).toEqual([]);
        });
    });

    describe("Suggested (non-enforcing) attribute values", () => {
        // The other half of the `suggestedValues` contract: the editor offers
        // the list (see `doenet-auto-complete.test.ts`) but must not warn
        // about anything outside it. `autocompleteValues` without `values` is
        // exactly the shape the schema generator emits for such an attribute.
        const suggestOnlySchema = [
            {
                name: "a",
                children: [],
                attributes: [
                    {
                        name: "lang",
                        autocompleteValues: [
                            { value: "en", description: "English." },
                            { value: "es", description: "Spanish." },
                        ],
                    },
                ],
                top: true,
                acceptsStringChildren: false,
            },
        ];

        it("Accepts a value outside the suggestion list", async () => {
            const source = `<a lang="de" />`;
            const ac = new AutoCompleter(source, suggestOnlySchema);
            expect(await ac.getSchemaViolations()).toMatchInlineSnapshot("[]");
        });

        it("Accepts a suggested value too", async () => {
            const source = `<a lang="es" />`;
            const ac = new AutoCompleter(source, suggestOnlySchema);
            expect(await ac.getSchemaViolations()).toMatchInlineSnapshot("[]");
        });

        it("Doesn't warn about an unlisted `<document lang>` in the real schema", async () => {
            // End-to-end against the bundled schema: a language DoenetML
            // ships no catalog for is still a legitimate document language —
            // it reaches the rendered `lang` attribute, and only the prose the
            // core computes falls back to English.
            const source = `<document lang="de">hello</document>`;
            const ac = new AutoCompleter(source, doenetSchema.elements);
            const messages = (await ac.getSchemaViolations()).map(
                (d) => d.message,
            );
            expect(messages.filter((m) => m.includes("lang"))).toEqual([]);
        });
    });
});

describe("Content-transparent composites in typed containers", () => {
    // A composite whose replacements are copies of whatever the author put
    // inside it can legitimately appear wherever its content can. Marking
    // those `allowInSchemaAnywhere` is what stops the LSP warning about
    // authoring that core accepts — `<math>1 + <group>2 3</group></math>`
    // evaluates to `1 + 2 * 3`, and `<numberList><sort>3 1 2</sort></numberList>`
    // to `1,2,3`. `<setup>` carries the same mark for the opposite reason: it
    // produces no replacements, so it is legal wherever anything is.
    const transparentComposites = [
        ["group", `<math><group><math>1</math></group></math>`],
        ["repeat", `<math><repeat for="1 2" valueName="v">$v</repeat></math>`],
        [
            "repeatForSequence",
            `<math><repeatForSequence to="2" valueName="v">$v</repeatForSequence></math>`,
        ],
        [
            "select",
            `<math><select><option><math>1</math></option></select></math>`,
        ],
        ["module", `<math><module><math>1</math></module></math>`],
        ["collect", `<math><collect from="$g" componentType="point" /></math>`],
        ["shuffle", `<numberList><shuffle>1 2 3</shuffle></numberList>`],
        ["sort", `<numberList><sort>3 1 2</sort></numberList>`],
        ["setup", `<math>1+<setup><number name="n">5</number></setup>2</math>`],
    ] as const;

    for (const [name, source] of transparentComposites) {
        it(`Accepts <${name}> inside a container that takes one concrete type`, async () => {
            const ac = new AutoCompleter(source, doenetSchema.elements);
            const messages = (await ac.getSchemaViolations()).map(
                (d) => d.message,
            );
            expect(
                messages.filter((m) => m.includes("not allowed inside")),
            ).toEqual([]);
        });
    }

    it("Still rejects a composite with a fixed replacement type in the wrong container", async () => {
        // `<intersection>` expands to `point`, which `<text>` doesn't take.
        // Widening the transparent composites must leave these checks intact.
        // (No composite of a fixed replacement type is refused in a `<math>`
        // now that a `<booleanList>` is a `<list>`, which a `<math>` takes.)
        const source = `<text><intersection><line through="(0,0) (1,1)"/><line through="(0,1) (1,0)"/></intersection></text>`;
        const ac = new AutoCompleter(source, doenetSchema.elements);
        const messages = (await ac.getSchemaViolations()).map((d) => d.message);
        expect(messages).toContain(
            "Element `<intersection>` is not allowed inside of `<text>`.",
        );
    });

    it("Rejects <split> in a graphical container now that it expands to `text`", async () => {
        // `<split>` produces `text` replacements, so the old
        // `_inline`/`_block`/`_graphical` mark let it into containers that
        // take only graphical objects. `["text"]` takes it back out.
        const source = `<graph><point name="P">(1,2)<constrainTo><split>a b</split></constrainTo></point></graph>`;
        const ac = new AutoCompleter(source, doenetSchema.elements);
        const messages = (await ac.getSchemaViolations()).map((d) => d.message);
        expect(messages).toEqual([
            "Element `<split>` is not allowed inside of `<constrainTo>`.",
        ]);
    });

    it("Doesn't let <sortIndices> inherit <sort>'s anywhere mark", async () => {
        // `<sortIndices>` extends `<sort>` and would pick up its
        // `allowInSchemaAnywhere` static by inheritance, but it expands to
        // `number` rather than to copies of its children, so it belongs only
        // where a number belongs.
        const inImage = new AutoCompleter(
            `<image source="doenet:x"><sortIndices>3 1 2</sortIndices></image>`,
            doenetSchema.elements,
        );
        expect(
            (await inImage.getSchemaViolations()).map((d) => d.message),
        ).toEqual([
            "Element `<sortIndices>` is not allowed inside of `<image>`.",
        ]);

        // `<sort>` itself, being content-transparent, is fine there.
        const sortInImage = new AutoCompleter(
            `<image source="doenet:x"><sort>3 1 2</sort></image>`,
            doenetSchema.elements,
        );
        expect(
            (await sortInImage.getSchemaViolations()).map((d) => d.message),
        ).toEqual([]);

        const inNumberList = new AutoCompleter(
            `<numberList><sortIndices>3 1 2</sortIndices></numberList>`,
            doenetSchema.elements,
        );
        expect(
            (await inNumberList.getSchemaViolations()).map((d) => d.message),
        ).toEqual([
            '[deprecation] `<numberList>` is deprecated; use `<list type="number">` instead.',
        ]);
    });

    it("Doesn't offer a composite as a child of a childless element", async () => {
        // `allowInSchemaAnywhere` only expands declared child groups, so
        // `<br>` and friends stay empty.
        const br = doenetSchema.elements.find((e) => e.name === "br");
        expect(br?.children).toEqual([]);
    });

    it("Accepts a narrowed child inside a transparent composite", async () => {
        // The other direction of the same argument. A component narrowed by
        // `inSchemaOnlyInheritAs` — `<series>`, `<shortDescription>` — no
        // longer reaches the `_base` that a composite's child groups are
        // written in terms of, so without the matching widening it is reported
        // in the wrong place merely for being wrapped. Building one series per
        // group of the data is exactly what a `<repeat>` is for.
        const inRepeat = new AutoCompleter(
            `<chart type="bar"><repeat for="1 2" valueName="v"><series>$v</series></repeat></chart>`,
            doenetSchema.elements,
        );
        expect(
            (await inRepeat.getSchemaViolations()).map((d) => d.message),
        ).toEqual([]);

        const descriptionInGroup = new AutoCompleter(
            `<chart type="bar"><group><shortDescription>counts</shortDescription></group>4 9</chart>`,
            doenetSchema.elements,
        );
        expect(
            (await descriptionInGroup.getSchemaViolations()).map(
                (d) => d.message,
            ),
        ).toEqual([]);
    });

    it("Does not see a chart-only child hidden inside a wrapper", async () => {
        // The limit of a context-free schema plus an immediate-parent check.
        // `<section>` accepts `<group>`, `<group>` accepts anything its
        // container would have, and the violation checker compares a node only
        // with its own parent — so a `<series>` one level down is invisible,
        // even though the same tag written directly under `<section>` is
        // caught.
        //
        // Pinned rather than fixed: closing it means resolving a node through
        // the content-transparent composites to the first container that
        // really constrains it, which needs the schema to say which composites
        // those are. Tracked in #1886. Asserted here so that it is a known
        // gap with a shape, and so that a future fix has something to flip.
        const wrapped = new AutoCompleter(
            `<section><group><series>4</series></group></section>`,
            doenetSchema.elements,
        );
        expect(
            (await wrapped.getSchemaViolations()).map((d) => d.message),
        ).toEqual([]);

        // Directly under the same parent, it is caught.
        const direct = new AutoCompleter(
            `<section><series>4</series></section>`,
            doenetSchema.elements,
        );
        expect(
            (await direct.getSchemaViolations()).map((d) => d.message),
        ).toContain("Element `<series>` is not allowed inside of `<section>`.");
    });

    it("Reports a chart-only child written outside a chart", async () => {
        // What the narrowing buys: `<series>` means nothing outside a
        // `<chart>`, and a chart is the only element whose child groups name
        // it. Without `inSchemaOnlyInheritAs` it would inherit from `_base`
        // and so be accepted at the root of a document, in a `<section>` and
        // in every other container that takes arbitrary content — where it
        // would be built, drawn by nothing, and never mentioned.
        const atRoot = new AutoCompleter(
            `<series>4 9</series>`,
            doenetSchema.elements,
        );
        expect(
            (await atRoot.getSchemaViolations()).map((d) => d.message),
        ).toContain(
            "Element `<series>` is not allowed at the root of the document.",
        );

        const inSection = new AutoCompleter(
            `<section><series>4 9</series></section>`,
            doenetSchema.elements,
        );
        expect(
            (await inSection.getSchemaViolations()).map((d) => d.message),
        ).toContain("Element `<series>` is not allowed inside of `<section>`.");
    });

    it("Doesn't widen a composite that takes named children", async () => {
        // `allowInSchemaAnywhere` describes where a composite may be written,
        // not what may be written inside it. `<select>` takes only `<option>`
        // and `<collect>` takes no children at all, and core rejects anything
        // else as an invalid child — so the widening above must not reach
        // them, or the editor would accept what core then refuses.
        const inSelect = new AutoCompleter(
            `<select numToSelect="1"><p>a</p></select>`,
            doenetSchema.elements,
        );
        expect(
            (await inSelect.getSchemaViolations()).map((d) => d.message),
        ).toEqual(["Element `<p>` is not allowed inside of `<select>`."]);

        const inCollect = new AutoCompleter(
            `<graph name="g" /><collect from="$g" componentType="point"><p>a</p></collect>`,
            doenetSchema.elements,
        );
        expect(
            (await inCollect.getSchemaViolations()).map((d) => d.message),
        ).toEqual(["Element `<p>` is not allowed inside of `<collect>`."]);
    });
});
