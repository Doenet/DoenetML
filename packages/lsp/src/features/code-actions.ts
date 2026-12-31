import {
    CodeAction,
    CodeActionKind,
    Connection,
} from "vscode-languageserver/browser";
import { DocumentInfo } from "../globals";

/** The deprecation of a typed list tag (`<mathList>`, …). */
const TYPED_LIST_TAG_DEPRECATION = "doenet-w0267";

/**
 * Quick fixes. One for now: rewrite a typed list tag (`<mathList>`,
 * `<pointList>`, …) to the `<list type="…">` the parser reads it as
 * (`AutoCompleter.getTypedListTagFixes`), offered on each such tag in the
 * range asked about, attached to its deprecation warning when the client
 * sends it.
 */
export function addCodeActionSupport(
    connection: Connection,
    documentInfo: DocumentInfo,
) {
    connection.onCodeAction((params) => {
        const info = documentInfo.get(params.textDocument.uri);
        if (!info) {
            return [];
        }
        const sourceObj = info.autoCompleter.sourceObj;
        const toOffset = (position: { line: number; character: number }) =>
            sourceObj.rowColToOffset({
                line: position.line + 1,
                column: position.character + 1,
            });
        const fixes = info.autoCompleter.getTypedListTagFixes(
            toOffset(params.range.start),
            toOffset(params.range.end),
        );
        return fixes.map((fix): CodeAction => {
            const diagnostics = params.context.diagnostics.filter(
                (d) =>
                    d.code === TYPED_LIST_TAG_DEPRECATION &&
                    d.range.start.line === fix.range.start.line &&
                    d.range.start.character === fix.range.start.character,
            );
            return {
                title: fix.title,
                kind: CodeActionKind.QuickFix,
                isPreferred: true,
                diagnostics,
                edit: {
                    changes: { [params.textDocument.uri]: fix.edits },
                },
            };
        });
    });
}
