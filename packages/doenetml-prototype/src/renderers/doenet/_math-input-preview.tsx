/**
 * A math input's preview, as `DoenetViewer`'s (`useMathInputPreview` and
 * `MathInputPreviewPopover` in `packages/doenetml-legacy/src/Viewer/renderers/
 * mathInput.tsx`), with its markup, classes and stylesheet
 * (`mathInput.css`): beside the field while it is focused, the expression
 * the core parsed what is typed to, typeset, or the reason it could not be
 * parsed.
 *
 * It shows only with the input's `showPreview`, which the cells core does
 * not send yet, nor the parse error (`errorMessageRawRenderer`); until it
 * does, nothing is drawn (#2928).
 */
import React from "react";
import * as Ariakit from "@ariakit/react";
import { useT, useUiLocale } from "../../i18n";
import { MathJaxWhenReady } from "./_mathjax-when-ready";

/** How long typing waits before the preview follows, as `DoenetViewer`. */
export const PREVIEW_UPDATE_DELAY_MS = 500;
/** The LaTeX of an expression that could not be parsed. */
const PARSE_ERROR_PLACEHOLDER_LATEX = "\uff3f";

type PreviewContent = {
    rawRendererValue: string;
    immediateValueLatex: string;
    errorMessageRawRenderer: string | null;
};

/**
 * The preview's state. It is shown only when it is enabled, what is typed
 * is not blank, and the field is focused or the reader is using the
 * preview (pointer, focus or wheel). While the field is focused its opening
 * and content follow after `previewUpdateDelayMs`. Escape dismisses it
 * until its content next changes, or the field is left.
 */
export function useMathInputPreview({
    id,
    showPreview,
    rawRendererValue,
    immediateValueLatex,
    errorMessageRawRenderer,
    focused,
    previewUpdateDelayMs = PREVIEW_UPDATE_DELAY_MS,
    placement = "right",
    onEscapeFromPreview,
}: PreviewContent & {
    id: string;
    showPreview: boolean;
    focused: boolean;
    previewUpdateDelayMs?: number;
    placement?: Ariakit.PopoverStoreProps["placement"];
    onEscapeFromPreview: () => void;
}) {
    const [interactingWithPreview, setInteractingWithPreview] =
        React.useState(false);
    const [escapeDismissed, setEscapeDismissed] = React.useState(false);
    const previewWheelTimeout = React.useRef<number | null>(null);
    const previewUpdateTimeout = React.useRef<number | null>(null);
    const [debounced, setDebounced] = React.useState<PreviewContent>({
        rawRendererValue,
        immediateValueLatex,
        errorMessageRawRenderer,
    });
    const previewRef = React.useRef<HTMLDivElement | null>(null);
    const previewPopover = Ariakit.usePopoverStore({ placement });
    const previewId = `${id}-preview`;

    const shouldShowPreview =
        showPreview &&
        (debounced.rawRendererValue?.trim() ?? "") !== "" &&
        !escapeDismissed &&
        (focused || interactingWithPreview);
    const isPreviewOpen = Ariakit.useStoreState(previewPopover, "open");

    React.useEffect(() => {
        if (shouldShowPreview && !isPreviewOpen) {
            previewPopover.show();
        } else if (!shouldShowPreview && isPreviewOpen) {
            previewPopover.hide();
        }
    }, [shouldShowPreview, isPreviewOpen, previewPopover]);

    // The content follows what is typed after a delay while the field is
    // focused, and at once when it is left, so a preview focus moved into
    // shows no stale content. Equal content is not written again, so a
    // dismissed preview reopens only for a real change. Without a preview
    // nothing follows: the delayed update rendered the input again half a
    // second after each entry, for a preview it does not draw.
    React.useEffect(() => {
        if (previewUpdateTimeout.current !== null) {
            window.clearTimeout(previewUpdateTimeout.current);
            previewUpdateTimeout.current = null;
        }
        if (!showPreview) return;
        const pending =
            debounced.rawRendererValue !== rawRendererValue ||
            debounced.immediateValueLatex !== immediateValueLatex ||
            debounced.errorMessageRawRenderer !== errorMessageRawRenderer;
        const next = {
            rawRendererValue,
            immediateValueLatex,
            errorMessageRawRenderer,
        };
        if (!focused) {
            setEscapeDismissed(false);
            if (pending) setDebounced(next);
        } else if (pending) {
            previewUpdateTimeout.current = window.setTimeout(() => {
                setEscapeDismissed(false);
                setDebounced(next);
                previewUpdateTimeout.current = null;
            }, previewUpdateDelayMs);
        }
    }, [
        showPreview,
        rawRendererValue,
        immediateValueLatex,
        errorMessageRawRenderer,
        focused,
        previewUpdateDelayMs,
        debounced,
    ]);

    React.useEffect(
        () => () => {
            if (previewWheelTimeout.current !== null) {
                window.clearTimeout(previewWheelTimeout.current);
            }
            if (previewUpdateTimeout.current !== null) {
                window.clearTimeout(previewUpdateTimeout.current);
            }
        },
        [],
    );

    const dismissPreview = () => {
        setInteractingWithPreview(false);
        setEscapeDismissed(true);
        previewPopover.hide();
    };

    return {
        setInteractingWithPreview,
        previewRef,
        previewPopover,
        previewId,
        isPreviewOpen,
        dismissPreview,
        content: debounced,
        handlePreviewPointerDown: () => setInteractingWithPreview(true),
        handlePreviewPointerLeave: () => setInteractingWithPreview(false),
        handlePreviewWheel: () => {
            setInteractingWithPreview(true);
            if (previewWheelTimeout.current !== null) {
                window.clearTimeout(previewWheelTimeout.current);
            }
            previewWheelTimeout.current = window.setTimeout(() => {
                setInteractingWithPreview(false);
                previewWheelTimeout.current = null;
            }, 200);
        },
        handlePreviewKeyDown: (e: React.KeyboardEvent<HTMLDivElement>) => {
            const scrollAmount = 40;
            const target = e.currentTarget;
            // Escape dismisses it and returns focus to the field; the
            // arrows, Home and End scroll a long expression.
            if (e.key === "Escape") {
                dismissPreview();
                onEscapeFromPreview();
                e.preventDefault();
                e.stopPropagation();
            } else if (e.key === "ArrowRight") {
                target.scrollLeft += scrollAmount;
                e.preventDefault();
            } else if (e.key === "ArrowLeft") {
                target.scrollLeft -= scrollAmount;
                e.preventDefault();
            } else if (e.key === "Home") {
                target.scrollLeft = 0;
                e.preventDefault();
            } else if (e.key === "End") {
                target.scrollLeft = target.scrollWidth;
                e.preventDefault();
            }
        },
    };
}

