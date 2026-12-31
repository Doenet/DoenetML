# @doenet/doenetml-editor

The DoenetML editor (source pane, diagnostics, responses and accessibility
panels, context help, variant picker), and the parts of a DoenetML viewer that
the editor uses as well. It holds no viewer and no core.

It is private: `@doenet/doenetml` and `@doenet/doenetml-legacy` each draw it
around their own viewer, and the published bundles include it.

## Entries

| Import                 | What it is                                                                                                               |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `.`                    | `DoenetEditor`, `EditorViewerLazy` (the editor without its page-level wrappers), `VariantSelect`, and their types         |
| `viewer-utils.js`      | The chrome's language, theme, variants, diagnostics, visibility, `DynamicMath`, the error boundary for a lazy chunk, and `initMathEngine`, which starts the math engine. `@doenet/doenetml-legacy`'s viewer uses it; `@doenet/doenetml`'s takes only the error boundary, its retry and `initMathEngine` |
| `source-navigation.js` | Click-to-navigate between the source and the rendering                                                                   |
| `mathjax-tab-order.js` | `useMathJaxOutOfTabOrder`                                                                                                |
| `style.css`            | The editor's stylesheet, complete: the base styles, `@doenet/ui-components`' and the editor's own. Its fonts are in `fonts/` |
| `styles/*`             | The stylesheets' sources: `DoenetML.css` (fonts and base), `viewer.css` (base), `fonts.css` (Open Sans), `editor.css` (the editor's own), and `renderers/` (the ones both viewers' renderers use) |

## What the package that draws it supplies

`EditorHostProps` (`src/EditorViewer/hostProps.ts`), all required:

- `viewerComponent`: the viewer the document is drawn with. It gets
  `EditorEmbeddedViewerProps`.
- `getLanguageServerCore`: the core the language server runs, as the URL of a
  worker or of the cells core's WebAssembly.
- `doenetmlVersion`: the version the editor's footer shows.

`DoenetEditor` also takes a `frame`, drawn around the editor:
`@doenet/doenetml-legacy` passes the one that mounts its virtual keyboard.

## Building

Every package import is external to this build, `@doenet/*` included, so a
bundle that takes it in holds one copy of each.
