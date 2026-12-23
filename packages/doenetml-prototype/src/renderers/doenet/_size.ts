/** A size the core settled: pixels, or a percentage of the line. */
export type Size = { size: number; isAbsolute: boolean };

/** A size as CSS, as `DoenetViewer`'s `sizeToCSS`: none when it is not a
 * number. */
export function sizeToCss(size: Size | null | undefined): string | undefined {
    if (!size || !Number.isFinite(size.size)) return undefined;
    return `${size.size}${size.isAbsolute ? "px" : "%"}`;
}
