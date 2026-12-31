import React from "react";

/**
 * Whether a control is drawn on a graph's board (`inGraphControl`), where
 * DoenetViewer draws an input as JSXGraph does: one line, sized in pixels.
 * Its own module, so a control reads it without loading the graph's.
 */
export const OnBoardContext = React.createContext(false);
