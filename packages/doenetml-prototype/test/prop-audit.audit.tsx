// @vitest-environment jsdom
/**
 * Nothing an author writes is silently missing on screen (the exit's
 * criterion 2): every prop the cells view sends a renderer is read by it,
 * and every element it sends has a renderer, unless `prop-audit.allowlist.ts`
 * says why not.
 *
 * Each case of the spec corpus (`docs/principles`, `docs/tags`) is loaded on
 * the cells core and drawn once in jsdom, each element's `props` behind a
 * Proxy that records what its renderer reads while it draws. Then every
 * schema tag is drawn alone, as text, for elements with no renderer. A
 * prop that is only copied by a spread (`...labelProps`, `{...defaults,
 * ...props}`) counts as read: what happens to the copy can't be seen here.
 *
 * It fails on:
 * - a prop sent and never read that the allowlist doesn't name;
 * - an allowlisted prop that is no longer unread (a fix landed, or it is
 *   no longer sent): remove its entry;
 * - an element drawn as text with no renderer that the allowlist doesn't
 *   name.
 *
 * Slow (minutes), so it is its own project: `npm run test:prop-audit`.
 * `AUDIT_WRITE=<file>` writes what it found there as JSON, to draft entries.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { beforeAll, expect, test, vi } from "vitest";
import YAML from "yaml";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import {
    Element,
    loadAllLazyRenderers,
    loadGraphRenderers,
} from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";
import { NO_RENDERER, UNREAD } from "./prop-audit.allowlist";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has neither; the visibility sensor and some renderers watch with
// them.
for (const name of ["IntersectionObserver", "ResizeObserver"]) {
    (globalThis as any)[name] ??= class {
        observe() {}
        unobserve() {}
        disconnect() {}
    };
}

const repo = resolve(__dirname, "../../..");

type Case = { where: string; source: string };

/** Every `yaml case` of the spec with its DoenetML. */
function specCases(): Case[] {
    const out: Case[] = [];
    for (const dir of ["docs/principles", "docs/tags"]) {
        for (const file of readdirSync(resolve(repo, dir))) {
            if (!file.endsWith(".md")) continue;
            const text = readFileSync(resolve(repo, dir, file), "utf8");
            for (const m of text.matchAll(/^```yaml case\n([\s\S]*?)^```/gm)) {
                let parsed: any;
                try {
                    parsed = YAML.parse(m[1]);
                } catch {
                    continue;
                }
                if (typeof parsed?.doenetML === "string") {
                    out.push({
                        where: `${dir}/${file}: ${parsed.name}`,
                        source: parsed.doenetML,
                    });
                }
            }
        }
    }
    return out;
}

/** Every tag of the schema, alone. */
function everyTag(): Case[] {
    const schema = JSON.parse(
        readFileSync(
            resolve(
                repo,
                "packages/static-assets/src/generated/doenet-schema.json",
            ),
            "utf8",
        ),
    ).elements as { name: string }[];
    return schema.map(({ name }) => ({
        where: `<${name}/>`,
        source: `<${name}/>`,
    }));
}

