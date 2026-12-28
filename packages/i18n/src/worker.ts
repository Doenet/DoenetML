/**
 * What a worker needs to render catalogs it was sent, without the rest of
 * this package: no locale loaders (`load.ts`, whose dynamic imports reach
 * every locale and which a single-file worker build inlines whole) and no
 * bundled English (`catalogs.ts`'s 300 kB, mostly diagnostics). The cells
 * worker renders the document's words with it (#2945): the host sends the
 * catalogs as `LocaleData.resources`, and each word carries its English.
 *
 * `FluentBundle` and `FluentResource` are re-exported so that the worker
 * formats with the same Fluent this package bundles and declares.
 */
export { FluentBundle, FluentResource } from "@fluent/bundle";
export { formatDecimalString, intlLocale } from "./intl";
export {
    negotiateLocales,
    normalizeLocaleTag,
    resolveDocumentLocale,
} from "./negotiate";
export type { LocaleData } from "./localeData";
export type { Translator, TranslationArgs } from "./translator";
