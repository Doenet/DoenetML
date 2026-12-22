/**
 * The footer and the collapsible tab panels of a `codeEditor`, as the
 * current viewer's `EditorFooter` and `DiagnosticsResponseTabContents` draw
 * them: the DoenetML version, a tab per kind of diagnostic, the submitted
 * responses and context help, and the formatter's menu. Their text is the
 * current viewer's English.
 */
import React, { ReactElement, ReactNode } from "react";
import { useT } from "../../i18n";
import { fillSlots, slot } from "./_slots";

/** Written as code in context help's placeholder, in every language. */
const REF_PROPERTY = "$ref.property";
/** The standard's name, in every language. */
const WCAG_AA = "WCAG AA";
import {
    Menu,
    MenuButton,
    MenuItem,
    MenuProvider,
    Tab,
    TabList,
    TabPanel,
    TabProvider,
    TabStore,
} from "@ariakit/react";
import {
    BsChatSquareText,
    BsChatSquareTextFill,
    BsCodeSlash,
    BsExclamationTriangle,
    BsExclamationTriangleFill,
    BsInfoCircle,
    BsInfoCircleFill,
    BsThreeDotsVertical,
    BsXOctagon,
    BsXOctagonFill,
} from "react-icons/bs";
import { IoAccessibility, IoAccessibilityOutline } from "react-icons/io5";
import classNames from "classnames";
import {
    isAccessibilityRecord,
    type AccessibilityRecord,
    type DiagnosticRecord,
} from "@doenet/utils";
import { renderDiagnosticMarkdownHtml } from "@doenet/utils/diagnostics/renderDiagnosticMarkdownHtml";
import { MathJax } from "better-react-mathjax";
import me from "math-expressions";

// Injected by vite
declare const DOENETML_VERSION: string;

export type CodeEditorTabId =
    "errors" | "warnings" | "info" | "accessibility" | "responses" | "help";

/** Where the current viewer's documentation lives (`DEFAULT_DOCS_URL`). */
const DOCS_URL = "https://docs.doenet.org/0.8";
const WCAG_URL = "https://www.w3.org/WAI/standards-guidelines/wcag/";

/** A document's diagnostics by tab, as the current viewer sorts them
 * (`mergeDiagnosticsByType`). */
export function diagnosticsByTab(diagnostics: DiagnosticRecord[]) {
    const errors = diagnostics.filter((d) => d.type === "error");
    const warnings = diagnostics.filter((d) => d.type === "warning");
    const infos = diagnostics.filter((d) => d.type === "info");
    const accessibility = diagnostics.filter(isAccessibilityRecord);
    return {
        errors,
        warnings,
        infos,
        accessibility,
        accessibilityLevel1Count: accessibility.filter((d) => d.level === 1)
            .length,
        accessibilityLevel2Count: accessibility.filter((d) => d.level === 2)
            .length,
    };
}
export type DiagnosticsByTab = ReturnType<typeof diagnosticsByTab>;

/** An answer's submission, as the responses tab lists it. */
export type SubmittedResponse = {
    answerId: string;
    response: ReactElement;
    creditAchieved: number;
    submittedAt: string;
};

const MATH_TYPES = ["math", "point", "matrix", "vector"];

/** One value of a response, math typeset, as the current viewer's
 * `formatResponse` shows it. */
function formatValue(value: unknown, componentType: string, key: number) {
    if (MATH_TYPES.includes(componentType)) {
        const expr = me
            .fromAst(value as any)
            .round_numbers_to_precision_plus_decimals(6, 2);
        return (
            <MathJax key={key} inline dynamic>
                {"\\(" + expr.toLatex() + "\\)"}
            </MathJax>
        );
    }
    return <span key={key}>{String(value)}</span>;
}

/** A submitted response, as the current viewer's `formatResponse` shows
 * it: each of its parts on a line, after the name of its source if it
 * has one, a list's entries with commas. */
