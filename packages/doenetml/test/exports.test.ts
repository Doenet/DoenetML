/**
 * This package exports every name `@doenet/doenetml-legacy` exports
 * (`packages/doenetml-legacy/src/index.ts`), so that when it takes that name
 * (`docs/switch-plan.md`) a host's imports still resolve.
 *
 * Checked by the type checker, not when the test runs (`tsc -p test`, as
 * `viewer-props.test.ts`): `@doenet/doenetml-legacy` resolves to its built `dist`.
 */
import type React from "react";
import { describe, expectTypeOf, it } from "vitest";
import type * as Legacy from "@doenet/doenetml-legacy";
import type * as Prototype from "../src/index";
import type {
    DiagnosticsTabId,
    DoenetEditorHandle,
    EditorEmbeddedViewerProps,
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
    LocaleLoader,
    LocaleLoaders,
} from "../src/index";

describe("the exports @doenet/doenetml-legacy has", () => {
    it("are all exported here", () => {
        // The values (components, functions, constants).
        expectTypeOf<
            Exclude<keyof typeof Legacy, keyof typeof Prototype>
        >().toEqualTypeOf<never>();
    });

    it("include the types, as the same types", () => {
        expectTypeOf<DiagnosticsTabId>().toEqualTypeOf<Legacy.DiagnosticsTabId>();
        expectTypeOf<DoenetEditorHandle>().toEqualTypeOf<Legacy.DoenetEditorHandle>();
        expectTypeOf<EditorEmbeddedViewerProps>().toEqualTypeOf<Legacy.EditorEmbeddedViewerProps>();
        expectTypeOf<StylePaletteInfo>().toEqualTypeOf<Legacy.StylePaletteInfo>();
        expectTypeOf<ResolvedStyleDefinition>().toEqualTypeOf<Legacy.ResolvedStyleDefinition>();
        expectTypeOf<DiagnosticRecord>().toEqualTypeOf<Legacy.DiagnosticRecord>();
        expectTypeOf<ErrorRecord>().toEqualTypeOf<Legacy.ErrorRecord>();
        expectTypeOf<WarningRecord>().toEqualTypeOf<Legacy.WarningRecord>();
        expectTypeOf<ReaderStyleOverrides>().toEqualTypeOf<Legacy.ReaderStyleOverrides>();
        expectTypeOf<ReaderStyleValueOverrides>().toEqualTypeOf<Legacy.ReaderStyleValueOverrides>();
        expectTypeOf<MediaLicenseInfo>().toEqualTypeOf<Legacy.MediaLicenseInfo>();
        expectTypeOf<MediaLicenseKind>().toEqualTypeOf<Legacy.MediaLicenseKind>();
        expectTypeOf<MediaLicenseDisplay>().toEqualTypeOf<Legacy.MediaLicenseDisplay>();
        expectTypeOf<CreativeCommonsVersion>().toEqualTypeOf<Legacy.CreativeCommonsVersion>();
        expectTypeOf<LocaleLoader>().toEqualTypeOf<Legacy.LocaleLoader>();
        expectTypeOf<LocaleLoaders>().toEqualTypeOf<Legacy.LocaleLoaders>();
    });

    it("include a DoenetViewer that takes what the editor passes its viewer", () => {
        expectTypeOf<EditorEmbeddedViewerProps>().toExtend<
            React.ComponentProps<typeof Prototype.DoenetViewer>
        >();
    });
});

describe("DoenetViewer's props", () => {
    it("are all taken by the prototype's DoenetViewer", () => {
        // By name: a host passing any of `DoenetViewer`'s props still
        // compiles. The README's table says which are acted on.
        expectTypeOf<
            Exclude<
                keyof React.ComponentProps<typeof Legacy.DoenetViewer>,
                keyof React.ComponentProps<typeof Prototype.DoenetViewer>
            >
        >().toEqualTypeOf<never>();
    });

    it("include DoenetEditor's, which is the same editor", () => {
        expectTypeOf<
            Exclude<
                keyof React.ComponentProps<typeof Legacy.DoenetEditor>,
                | keyof React.ComponentProps<typeof Prototype.DoenetEditor>
                | "viewerComponent"
            >
        >().toEqualTypeOf<never>();
    });
});
