import React from "react";
import { DoenetViewer } from "../../../src/index";
import {
    ExternalVirtualKeyboard,
    IFRAME_KEYS_PROTOCOL_TIMEOUT_MS,
} from "../../../../virtual-keyboard/src/virtual-keyboard";
import {
    CONTENT_TIMEOUT,
    STANDALONE_BLOB_URL,
    STANDALONE_CSS_BLOB_URL,
} from "./helpers";

/**
 * The page's keyboard tray holds its keys, and the MathJax that typesets
 * them, for the iframe's viewer (`holdKeysForIframe`, the keys protocol):
 *
 * - a bundle that doesn't speak the protocol (version 0.7 of
 *   `@doenet/standalone`) has them drawn as soon as it has loaded, before its
 *   document renders, without the tray being opened;
 * - this version's, which does, has them drawn once its document has
 *   a math input, and otherwise only when the reader opens the tray; the
 *   page then loads no MathJax until that opening, and the tray slides in
 *   with its keys typeset, never as raw TeX.
 *
 * `ExternalVirtualKeyboard` on its own, as an older wrapper or another host
 * uses it, never holds its keys.
 *
 * The tests share the page, so the one that reads the page's MathJax as not
 * loaded runs first.
 */
const thisBundle = {
    standaloneUrl: STANDALONE_BLOB_URL,
    cssUrl: STANDALONE_CSS_BLOB_URL,
};

/** This version's bundle without the global that says it speaks the protocol,
 * as version 0.7's has none. */
const bundleWithoutProtocol = {
    standaloneUrl: URL.createObjectURL(
        new Blob(
            [
                `import ${JSON.stringify(STANDALONE_BLOB_URL)};\n`,
                "delete window.doenetKeyboardKeys;\n",
            ],
            { type: "application/javascript" },
        ),
    ),
    cssUrl: STANDALONE_CSS_BLOB_URL,
};

/** The text of the body of the viewer's iframe. */
function frameBody() {
    return cy
        .get("iframe")
        .its("0.contentDocument.body", { timeout: CONTENT_TIMEOUT })
        .should("not.be.empty")
        .then((body) => cy.wrap(body, { timeout: CONTENT_TIMEOUT }));
}

const keys = () => cy.get("#virtual-keyboard-tray .key.math");

/** A tray holding its keys for an iframe that never says which bundle it
 * runs. */
function SilentIframe() {
    const ref = React.useRef<HTMLIFrameElement>(null);
    return (
        <div>
            <ExternalVirtualKeyboard ownerRef={ref} holdKeysForIframe />
            <iframe ref={ref} srcDoc="<p>a silent iframe</p>" title="x" />
        </div>
    );
}

