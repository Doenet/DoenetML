import React from "react";
import { useContentT } from "../../i18n";

/** The text the core sends for a missing value (the bridge's `numberText`). */
export const BLANK_TEXT = "＿";

/**
 * What is missing, drawn as the JS viewer's `_blank` renderer draws it: a
 * `＿` announced as a blank, with the id of the element it stands for.
 */
export function Blank({ id }: { id?: string }) {
    const t = useContentT();
    return (
        <span
            id={id}
            role="img"
            aria-label={t("missing-value-blank", undefined, "blank")}
        >
            <span aria-hidden="true">{BLANK_TEXT}</span>
        </span>
    );
}
