import type { ResolvedStyleDefinition } from "@doenet/utils";
import { LabelPosition } from "./graph";

/**
 * Truly universal state-variable shape — present on every JSXgraph-renderable
 * component, labelled or not, draggable or not. Layer, visibility and style.
 */
export interface UnlabeledGraphicalSVs {
    hidden: boolean;
    layer: number;
    selectedStyle: ResolvedStyleDefinition;
    /**
     * For an object drawn as text outside a graph (a point, a vector, a line,
     * an angle): the text and background colors of its container's style,
     * which that text is in, not its own (INHERITANCE-1.5).
     */
    textStyleWhereDrawn?: Pick<
        ResolvedStyleDefinition,
        | "textColor"
        | "textColorDarkMode"
        | "backgroundColor"
        | "backgroundColorDarkMode"
    >;
}

/**
 * The state variables a component that can carry a label adds. Most of them
 * come from `returnLabelStateVariableDefinitions`, which the worker gives every
 * graphical component bar the ones that set `static includeLabels = false` — a
 * field or a pegboard covers the whole viewport, so there is nowhere for a
 * label to sit and it has none of these. `labelPosition` is narrower still:
 * the components that can place their label somewhere declare it for
 * themselves.
 *
 * Split out so that a label-free renderer names the half it does receive
 * ({@link UnlabeledGraphicalSVs}) rather than subtracting the half it does not:
 * a subtraction has to be revisited every time a label state variable is added
 * here, and silently claims the new one until it is.
 */
export interface GraphicalLabelSVs {
    labelForGraph: string;
    labelHasLatex: boolean;
    labelPosition: LabelPosition;
    applyStyleToLabel: boolean;
    maskLabel: boolean;
    /**
     * The text colors the label is drawn in when `applyStyleToLabel` is off:
     * its `<label>` child's style, which is the object's unless the label
     * writes its own `styleNumber` (INHERITANCE-1.5, #2695).
     */
    labelTextStyle?: Pick<
        ResolvedStyleDefinition,
        "textColor" | "textColorDarkMode"
    >;
}

/**
 * The shape of a graphical component that carries a label, which is nearly all
 * of them.
 */
export interface GraphicalSVs
    extends UnlabeledGraphicalSVs, GraphicalLabelSVs {}

/**
 * Control-related state variables present on draggable graphical components
 * (point, line, circle, vector, polygon, etc.) but not on non-draggable ones
 * (angle, region, label).
 *
 * When the controls refactor (`refactor-controls-logic.md`) lands these fields
 * may consolidate into a new shape; per-renderer SVs interfaces only extend
 * this base when the renderer participates in drag/click control logic.
 */
export interface DraggableGraphicalSVs extends GraphicalSVs {
    fixed: boolean;
    fixLocation: boolean;
    draggable: boolean;
}
