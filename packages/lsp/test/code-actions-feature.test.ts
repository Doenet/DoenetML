/**
 * Unit tests for `features/code-actions.ts`: the quick fix that rewrites a
 * typed list tag (`<mathList>`, …) to `<list type="…">`.
 */
import { describe, expect, it } from "vitest";
import { AutoCompleter } from "@doenet/lsp-tools";
import { doenetSchema } from "@doenet/static-assets/schema";
import { CodeActionKind } from "vscode-languageserver-protocol";
import { addCodeActionSupport } from "../src/features/code-actions";

const uri = "file:///test.doenet";

function getCodeActionHandler(source: string) {
    let handler: ((params: any) => any) | undefined;
    const connection = {
        onCodeAction: (h: any) => {
            handler = h;
        },
    };
    const documentInfo = new Map([
        [
            uri,
            {
                autoCompleter: new AutoCompleter(source, doenetSchema.elements),
                additionalDiagnostics: [],
                rustState: "unavailable",
            },
        ],
    ]);
    addCodeActionSupport(connection as any, documentInfo as any);
    return handler!;
}

describe("addCodeActionSupport", () => {
    it("offers to rewrite a typed list tag in the range as a <list>, attached to its deprecation warning", () => {
        const source = `<p>a</p><mathList>1 2</mathList>`;
        const handler = getCodeActionHandler(source);
        const warning = {
            code: "doenet-w0267",
            message: "…",
            range: {
                start: { line: 0, character: 8 },
                end: { line: 0, character: source.length },
            },
        };
        const actions = handler({
            textDocument: { uri },
            range: warning.range,
            context: { diagnostics: [warning] },
        });
        expect(actions).toEqual([
            {
                title: 'Rewrite `<mathList>` as `<list type="math">`',
                kind: CodeActionKind.QuickFix,
                isPreferred: true,
                diagnostics: [warning],
                edit: {
                    changes: {
                        [uri]: [
                            {
                                range: {
                                    start: { line: 0, character: 9 },
                                    end: { line: 0, character: 17 },
                                },
                                newText: "list",
                            },
                            {
                                range: {
                                    start: { line: 0, character: 17 },
                                    end: { line: 0, character: 17 },
                                },
                                newText: ' type="math"',
                            },
                            {
                                range: {
                                    start: { line: 0, character: 23 },
                                    end: { line: 0, character: 31 },
                                },
                                newText: "list",
                            },
                        ],
                    },
                },
            },
        ]);
    });

    it("offers nothing where there is no typed list tag", () => {
        const handler = getCodeActionHandler(`<p>a</p><mathList>1</mathList>`);
        expect(
            handler({
                textDocument: { uri },
                range: {
                    start: { line: 0, character: 1 },
                    end: { line: 0, character: 2 },
                },
                context: { diagnostics: [] },
            }),
        ).toEqual([]);
    });
});
