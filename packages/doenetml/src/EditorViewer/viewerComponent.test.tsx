// @vitest-environment jsdom
// (`@doenet/codemirror`, which `EditorViewer` imports, reads `document` as it
// loads; nothing here mounts into a DOM.)
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Provider as ReduxProvider } from "react-redux";
import { describe, expect, it } from "vitest";
import { EditorViewer } from "./EditorViewer";
import type { EditorEmbeddedViewerProps } from "./embeddedViewer";
import { store } from "../state";

/**
 * `viewerComponent` swaps the viewer the editor mounts beside the code (the
 * prototype's viewer, on the cells core, for one). The swapped-in component
 * must be the one rendered, and it must get the props `DocViewer` would.
 * Rendered to static markup, so no effect runs: only the first render's props
 * are seen, which is all this checks.
 */
describe("EditorViewer viewerComponent", () => {
    it("renders the supplied viewer with the editor's viewer props", () => {
        const received: EditorEmbeddedViewerProps[] = [];
        function FakeViewer(props: EditorEmbeddedViewerProps) {
            received.push(props);
            return <div data-test="fake-viewer">{props.doenetML}</div>;
        }

        const html = renderToStaticMarkup(
            <ReduxProvider store={store}>
                <EditorViewer
                    doenetML="<p>hi</p>"
                    activityId="act"
                    prefixForIds="pre-"
                    darkMode="dark"
                    documentLocale="es"
                    viewerComponent={FakeViewer}
                />
            </ReduxProvider>,
        );

        expect(html).toContain('data-test="fake-viewer"');
        expect(received.length).toBeGreaterThan(0);
        const props = received[0];
        expect(props.doenetML).toBe("<p>hi</p>");
        expect(props.activityId).toBe("act");
        expect(props.prefixForIds).toBe("pre-");
        expect(props.darkMode).toBe("dark");
        expect(props.documentLocale).toBe("es");
        expect(props.attemptNumber).toBe(1);
        expect(props.requestedVariantIndex).toBe(1);
        expect(props.flags.readOnly).toBe(false);
        expect(props.flags.allowSaveState).toBe(false);
        expect(props.scrollToSourceOffset).toBeNull();
        for (const callback of [
            "generatedVariantCallback",
            "setDiagnosticsCallback",
            "documentStructureCallback",
            "resolvedUiLocaleCallback",
            "requestScrollTo",
            "onSourcePositionClick",
        ] as const) {
            expect(typeof props[callback], callback).toBe("function");
        }
        // Nothing beyond the declared props: a key in neither list means the
        // type and what the editor passes have drifted.
        expect(Object.keys(props).sort()).toEqual(
            [
                "activityId",
                "answerResponseCounts",
                "attemptNumber",
                "coreStartFailedCallback",
                "darkMode",
                "doenetImagesUrl",
                "doenetML",
                "doenetViewerUrl",
                "documentLocale",
                "documentStructureCallback",
                "fetchExternalDoenetML",
                "flags",
                "generatedVariantCallback",
                "localeResources",
                "onSourcePositionClick",
                "prefixForIds",
                "requestScrollTo",
                "requestedVariantIndex",
                "resolvedUiLocaleCallback",
                "scrollToSourceOffset",
                "setDiagnosticsCallback",
                "showAnswerResponseButton",
                "styleOverrides",
                "uiLocale",
            ].sort(),
        );
    });
});
