# @doenet/doenetml-prototype

The prototype viewer: renderers driven by flat DAST (elements, element updates
and named actions), from the Rust core, the JavaScript core
(`flatDastFromJS.ts`) or the cells core (`packages/doenetml-worker/src/cells`).
Its `DoenetML` component is meant to take the place of `DoenetViewer`
(`packages/doenetml/src/doenetml.tsx`), so it takes `DoenetViewer`'s props
with the same names and types.

## The host API: `DoenetViewer`'s props

Both hosts in this repository pass every `DoenetViewer` prop through:
`@doenet/doenetml-iframe` (`DoenetViewerIframeProps`) and `@doenet/standalone`
(its `config` and `data-doenet-*` attributes). Which of them doenet.org uses
is not recorded here, since its source is in another repository.

"Yes" means the prototype takes the prop and it works with every core unless
the notes say otherwise. Everything else names the issue that tracks it.

| Prop                                                                                    | Prototype | Notes                                                                                                                                                                                                                                      |
| --------------------------------------------------------------------------------------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `doenetML`                                                                              | Yes       |                                                                                                                                                                                                                                            |
| `flags`                                                                                 | Yes       | The same `DoenetMLFlags`. The cells core takes all of them (#2937); the Rust and JavaScript cores take what `CoreWorker` does.                                                                                                             |
| `activityId`, `docId`, `attemptNumber`                                                  | Yes       | Name the attempt to the core, in its reports, and in the SPLICE messages.                                                                                                                                                                  |
| `userId`                                                                                | Yes       | Only in `SPLICE.requestSolutionView`, as in `DoenetViewer`.                                                                                                                                                                                |
| `requestedVariantIndex`                                                                 | Yes       |                                                                                                                                                                                                                                            |
| `initialState`                                                                          | Yes       | Cells core: its own reports only; another core's or release's is refused and the document loads fresh (#2940). The JavaScript core's flat path does not restore one yet. A new `initialState` alone does not reload, as in `DoenetViewer`. |
| `reportScoreAndStateCallback`                                                           | Yes       | Without it, `SPLICE.reportScoreAndState` is posted. Cells core and the JavaScript core's flat path.                                                                                                                                        |
| `generatedVariantCallback`, `documentStructureCallback`                                 | Yes       | Cells core and the JavaScript core's flat path; the Rust core reports neither.                                                                                                                                                             |
| `initializedCallback`                                                                   | Yes       | Called once the document has loaded.                                                                                                                                                                                                       |
| `setIsInErrorState`                                                                     | Yes       | Called with `true` when the core fails.                                                                                                                                                                                                    |
| `darkMode`                                                                              | No        | Taken but not read: the prototype follows the OS's preference whatever it says. #2929                                                                                                                                                      |
| `styleOverrides`                                                                        | No        | #2929                                                                                                                                                                                                                                      |
| `addVirtualKeyboard`, `externalVirtualKeyboardProvided`                                 | No        | #2928                                                                                                                                                                                                                                      |
| `documentLocale`, `localeResources`                                                     | Yes       | Cells core: section names and title templates (#2945); a `<document lang>` wins. The prototype loads no catalogs: a host passes them in `localeResources`.                                                                                 |
| `uiLocale`                                                                              | No        | #2930                                                                                                                                                                                                                                      |
| `requestScrollTo`                                                                       | No        | #2947                                                                                                                                                                                                                                      |
| `onSourcePositionClick`, `scrollToSourceOffset`                                         | No        | #2919 (the editor)                                                                                                                                                                                                                         |
| `setDiagnosticsCallback`, `setErrorsAndWarningsCallback` (deprecated)                   | No        | #2918. The cells worker has `diagnostics()`; the prototype does not hand them to a host yet.                                                                                                                                               |
| `coreStartFailedCallback`                                                               | No        | #2918                                                                                                                                                                                                                                      |
| `forceDisable`, `forceShowCorrectness`, `forceShowSolution`, `forceUnsuppressCheckWork` | No        | #2918                                                                                                                                                                                                                                      |
| `showAnswerResponseButton`, `answerResponseCounts`                                      | No        | #2918                                                                                                                                                                                                                                      |
| `includeVariantSelector`                                                                | No        | #2918                                                                                                                                                                                                                                      |
| `fetchExternalDoenetML`                                                                 | No        | #2918                                                                                                                                                                                                                                      |
| `initializeCounters`, `prefixForIds`, `render`                                          | No        | #2918                                                                                                                                                                                                                                      |
| `doenetViewerUrl`, `doenetImagesUrl`, `mathjaxUrl`, `useExistingMathjax`, `onInit`      | No        | #2918                                                                                                                                                                                                                                      |

Events and requests to view a solution have no `DoenetViewer` prop: both go
out as SPLICE messages (`SPLICE.sendEvent`, `SPLICE.requestSolutionView`),
which the prototype posts as `DoenetViewer` does (`src/host.ts`).

The prototype also takes `coreType` (`"rust"`, `"javascript"` or `"cells"`),
which `DoenetViewer` does not have.
