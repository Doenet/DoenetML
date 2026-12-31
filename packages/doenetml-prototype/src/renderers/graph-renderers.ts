/**
 * The graph renderers: `<graph>` and what is drawn on its board, with
 * JSXGraph under them. A chunk of its own, loaded the first time a page
 * draws a graph (`loadGraphRenderers` in `renderers.ts`), so a page
 * without one does not fetch JSXGraph.
 */
import { Graph, GraphInGraph } from "./doenet/graph";
import { AngleInGraph } from "./doenet/graph-angle";
import { CircleInGraph } from "./doenet/graph-circle";
import { CobwebPolylineInGraph } from "./doenet/graph-cobweb-polyline";
import { FieldInGraph } from "./doenet/graph-field";
import { ImageInGraph } from "./doenet/graph-image";
import { LegendInGraph } from "./doenet/graph-legend";
import { LineInGraph } from "./doenet/graph-line";
import { LineSegmentInGraph } from "./doenet/graph-line-segment";
import { PegboardInGraph } from "./doenet/graph-pegboard";
import { PointInGraph } from "./doenet/graph-point";
import { PolygonInGraph } from "./doenet/graph-polygon";
import { PolylineInGraph } from "./doenet/graph-polyline";
import { RayInGraph } from "./doenet/graph-ray";
import { RegionInGraph } from "./doenet/graph-region";
import { ValueInGraph } from "./doenet/graph-value";
import { VectorInGraph } from "./doenet/graph-vector";
import { inGraphControl } from "./doenet/in-graph-control";
import { BooleanInput } from "./doenet/boolean-input";
import { Button } from "./doenet/_button";
import { ChoiceInput } from "./doenet/choice-input";
import { MathInput } from "./doenet/math-input";
import { NumberInput } from "./doenet/number-input";
import { PaginatorControls } from "./doenet/paginator";
import { Slider } from "./doenet/slider";
import { TextInput } from "./doenet/text-input";

export const GRAPH_RENDERERS = {
    Graph,
    AngleInGraph,
    CircleInGraph,
    CobwebPolylineInGraph,
    FieldInGraph,
    ImageInGraph,
    LegendInGraph,
    LineInGraph,
    LineSegmentInGraph,
    PegboardInGraph,
    PointInGraph,
    PolygonInGraph,
    PolylineInGraph,
    RayInGraph,
    RegionInGraph,
    ValueInGraph,
    VectorInGraph,
    // A `<label>` the core sends: in a graph a text at its anchor,
    // elsewhere DoenetViewer's span (`./doenet/label`).
    // Inputs and buttons, over the board's corner (see `inGraphControl`).
    GraphInGraph,
    BooleanInputInGraph: inGraphControl(BooleanInput, {
        // Its toggle button (`asToggleButton`); its checkbox is a field.
        dragsByPress: true,
    }),
    ButtonInGraph: inGraphControl(Button, {
        dragsByPress: true,
        moveAction: "moveButton",
    }),
    ChoiceInputInGraph: inGraphControl(ChoiceInput),
    MathInputInGraph: inGraphControl(MathInput),
    NumberInputInGraph: inGraphControl(NumberInput),
    SliderInGraph: inGraphControl(Slider),
    TextInputInGraph: inGraphControl(TextInput),
    PaginatorControlsInGraph: inGraphControl(PaginatorControls),
};

export type GraphRenderers = typeof GRAPH_RENDERERS;
