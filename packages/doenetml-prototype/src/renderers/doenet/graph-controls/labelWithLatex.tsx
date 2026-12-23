import type React from "react";
import { processLabelWithMath } from "../_labeled-input";

/**
 * A label as plain text, or with its math typeset, as `DoenetViewer`'s graph
 * controls draw it (`renderLabelWithLatex`).
 */
export function renderLabelWithLatex({
    label,
    labelHasLatex,
}: {
    label: string;
    labelHasLatex: boolean;
}): React.ReactNode {
    return processLabelWithMath(label, labelHasLatex);
}

/**
 * A label for assistive technologies: a LaTeX label is read as `fallback`,
 * so a slider's aria label doesn't announce raw TeX.
 */
export function accessibleLabelText({
    label,
    labelHasLatex,
    fallback,
}: {
    label: string;
    labelHasLatex: boolean;
    fallback: string;
}): string {
    const trimmed = label.trim();
    if (!trimmed) {
        return fallback;
    }
    return labelHasLatex ? fallback : trimmed;
}

/**
 * A control card's two labels for a shape: its name for assistive
 * technologies (`accessibleLabelText`) and its heading, its label with its
 * math typeset, else `fallback` (the shape's kind and number).
 */
export function cardLabels(
    shape: { label: string; labelHasLatex: boolean },
    fallback: string,
): { labelForAria: string; labelForDisplay: React.ReactNode } {
    return {
        labelForAria: accessibleLabelText({ ...shape, fallback }),
        labelForDisplay: shape.label.trim()
            ? renderLabelWithLatex(shape)
            : fallback,
    };
}
