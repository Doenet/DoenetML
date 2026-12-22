// @vitest-environment jsdom
/**
 * A ref to another activity (`<ref to="doenet:abc?x">`) links to the
 * host's `doenetViewerUrl`, in a new tab, as `DoenetViewer`'s does. The
 * cells core's view does not send the activity yet (#3996), so the ref's
 * props are written out here.
 */
import "../src/index";
import React from "react";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { describe, expect, it } from "vitest";
import { Ref } from "../src/renderers/doenet/ref";
import {
    DEFAULT_DOENET_VIEWER_URL,
    HostUrlsProvider,
} from "../src/viewer/host-urls";

const store = {
    getState: () => ({ dast: { flatDastRoot: { elements: [] } } }),
    subscribe: () => () => {},
    dispatch: () => {},
} as any;

function render(props: Record<string, unknown>, doenetViewerUrl?: string) {
    const node = {
        type: "element",
        name: "ref",
        attributes: {},
        children: [],
        data: { id: 3, props: { url: null, targetId: null, ...props } },
    } as any;
    const ref = (
        <Ref node={node} htmlId="r" ancestors="" annotation="original">
            x
        </Ref>
    );
    return renderToString(
        <Provider store={store}>
            {doenetViewerUrl ? (
                <HostUrlsProvider
                    value={{ doenetViewerUrl, doenetImagesUrl: "" }}
                >
                    {ref}
                </HostUrlsProvider>
            ) : (
                ref
            )}
        </Provider>,
    );
}

describe("a ref to another activity", () => {
    it("goes to doenet.org's viewer by default", () => {
        const html = render({
            activityId: "abc",
            activityUrlPostfix: "?cid=d",
        });
        expect(html).toContain(`href="${DEFAULT_DOENET_VIEWER_URL}/abc?cid=d"`);
        expect(html).toContain('target="_blank"');
    });

    it("goes to the host's doenetViewerUrl", () => {
        const html = render(
            { activityId: "abc", activityUrlPostfix: "" },
            "https://example.org/view",
        );
        expect(html).toContain('href="https://example.org/view/abc"');
    });

    it("leaves a web address as it is", () => {
        const html = render({ url: "https://doenet.org", activityId: "" });
        expect(html).toContain('href="https://doenet.org"');
        expect(html).not.toContain("target=");
    });
});
