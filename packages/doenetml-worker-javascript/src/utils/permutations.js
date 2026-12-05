/**
 * Whether a component shuffles its items: the `shuffleOrder` primitive, which
 * for `<parsons>` and `<matching>` (unlike `<choiceInput>`) defaults to true
 * when absent.
 */
export function shufflesOrder(serializedComponent) {
    const primitive = serializedComponent.attributes?.shuffleOrder?.primitive;
    return primitive === undefined ? true : Boolean(primitive.value);
}

/**
 * The `index`-th permutation of `values`, counting from 1, computed directly
 * from the index rather than by enumerating every permutation before it:
 * there are n! of them.
 */
export function permutationAtIndex(values, index) {
    const remaining = [...values];
    const factorials = [1];
    for (let i = 1; i <= remaining.length; i++) {
        factorials[i] = factorials[i - 1] * i;
    }

    const permutation = [];
    let k = index - 1;
    for (let n = remaining.length; n > 0; n--) {
        const pick = Math.floor(k / factorials[n - 1]);
        k -= pick * factorials[n - 1];
        permutation.push(remaining.splice(pick, 1)[0]);
    }
    return permutation;
}
