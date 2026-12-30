import "./styles/index.css";
// The styles of the buttons, button groups and panel handles the renderers
// draw from `@doenet/ui-components`, which the current viewer imports at its
// root as well (`doenetml.tsx`).
import "@doenet/ui-components/style.css";

export { DoenetML } from "./DoenetML";
// The editors load when first drawn, so a page that only shows documents does
// not parse their stack.
export {
    EditorViewer,
    DoenetEditor,
    EditorViewer,
    type DoenetEditorProps,
    type DoenetEditorHandle,
} from "./editors-lazy";
export { setCellsWorkerUrl, hostProvidedCellsWorkerUrl } from "./global-config";

// The rest of what `@doenet/doenetml` exports (`packages/doenetml/src/index.ts`),
// by the same names, so that when this package takes that name
// (`docs/switch-plan.md`) no host changes an import. `DoenetViewer` is
// `DoenetML`, which takes `DoenetViewer`'s props. `test/exports.test.ts`
// checks that nothing is missing.
export { DoenetML as DoenetViewer } from "./DoenetML";
export type {
    DiagnosticsTabId,
    EditorEmbeddedViewerProps,
} from "@doenet/doenetml-editor";
export {
    getStylePalettes,
    getStylePalette,
    mathjaxConfig,
    cidFromText,
    retrieveTextFileForCid,
    serializedComponentsReplacer,
    serializedComponentsReviver,
    mediaLicenses,
    getMediaLicenseInfo,
    getMediaLicenseDisplay,
    creativeCommonsVersions,
    defaultCreativeCommonsVersion,
} from "@doenet/utils";
export type {
    StylePaletteInfo,
    ResolvedStyleDefinition,
    DiagnosticRecord,
    ErrorRecord,
    WarningRecord,
    ReaderStyleOverrides,
    ReaderStyleValueOverrides,
    MediaLicenseInfo,
    MediaLicenseKind,
    MediaLicenseDisplay,
    CreativeCommonsVersion,
} from "@doenet/utils";
// From the copy of `@doenet/i18n` the viewer reads (`src/i18n.tsx`): loaders
// installed on another copy would not reach it.
export {
    setLocaleLoaders,
    fetchLocaleLoaders,
    type LocaleLoader,
    type LocaleLoaders,
} from "@doenet/i18n";
