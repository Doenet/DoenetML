import React from "react";
import type { DiagnosticFormatter } from "@doenet/i18n";
import { diagnosticLines } from "./diagnostics-format";
import { useAppSelector } from "../../state/hooks";
import { flatDastSelector } from "../../state/redux-slices/dast";
import { DIAGNOSTIC_POLICY, useT } from "../../i18n";

/** The document's diagnostics, where they point and what they say: in a
 * host's language through `format`, else in the worker's English. Only a
 * core that sends them (the cells core) fills it. */
export function DiagnosticsList({ format }: { format?: DiagnosticFormatter }) {
    const t = useT();
    const root = useAppSelector(flatDastSelector);
    const lines = React.useMemo(
        () =>
            diagnosticLines(root.diagnostics ?? [], format, DIAGNOSTIC_POLICY),
        [root.diagnostics, format],
    );
    if (lines.length === 0) {
        return null;
    }
    return (
        <ul className="editor-diagnostics" aria-label={t("editor-diagnostics")}>
            {lines.map((line, i) => (
                <li key={i} className={`editor-diagnostic-${line.type}`}>
                    {line.where ? <code>{line.where}</code> : null}{" "}
                    <strong>{line.type}</strong> {line.message}
                </li>
            ))}
        </ul>
    );
}
