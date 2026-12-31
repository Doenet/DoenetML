/**
 * MathJax's output taken out of the tab order: math a keyboard user can't act
 * on (a label kept out of sight in an expression's slot, a disclosure
 * button's title) gets no tab stop. Both viewers' renderers use it.
 */
export { useMathJaxOutOfTabOrder } from "./utils/useMathJaxOutOfTabOrder";
