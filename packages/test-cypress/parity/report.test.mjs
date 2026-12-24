import { test } from "node:test";
import assert from "node:assert/strict";
import {
    randomDrawOnly,
    anonWrapperOnly,
    footnoteAriaOnly,
    maskedDiffs,
    asideDepthOnly,
    aggregate,
    coreCrash,
} from "./report.mjs";

const doc = (dom, extra = {}) => ({
    random: true,
    visible: true,
    dom,
    styles: [],
    pixel: { comps: {} },
    ...extra,
});
const line = (side, l, comp = "number") => ({ side, comp, line: l });

test("a different value in the same element is an accepted random draw", () => {
    assert.equal(
        randomDrawOnly(doc([line("old", 'span "8"'), line("new", 'span "3"')])),
        true,
    );
});

test("the same lines in another order are an accepted draw, another name isn't", () => {
    const b = (side, n) =>
        line(
            side,
            `button[aria-label=Move ${n} type=button] "Move"`,
            "matching",
        );
    const t = (side, n) => line(side, `span "${n}"`, "m");
    assert.equal(
        randomDrawOnly(
            doc([
                b("old", "two"),
                b("new", "three"),
                b("old", "three"),
                b("new", "two"),
                line("old", "span", "m"),
                line("new", "span", "m"),
            ]),
        ),
        true,
    );
    assert.equal(randomDrawOnly(doc([b("old", "x²"), b("new", "x^2")])), false);
    assert.equal(randomDrawOnly(doc([t("old", "x"), t("new", "y")])), true);
});

test("a lorem's paragraph is a p in DoenetViewer and a text in cells", () => {
    assert.equal(
        randomDrawOnly(
            doc([
                line("old", 'div.para[role=paragraph] "Lorem ipsum"', "p"),
                line("new", 'div.para[role=paragraph] "Dolor sit"', "text"),
            ]),
        ),
        true,
    );
});

test("not a draw: no random content, an element on one side only, or a style", () => {
    const pair = [line("old", 'span "8"'), line("new", 'span "3"')];
    assert.equal(randomDrawOnly(doc(pair, { random: false })), false);
    assert.equal(randomDrawOnly(doc([line("new", 'span "3"')])), false);
    assert.equal(
        randomDrawOnly(doc([line("old", 'span "8"'), line("new", 'math "3"')])),
        false,
    );
    assert.equal(
        randomDrawOnly(
            doc(pair, {
                styles: [{ comp: "number", sig: "span", prop: "color" }],
            }),
        ),
        false,
    );
});

test("an error box alone doesn't make a draw, and a document already the same isn't one", () => {
    assert.equal(randomDrawOnly(doc([line("new", 'b "Error"', "p")])), false);
    assert.equal(randomDrawOnly(doc([], { visible: false })), false);
});

test("JS-only bare spans with the same text are an accepted anonymous wrapper", () => {
    const w = (dom, extra = {}) =>
        doc(dom, { random: false, textSame: true, ...extra });
    assert.equal(
        anonWrapperOnly(
            w([line("old", "span", "text"), line("old", 'span "a"', "text")]),
        ),
        true,
    );
    assert.equal(
        anonWrapperOnly(w([line("old", "span")], { textSame: false })),
        false,
    );
    assert.equal(anonWrapperOnly(w([line("new", "span")])), false);
    assert.equal(anonWrapperOnly(w([line("old", "span[tabindex=0]")])), false);
    assert.equal(
        anonWrapperOnly(w([line("old", "span"), line("old", "td")])),
        false,
    );
});

test("a footnote button's aria-expanded alone is accepted; other aria isn't", () => {
    const f = (dom) => doc(dom, { random: false });
    const J = line("old", 'button[type=button] "[1]"', "footnote");
    const P = line(
        "new",
        'button[aria-expanded=false type=button] "[1]"',
        "footnote",
    );
    assert.equal(footnoteAriaOnly(f([J, P])), true);
    assert.equal(footnoteAriaOnly(f([P])), false);
    assert.equal(
        footnoteAriaOnly(
            f([
                J,
                line(
                    "new",
                    'button[aria-label=x type=button] "[1]"',
                    "footnote",
                ),
            ]),
        ),
        false,
    );
    assert.equal(
        footnoteAriaOnly(
            f([
                line("old", 'button[type=button] "[1]"', "aside"),
                line(
                    "new",
                    'button[aria-expanded=false type=button] "[1]"',
                    "aside",
                ),
            ]),
        ),
        false,
    );
});