beforeAll(async () => {
    await loadAllLazyRenderers();
    await loadGraphRenderers();
    await initCellsCore(
        readFileSync(
            resolve(repo, "packages/cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

test("the cells view sends no prop or element its renderers ignore", async () => {
    /** `component.prop` → where it was first sent. */
    const sent = new Map<string, string>();
    const read = new Set<string>();
    /** A component drawn as text with no renderer → where. */
    const noRenderer = new Map<string, string>();
    let recording = false;
    let where = "";

    vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation((message: unknown) => {
        // A miss in a graph is the spec's ("text, a paragraph or a section
        // in a graph isn't drawn, with a warning"); only text counts.
        const m =
            /^No component for element <([^>]*)> satisfying constraint "text"$/.exec(
                String(message),
            );
        if (m && !noRenderer.has(m[1])) noRenderer.set(m[1], where);
    });

    for (const c of [...specCases(), ...everyTag()]) {
        where = c.where;
        let bridge: any;
        try {
            bridge = await loadCellsDocument(
                normalizeDocumentDast(lezerToDast(c.source)),
            );
        } catch {
            // A source the core refuses is its own spec case's business.
            continue;
        }
        const flat = bridge.flatDast();
        for (const e of flat.elements) {
            const props = e?.type === "element" ? e.data?.props : undefined;
            if (!props || typeof props !== "object") continue;
            const name: string = e.name;
            for (const key of Object.keys(props)) {
                const k = `${name}.${key}`;
                if (!sent.has(k)) sent.set(k, where);
            }
            e.data.props = new Proxy(props, {
                get(target, key, receiver) {
                    if (recording && typeof key === "string") {
                        read.add(`${name}.${key}`);
                    }
                    return Reflect.get(target, key, receiver);
                },
                has(target, key) {
                    if (recording && typeof key === "string") {
                        read.add(`${name}.${key}`);
                    }
                    return Reflect.has(target, key);
                },
            });
        }
        // Dispatched before recording starts: the store freezes what it is
        // given, which reads every prop.
        const store = createDoenetStore();
        const pageStore = {
            ...store,
            // A page in a browser, so inputs are drawn as a reader sees them.
            getState: () => {
                const state = store.getState();
                return {
                    ...state,
                    global: { ...state.global, renderingOnServer: false },
                };
            },
        };
        store.dispatch(_dastReducerActions._setFlatDastRoot(flat));
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        recording = true;
        await act(async () => {
            root.render(
                <Provider store={pageStore as any}>
                    {flat.children
                        .filter(
                            (child: any) =>
                                typeof child === "object" && "id" in child,
                        )
                        .map((child: any) => (
                            <Element
                                key={child.id}
                                id={child.id}
                                ancestors=""
                                annotation="original"
                            />
                        ))}
                </Provider>,
            );
        });
        // What an effect reads once the first draw is on the page.
        await act(async () => {
            await new Promise((r) => setTimeout(r, 0));
        });
        recording = false;
        await act(async () => root.unmount());
        container.remove();
    }

    const unread = [...sent.keys()].filter((k) => !read.has(k)).sort();
    if (process.env.AUDIT_WRITE) {
        writeFileSync(
            process.env.AUDIT_WRITE,
            JSON.stringify(
                {
                    unread: Object.fromEntries(
                        unread.map((k) => [k, sent.get(k)]),
                    ),
                    noRenderer: Object.fromEntries(noRenderer),
                },
                null,
                1,
            ),
        );
    }

    const newUnread = unread
        .filter((k) => !(k in UNREAD))
        .map((k) => `${k} (first sent in ${sent.get(k)})`);
    // An entry that is no longer unread: read now (a fix landed), or no
    // longer sent at all.
    const unreadNow = new Set(unread);
    const stale = Object.keys(UNREAD)
        .filter((k) => !unreadNow.has(k))
        .map((k) => `${k} (${read.has(k) ? "read now" : "not sent"})`);
    const newMissing = [...noRenderer.keys()]
        .filter((k) => !(k in NO_RENDERER))
        .map((k) => `<${k}> (in ${noRenderer.get(k)})`);
    const nowDrawn = Object.keys(NO_RENDERER).filter((k) => !noRenderer.has(k));

    expect(
        newUnread,
        "sent and never read: draw it, or add it to UNREAD with the reason",
    ).toEqual([]);
    expect(
        stale,
        "no longer unread: remove these from UNREAD in prop-audit.allowlist.ts",
    ).toEqual([]);
    expect(
        newMissing,
        "drawn as text with no renderer: add one, or add it to NO_RENDERER with the reason",
    ).toEqual([]);
    expect(
        nowDrawn,
        "drawn now, or not sent: remove these from NO_RENDERER in prop-audit.allowlist.ts",
    ).toEqual([]);
});