export function formatResponse(
    response: unknown[],
    componentTypes: string[],
    responseSources?: (string | null)[],
): ReactElement {
    return (
        <>
            {response.map((v, i) => {
                const componentType = componentTypes[i];
                const entryType = componentType?.endsWith("List")
                    ? componentType.slice(0, -"List".length)
                    : undefined;
                const source = responseSources?.[i];
                return (
                    <div style={{ whiteSpace: "pre-line" }} key={i}>
                        {source ? `${source}: ` : null}
                        {entryType !== undefined && Array.isArray(v)
                            ? v.map((entry, j) => (
                                  <React.Fragment key={j}>
                                      {j > 0 ? ", " : null}
                                      {formatValue(entry, entryType, j)}
                                  </React.Fragment>
                              ))
                            : formatValue(v, componentType, 0)}
                    </div>
                );
            })}
        </>
    );
}

function TabTrigger({
    id,
    icon,
    label,
    count,
    inlineLabel,
    iconClassName,
    onActivate,
}: {
    id: CodeEditorTabId;
    icon: ReactElement;
    label: string;
    count?: number;
    inlineLabel?: string;
    iconClassName?: string;
    onActivate: (tabId: CodeEditorTabId) => void;
}) {
    const t = useT();
    return (
        <Tab
            id={id}
            title={label}
            aria-label={
                count === undefined
                    ? label
                    : t(
                          "editor-tab-with-count",
                          { label, count },
                          `${label}: ${count}`,
                      )
            }
            className="diagnostic-tab-trigger"
            data-test={`footer-tab-${id}`}
            onClick={() => onActivate(id)}
        >
            <span className={classNames("diagnostic-tab-icon", iconClassName)}>
                {icon}
            </span>
            {inlineLabel !== undefined && (
                <span className="diagnostic-tab-label">{inlineLabel}</span>
            )}
            {count !== undefined && (
                <span className="diagnostic-tab-count">{count}</span>
            )}
        </Tab>
    );
}

/** The footer below the editor: its version, its tabs and the
 * formatter's menu. */