test("a span that only holds an error box is masked with the box; other spans aren't", () => {
    const box = (c) => [
        line("new", "span", c),
        line("new", "div", c),
        line("new", 'div ": invalid attribute"', c),
        line("new", 'b "Error"', c),
        line("new", "br", c),
        line("new", 'em "Found on line 1."', c),
    ];
    assert.deepEqual(maskedDiffs(doc(box("sideBySide"))).dom, []);
    assert.equal(
        maskedDiffs(
            doc([line("new", "span", "sideBySide"), line("new", 'p "x"', "p")]),
        ).dom.length,
        2,
    );
});

test("an aside's heading level is accepted, alone or with a draw; another heading change isn't", () => {
    const h = (side, l) => line(side, l, "aside");
    assert.equal(
        asideDepthOnly(
            doc([h("old", "h4"), h("new", "h3")], { random: false }),
        ),
        true,
    );
    const draw = [
        line("old", 'div.para[role=paragraph] "Lorem a"', "p"),
        line("new", 'div.para[role=paragraph] "Lorem b"', "text"),
    ];
    assert.equal(
        asideDepthOnly(doc([h("old", "h4"), h("new", "h2"), ...draw])),
        true,
    );
    assert.equal(
        asideDepthOnly(
            doc([h("old", "h4"), h("new", "h3"), ...draw], { random: false }),
        ),
        false,
    );
    assert.equal(
        asideDepthOnly(
            doc([h("old", 'h4 "A"'), h("new", 'h3 "B"')], { random: false }),
        ),
        false,
    );
    assert.equal(
        asideDepthOnly(doc([h("old", "h4")], { random: false })),
        false,
    );
    const fs = { comp: "aside", prop: "font-size", old: "16px", new: "20px" };
    assert.equal(
        asideDepthOnly(
            doc([h("old", "h4"), h("new", "h3")], {
                random: false,
                styles: [fs],
            }),
        ),
        true,
    );
    assert.equal(
        asideDepthOnly(
            doc([h("old", "h4"), h("new", "h3")], {
                random: false,
                styles: [{ ...fs, prop: "color" }],
            }),
        ),
        false,
    );
});

test("an aside heading's caret offset follows its font size; another element's doesn't", () => {
    const h = (side, l) => line(side, l, "aside");
    const heads = [h("old", "h4"), h("new", "h3")];
    const caret = {
        comp: "aside",
        sig: "svg.fa-caret-right.svg-inline--fa[aria-hidden=true role=img]",
        prop: "vertical-align",
        old: "-2px",
        new: "-3px",
    };
    assert.equal(
        asideDepthOnly(doc(heads, { random: false, styles: [caret] })),
        true,
    );
    assert.equal(
        asideDepthOnly(
            doc(heads, { random: false, styles: [{ ...caret, sig: "span" }] }),
        ),
        false,
    );
});

test("a document with no visible difference isn't ranked, though its DOM differs", () => {
    const page = {
        bodyFont: "f",
        mathCount: 0,
        unrenderedMath: false,
        height: 100,
    };
    const full = (origin, visible) => ({
        key: origin,
        origin,
        random: false,
        visible,
        visibleAligned: visible,
        textSame: true,
        dom: [line("old", "img[src=a.png]", "image")],
        styles: [],
        pixel: { comps: {} },
        errors: { js: [], prototype: [] },
        page: { js: page, prototype: page },
    });
    const a = aggregate([full("hidden", false), full("shown", true)]);
    const image = a.ranked.find((c) => c.name === "image");
    assert.equal(image.docs, 1);
    assert.equal(image.example, "shown");
});

test("a core panic in the console is a crash, with its location and message", () => {
    const errors = [
        "Failed to load resource: net::ERR_FAILED",
        "panicked at crates/cells-core/src/compile/graph/define.rs:114:27:\ninternal error: entered unreachable code",
        "the cells core trapped: The cells core stopped: panicked at crates/cells-core/src/compile/graph/defi",
    ];
    assert.equal(
        coreCrash(errors),
        "the cells core crashed: panicked at crates/cells-core/src/compile/graph/define.rs:114:27: internal error: entered unreachable code",
    );
    assert.match(
        coreCrash(["the cells core trapped: x"]),
        /^the cells core crashed: the cells core trapped/,
    );
    assert.equal(coreCrash(["Failed to load resource: net::ERR_FAILED"]), null);
    assert.equal(coreCrash([]), null);
});
