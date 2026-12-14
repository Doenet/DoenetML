import { filterPositionInfo } from "@doenet/parser";
import type {
    FlatDastRoot,
    FlatDastRootWithErrors,
} from "@doenet/doenetml-worker";

/**
 * Filter out position information from a flat DAST, as a core worker's
 * `returnDast` gives it: its elements may be errors as well as elements.
 */
export function flatDastFilterPositionInfo(
    flatDast: FlatDastRoot | FlatDastRootWithErrors,
): FlatDastRoot {
    return filterPositionInfo(flatDast as any) as any as FlatDastRoot;
}