export function CodeEditorFooter({
    store,
    isOpen,
    activateTab,
    showResponses,
    showFormatter,
    diagnostics,
    submittedResponsesCount,
    onFormat,
}: {
    store: TabStore;
    isOpen: boolean;
    activateTab: (tabId: CodeEditorTabId) => void;
    showResponses: boolean;
    showFormatter: boolean;
    diagnostics: DiagnosticsByTab;
    submittedResponsesCount: number;
    onFormat: (asDoenetML: boolean) => void;
}) {
    const t = useT();
    const errorsCount = diagnostics.errors.length;
    const warningsCount = diagnostics.warnings.length;
    const infosCount = diagnostics.infos.length;
    const { accessibilityLevel1Count, accessibilityLevel2Count } = diagnostics;
    const accessibilityCount =
        accessibilityLevel1Count + accessibilityLevel2Count;
    return (
        <div className="editor-footer">
            <div
                className="doenetml-version"
                title={t(
                    "editor-version-title",
                    { version: DOENETML_VERSION },
                    `DoenetML version ${DOENETML_VERSION}`,
                )}
            >
                v{DOENETML_VERSION}
            </div>
            <TabProvider store={store}>
                <TabList
                    store={store}
                    className={classNames("footer-icons", {
                        "is-open": isOpen,
                    })}
                >
                    <TabTrigger
                        id="help"
                        icon={<BsCodeSlash />}
                        iconClassName="is-help"
                        label={t(
                            "editor-tab-help",
                            undefined,
                            "Context-sensitive help",
                        )}
                        inlineLabel="Context"
                        onActivate={activateTab}
                    />
                    <div
                        className="footer-icons-group-gap"
                        aria-hidden="true"
                    />
                    <TabTrigger
                        id="errors"
                        icon={
                            errorsCount > 0 ? (
                                <BsXOctagonFill />
                            ) : (
                                <BsXOctagon />
                            )
                        }
                        iconClassName={errorsCount > 0 ? "is-error" : undefined}
                        label={t("editor-tab-errors", undefined, "Errors")}
                        count={errorsCount}
                        onActivate={activateTab}
                    />
                    <TabTrigger
                        id="warnings"
                        icon={
                            warningsCount > 0 ? (
                                <BsExclamationTriangleFill />
                            ) : (
                                <BsExclamationTriangle />
                            )
                        }
                        iconClassName={
                            warningsCount > 0 ? "is-warning" : undefined
                        }
                        label={t("editor-tab-warnings", undefined, "Warnings")}
                        count={warningsCount}
                        onActivate={activateTab}
                    />
                    <TabTrigger
                        id="info"
                        icon={
                            infosCount > 0 ? (
                                <BsInfoCircleFill />
                            ) : (
                                <BsInfoCircle />
                            )
                        }
                        iconClassName={infosCount > 0 ? "is-info" : undefined}
                        label={t("editor-tab-info", undefined, "Info")}
                        count={infosCount}
                        onActivate={activateTab}
                    />
                    <TabTrigger
                        id="accessibility"
                        icon={
                            accessibilityCount > 0 ? (
                                <IoAccessibility />
                            ) : (
                                <IoAccessibilityOutline />
                            )
                        }
                        iconClassName={
                            accessibilityLevel1Count > 0
                                ? "is-accessibility-critical"
                                : accessibilityLevel2Count > 0
                                  ? "is-accessibility-advisory"
                                  : undefined
                        }
                        label={t(
                            "editor-tab-accessibility",
                            undefined,
                            "Accessibility",
                        )}
                        count={accessibilityCount}
                        onActivate={activateTab}
                    />
                    {showResponses && (
                        <div
                            className="footer-icons-group-gap"
                            aria-hidden="true"
                        />
                    )}
                    {showResponses && (
                        <TabTrigger
                            id="responses"
                            icon={
                                submittedResponsesCount > 0 ? (
                                    <BsChatSquareTextFill />
                                ) : (
                                    <BsChatSquareText />
                                )
                            }
                            iconClassName={
                                submittedResponsesCount > 0
                                    ? "is-responses"
                                    : undefined
                            }
                            label={t(
                                "editor-tab-responses",
                                undefined,
                                "Submitted responses",
                            )}
                            count={submittedResponsesCount}
                            onActivate={activateTab}
                        />
                    )}
                </TabList>
            </TabProvider>
            {showFormatter && (
                <MenuProvider>
                    <MenuButton
                        className="footer-menu-button"
                        title={t("editor-options", undefined, "Editor options")}
                        aria-label={t(
                            "editor-options",
                            undefined,
                            "Editor options",
                        )}
                        data-test="footer-menu-button"
                    >
                        <BsThreeDotsVertical />
                    </MenuButton>
                    <Menu className="footer-menu" gutter={4}>
                        <MenuItem
                            className="footer-menu-item"
                            onClick={() => onFormat(true)}
                            data-test="footer-menu-format-doenetml"
                        >
                            {t(
                                "editor-format-as-doenetml",
                                undefined,
                                "Format as DoenetML",
                            )}
                        </MenuItem>
                        <MenuItem
                            className="footer-menu-item"
                            onClick={() => onFormat(false)}
                            data-test="footer-menu-format-xml"
                        >
                            {t(
                                "editor-format-as-xml",
                                undefined,
                                "Format as XML",
                            )}
                        </MenuItem>
                    </Menu>
                </MenuProvider>
            )}
        </div>
    );
}

