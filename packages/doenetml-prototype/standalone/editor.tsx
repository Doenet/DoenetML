/**
 * The standalone bundle's editor (`renderDoenetEditorToContainer` in
 * `./index.tsx`): the prototype's `DoenetEditor`, the legacy editor of
 * `@doenet/doenetml` around the prototype's viewer. A chunk of its own,
 * imported when an editor is first drawn, so a page that only shows
 * documents loads neither `@doenet/doenetml` nor its stylesheet.
 *
 * That stylesheet is a file of its own beside the bundle, scoped to the
 * bundle's containers like `style.css`: a library build puts every
 * stylesheet it imports in `style.css`, whichever chunk imports it, so it
 * is linked from here instead, once a page, and `stylesheetLoaded` settles
 * when it has loaded (or failed to), for the editor to be drawn styled.
 */
import editorStylesheetUrl from "./editor-styles.css?url";
import { DoenetEditor } from "../src/doenet-editor";

const LINK_ATTRIBUTE = "data-doenet-editor-stylesheet";

function linkStylesheet(): Promise<void> {
    if (typeof document === "undefined") return Promise.resolve();
    const href = new URL(editorStylesheetUrl, import.meta.url).href;
    let link = document.querySelector<HTMLLinkElement>(
        `link[${LINK_ATTRIBUTE}]`,
    );
    if (link?.sheet) return Promise.resolve();
    if (!link) {
        link = document.createElement("link");
        link.rel = "stylesheet";
        link.href = href;
        link.setAttribute(LINK_ATTRIBUTE, "");
        document.head.append(link);
    }
    const added = link;
    return new Promise((resolve) => {
        added.addEventListener("load", () => resolve(), { once: true });
        added.addEventListener(
            "error",
            () => {
                console.warn(`Could not load the editor's stylesheet, ${href}`);
                resolve();
            },
            { once: true },
        );
    });
}

export const stylesheetLoaded = linkStylesheet();

export default DoenetEditor;
