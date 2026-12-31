import { asText } from "./_view-values";

/**
 * The marker a list draws its items with (#3350), as `DoenetViewer`'s
 * `list.tsx` picks it: its `marker` as written (a numbered list's by its
 * first character, `1`, `a`, `A`, `i` or `I`; a bulleted list's `disc`,
 * `circle` or `square`), else the one its `level` takes, the styles cycling
 * as lists nest.
 */
const NUMBERED_BY_LEVEL = [
    "decimal",
    "lower-alpha",
    "lower-roman",
    "upper-alpha",
    "upper-roman",
];
const BULLETS = ["disc", "circle", "square"];

const NUMBERED_BY_MARKER: Record<string, string> = {
    "1": "decimal",
    a: "lower-alpha",
    i: "lower-roman",
    A: "upper-alpha",
    I: "upper-roman",
};

/** The CSS `list-style-type` of a list. */
export function listStyleType(
    numbered: boolean,
    marker: string | undefined,
    level: number | undefined,
): string {
    const m = (asText(marker) ?? "").trim();
    const byLevel = numbered ? NUMBERED_BY_LEVEL : BULLETS;
    if (numbered && m !== "" && NUMBERED_BY_MARKER[m[0]]) {
        return NUMBERED_BY_MARKER[m[0]];
    }
    if (!numbered && BULLETS.includes(m.toLowerCase())) {
        return m.toLowerCase();
    }
    const l = typeof level === "number" && level > 0 ? Math.round(level) : 1;
    return byLevel[(l - 1) % byLevel.length];
}

/** What a list's element sends of its marker. */
export type ListMarkerProps = {
    /** Its `marker` as written; `""` when it has none. */
    marker?: string;
    /** Its level: written, else how deep it is among the lists around it. */
    level?: number;
};
