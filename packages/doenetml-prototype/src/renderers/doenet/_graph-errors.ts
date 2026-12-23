import React from "react";

/**
 * Where the errors written in a graph are drawn, as `DoenetViewer` draws
 * them: after the graph, not on or under its board. `register` notes one
 * (and returns what takes it out again), so the graph makes its box,
 * `box`, only while it has errors. Null outside a graph.
 */
export const GraphErrorsContext = React.createContext<{
    box: HTMLElement | null;
    register: () => () => void;
} | null>(null);
