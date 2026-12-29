import React from "react";
import type { DiagnosticArgs, DiagnosticCode } from "@doenet/i18n";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { useChromeLangDir, useT, useUiLocale } from "../../utils/i18n";
import { useDiagnosticFormatter } from "../../utils/diagnostics";

interface ErrorSVs {
    hidden: boolean;
    showMessage: boolean;
    rangeMessage?: string;
    /** `{span, startLine, endLine}`, or `null` when the source position is unknown. */
    rangeArgs?: {
        span: "line" | "lines";
        startLine: string;
        endLine: string;
    } | null;
    message: string;
    /** The diagnostic this error came from, when it has migrated to the catalogs. */
    code?: DiagnosticCode | null;
    args?: DiagnosticArgs | null;
}

/** What an error box shows: an `_error`'s state, or an error a `<graph>` left out. */
export interface ErrorMessage {
    rangeMessage?: string | null;
    rangeArgs?: ErrorSVs["rangeArgs"];
    message: string;
    code?: DiagnosticCode | null;
    args?: DiagnosticArgs | null;
}

/**
 * The box an error is shown in. A `<graph>` shows the errors its points and
 * the graphs in it left out (DIAGNOSTICS-2.5) in the same box, below its board.
 */
export function ErrorMessageBox({ error }: { error: ErrorMessage }) {
    const t = useT();
    const uiLocale = useUiLocale();
    // The box is addressed to whoever is looking at the screen (#1570), so it
    // is in the reader's language inside a document that may be in another.
    // Empty unless the two run opposite ways.
    const chromeLangDir = useChromeLangDir();
    // The same formatter the Diagnostics panel renders with, over the same
    // translator: one diagnostic now reads the same in both places, where this
    // box used to show the English the worker wrote beside a panel showing the
    // reader's language.
    const formatDiagnostic = useDiagnosticFormatter(t, uiLocale);

    let errorStyle: React.CSSProperties = {
        backgroundColor: "var(--lightRed)",
        color: "var(--canvasText)",
        textAlign: "center",
        borderWidth: 3,
        borderStyle: "solid",
        borderColor: "var(--mainRed)",
    };
    // An error with no code — anything not yet migrated (#1518) — has
    // nothing to render from, and the formatter hands `message` straight
    // back. So does one whose code the negotiated catalogs don't answer
    // for: the English travels on the record as the fallback.
    const message = formatDiagnostic({
        message: error.message,
        code: error.code,
        args: error.args,
    });
    // Named apart from `error.rangeMessage`, which is the English sentence
    // this falls back to.
    let locationLine = null;
    if (error.rangeMessage) {
        locationLine = (
            <>
                <br />
                <em>
                    {error.rangeArgs
                        ? t(
                              "error-found-at",
                              error.rangeArgs,
                              error.rangeMessage,
                          )
                        : error.rangeMessage}
                </em>
            </>
        );
    }
    return (
        <div style={errorStyle} {...chromeLangDir}>
            <b>{t("error-heading", undefined, "Error")}</b>: {message}
            {locationLine}
        </div>
    );
}

export default React.memo(function Error(props: UseDoenetRendererProps) {
    let { id, SVs, children } = useDoenetRenderer<ErrorSVs>(props);

    return (
        <div id={id}>
            {SVs.showMessage ? <ErrorMessageBox error={SVs} /> : null}
            {children}
        </div>
    );
});
