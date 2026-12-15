/**
 * The one place that decides a component's `styleNumber` when none is written
 * on it or around it (INHERITANCE-1.5, #2695).
 *
 * The default is by tag, wherever the component is: style 1 for a component
 * that draws in a style's line, marker or fill colors (a class that sets
 * `static drawsInStyleColors = true`: graphical objects, charts, buttons),
 * and style 0, the page's text, for everything else.
 *
 * Style 0 draws no graphics, so such a component doesn't inherit it: a 0 set
 * around it stops there, and it takes its own default, 1. (A `styleNumber="0"`
 * written on it is an error at load, `graphicalStyleNumberAtLoad.ts`.)
 */
export const PAGE_TEXT_STYLE = 0;
export const GRAPHICAL_DEFAULT_STYLE = 1;

export function defaultStyleNumber(componentClass: {
    drawsInStyleColors?: boolean;
}): number {
    return componentClass.drawsInStyleColors
        ? GRAPHICAL_DEFAULT_STYLE
        : PAGE_TEXT_STYLE;
}

/**
 * The style numbers a component doesn't inherit from around it
 * (`fallBackIgnoresValues` of its `styleNumber` attribute).
 */
export function styleNumbersNotInherited(componentClass: {
    drawsInStyleColors?: boolean;
}): number[] {
    return componentClass.drawsInStyleColors ? [PAGE_TEXT_STYLE] : [];
}
