/**
 * A size as CSS draws it: `px` when absolute, `%` when not, unless the core
 * names its `unit` (`em`, a multiple of the font size, which is absolute in
 * that it is no share of the space available).
 */
export function sizeToCSS(size?: {
    size: string;
    isAbsolute: boolean;
    unit?: string;
}) {
    let cssSize;

    if (size) {
        cssSize = size.size;
        if (size.unit) {
            cssSize += size.unit;
        } else if (size.isAbsolute) {
            cssSize += "px";
        } else {
            cssSize += "%";
        }
    }
    return cssSize;
}
