/**
 * MathJax's output taken out of the tab order, as `DoenetViewer`'s
 * renderers do (`Viewer/renderers/utils/useMathJaxOutOfTabOrder.ts`): math
 * a keyboard user can't act on (a label kept out of sight in an
 * expression's slot, a disclosure button's title) gets no tab stop. Another
 * viewer, the prototype's among them, imports it from here
 * (`@doenet/doenetml/mathjax-tab-order.js`) so both behave alike.
 */
export { useMathJaxOutOfTabOrder } from "./Viewer/renderers/utils/useMathJaxOutOfTabOrder";
