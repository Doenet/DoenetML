/**
 * Whether an angle of measure `radians` turns clockwise from its first ray
 * to its third: the counterclockwise turn between them is not its measure,
 * and the clockwise one is nearer it. With no third ray to go by, it turns
 * counterclockwise.
 */
export function clockwise(
    [x1, y1]: [number, number],
    [vx, vy]: [number, number],
    third: [number, number] | undefined,
    radians: number,
): boolean {
    if (
        !third ||
        ![x1, y1, vx, vy, third[0], third[1], radians].every(Number.isFinite)
    ) {
        return false;
    }
    const [x3, y3] = third;
    if ((x3 === vx && y3 === vy) || (x1 === vx && y1 === vy)) {
        return false;
    }
    const turn =
        (Math.atan2(y3 - vy, x3 - vx) -
            Math.atan2(y1 - vy, x1 - vx) +
            4 * Math.PI) %
        (2 * Math.PI);
    return Math.abs(2 * Math.PI - turn - radians) < Math.abs(turn - radians);
}
