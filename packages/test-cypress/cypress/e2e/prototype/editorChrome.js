/**
 * Mounting the prototype's `DoenetEditor` for the ports of
 * `packages/doenetml-legacy/test/cypress/component/DoenetEditor.*.cy.tsx`.
 *
 * The test app mounts the legacy editor with the prototype's viewer when a
 * message carries `usePrototype` (CypressTest.tsx, `PrototypeEditor`). The
 * chrome is the legacy editor's, so a component spec's selectors apply as
 * they are. `doenetML`, `uiLocale` and `documentLocale` are posted as the
 * test app's own keys; every other key of `props` is one of the editor's
 * props (`initialOpenTab`, `showHelp`, …), posted as `editorProps` with the
 * source, since the editor reads some of them only at mount.
 */
export function mountPrototypeEditor(props) {
    const { doenetML, uiLocale, documentLocale, ...editorProps } = props;
    cy.get("#testRunner_toggleControls").click();
    cy.get("#testRunner_showEditor").click();
    cy.wait(100);
    cy.get("#testRunner_toggleControls").click();
    cy.window().then((win) => {
        win.postMessage(
            {
                usePrototype: true,
                editorProps,
                doenetML,
                ...(uiLocale === undefined ? {} : { uiLocale }),
                ...(documentLocale === undefined ? {} : { documentLocale }),
            },
            "*",
        );
    });
}
