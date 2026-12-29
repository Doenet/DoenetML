import { describe, expect, it } from "vitest";
import { DiagnosticSeverity } from "vscode-languageserver/browser";
import { doenetSchema } from "@doenet/static-assets/schema";
import { AutoCompleter } from "../src";

/**
 * The typed list tags (`<mathList>`, `<pointList>`, …) are not in the schema:
 * the parser rewrites each to a `<list>` of its type, with a deprecation
 * warning (`doenet-w0267`). The editor reports that warning, checks the tag
 * as the `<list>` it is, and offers the rewrite as a quick fix.
 */
function completer(source: string) {
    return new AutoCompleter(source, doenetSchema.elements);
}

/** `source`, on one line, with every quick fix applied. */
function applyFixes(source: string) {
    const edits = completer(source)
        .getTypedListTagFixes()
        .flatMap((fix) => fix.edits)
        .sort((a, b) => b.range.start.character - a.range.start.character);
    let result = source;
    for (const { range, newText } of edits) {
        expect(range.start.line).toBe(0);
        result =
            result.slice(0, range.start.character) +
            newText +
            result.slice(range.end.character);
    }
    return result;
}

describe("typed list tags in the editor", () => {
    it("warns at a typed list tag, as the parser does, and checks it as a <list>", async () => {
        const source = `<mathList name="ml" type="math">1 2</mathList><pointList extend="$pl" />`;
        const diagnostics = await completer(source).getSchemaViolations();
        expect(
            diagnostics.map((d) => [d.code, d.severity, d.data, d.message]),
        ).toEqual([
            [
                "doenet-w0267",
                DiagnosticSeverity.Warning,
                { args: { tag: "mathList", type: "math", extend: "false" } },
                '[deprecation] `<mathList>` is deprecated; use `<list type="math">` instead.',
            ],
            [
                "doenet-w0267",
                DiagnosticSeverity.Warning,
                {
                    args: {
                        tag: "pointList",
                        type: "point",
                        extend: "true",
                        source: "$pl",
                    },
                },
                '[deprecation] `<pointList>` is deprecated; use `<list>` instead, which takes its type from the list it extends. To make a list from something that isn\'t a list, write `<list type="point">$pl</list>`.',
            ],
        ]);
        // the whole element, as the parser's warning
        expect(diagnostics[0].range).toEqual({
            start: { line: 0, character: 0 },
            end: { line: 0, character: source.indexOf("<pointList") },
        });
    });

    it("checks the children and the attributes of a typed list tag as a <list>'s", async () => {
        const diagnostics = await completer(
            `<p><numberList bogus="1"><math>1</math></numberList></p>`,
        ).getSchemaViolations();
        expect(diagnostics.map((d) => [d.code, d.data?.args])).toEqual([
            [
                "doenet-w0267",
                { tag: "numberList", type: "number", extend: "false" },
            ],
            ["doenet-w0115", { tag: "list", attribute: "bogus" }],
        ]);
    });

    it("rewrites each typed list tag to a <list> of its type", () => {
        expect(
            applyFixes(
                `<mathList name="ml">1 2</mathList><tupleList>(1,2)</tupleList><textList/><booleanList></booleanList>`,
            ),
        ).toBe(
            `<list type="math" name="ml">1 2</list><list type="math">(1,2)</list><list type="text"/><list type="boolean"></list>`,
        );
    });

    it("rewrites a typed list tag with an extend to a <list> with no type, and one with a copy to a <list> of its type", () => {
        expect(
            applyFixes(
                `<pointList extend="$pl" /><vectorList extend="$vl" type="vector">(1,2)</vectorList><intervalList copy="$il"/>`,
            ),
        ).toBe(
            `<list extend="$pl" /><list extend="$vl">(1,2)</list><list type="interval" copy="$il"/>`,
        );
    });

    it("rewrites nested typed list tags, and offers a fix only for the tags in the range asked about", () => {
        const source = `<p><mathList>1</mathList></p><textList>a</textList>`;
        expect(applyFixes(source)).toBe(
            `<p><list type="math">1</list></p><list type="text">a</list>`,
        );
        const fixes = completer(source).getTypedListTagFixes(5, 6);
        expect(fixes.map((f) => f.title)).toEqual([
            'Rewrite `<mathList>` as `<list type="math">`',
        ]);
    });

    it("leaves the closing tag of a typed list tag in an unclosed one of the same name to the inner tag's fix", () => {
        for (const [source, fixed] of [
            [
                `<mathList>1 <mathList>2</mathList>`,
                `<list type="math">1 <list type="math">2</list>`,
            ],
            [
                `<p><mathList>1 <mathList>2</mathList></p>`,
                `<p><list type="math">1 <list type="math">2</list></p>`,
            ],
        ]) {
            expect(applyFixes(source)).toBe(fixed);
            // the outer tag's fix alone renames only its opening tag
            const [outer] = completer(source).getTypedListTagFixes();
            expect(outer.edits.map((edit) => edit.newText)).toEqual([
                "list",
                ' type="math"',
            ]);
        }
    });

    it("renames a closing tag with no `>`, which still closes the element", () => {
        expect(applyFixes(`<mathList>1</mathList`)).toBe(
            `<list type="math">1</list`,
        );
        expect(applyFixes(`<p><mathList>1 <mathList>2</mathList</p>`)).toBe(
            `<p><list type="math">1 <list type="math">2</list</p>`,
        );
    });
});
