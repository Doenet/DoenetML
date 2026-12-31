/**
 * The least and the greatest value of the variable that a function's graph is
 * drawn for: a tenth of the graph past each of its sides, as far as the
 * function's domain, `parMin` to `parMax`, goes. A graph's first bound can be
 * the larger one.
 */
export function functionRange(
    bound1: number,
    bound2: number,
    parMin: number,
    parMax: number,
): [number, number] {
    const low = Math.min(bound1, bound2);
    const high = Math.max(bound1, bound2);
    const margin = (high - low) * 0.1;
    return [Math.max(low - margin, parMin), Math.min(high + margin, parMax)];
}
