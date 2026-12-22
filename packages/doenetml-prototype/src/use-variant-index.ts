import { useRef } from "react";

/**
 * The variant to load, by `DoenetViewer`'s rule (`doenetml.tsx`): a
 * `requestedVariantIndex` rounded to an integer (1 if it is not a finite
 * number), or, with none, one picked at random in 1–1,000,000. A pick is
 * kept until `doenetML`, `activityId`, `userId` or `requestedVariantIndex`
 * changes, so a rerender doesn't draw another variant. The worker itself
 * stays deterministic: given no index, it loads variant 1.
 *
 * A restored state loads at its own saved variant whatever is requested,
 * so a random pick doesn't move a student's work to another variant.
 */
export function useVariantIndex(
    requestedVariantIndex: number | undefined,
    doenetML: string,
    activityId: string | undefined,
    userId: string | undefined,
    random: () => number = Math.random,
): number {
    const propSet = [doenetML, activityId, userId, requestedVariantIndex];
    const last = useRef<{ propSet: unknown[]; index: number } | null>(null);
    if (
        last.current === null ||
        propSet.some((v, i) => v !== last.current!.propSet[i])
    ) {
        const requested =
            requestedVariantIndex ?? Math.floor(random() * 1000000) + 1;
        const index = Math.round(requested);
        last.current = {
            propSet,
            index: Number.isInteger(index) ? index : 1,
        };
    }
    return last.current.index;
}
