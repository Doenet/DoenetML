// @vitest-environment jsdom
/**
 * A ref to another activity (`<ref to="doenet:abc?x">`) links to the
 * host's `doenetViewerUrl`, in a new tab, and a ref within the document
 * scrolls with the host's `requestScrollTo`, as `DoenetViewer`'s do
 * (#3996). The ref's props are written out here; `cells-prerender` checks
 * that the cells core's view sends them.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { describe, expect, it, vi } from "vitest";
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

function render(
    props: Record<string, unknown>,
    doenetViewerUrl?: string,
    content: React.ReactNode = "x",
) {
    const node = {
        type: "element",
        name: "ref",
        attributes: {},
        children: [],
        data: { id: 3, props: { url: null, targetId: null, ...props } },
    } as any;
    const ref = (
        <Ref node={node} htmlId="r" ancestors="" annotation="original">
            {content}
        </Ref>
    );
    return renderToString(
        <Provider store={store}>
            {doenetViewerUrl ? (
                <HostUrlsProvider value={{ doenetViewerUrl }}>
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

    it("goes to the page's top where its target isn't there, as DoenetViewer's", () => {
        expect(render({ url: null, activityId: "" })).toContain('href="#"');
    });

    it("opens another page in a new tab, and a fragment in this one", () => {
        const html = render({ url: "https://doenet.org", activityId: "" });
        expect(html).toContain('href="https://doenet.org"');
        expect(html).toContain('target="_blank"');
        expect(render({ url: "#n" })).not.toContain("target=");
    });

    it("is a button that can't be pressed when disabled", () => {
        const button = { url: "https://doenet.org", createButton: true };
        expect(render({ ...button, disabled: true })).toContain("disabled");
        expect(render({ ...button, disabled: false })).not.toContain(
            "disabled",
        );
    });

    it("with no content, shows its link text, else its address", () => {
        expect(
            render({ url: "https://doenet.org", linkText: "" }, undefined, []),
        ).toMatch(/>https:\/\/doenet\.org<\/a>/);
        expect(
            render(
                { url: "https://doenet.org", linkText: "Doenet" },
                undefined,
                [],
            ),
        ).toMatch(/>Doenet<\/a>/);
        expect(render({ url: "https://doenet.org", linkText: "" })).toMatch(
            />x<\/a>/,
        );
    });
});

describe("a ref within the document", () => {
    it("asks a host that scrolls for the document to (requestScrollTo)", async () => {
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        const target = document.createElement("p");
        target.id = "doenet-id-5";
        document.body.append(target);
        const container = document.createElement("div");
        document.body.append(container);
        const requestScrollTo = vi.fn();
        const node = {
            type: "element",
            name: "ref",
            attributes: {},
            children: [],
            data: { id: 3, props: { url: null, targetId: 5 } },
        } as any;
        const root = createRoot(container);
        await act(() =>
            root.render(
                <Provider store={store}>
                    <HostUrlsProvider
                        value={{
                            doenetViewerUrl: DEFAULT_DOENET_VIEWER_URL,
                            requestScrollTo,
                        }}
                    >
                        <Ref
                            node={node}
                            htmlId="r"
                            ancestors=""
                            annotation="original"
                        >
                            x
                        </Ref>
                    </HostUrlsProvider>
                </Provider>,
            ),
        );
        const link = container.querySelector("a")!;
        expect(link.getAttribute("href")).toBe("#doenet-id-5");
        const click = new MouseEvent("click", {
            bubbles: true,
            cancelable: true,
        });
        await act(() => link.dispatchEvent(click));
        expect(requestScrollTo).toHaveBeenCalledWith(target.offsetTop);
        expect(click.defaultPrevented).toBe(true);
        act(() => root.unmount());
    });
});

describe("a ref in another ref", () => {
    it.each([{}, { createButton: true }])(
        "is its text, not a link or a button in the outer one's (%o)",
        (props) => {
            const inner = {
                type: "element",
                name: "ref",
                attributes: {},
                children: [],
                data: { id: 4, props: { url: "https://b.org", ...props } },
            } as any;
            const html = render(
                { url: "https://a.org", ...props },
                undefined,
                <Ref
                    node={inner}
                    htmlId="inner"
                    ancestors=""
                    annotation="original"
                >
                    b
                </Ref>,
            );
            expect(html).toContain('<span id="inner">b</span>');
            expect(html.match(/<(a|button)\b/g)).toHaveLength(1);
        },
    );
});