function DiagnosticList({
    diagnostics,
    emptyMessage,
    testPrefix,
    icon,
    iconClassName,
}: {
    diagnostics: DiagnosticRecord[];
    emptyMessage: ReactNode;
    testPrefix: string;
    icon: ReactElement;
    iconClassName: string;
}) {
    const t = useT();
    if (diagnostics.length === 0) {
        return <>{emptyMessage}</>;
    }
    return (
        <ul className="diagnostic-list">
            {diagnostics.map((diagnostic, i) => (
                <li
                    key={i}
                    data-test={`${testPrefix} ${i}`}
                    className="diagnostic-entry"
                >
                    <span
                        className={classNames(
                            "diagnostic-entry-icon",
                            iconClassName,
                        )}
                    >
                        {icon}
                    </span>
                    <div>
                        {diagnostic.position ? (
                            <span className="diagnostic-entry-location">
                                {t(
                                    "editor-diagnostic-line",
                                    {
                                        line: String(
                                            diagnostic.position.start.line,
                                        ),
                                    },
                                    `Line #${diagnostic.position.start.line}`,
                                )}
                            </span>
                        ) : null}
                        <div
                            className="diagnostic-entry-message"
                            dangerouslySetInnerHTML={{
                                __html: renderDiagnosticMarkdownHtml(
                                    diagnostic.message,
                                ),
                            }}
                        />
                    </div>
                </li>
            ))}
        </ul>
    );
}

function AnnotationToggle({
    checked,
    label,
    onChange,
}: {
    checked: boolean;
    label: string;
    onChange: (checked: boolean) => void;
}) {
    return (
        <label className="diagnostic-editor-toggle">
            <input
                type="checkbox"
                checked={checked}
                onChange={(event) => onChange(event.target.checked)}
            />
            <span>{label}</span>
        </label>
    );
}

/** Context help's panel before its content has loaded, as it draws with
 * none. */
export function EmptyHelpPanel() {
    const t = useT();
    return (
        <div className="help-panel help-panel-empty">
            <p className="help-placeholder">
                {fillSlots(
                    t(
                        "help-placeholder",
                        { ref: slot(0) },
                        `Place cursor on a tag name, attribute, or ${slot(0)} for documentation.`,
                    ),
                    [<code key="ref">{REF_PROPERTY}</code>],
                )}
            </p>
        </div>
    );
}

