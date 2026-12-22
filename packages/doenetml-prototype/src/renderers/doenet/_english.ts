import type { Translator } from "@doenet/i18n";

/**
 * The current viewer's translator, as the copies of its editor's components
 * use it (`useT`), giving each string's English: the fallback each call
 * passes, which it has already filled. The prototype carries no catalog.
 */
const english: Translator = (_key, _args, fallback) => fallback ?? "";

export function useT(): Translator {
    return english;
}
