/**
 * Convert a size type to a CSS size string: in the `unit` the core names
 * (`em`, a multiple of the font size), else in pixels where it is absolute,
 * else as a percentage.
 */
export function sizeToCSS(size?: {
    size: string | number;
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
