/**
 * The units a `componentSize` (a `width` or `height`) reads, each with the
 * factor that turns a size in it into pixels, or, for `%` and `em`, into a
 * percentage. `em` is read as a multiple of 100%, not as a size relative to
 * the font (#1788), which is warned of where it is written
 * (`doenet-w0219`).
 */
export const COMPONENT_SIZE_UNITS: Record<string, number> = {
    "": 1,
    px: 1,
    pixel: 1,
    pixels: 1,
    "%": 1,
    em: 100,
    in: 96,
    inch: 96,
    inches: 96,
    pt: 1.333333333333,
    mm: 3.7795296,
    millimeter: 3.7795296,
    millimeters: 3.7795296,
    cm: 37.795296,
    centimeter: 37.795296,
    centimeters: 37.795296,
};

/**
 * The factor of {@link COMPONENT_SIZE_UNITS} for `unit`, read without case
 * (`5 PX` is `5px`): a unit is a keyword in the value, and keywords in
 * attribute values are case-insensitive (D51 decision 3). `undefined` for a
 * unit it doesn't read.
 */
export function componentSizeUnitFactor(unit: string): number | undefined {
    const lower = unit.toLowerCase();
    return Object.hasOwn(COMPONENT_SIZE_UNITS, lower)
        ? COMPONENT_SIZE_UNITS[lower]
        : undefined;
}

/**
 * Whether a size in `unit` is a percentage of the space available (read
 * without case, as {@link componentSizeUnitFactor}).
 */
export function unitIsRelative(unit: string) {
    const lower = unit.toLowerCase();
    return lower === "%" || lower === "em";
}