/** The tab panels that open above the footer. */
export function CodeEditorTabPanels({
    store,
    isOpen,
    showResponses,
    diagnostics,
    showInfoAnnotations,
    setShowInfoAnnotations,
    showAccessibilityAnnotations,
    setShowAccessibilityAnnotations,
    help,
    submittedResponses,
}: {
    store: TabStore;
    isOpen: boolean;
    showResponses: boolean;
    submittedResponses: SubmittedResponse[];
    /** Context help's panel. */
    help: ReactNode;
    diagnostics: DiagnosticsByTab;
    showInfoAnnotations: boolean;
    setShowInfoAnnotations: (checked: boolean) => void;
    showAccessibilityAnnotations: boolean;
    setShowAccessibilityAnnotations: (checked: boolean) => void;
}) {
    const t = useT();
    const level = (n: 1 | 2) =>
        diagnostics.accessibility.filter(
            (d: AccessibilityRecord) => d.level === n,
        );
    return (
        <div
            className={classNames("diagnostics-response-tabs-container", {
                "is-open": isOpen,
            })}
        >
            <TabProvider store={store}>
                {isOpen && (
                    <div className="diagnostics-response-tabs-panels">
                        <TabPanel
                            store={store}
                            tabId="errors"
                            className="diagnostic-panel"
                        >
                            <DiagnosticList
                                diagnostics={diagnostics.errors}
                                emptyMessage={
                                    <h3>
                                        {t(
                                            "editor-no-errors",
                                            undefined,
                                            "No Errors",
                                        )}
                                    </h3>
                                }
                                testPrefix="Error"
                                icon={<BsXOctagonFill />}
                                iconClassName="is-error"
                            />
                        </TabPanel>
                        <TabPanel
                            store={store}
                            tabId="warnings"
                            className="diagnostic-panel"
                        >
                            <DiagnosticList
                                diagnostics={diagnostics.warnings}
                                emptyMessage={
                                    <h3>
                                        {t(
                                            "editor-no-warnings",
                                            undefined,
                                            "No Warnings",
                                        )}
                                    </h3>
                                }
                                testPrefix="Warning"
                                icon={<BsExclamationTriangleFill />}
                                iconClassName="is-warning"
                            />
                        </TabPanel>
                        <TabPanel
                            store={store}
                            tabId="info"
                            className="diagnostic-panel"
                        >
                            <AnnotationToggle
                                checked={showInfoAnnotations}
                                label={t(
                                    "editor-show-info-annotations",
                                    undefined,
                                    "Show info diagnostics in editor",
                                )}
                                onChange={setShowInfoAnnotations}
                            />
                            <DiagnosticList
                                diagnostics={diagnostics.infos}
                                emptyMessage={
                                    <h3>
                                        {t(
                                            "editor-no-info",
                                            undefined,
                                            "No Info Diagnostics",
                                        )}
                                    </h3>
                                }
                                testPrefix="Info"
                                icon={<BsInfoCircleFill />}
                                iconClassName="is-info"
                            />
                        </TabPanel>
                        <TabPanel
                            store={store}
                            tabId="accessibility"
                            className="diagnostic-panel accessibility-report"
                        >
                            <AnnotationToggle
                                checked={showAccessibilityAnnotations}
                                label={t(
                                    "editor-show-accessibility-annotations",
                                    undefined,
                                    "Show accessibility diagnostics in editor",
                                )}
                                onChange={setShowAccessibilityAnnotations}
                            />
                            <p className="accessibility-report-intro">
                                <a
                                    href={`${DOCS_URL}/concepts/accessibility`}
                                    target="_blank"
                                    rel="noreferrer"
                                >
                                    {t(
                                        "editor-accessibility-learn-more",
                                        undefined,
                                        "Learn how Doenet approaches accessibility",
                                    )}
                                </a>
                            </p>
                            <section className="accessibility-report-section">
                                <div className="accessibility-report-heading critical">
                                    <h3>
                                        {fillSlots(
                                            t(
                                                "editor-accessibility-violations-heading",
                                                { standard: slot(0) },
                                                `Accessibility violations (${slot(0)})`,
                                            ),
                                            [
                                                <a
                                                    key="wcag"
                                                    href={WCAG_URL}
                                                    target="_blank"
                                                >
                                                    {WCAG_AA}
                                                </a>,
                                            ],
                                        )}
                                    </h3>
                                </div>
                                <DiagnosticList
                                    diagnostics={level(1)}
                                    emptyMessage={
                                        <p>
                                            {t(
                                                "editor-none-found",
                                                undefined,
                                                "None found",
                                            )}
                                        </p>
                                    }
                                    testPrefix="WCAG AA Accessibility Violation"
                                    icon={<IoAccessibility />}
                                    iconClassName="is-accessibility-critical"
                                />
                            </section>
                            <section className="accessibility-report-section">
                                <div className="accessibility-report-heading advisory">
                                    <h3>
                                        {t(
                                            "editor-accessibility-other-heading",
                                            undefined,
                                            "Other accessibility issues",
                                        )}
                                    </h3>
                                </div>
                                <DiagnosticList
                                    diagnostics={level(2)}
                                    emptyMessage={
                                        <p>
                                            {t(
                                                "editor-none-found",
                                                undefined,
                                                "None found",
                                            )}
                                        </p>
                                    }
                                    testPrefix="Accessibility alert"
                                    icon={<IoAccessibility />}
                                    iconClassName="is-accessibility-advisory"
                                />
                            </section>
                        </TabPanel>
                        {showResponses && (
                            <TabPanel
                                store={store}
                                tabId="responses"
                                className="diagnostic-panel"
                            >
                                {submittedResponses.length === 0 ? (
                                    <h3>
                                        {t(
                                            "editor-no-responses",
                                            undefined,
                                            "No submitted responses yet",
                                        )}
                                    </h3>
                                ) : (
                                    <div style={{ minWidth: "fit-content" }}>
                                        <table>
                                            <thead>
                                                <tr>
                                                    <th scope="col">
                                                        {t(
                                                            "editor-response-answer-id",
                                                            undefined,
                                                            "Answer Id",
                                                        )}
                                                    </th>
                                                    <th scope="col">
                                                        {t(
                                                            "editor-response-response",
                                                            undefined,
                                                            "Response",
                                                        )}
                                                    </th>
                                                    <th scope="col">
                                                        {t(
                                                            "editor-response-credit",
                                                            undefined,
                                                            "Credit",
                                                        )}
                                                    </th>
                                                    <th scope="col">
                                                        {t(
                                                            "editor-response-submitted",
                                                            undefined,
                                                            "Submitted",
                                                        )}
                                                    </th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {submittedResponses.map(
                                                    (resp, i) => (
                                                        <tr key={i}>
                                                            <td>
                                                                {resp.answerId}
                                                            </td>
                                                            <td>
                                                                {resp.response}
                                                            </td>
                                                            <td>
                                                                {Math.round(
                                                                    resp.creditAchieved *
                                                                        1000,
                                                                ) / 10}
                                                                %
                                                            </td>
                                                            <td>
                                                                {
                                                                    resp.submittedAt
                                                                }
                                                            </td>
                                                        </tr>
                                                    ),
                                                )}
                                            </tbody>
                                        </table>
                                    </div>
                                )}
                            </TabPanel>
                        )}
                        <TabPanel
                            store={store}
                            tabId="help"
                            className="diagnostic-panel"
                        >
                            {help}
                        </TabPanel>
                    </div>
                )}
            </TabProvider>
        </div>
    );
}