describe("The page's keyboard tray and the iframe's keys protocol", () => {
    it("without a math input, the keys wait for the opening", () => {
        cy.mount(
            <DoenetViewer
                doenetML={`<p>No math input here: <number>2+3</number>.</p>`}
                {...thisBundle}
            />,
        );
        frameBody().should("contain.text", "No math input here: 5.");
        // Give a late `wanted` the time to arrive before reading its absence.
        cy.wait(1000);
        cy.get("#virtual-keyboard-tray .key").should("not.exist");
        cy.window().its("MathJax").should("be.undefined");

        // Every frame from the press: an open tray never shows raw TeX.
        cy.window().then((win) => {
            const frames: string[][] = [];
            (win as any).__rawKeyFrames = frames;
            const t0 = win.performance.now();
            const tick = () => {
                const tray = win.document.querySelector(
                    "#virtual-keyboard-tray.open",
                );
                if (tray) {
                    const raw = [...tray.querySelectorAll(".key.math")].filter(
                        (key) => !key.querySelector("mjx-container"),
                    );
                    if (raw.length > 0) {
                        frames.push(raw.map((key) => key.textContent ?? ""));
                    }
                }
                if (win.performance.now() - t0 < 4000) {
                    win.requestAnimationFrame(tick);
                } else {
                    (win as any).__rawKeyWatchDone = true;
                }
            };
            win.requestAnimationFrame(tick);
        });
        cy.get(".open-keyboard-button").click();
        cy.get("#virtual-keyboard-tray", { timeout: 10_000 }).should(
            "have.class",
            "open",
        );
        keys()
            .should("have.length.greaterThan", 10)
            .each((key) => cy.wrap(key).find("mjx-container").should("exist"));
        cy.window({ timeout: 10_000 }).should(
            "have.property",
            "__rawKeyWatchDone",
        );
        cy.window().then((win) => {
            expect(
                (win as any).__rawKeyFrames,
                "frames of an open tray showing a key as raw TeX",
            ).to.deep.equal([]);
        });
    });

    it("on its own, ExternalVirtualKeyboard draws its keys at once", () => {
        function Harness() {
            const ref = React.useRef<HTMLIFrameElement>(null);
            return (
                <div>
                    <ExternalVirtualKeyboard ownerRef={ref} />
                    <iframe ref={ref} srcDoc="<p>an iframe</p>" title="x" />
                </div>
            );
        }
        cy.mount(<Harness />);
        keys().should("have.length.greaterThan", 10);
        cy.get("#virtual-keyboard-tray").should("not.have.class", "open");
    });

    it("on a bundle that doesn't speak the protocol, the keys are drawn without an opening", () => {
        cy.mount(
            <DoenetViewer
                doenetML={`<p>No math input here: <number>2+3</number>.</p>`}
                {...bundleWithoutProtocol}
            />,
        );
        frameBody().should("contain.text", "No math input here: 5.");
        keys()
            .should("have.length.greaterThan", 10)
            .each((key) => cy.wrap(key).find("mjx-container").should("exist"));
        cy.get("#virtual-keyboard-tray").should("not.have.class", "open");
    });

    it("with a math input, the keys are drawn as it loads", () => {
        cy.mount(
            <DoenetViewer
                doenetML={`<p>Type here: <mathInput name="mi" /></p>`}
                {...thisBundle}
            />,
        );
        frameBody().find("#mi").should("exist");
        keys()
            .should("have.length.greaterThan", 10)
            .each((key) => cy.wrap(key).find("mjx-container").should("exist"));
        cy.get("#virtual-keyboard-tray").should("not.have.class", "open");
    });

    it("with no word from the iframe, the keys are drawn after a timeout", () => {
        cy.clock();
        cy.mount(<SilentIframe />);
        cy.get("#virtual-keyboard-tray .keyboard-container").should("exist");
        cy.get("#virtual-keyboard-tray .key").should("not.exist");
        cy.tick(IFRAME_KEYS_PROTOCOL_TIMEOUT_MS + 100);
        cy.clock().invoke("restore");
        keys()
            .should("have.length.greaterThan", 10)
            .each((key) => cy.wrap(key).find("mjx-container").should("exist"));
        cy.get("#virtual-keyboard-tray").should("not.have.class", "open");
    });

    it("opened before any word from the iframe, the tray draws its keys at once and slides in typeset", () => {
        cy.mount(<SilentIframe />);
        cy.get("#virtual-keyboard-tray .key").should("not.exist");
        cy.window().then((win) => {
            const frames: string[][] = [];
            (win as any).__rawKeyFrames2 = frames;
            const t0 = win.performance.now();
            const tick = () => {
                const tray = win.document.querySelector(
                    "#virtual-keyboard-tray.open",
                );
                if (tray) {
                    const raw = [...tray.querySelectorAll(".key.math")].filter(
                        (key) => !key.querySelector("mjx-container"),
                    );
                    if (raw.length > 0) {
                        frames.push(raw.map((key) => key.textContent ?? ""));
                    }
                }
                if (win.performance.now() - t0 < 3000) {
                    win.requestAnimationFrame(tick);
                } else {
                    (win as any).__rawKeyWatchDone2 = true;
                }
            };
            win.requestAnimationFrame(tick);
        });
        cy.get(".open-keyboard-button").click();
        cy.get("#virtual-keyboard-tray", { timeout: 10_000 }).should(
            "have.class",
            "open",
        );
        keys()
            .should("have.length.greaterThan", 10)
            .each((key) => cy.wrap(key).find("mjx-container").should("exist"));
        cy.window({ timeout: 10_000 }).should(
            "have.property",
            "__rawKeyWatchDone2",
        );
        cy.window().then((win) => {
            expect(
                (win as any).__rawKeyFrames2,
                "frames of an open tray showing a key as raw TeX",
            ).to.deep.equal([]);
        });
    });
});
