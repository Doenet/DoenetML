/**
 * The prototype's UI strings, from `@doenet/i18n`'s `chrome` catalogs in the
 * host's `uiLocale`, as `DoenetViewer`'s (`packages/doenetml-editor/src/utils/i18n.tsx`):
 * a renderer calls `useT()` and then `t(…)` with a
 * literal key, which `npm run lint:i18n` checks against the catalogs.
 *
 * `@doenet/i18n` is external to the editor's build (`@doenet/doenetml-editor`)
 * and this package's bundles both, so it holds one copy, as
 * `npm run check:i18n-instances` requires.
 */
import {
    type DiagnosticPolicy,
    withDiagnosticPolicy,
} from "./diagnostic-fallback";
import React from "react";
import type { DastElement, DastRoot } from "@doenet/parser";
import { useAppSelector, useAppStore } from "./state/hooks";
import { sendDiagnostics } from "./state/instance";
import {
    CATALOG_NAMESPACES,
    CORE_MESSAGE_ONLY_CODES,
    DEFAULT_LOCALE,
    createDiagnosticFormatter,
    EN_CHROME_TRANSLATOR,
    formatEnglishDiagnostic,
    missingDiagnosticArgs,
    stripBidiIsolates,
    createChromeTranslator,
    directionOf,
    loadLocaleResourcesFor,
    localeResourceKey,
    reachableCatalogLocales,
    resolveDocumentLocale,
    resolveUiLocale,
} from "@doenet/i18n";
import type {
    DiagnosticCode,
    DiagnosticFormatter,
    Direction,
    Translator,
} from "@doenet/i18n";

export type { Translator };

type I18nValue = { translate: Translator; locale: string; dir: Direction };

/** English outside a viewer, so a renderer mounted alone reads as before. */
const I18nContext = React.createContext<I18nValue>({
    translate: EN_CHROME_TRANSLATOR,
    locale: DEFAULT_LOCALE,
    dir: "ltr",
});

/** English outside a viewer, as `I18nContext`. */
const ContentI18nContext =
    React.createContext<Translator>(EN_CHROME_TRANSLATOR);

/**
 * The chrome catalogs in the document's language, for a control the core
 * writes part of, as `DoenetViewer`'s `useContentT`: the check-work button,
 * whose resting label (`submitLabel`) is the document's word, so the rest
 * of what it says answers to the same language. Bind it as `tContent` and
 * reach its keys through a helper whose parameter is named `t`, so that
 * `lint:i18n` sees them.
 */
export function useContentT(): Translator {
    return React.useContext(ContentI18nContext);
}

/** English, left to right, outside a viewer. */
const ContentLocaleContext = React.createContext<{
    locale: string;
    dir: Direction;
}>({ locale: DEFAULT_LOCALE, dir: "ltr" });

/**
 * The document's language and direction, as `DocViewer` writes them on
 * `div.doenet-viewer` (#2930): the authored `<document lang>`,
 * canonicalised, else `documentLocale`, else English.
 */
export function useContentLocale(): { locale: string; dir: Direction } {
    return React.useContext(ContentLocaleContext);
}

/**
 * `lang` and `dir` for a piece of chrome inside the document, as
 * `DoenetViewer`'s `useChromeLangDir`: the chrome's, where its direction
 * differs from the document's (which `div.doenet-viewer` declares), and
 * otherwise nothing, so spreading it adds no attribute.
 */
export function useChromeLangDir(): { lang?: string; dir?: Direction } {
    const chrome = React.useContext(I18nContext);
    const content = React.useContext(ContentLocaleContext);
    return React.useMemo(
        () =>
            chrome.dir === content.dir
                ? {}
                : { lang: chrome.locale, dir: chrome.dir },
        [chrome.locale, chrome.dir, content.dir],
    );
}

/** The chrome translator in effect. */
export function useT(): Translator {
    return React.useContext(I18nContext).translate;
}

/**
 * What decides a coded diagnostic's words (`./diagnostic-fallback`): the
 * core's `message` unless the reader's locale has its own entry, true of
 * the cells core's situation, with every value it names sent.
 */
export const DIAGNOSTIC_POLICY: DiagnosticPolicy = {
    english: (d) =>
        formatEnglishDiagnostic(d.code as DiagnosticCode, d.args ?? undefined),
    strip: stripBidiIsolates,
    messageOnly: CORE_MESSAGE_ONLY_CODES,
    missing: (d) => missingDiagnosticArgs(d.code ?? "", d.args),
};

/** A diagnostic's message in the chrome's language, by its code, as the
 * host's diagnostics are (#3997, #1568), where `DIAGNOSTIC_POLICY` allows;
 * else the core's own message. */
export function useFormatDiagnostic(): DiagnosticFormatter {
    const { translate, locale } = React.useContext(I18nContext);
    return React.useMemo(
        () =>
            withDiagnosticPolicy(
                createDiagnosticFormatter(translate, locale),
                DIAGNOSTIC_POLICY,
            ),
        [translate, locale],
    );
}