export type MathInputPreviewState = ReturnType<typeof useMathInputPreview>;

/** The preview's popover, anchored at the field's `PopoverAnchor`. */
export function MathInputPreviewPopover({
    preview,
    showPreview,
}: {
    preview: MathInputPreviewState;
    showPreview: boolean;
}) {
    const t = useT();
    // The message is the reader's language; the expression after it is
    // what they typed.
    const { locale, dir } = useUiLocale();
    if (!showPreview) {
        return null;
    }
    const { immediateValueLatex, errorMessageRawRenderer } = preview.content;
    const showParseErrorMessage =
        immediateValueLatex === PARSE_ERROR_PLACEHOLDER_LATEX &&
        errorMessageRawRenderer !== null;
    return (
        <Ariakit.Popover
            store={preview.previewPopover}
            className="description-popover mathInputPreviewPopover"
            aria-label={t(
                "math-input-preview-region",
                undefined,
                "math expression preview",
            )}
            gutter={8}
            flip="top bottom left"
            fitViewport
            overflowPadding={12}
            autoFocusOnShow={false}
            autoFocusOnHide={false}
            ref={preview.previewRef}
            data-test="MathInput Preview"
            onPointerDownCapture={preview.handlePreviewPointerDown}
            onPointerLeave={preview.handlePreviewPointerLeave}
            onWheelCapture={preview.handlePreviewWheel}
        >
            <Ariakit.PopoverArrow />
            <div
                id={preview.previewId}
                className="mathInputPreviewContent"
                // Notation scrolls left to right whatever the document's
                // direction; the error message is prose and inherits.
                dir={showParseErrorMessage ? undefined : "ltr"}
                tabIndex={0}
                aria-label={t("math-input-preview", undefined, "Preview")}
                onFocus={() => preview.setInteractingWithPreview(true)}
                onBlur={() => preview.setInteractingWithPreview(false)}
                onKeyDown={preview.handlePreviewKeyDown}
            >
                {showParseErrorMessage ? (
                    <div
                        className="mathInputPreviewErrorMessage"
                        lang={locale}
                        dir={dir}
                    >
                        <strong>
                            {t(
                                "math-input-invalid-expression",
                                undefined,
                                "Invalid expression:",
                            )}
                        </strong>{" "}
                        {errorMessageRawRenderer}
                    </div>
                ) : (
                    <MathJaxWhenReady>{`\\(${immediateValueLatex}\\)`}</MathJaxWhenReady>
                )}
            </div>
        </Ariakit.Popover>
    );
}
