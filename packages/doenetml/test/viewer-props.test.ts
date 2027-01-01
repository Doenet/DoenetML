/**
 * The editor can mount the prototype's `DoenetML` as its viewer (#3967):
 * `DoenetML` takes every prop the editor hands the viewer it mounts
 * (`EditorEmbeddedViewerProps`), with types that accept what it passes.
 *
 * Checked by the type checker, not when the test runs: the test project's
 * `tsc --noEmit` (`npm run typecheck`, which CI runs) fails if a prop the
 * editor passes is missing from `DoenetMLProps` or typed narrower than
 * the editor's. `@doenet/doenetml-legacy` resolves to its built `dist`.
 */
import type React from "react";
import { describe, expectTypeOf, it } from "vitest";
import type { EditorEmbeddedViewerProps } from "@doenet/doenetml-editor";
import type { DoenetML, DoenetMLProps } from "../src/DoenetML";

describe("DoenetML as the editor's viewer", () => {
    it("is a viewer component the editor can mount", () => {
        // What a host passes as the editor's `viewerComponent`.
        expectTypeOf<typeof DoenetML>().toExtend<
            React.ComponentType<EditorEmbeddedViewerProps>
        >();
        expectTypeOf<React.FC<DoenetMLProps>>().toExtend<
            React.FC<EditorEmbeddedViewerProps>
        >();
        // The same, as the props: what the editor passes, `DoenetML` takes.
        expectTypeOf<EditorEmbeddedViewerProps>().toExtend<DoenetMLProps>();
    });
});
