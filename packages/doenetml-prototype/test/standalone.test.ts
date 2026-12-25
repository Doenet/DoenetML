// @vitest-environment jsdom
/**
 * The prototype's standalone bundle for host pages
 * (`standalone/index.tsx`, `vite.standalone.config.ts`): its stylesheet
 * reaches only the containers it draws into, and it starts the cells core's
 * worker from beside its own script, through a same-origin bootstrap when
 * the script is on another origin. `test-cypress`'s
 * `e2e/prototype/standaloneBundle.cy.js` draws docs examples with the built
 * bundle.
 */
import postcss from "postcss";
import { describe, expect, it, vi } from "vitest";
import { scopeToContainer } from "../standalone/scope-to-container";
import {
    CONTAINER_CLASS,
    cellsWorkerUrlBeside,
    viewerAttributes,
    workerUrlForPage,
} from "../standalone/index";

async function scoped(css: string) {
    return (
        await postcss([scopeToContainer()]).process(css, { from: undefined })
    ).css;
}

describe("the standalone bundle's stylesheet", () => {
    it("reaches only the bundle's containers", async () => {
        expect(CONTAINER_CLASS).toBe("doenet-standalone");
        expect(
            await scoped(
                `*, ::before { box-sizing: border-box }
                 html { line-height: 1.5 }
                 body p { margin: 0 }
                 :root { --x: 1 }
                 a:hover, .doenet-viewer h1 { color: red }`,
            ),
        ).toBe(
            `:where(.doenet-standalone) *, :where(.doenet-standalone) ::before { box-sizing: border-box }
                 .doenet-standalone, :where(#virtual-keyboard-tray) { line-height: 1.5 }
                 .doenet-standalone p { margin: 0 }
                 .doenet-standalone, :where(#virtual-keyboard-tray) { --x: 1 }
                 :where(.doenet-standalone) a:hover, :where(.doenet-standalone) .doenet-viewer h1 { color: red }`,
        );
    });

    it("reaches the keyboard tray, which is drawn in the page's body", async () => {
        expect(
            await scoped(
                `#virtual-keyboard-tray { position: fixed }
                 #virtual-keyboard-tray[data-theme=dark] .key, #virtual-keyboard-tray.open { color: red }
                 #virtual-keyboard-tray-x { color: blue }
                 .virtual-keyboard .key { margin: 0 }`,
            ),
        ).toBe(
            `#virtual-keyboard-tray { position: fixed }
                 #virtual-keyboard-tray[data-theme=dark] .key, #virtual-keyboard-tray.open { color: red }
                 :where(.doenet-standalone, #virtual-keyboard-tray) #virtual-keyboard-tray-x { color: blue }
                 :where(.doenet-standalone, #virtual-keyboard-tray) .virtual-keyboard .key { margin: 0 }`,
        );
    });

    it("leaves keyframes and font faces as they are", async () => {
        const css = `@keyframes spin { from { opacity: 0 } to { opacity: 1 } }
@font-face { font-family: X; src: url(x.woff) }
@media (min-width: 1px) { p { color: blue } }`;
        expect(await scoped(css)).toBe(
            `@keyframes spin { from { opacity: 0 } to { opacity: 1 } }
@font-face { font-family: X; src: url(x.woff) }
@media (min-width: 1px) { :where(.doenet-standalone) p { color: blue } }`,
        );
    });
});

describe("the standalone bundle's worker", () => {
    it("is the cells core's worker beside the script", () => {
        expect(
            cellsWorkerUrlBeside(
                "https://cdn.example/pkg@1/doenet-standalone.js",
            ),
        ).toBe("https://cdn.example/pkg@1/doenetml-worker/cells-worker.js");
        expect(
            cellsWorkerUrlBeside(
                "https://cdn.example/pkg@1/doenet-standalone.js",
                "AbCd1234/cells_wasm_bg.wasm",
            ),
        ).toBe(
            "https://cdn.example/pkg@1/doenetml-worker/AbCd1234/cells_wasm_bg.wasm",
        );
        expect(cellsWorkerUrlBeside(undefined)).toBeNull();
    });

    it("starts on the page's origin as it is, and from another through a bootstrap", async () => {
        const url = "https://site.example/b/doenetml-worker/cells-worker.js";
        expect(workerUrlForPage(url, "https://site.example/page")).toBe(url);
        // jsdom has no blob URLs: record the bootstrap made.
        let made: Blob | undefined;
        const createObjectURL = vi.fn((blob: Blob) => {
            made = blob;
            return "blob:bootstrap";
        });
        vi.stubGlobal("URL", Object.assign(URL, { createObjectURL }));
        expect(workerUrlForPage(url, "https://other.example/page")).toBe(
            "blob:bootstrap",
        );
        expect(await made!.text()).toBe(
            `self.__doenetWorkerScriptUrl = "${url}";\nimportScripts("${url}");\n`,
        );
        vi.unstubAllGlobals();
    });
});

describe("the standalone bundle's container attributes", () => {
    it("sorts them as @doenet/standalone does: viewer props apart from flags", () => {
        expect(
            viewerAttributes({
                addVirtualKeyboard: false,
                mathjaxUrl: "https://host/mathjax.js",
                useExistingMathjax: true,
                documentLocale: "es",
                uiLocale: "fr",
                sendResizeEvents: true,
                showFeedback: false,
                maxNumAttempts: "3",
            }),
        ).toEqual({
            props: {
                addVirtualKeyboard: false,
                mathjaxUrl: "https://host/mathjax.js",
                useExistingMathjax: true,
                documentLocale: "es",
                uiLocale: "fr",
            },
            flags: { showFeedback: false, maxNumAttempts: 3 },
            sendResizeEvents: true,
        });
    });

    it("leaves out the props a container does not set", () => {
        expect(viewerAttributes({ maxNumAttempts: "" })).toEqual({
            props: {},
            flags: { maxNumAttempts: null },
            sendResizeEvents: undefined,
        });
    });
});
