/**
 * The PreFigure conversion of a `<graph>` (#2925), shared by every consumer:
 * the JS core's `prefigureXML` state variable, the prototype's renderer and
 * the PreTeXt export. See `README.md`.
 *
 * The converters take a core-independent input (`Descendant`s with
 * `PrefigureStateValues`, and a graph's `GraphDependencyValues`). `cells/`
 * adapts the cells core's view of a graph to that input.
 */
export * from "./types";
export * from "./common";
export * from "./label";
export * from "./style";
export * from "./grid";
export * from "./graph";
export * from "./descendant";
export * from "./formulaUtils";
export * from "./pythonRaise";
export * from "./sections";
export * from "./annotations";
export * from "./refTargets";
export * from "./components/point";
export * from "./components/line";
export * from "./components/vector";
export * from "./components/circle";
export * from "./components/polygon";
export * from "./components/angle";
export * from "./components/curve";
export * from "./components/text";
export * from "./components/field";
export * from "./components/regionBetweenCurves";
export * from "./chart";
export * from "./chart/scale";
export * from "./cells";
