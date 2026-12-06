/**
 * Whether a component shuffles its items: the `shuffleOrder` primitive, which
 * for `<parsons>` and `<matching>` (unlike `<choiceInput>`) defaults to true
 * when absent.
 */
export function shufflesOrder(serializedComponent) {
    const primitive = serializedComponent.attributes?.shuffleOrder?.primitive;
    return primitive === undefined ? true : Boolean(primitive.value);
}
