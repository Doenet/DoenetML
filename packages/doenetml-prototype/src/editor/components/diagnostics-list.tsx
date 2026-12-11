import React from "react";
import { loadLocaleResources, type DiagnosticFormatter } from "@doenet/i18n";
import { diagnosticFormatterFor, diagnosticLines } from "./diagnostics-format";
import { useAppSelector } from "../../state/hooks";
import { flatDastSelector } from "../../state/redux-slices/dast";

/** The formatter for `uiLocale`, English until its catalogs have loaded. */
function useDiagnosticFormatter(uiLocale: string): DiagnosticFormatter {
    const [format, setFormat] = React.useState(() =>
        diagnosticFormatterFor("en"),
    );
    React.useEffect(() => {
        let current = true;
        loadLocaleResources(uiLocale)
            .then((resources) => {
                if (current) {
                    setFormat(() =>
                        diagnosticFormatterFor(uiLocale, resources),
                    );
                }
            })
            .catch((e) => {
                console.warn(`No catalogs for ${uiLocale}`, e);
            });
        return () => {
            current = false;
        };
    }, [uiLocale]);
    return format;
}

/** The document's diagnostics, where they point and what they say, in
 * `uiLocale`. Only a core that sends them (the cells core) fills it. */
export function DiagnosticsList({ uiLocale = "en" }: { uiLocale?: string }) {
    const root = useAppSelector(flatDastSelector);
    const format = useDiagnosticFormatter(uiLocale);
    const lines = React.useMemo(
        () => diagnosticLines(root.diagnostics ?? [], format),
        [root.diagnostics, format],
    );
    if (lines.length === 0) {
        return null;
    }
    return (
        <ul className="editor-diagnostics" aria-label="Diagnostics">
            {lines.map((line, i) => (
                <li key={i} className={`editor-diagnostic-${line.type}`}>
                    {line.where ? <code>{line.where}</code> : null}{" "}
                    <strong>{line.type}</strong> {line.message}
                </li>
            ))}
        </ul>
    );
}
