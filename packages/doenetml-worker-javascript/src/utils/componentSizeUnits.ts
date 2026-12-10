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

/** A size as it is read: absolute pixels, or a percentage. */
export type ComponentSizeValue = { size: number; isAbsolute: boolean };

/**
 * How a size is read, the same way whether it is written out or comes from
 * a reference (VALUES-1.1, #1788). `componentSize` is what it is read as: `null`
 * for one it can't read, which is read as if the attribute weren't written
 * (the component's default), and 100% for a percentage past 100%.
 * `reason`, `pastAll` and `em` say why, for the warnings at load
 * (`componentSizesAtLoad.ts`).
 */
export type ComponentSizeReading =
    | {
          ok: true;
          componentSize: ComponentSizeValue;
          /** a percentage past 100%, read as 100% */
          pastAll: boolean;
          /** written in `em`, read as a percentage */
          em: boolean;
          /** the size before a percentage is capped, in pixels or % */
          size: number;
      }
    | {
          ok: false;
          componentSize: null;
          /** no number, a unit it doesn't read, or a negative size */
          reason: "no-number" | "unit" | "negative";
          unit?: string;
      };

/**
 * Read `number` in `unit` (`""` is pixels): a number that isn't finite, a
 * unit it doesn't read and a negative size can't be read; a percentage past
 * 100% is more than the space there is, and is read as 100%.
 */
export function readComponentSize(
    number: unknown,
    unit: string,
): ComponentSizeReading {
    if (typeof number !== "number" || !Number.isFinite(number)) {
        return { ok: false, componentSize: null, reason: "no-number" };
    }
    const factor = componentSizeUnitFactor(unit);
    if (factor === undefined) {
        return { ok: false, componentSize: null, reason: "unit", unit };
    }
    if (number < 0) {
        return { ok: false, componentSize: null, reason: "negative" };
    }
    const size = number * factor;
    const isAbsolute = !unitIsRelative(unit);
    const pastAll = !isAbsolute && size > 100;
    return {
        ok: true,
        componentSize: { size: pastAll ? 100 : size, isAbsolute },
        pastAll,
        em: unit.toLowerCase() === "em",
        size,
    };
}

/**
 * A number, in scientific notation too (`1e2`, as CSS reads `1e2px`), then
 * the unit: an `e` not followed by digits is the unit's (`2em`).
 */
export const COMPONENT_SIZE_TEXT = /^(-?[\d.]+(?:e[+-]?\d+)?)\s*(.*)$/i;

/**
 * Read a size written as text (`50%`, `300 px`, `2 CM`, `1e2px`): a number,
 * then a unit, as {@link readComponentSize}. `value` is trimmed.
 */
export function readComponentSizeText(value: string): ComponentSizeReading {
    const match = value.trim().match(COMPONENT_SIZE_TEXT);
    if (!match) {
        return { ok: false, componentSize: null, reason: "no-number" };
    }
    return readComponentSize(Number(match[1]), match[2].trim());
}
