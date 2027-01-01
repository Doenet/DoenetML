import me from "math-expressions";

/**
 * The tick labels of a numeric slider, as `DoenetViewer`'s `slider.tsx`
 * picks them (its `generateNumericLabels` for a slider of `from`, `to` and
 * `step`, with no items of its own): every step when the labels fit the
 * track, else ticks at a rounded spacing that does, else only the first.
 * A port, not an import: the old renderer's module draws the old viewer's
 * component, which the prototype doesn't load.
 *
 * Each label's `value` is the index of its step, as the old renderer's
 * range input counts. A rotated label (`rotateTickLabels`) takes 20px,
 * whatever its length, as the old renderer's `findMaxValueWidth` says.
 */
export function sliderLabels(
    from: number,
    to: number,
    step: number,
    inputWidth: number,
    rotated = false,
): { index: number; label: string }[] {
    if (!(step > 0) || !Number.isFinite(from) || !Number.isFinite(to)) {
        return [];
    }
    const numItems = Math.floor((to - from) / step + 1e-10) + 1;
    const firstItem = from;
    const lastItem = from + (numItems - 1) * step;
    const maxAbs = Math.max(Math.abs(firstItem), Math.abs(lastItem));
    let magnitudeOfMaxAbs = Math.round(Math.log(maxAbs) / Math.log(10));
    if (maxAbs === 0) {
        magnitudeOfMaxAbs = 1;
    }
    const roundDecimals = 5 - magnitudeOfMaxAbs;

    const numToTest = Math.min(numItems, 100);
    const dInd = Math.floor(numItems / numToTest);
    const pointsToTest = [
        roundToDecimals(firstItem, roundDecimals),
        roundToDecimals(lastItem, roundDecimals),
    ];
    for (let i = 1; i < numToTest; i++) {
        pointsToTest.push(
            roundToDecimals(from + step * i * dInd, roundDecimals),
        );
    }
    const maxValueWidth = rotated ? 20 : maxLabelWidth(pointsToTest);

    if (inputWidth >= maxValueWidth * numItems) {
        return Array.from({ length: numItems }, (_, index) => ({
            index,
            label: roundToDecimals(
                from + step * index,
                roundDecimals,
            ).toString(),
        }));
    }
    if (inputWidth < maxValueWidth) {
        return [{ index: 0, label: from.toString() }];
    }
    const desiredNumberOfTicks = Math.floor(inputWidth / maxValueWidth);
    const tickSpan = lastItem - firstItem;
    const desiredDTick = tickSpan / (desiredNumberOfTicks + 1);
    const roundDecimalsForTickSpacing = 1 - magnitudeOfMaxAbs;
    const dTick = Math.max(
        roundToDecimals(desiredDTick, roundDecimalsForTickSpacing),
        10 ** -roundDecimalsForTickSpacing,
    );
    const numberOfTicks = Math.floor(tickSpan / dTick) + 1;
    return Array.from(
        { length: numberOfTicks },
        (_, i) => from + dTick * i,
    ).map((x) => ({
        index: Math.round((x - from) / step),
        label: roundToDecimals(x, roundDecimals).toString(),
    }));
}

/**
 * The tick labels of a slider of texts, as `DoenetViewer`'s
 * `generateTextLabels`: each text whole when they fit the track, else its
 * first three letters (the last one whole), else only the first text.
 */
export function textSliderLabels(
    texts: string[],
    inputWidth: number,
    rotated = false,
): { index: number; label: string }[] {
    if (texts.length === 0) {
        return [];
    }
    const maxWidth = rotated ? 20 : maxLabelWidth(texts);
    if (inputWidth >= maxWidth * texts.length) {
        return texts.map((label, index) => ({ index, label }));
    }
    if (inputWidth >= 13 * 3 * texts.length) {
        return texts.map((text, index) => ({
            index,
            label:
                index === texts.length - 1 || text.length < 3
                    ? text
                    : text.slice(0, 3) + "...",
        }));
    }
    return [{ index: 0, label: texts[0] }];
}

/** The widest label's width, at 13px a character, as the old renderer
 * estimates it. */
function maxLabelWidth(points: (number | string)[]) {
    const chars = Math.max(1, ...points.map((p) => p.toString().length));
    return chars * 13;
}

function roundToDecimals(x: number, n: number): number {
    try {
        return me.round_numbers_to_decimals(x, n).tree as number;
    } catch {
        return NaN;
    }
}
