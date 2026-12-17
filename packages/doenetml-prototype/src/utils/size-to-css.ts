/**
 * Convert a size type to a CSS size string.
 */
export function sizeToCSS(size?: {
    size: string | number;
    isAbsolute: boolean;
}) {
    let cssSize;

    if (size) {
        cssSize = size.size;
        if (size.isAbsolute) {
            cssSize += "px";
        } else {
            cssSize += "%";
        }
    }
    return cssSize;
}
