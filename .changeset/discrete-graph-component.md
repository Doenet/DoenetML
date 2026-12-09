---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

New `<discreteGraph>` component for graph theory: vertices joined by edges, drawn inside a `<graph>`. Give `vertices`, `edges` (by vertex number or `vertexLabels`), and optional `weights` and `directed`, or an adjacency `<matrix>` child, including `$m` of a `<matrixInput>` that students type. Without positions, vertices go around a circle. With `editable`, students click two vertices to add or remove an edge, click an empty spot to add a vertex, press Delete to remove one, and can be reset. Grade with `degrees`, `numEdges`, `isConnected`, `isTree`, `isBipartite`, `totalWeight` and similar properties. Authors are warned about edges that don't join two different vertices.
