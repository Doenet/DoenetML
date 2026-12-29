import React from "react";
import type { DastError } from "@doenet/parser";
import { useFormatDiagnostic, useT } from "../i18n";
import "./error.css";

/** `DoenetViewer`'s error box (`_error.tsx`'s `ErrorMessageBox`). */
const ERROR_STYLE: React.CSSProperties = {
    backgroundColor: "var(--lightRed)",
    color: "var(--canvasText)",
    textAlign: "center",
    borderWidth: 3,
    borderStyle: "solid",
    borderColor: "var(--mainRed)",
};

/** An error as `DoenetViewer` draws it: in a `div` with its id, a box
 * with its message and the source line it was found on, then the children
 * an error that keeps them shows; one with no message of its own shows
 * only those, in the same `div`. A warning (a
 * change the core refused, the document unchanged, #3042) is the
 * prototype's own: an inline box, announced politely. */
export function DastErrorComponent({
    errorNode,
    children,
    htmlId,
}: {
    errorNode: DastError;
    children?: React.ReactNode;
    /** The box's id, on its outer `div` as `DoenetViewer` puts it. */
    htmlId?: string;
}) {
    const t = useT();
    // In the chrome's language, as the host's diagnostics are (#1568): by
    // the code of the diagnostic it shows, else the English it came with.
    const format = useFormatDiagnostic();
    const message =
        errorNode.code && errorNode.message
            ? format(errorNode)
            : errorNode.message;
    if (errorNode.error_type === "warning") {
        return (
            <>
                <span className="dast-error dast-warning" role="status">
                    {message}
                </span>
                {children}
            </>
        );
    }
    if (!errorNode.message) {
        // Its children in its `div`, with its id, as `DoenetViewer` draws
        // an `_error` whose message it doesn't show (CORE-REQUESTS row 60).
        return <div id={htmlId}>{children}</div>;
    }
    const start = errorNode.position?.start?.line;
    const end = errorNode.position?.end?.line ?? start;
    let found: string | null = null;
    if (start != null) {
        const args = {
            span: start === end ? "line" : "lines",
            startLine: String(start),
            endLine: String(end),
        };
        found = t(
            "error-found-at",
            args,
            start === end
                ? `Found on line ${start}.`
                : `Found on lines ${start}–${end}.`,
        );
    }
    return (
        <div id={htmlId}>
            {/* No class, as `DoenetViewer`'s; marked for tests and styles
                by a data attribute, which changes nothing it draws. */}
            <div data-doenet-error="" style={ERROR_STYLE}>
                <b>{t("error-heading", undefined, "Error")}</b>
                {`: ${message}`}
                {found != null ? (
                    <>
                        <br />
                        <em>{found}</em>
                    </>
                ) : null}
            </div>
            {children}
        </div>
    );
}