/** The chrome's resolved locale and writing direction. */
export function useUiLocale(): { locale: string; dir: Direction } {
    const { locale, dir } = React.useContext(I18nContext);
    return { locale, dir };
}

/**
 * The catalogs for `locales`: the host's, and what `@doenet/i18n` can load
 * for the others, as `DoenetViewer`'s `useLocaleCatalogs`. The host's map is
 * returned as it is until something loads, and its entries win.
 */
export function useLocaleCatalogs(
    locales: (string | null | undefined)[],
    hostResources?: Record<string, string> | null,
): Record<string, string> | null | undefined {
    const [loaded, setLoaded] = React.useState<Record<string, string>>({});
    const hostKey = localeResourceKey(hostResources);
    const wantedKey = [...new Set(locales.filter(Boolean))].sort().join(",");

    React.useEffect(() => {
        let cancelled = false;
        loadLocaleResourcesFor(locales, CATALOG_NAMESPACES, {
            available: Object.keys(hostResources ?? {}),
        })
            .then((resources) => {
                if (cancelled || Object.keys(resources).length === 0) return;
                setLoaded((previous) => {
                    const next = { ...previous, ...resources };
                    return localeResourceKey(next) ===
                        localeResourceKey(previous)
                        ? previous
                        : next;
                });
            })
            .catch(() => {
                // A catalog that cannot be fetched leaves English.
            });
        return () => {
            cancelled = true;
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [wantedKey, hostKey]);

    return React.useMemo(() => {
        if (Object.keys(loaded).length === 0) return hostResources;
        return { ...loaded, ...hostResources };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [loaded, hostKey]);
}

/**
 * The catalogs on hand for the content's language (`DocumentI18nProvider`):
 * what the core is handed to render the document's words with, as
 * `DocViewer` hands its core `availableCatalogs`. `undefined` when there
 * are none, so the host's `localeResources` alone go to the core.
 */
export { directionOf, localeResourceKey };

export const ContentCatalogsContext = React.createContext<
    Record<string, string> | undefined
>(undefined);

/**
 * The catalogs among `catalogs` that `contentLocales` reach, as
 * `DocViewer`'s `contentCatalogsOnHand`: only the content's, so a change of
 * the chrome's language does not reload the document, and not English's.
 */
export function contentCatalogsOf(
    contentLocales: string | string[],
    catalogs: Record<string, string> | null | undefined,
): Record<string, string> | undefined {
    // English is the core's own, so its catalog adds nothing, and would
    // reload every English document when it arrived.
    const reachable = reachableCatalogLocales(
        [contentLocales].flat(),
        catalogs,
    ).filter((tag) => tag !== DEFAULT_LOCALE);
    if (reachable.length === 0 || !catalogs) return undefined;
    return Object.fromEntries(reachable.map((tag) => [tag, catalogs[tag]]));
}

/**
 * The chrome's locale from the host's props, as `DoenetViewer`'s: `uiLocale`,
 * else the document's language (`documentLocale`, else English).
 */
export function resolveHostUiLocale(
    uiLocale: string | null | undefined,
    documentLocale: string | null | undefined,
): string {
    return resolveUiLocale(
        uiLocale,
        resolveDocumentLocale(undefined, documentLocale),
    );
}

/** Builds the translator for `locale` from `resources`, and publishes it. */
export function I18nProvider({
    locale,
    resources,
    children,
}: React.PropsWithChildren<{
    locale: string;
    resources?: Record<string, string> | null;
}>) {
    const value = useChromeI18n(locale, resources);
    return (
        <I18nContext.Provider value={value}>{children}</I18nContext.Provider>
    );
}

/** The translator and direction for `locale`, kept while the catalogs'
 * locales stay the same. */
export function useChromeI18n(
    locale: string,
    resources?: Record<string, string> | null,
): I18nValue {
    const resourceKey = localeResourceKey(resources);
    return React.useMemo(
        () => ({
            translate: createChromeTranslator(locale, resources),
            locale,
            dir: directionOf(locale),
        }),
        // eslint-disable-next-line react-hooks/exhaustive-deps
        [locale, resourceKey],
    );
}

/** The root `<document>`'s `lang`, read as the cells bridge reads it
 * (`documentLang` in `doenetml-core/src/cells/bridge/words.ts`). */
export function authoredDocumentLang(dast: DastRoot): string | undefined {
    const document = dast.children.find(
        (child) => child.type === "element" && child.name === "document",
    );
    return document?.type === "element" ? authoredLang(document) : undefined;
}

/** The languages every `<document>` of `dast` writes, those inside another
 * too (#5574), in order, joined by commas: a string stays the same from one
 * render to the next. */
function documentLangs(dast: DastRoot): string {
    const langs = new Set<string>();
    const visit = (node: DastRoot | DastElement) => {
        for (const child of node.children) {
            if (child.type !== "element") continue;
            const lang =
                child.name === "document" ? authoredLang(child) : undefined;
            if (lang !== undefined)
                langs.add(resolveDocumentLocale(lang, undefined));
            visit(child);
        }
    };
    visit(dast);
    return [...langs].join(",");
}

/** A `<document>`'s `lang`: one text child, its name in any case. */
function authoredLang(document: DastElement): string | undefined {
    const attributes = document.attributes ?? {};
    const name = Object.keys(attributes).find(
        (n) => n.toLowerCase() === "lang",
    );
    const children = name === undefined ? [] : attributes[name].children;
    if (children.length !== 1 || children[0].type !== "text") {
        return undefined;
    }
    return children[0].value.trim() || undefined;
}

/**
 * The host's diagnostics in the chrome's language, as `DocViewer` renders
 * them (#3997): the store's instance formats each one sent from now on
 * with `translate`, and those already sent are sent again in a new
 * language, since nothing else would resend them.
 */
function useDiagnosticsLanguage(translate: Translator, locale: string) {
    const store = useAppStore();
    React.useEffect(() => {
        const instance = store.instance;
        instance.formatDiagnostic = createDiagnosticFormatter(
            translate,
            locale,
        );
        const sent = instance.diagnosticsSent;
        if (sent && sent.raw.length > 0) {
            try {
                sendDiagnostics(instance, sent.raw, sent.source);
            } catch (e) {
                console.warn("Error in the host's setDiagnosticsCallback", e);
            }
        }
    }, [store, translate, locale]);
}

/**
 * The translators inside the document, as `DocViewer` nests them: the
 * chrome in `uiLocale`, else the document's language, which is its
 * `<document lang>`, else `documentLocale`; and the document's language
 * for `useContentT`.
 */
export function DocumentI18nProvider({
    uiLocale,
    documentLocale,
    localeResources,
    resolvedUiLocaleCallback,
    children,
}: React.PropsWithChildren<{
    uiLocale?: string | null;
    documentLocale?: string | null;
    localeResources?: Record<string, string> | null;
    /** Called with the chrome's language each time it is resolved anew,
     * as `DocViewer` calls it. */
    resolvedUiLocaleCallback?: (uiLocale: string) => void;
}>) {
    const authored = useAppSelector((state) =>
        authoredDocumentLang(state.dast.dastFromSource),
    );
    const dast = useAppSelector((state) => state.dast.dastFromSource);
    const langsKey = React.useMemo(() => documentLangs(dast), [dast]);
    const contentLocale = resolveDocumentLocale(authored, documentLocale);
    const chromeLocale = resolveUiLocale(uiLocale, contentLocale);
    // The catalogs of the documents in the document too.
    const contentLocales = React.useMemo(
        () => [
            ...new Set([contentLocale, ...langsKey.split(",")].filter(Boolean)),
        ],
        [contentLocale, langsKey],
    );
    const catalogs = useLocaleCatalogs(
        [chromeLocale, ...contentLocales],
        localeResources,
    );
    const contentCatalogsKey = localeResourceKey(
        contentCatalogsOf(contentLocales, catalogs),
    );
    const contentCatalogs = React.useMemo(
        () => contentCatalogsOf(contentLocales, catalogs),
        // eslint-disable-next-line react-hooks/exhaustive-deps
        [contentCatalogsKey],
    );
    const chrome = useChromeI18n(chromeLocale, catalogs);
    const content = useChromeI18n(contentLocale, catalogs);
    const contentLocaleValue = React.useMemo(
        () => ({ locale: content.locale, dir: content.dir }),
        [content.locale, content.dir],
    );
    useDiagnosticsLanguage(chrome.translate, chrome.locale);
    React.useEffect(() => {
        resolvedUiLocaleCallback?.(chromeLocale);
    }, [chromeLocale, resolvedUiLocaleCallback]);
    return (
        <I18nContext.Provider value={chrome}>
            <ContentI18nContext.Provider value={content.translate}>
                <ContentLocaleContext.Provider value={contentLocaleValue}>
                    <ContentCatalogsContext.Provider value={contentCatalogs}>
                        {children}
                    </ContentCatalogsContext.Provider>
                </ContentLocaleContext.Provider>
            </ContentI18nContext.Provider>
        </I18nContext.Provider>
    );
}

/**
 * What is inside a document in another language than the one around it
 * (#5574): the words the viewer writes of the content are in `lang`, as
 * `DocumentI18nProvider` has them in the outermost document's.
 */
export function NestedDocumentI18nProvider({
    lang,
    children,
}: React.PropsWithChildren<{ lang: string }>) {
    const catalogs = React.useContext(ContentCatalogsContext);
    const content = useChromeI18n(lang, catalogs);
    const locale = React.useMemo(
        () => ({ locale: content.locale, dir: content.dir }),
        [content.locale, content.dir],
    );
    return (
        <ContentI18nContext.Provider value={content.translate}>
            <ContentLocaleContext.Provider value={locale}>
                {children}
            </ContentLocaleContext.Provider>
        </ContentI18nContext.Provider>
    );
}