/** The accessibility button beside the viewer's Update button, as the
 * current viewer's `AccessibilityStatusButton`: it opens and closes the
 * accessibility report, and says what the report holds. */
export function AccessibilityStatusButton({
    diagnostics,
    isReportOpen,
    onToggle,
}: {
    diagnostics: DiagnosticsByTab;
    isReportOpen: boolean;
    onToggle: () => void;
}) {
    const t = useT();
    const level1 = diagnostics.accessibilityLevel1Count;
    const level2 = diagnostics.accessibilityLevel2Count;
    const action = isReportOpen ? "close" : "open";
    const status =
        level1 > 0 ? "violations" : level2 > 0 ? "advisories" : "clean";
    const count = level1 > 0 ? level1 : level2;
    let englishTitle: string;
    let englishLabel: string;
    if (level1 > 0) {
        englishTitle = `WCAG AA accessibility violation identified. Click to ${action} accessibility report.`;
        englishLabel = `WCAG AA accessibility violation identified. ${level1} WCAG AA violation${level1 === 1 ? "" : "s"} found. Click to ${action} accessibility report.`;
    } else if (level2 > 0) {
        englishTitle = `Click to ${action} accessibility report. No WCAG AA violations were found, but additional accessibility recommendations are available.`;
        englishLabel = `No WCAG AA violations identified. ${level2} additional accessibility recommendation${level2 === 1 ? "" : "s"} found. Click to ${action} accessibility report.`;
    } else {
        englishTitle = `Click to ${action} accessibility report. No accessibility issues were found.`;
        englishLabel = `No WCAG AA violations identified. Click to ${action} accessibility report.`;
    }
    const title = t(
        "editor-accessibility-title",
        { status, action },
        englishTitle,
    );
    const label = t(
        "editor-accessibility-label",
        { status, action, count },
        englishLabel,
    );
    return (
        <button
            type="button"
            className={`accessibility-status-button ${
                level1 > 0 ? "has-level-1-issues" : "no-level-1-issues"
            }`}
            onClick={onToggle}
            title={title}
            aria-label={label}
        >
            {level1 > 0 ? (
                <>
                    <IoAccessibility />
                    <span>
                        {t("editor-accessibility-badge", undefined, "WCAG")}
                    </span>
                </>
            ) : (
                <IoAccessibility />
            )}
        </button>
    );
}
