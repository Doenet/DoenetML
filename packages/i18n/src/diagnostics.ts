/**
 * Stable diagnostic codes, and the formatter that turns one into a message.
 *
 * A diagnostic is produced in the worker, which knows what went wrong but not
 * what language the person looking at the screen reads — diagnostics answer to
 * `uiLocale`, and a nested `<document lang>` does not change who is reading.
 * So the worker emits a *code* plus the arguments that fill its blanks, and
 * carries the English rendering along as `message`; the main thread formats
 * the code in `uiLocale` and falls back to that English whenever it can't.
 *
 * That fallback is what makes the migration incremental. A record with no
 * `code` is a legacy diagnostic whose English string is all there is, and it
 * renders exactly as it does today; a record whose code has no translation in
 * the negotiated locale renders its English too. Both degrade to the status
 * quo rather than to a blank.
 *
 * ## Codes are append-only
 *
 * A code is a permanent name — what a bug report cites, what a host filters
 * on, and the anchor a documentation page will hang off (#1548). It travels on
 * the record and, for a positioned diagnostic, in the LSP `code` field; no
 * surface renders it as text yet.
 *
 * `diagnostic-codes.lock.json` records every code ever issued and `lint:i18n`
 * fails as soon as this registry stops agreeing with an entry, so a code can
 * be retired but never reused or renumbered. (Editing the lock itself is what
 * review is for — see the package README.)
 *
 * The letter records what the diagnostic was born as — `w` warning, `e` error,
 * `i` info, `a` accessibility. It is part of the name, not a live severity: a
 * diagnostic whose severity genuinely changes keeps its code, because the code
 * identifies the *situation*, and the emitting call site is what chooses the
 * `type` on the record.
 */
import { DEFAULT_LOCALE } from "./catalogs";
import type { MessageKey } from "./generated/messageKeys";
import { listFormatFor } from "./intl";
import { createTranslator, type Translator } from "./translator";

/**
 * Every numbered diagnostic code, mapped to the message that renders it.
 *
 * `satisfies` against {@link MessageKey} is load-bearing: `messageKeys.ts` is
 * generated from the English catalogs, so a code pointing at a message that
 * doesn't exist is a type error rather than a runtime miss.
 *
 * Append new codes at the end of their range. Never renumber, never reuse.
 * Each letter's range is kept contiguous and in numeric order here, so that
 * "the end of the range" is a single place to look for rather than something
 * to search the file for.
 */
const DOENET_DIAGNOSTIC_CODES = {
    "doenet-i0001": "line-segment-attributes-ignored-with-endpoints",
    "doenet-i0002": "line-segment-midpoint-offset-without-midpoint",
    "doenet-i0003":
        "line-segment-attributes-ignored-with-endpoint-and-midpoint",
    "doenet-i0004": "choice-input-indices-count-mismatch",
    "doenet-i0005": "pretzel-indices-count-mismatch",
    "doenet-i0006": "shuffle-indices-count-mismatch",
    "doenet-i0007": "indices-ignored-out-of-range",
    "doenet-i0008": "pretzel-indices-repeated",
    "doenet-i0009": "pretzel-circuit-first-index",
    "doenet-i0010": "variant-index-must-be-number",
    "doenet-i0011": "variant-index-must-be-integer",
    "doenet-i0012": "sequence-invalid-length",
    "doenet-i0013": "sequence-invalid-step",
    "doenet-i0014": "sequence-invalid-endpoint-number",
    "doenet-i0015": "sequence-invalid-endpoint-letters",
    "doenet-i0016": "sequence-invalid-endpoint",
    "doenet-i0017": "angle-too-many-lines",
    "doenet-i0018": "copy-prop-not-found",
    "doenet-i0019": "prefigure-annotations-not-rendered",
    "doenet-i0020": "multiple-annotations-children",
    "doenet-i0021": "attribute-invalid-values",
    "doenet-i0022": "variant-num-to-select-not-non-negative-integer",
    "doenet-i0023": "variant-num-to-select-not-constant-number",
    "doenet-i0024": "variant-with-replacement-not-constant-boolean",
    "doenet-i0025": "variant-select-weight-disables-unique",
    "doenet-i0026": "variant-coprime-undetermined",
    "doenet-i0027": "variant-attribute-not-constant",
    "doenet-i0028": "variant-attribute-not-number",
    "doenet-i0029": "variant-attribute-wrong-type-for-sequence",
    "doenet-i0030": "variant-length-not-integer",
    "doenet-i0031": "variant-sort-not-implemented",
    "doenet-i0032": "variant-exclude-combinations-not-implemented",
    "doenet-i0033": "variant-math-exclude-not-implemented",
    "doenet-i0034": "variant-non-constant-exclude-not-implemented",
    "doenet-i0048": "attribute-value-invalid-using-default",
    "doenet-i0049": "index-operator-no-values",
    "doenet-i0050": "tally-values-outside-categories",
    "doenet-i0051": "attribute-value-invalid-ignoring",
    "doenet-i0052": "chart-histogram-values-outside-bins",
    "doenet-i0053": "type-change-value-not-convertible",
    "doenet-i0054": "type-change-index-names-nothing",
    "doenet-i0055": "type-change-composite-holds-nothing",
    "doenet-i0056": "variant-select-options-not-written",
    "doenet-i0057": "select-from-sequence-coprime-draws-exhausted",
    "doenet-i0058": "list-brackets-unmatched",
    "doenet-i0059": "list-reference-joins-entry",
    "doenet-i0060": "action-target-not-shown",
    "doenet-i0061": "type-change-property-not-one-value",
    "doenet-i0062": "list-math-pieces-read-as-products",
    "doenet-i0063": "list-math-tuples-in-graph",
    "doenet-i0064": "list-in-brackets-empty",
    "doenet-i0065": "list-text-entry-holds-comma",
    "doenet-i0066": "math-input-entered-list",
    "doenet-i0067": "graphical-style-number-not-text-color",
    "doenet-i0068": "function-variables-from-input",

    "doenet-w0001": "line-points-undetermined-dimensions",
    "doenet-w0002": "line-points-too-few-dimensions",
    "doenet-w0003": "line-points-depend-on-variables",
    "doenet-w0004": "line-equation-invalid-format",
    "doenet-w0005": "ray-overprescribed-through",
    "doenet-w0006": "ray-dimension-mismatch",
    "doenet-w0007": "vector-overprescribed-head",
    "doenet-w0008": "vector-dimension-mismatch",
    "doenet-w0009": "attract-to-without-nearest-point",
    "doenet-w0010": "constrain-to-without-nearest-point",
    "doenet-w0011": "constrain-to-interior-without-nearest-point",
    "doenet-w0012": "choice-input-label-position-ignored",
    "doenet-w0013": "string-children-need-type",
    "doenet-w0014": "invalid-type-defaulting-to-math",
    "doenet-w0015": "string-not-valid-component-to-arrange",
    "doenet-w0016": "invalid-type-defaulting-to-number",
    "doenet-w0017": "invalid-variable-value",
    "doenet-w0018": "side-by-side-absolute-widths",
    "doenet-w0019": "side-by-side-absolute-margins",
    "doenet-w0020": "side-by-side-no-block-child",
    "doenet-w0021": "label-for-ignored-on-graphical",
    "doenet-w0022": "label-for-must-resolve-to-one",
    "doenet-w0023": "label-for-unresolved",
    "doenet-w0024": "label-for-answer-with-authored-inputs",
    "doenet-w0025": "label-for-answer-without-input",
    "doenet-w0026": "label-for-must-reference-input-or-answer",
    "doenet-w0027": "circle-through-points-non-numerical",
    "doenet-w0028": "circle-too-many-through-points",
    "doenet-w0029": "circle-overprescribed-radius-center-points",
    "doenet-w0030": "circle-center-with-multiple-points",
    "doenet-w0031": "circle-radius-too-small",
    "doenet-w0032": "circle-radius-with-many-points",
    "doenet-w0033": "circle-invalid-center-or-through-points",
    "doenet-w0034": "circle-radius-center-with-multiple-points",
    "doenet-w0035": "circle-change-radius-non-numerical",
    "doenet-w0036": "circle-radius-with-points-non-numerical",
    "doenet-w0037": "circle-change-center-non-numerical",
    "doenet-w0038": "function-domain-insufficient-dimensions",
    "doenet-w0039": "function-domain-invalid-format",
    "doenet-w0040": "function-ignoring-non-numerical",
    "doenet-w0041": "function-ignoring-empty",
    "doenet-w0042": "function-points-too-close",
    "doenet-w0043": "target-not-found",
    "doenet-w0044": "target-state-variable-not-found",
    "doenet-w0045": "ode-system-variables-match-independent",
    "doenet-w0046": "ode-system-duplicate-variable-names",
    "doenet-w0047": "ode-system-rhs-function-error",
    "doenet-w0048": "angle-invalid-through-point",
    "doenet-w0049": "parabola-vertex-too-many-points",
    "doenet-w0050": "parabola-too-many-points",
    "doenet-w0051": "select-from-sequence-coprime-not-numbers",
    "doenet-w0052": "select-from-sequence-coprime-with-exclude-combinations",
    "doenet-w0053": "ionic-compound-not-two-ions",
    "doenet-w0054": "ionic-compound-needs-cation-and-anion",
    "doenet-w0055": "intersection-too-many-items",
    "doenet-w0056": "function-iterates-input-output-mismatch",
    "doenet-w0057": "solve-equations-cannot-evaluate",
    "doenet-w0058": "math-operators-operand-number-required",
    "doenet-w0059": "eigen-decomposition-failed",
    "doenet-w0060": "prefigure-x-label-position-unsupported",
    "doenet-w0061": "prefigure-y-label-position-unsupported",
    "doenet-w0062": "prefigure-invalid-axis-bounds",
    "doenet-w0063": "prefigure-invalid-width",
    "doenet-w0064": "prefigure-invalid-aspect-ratio",
    "doenet-w0065": "copy-unrecognized-component-type",
    "doenet-w0066": "data-frame-inconsistent-row-lengths",
    "doenet-w0067": "data-frame-duplicate-column-names",
    "doenet-w0068": "data-frame-missing-column-name",
    "doenet-w0069": "answer-award-depends-on-own-response",
    "doenet-w0070": "answer-max-num-attempts-in-section-wide-check-work",
    "doenet-w0071": "answer-attributes-need-symbolic-equality",
    "doenet-w0072": "collect-no-source",
    "doenet-w0073": "collect-invalid-component-type",
    "doenet-w0074": "module-attribute-child-needs-name",
    "doenet-w0075": "module-attribute-name-already-defined",
    "doenet-w0076": "pretzel-problem-needs-statement-and-answer",
    "doenet-w0077": "attribute-must-be-references",
    "doenet-w0078": "answer-invalid-type",
    "doenet-w0079": "conditional-content-condition-ignored",
    "doenet-w0080": "slider-markers-type-mismatch",
    "doenet-w0081": "nested-section-wide-check-work-max-num-attempts",
    "doenet-w0082": "math-input-invalid-function-names",
    "doenet-w0083": "section-multiple-style-palettes",
    "doenet-w0084": "prefigure-descendant-unsupported",
    "doenet-w0085": "prefigure-descendant-invalid-geometry",
    "doenet-w0086": "prefigure-curve-label-omitted",
    "doenet-w0087": "prefigure-curve-unsupported-definition-type",
    "doenet-w0088": "prefigure-region-flip-functions-unsupported",
    "doenet-w0089": "prefigure-region-non-formula-child",
    "doenet-w0090": "prefigure-label-position-unsupported",
    "doenet-w0091": "prefigure-fill-style-unsupported",
    "doenet-w0092": "prefigure-line-style-unknown",
    "doenet-w0093": "prefigure-marker-style-mapped-to-diamond",
    "doenet-w0094": "prefigure-marker-style-unsupported",
    "doenet-w0095": "annotation-ref-unresolvable",
    "doenet-w0096": "annotation-ref-multiple-targets",
    "doenet-w0097": "annotation-ref-outside-graph",
    "doenet-w0098": "annotation-ref-unsupported-target",
    "doenet-w0099": "annotation-text-missing",
    "doenet-w0100": "reference-index-unavailable",
    "doenet-w0102": "component-action-unavailable",
    "doenet-w0104": "reference-no-referent",
    "doenet-w0105": "reference-multiple-referents",
    "doenet-w0106": "children-invalid-attribute-format",
    "doenet-w0107": "children-invalid",
    "doenet-w0108": "deprecated-attribute-renamed",
    "doenet-w0109": "deprecated-attribute-renamed-conflict",
    "doenet-w0110": "deprecated-attribute-ignored",
    "doenet-w0111": "pluralize-english-only",
    "doenet-w0112": "schema-element-unrecognized",
    "doenet-w0113": "schema-element-not-allowed-at-root",
    "doenet-w0114": "schema-element-not-allowed-inside",
    "doenet-w0115": "schema-attribute-unrecognized",
    "doenet-w0116": "schema-attribute-value-not-allowed",
    "doenet-w0117": "matches-pattern-parameter-not-in-pattern",
    "doenet-w0118": "prefigure-grid-spacing-too-fine",
    "doenet-w0119": "graph-grid-invalid",
    "doenet-w0120": "deprecated-attribute-to-child",
    "doenet-w0121": "deprecated-attribute-value-renamed",
    "doenet-w0122": "field-function-wrong-num-outputs",
    "doenet-w0123": "field-function-attribute-ignored-with-child",
    "doenet-w0124": "field-variables-ignored",
    "doenet-w0125": "math-embedded-input-shape-unsuitable",
    "doenet-w0126": "sample-gaussian-parameters-invalid",
    "doenet-w0127": "sample-hypergeometric-parameters-invalid",
    "doenet-w0128": "sample-hypergeometric-draws-too-many",
    "doenet-w0129": "sample-binomial-parameters-invalid",
    "doenet-w0130": "sample-binomial-trials-too-many",
    "doenet-w0131": "sample-poisson-mean-invalid",
    "doenet-w0132": "sample-poisson-mean-too-large",
    "doenet-w0133": "sample-distribution-slow",
    "doenet-w0134": "index-operator-missing-target",
    "doenet-w0135": "sample-multivariate-parameters-invalid",
    "doenet-w0136": "sample-multivariate-draws-too-many",
    "doenet-w0137": "sample-multivariate-type-not-specified",
    "doenet-w0138": "bin-counts-missing-bins",
    "doenet-w0139": "bin-counts-too-few-cut-points",
    "doenet-w0140": "bin-counts-values-not-numeric",
    "doenet-w0141": "bin-counts-cut-points-decreasing",
    "doenet-w0142": "tally-repeated-category",
    "doenet-w0143": "bar-chart-bar-width-invalid",
    "doenet-w0144": "bar-chart-values-not-drawable",
    "doenet-w0145": "invalid-type-ignored",
    "doenet-w0146": "chart-type-not-specified",
    "doenet-w0147": "chart-values-outside-series",
    "doenet-w0148": "chart-points-not-drawable",
    "doenet-w0149": "chart-pie-values-not-drawable",
    "doenet-w0150": "chart-pie-negative-values",
    "doenet-w0151": "chart-pie-total-not-positive",
    "doenet-w0152": "chart-pie-one-series",
    "doenet-w0153": "chart-pie-axis-name-ignored",
    "doenet-w0154": "chart-box-values-not-drawable",
    "doenet-w0155": "chart-box-categories-ignored",
    "doenet-w0156": "chart-histogram-values-not-drawable",
    "doenet-w0157": "chart-histogram-one-series",
    "doenet-w0158": "chart-histogram-bin-count-invalid",
    "doenet-w0159": "chart-histogram-cut-points-invalid",
    "doenet-w0160": "chart-histogram-categories-ignored",
    "doenet-w0161": "chart-histogram-bar-width-ignored",
    "doenet-w0162": "index-element-not-used-as-index",
    "doenet-w0163": "reference-index-not-a-number",
    "doenet-w0164": "index-operator-values-not-sorted",
    "doenet-w0165": "sample-lognormal-parameters-invalid",
    "doenet-w0166": "sample-normal-mixture-parameters-invalid",
    "doenet-w0167": "cascade-title-not-shown",
    "doenet-w0168": "extend-attribute-ignored",
    "doenet-w0169": "extend-children-ignored",
    "doenet-w0170": "prefigure-formula-unsupported",
    "doenet-w0171": "prefigure-field-non-formula-function",
    "doenet-w0172": "prefigure-field-function-undefined",
    "doenet-w0173": "prefigure-slope-field-mark-length-ignored",
    "doenet-w0174": "prefigure-vector-field-normalize-unequal-scales",
    "doenet-w0175": "prefigure-field-line-style-ignored",
    "doenet-w0176": "pretzel-problem-copy-not-supported",
    "doenet-w0177": "deprecated-attribute-modify-indirectly",
    "doenet-w0178": "pretzel-extend-changes-ignored",
    "doenet-w0179": "deprecated-index-selects-child",
    "doenet-w0180": "reference-index-selects-nothing",
    "doenet-w0181": "reference-index-past-instances",
    "doenet-w0182": "reference-index-use-property",
    "doenet-w0183": "reference-name-missing-in-branch",
    "doenet-w0184": "reference-name-types-differ-in-branches",
    "doenet-w0185": "copy-with-state-of-uri",
    "doenet-w0186": "copy-with-state-attribute-reaches-choice",
    "doenet-w0187": "copy-attribute-invalid-for-component",
    "doenet-w0188": "reference-index-selects-child",
    "doenet-w0189": "repeat-value-name-is-index-name",
    "doenet-w0190": "copy-children-ignored",
    "doenet-w0191": "reference-branches-hold-several",
    "doenet-w0192": "reference-property-partly-held",
    "doenet-w0193": "reference-property-after-several",
    "doenet-w0194": "matrix-math-child-ignored",
    "doenet-w0195": "action-target-not-one-value",
    "doenet-w0196": "latex-not-read-as-math",
    "doenet-w0197": "attribute-name-case",
    "doenet-w0198": "sort-by-prop-names-nothing",
    "doenet-w0199": "reference-to-variant-control",
    "doenet-w0200": "reference-name-after-collection",
    "doenet-w0201": "attribute-written-twice",
    "doenet-w0202": "content-unused-attributes-give-value",
    "doenet-w0203": "boolean-number-mix",
    "doenet-w0204": "text-ordered-against-number",
    "doenet-w0205": "award-content-type-mix",
    "doenet-w0206": "award-content-several-inputs",
    "doenet-w0207": "award-content-for-answer-input",
    "doenet-w0208": "counted-boolean-compared-with-number",
    "doenet-w0209": "answer-label-not-on-input",
    "doenet-w0210": "choice-reference-in-choice-input",
    "doenet-w0211": "action-target-not-a-component",
    "doenet-w0212": "list-item-in-list",
    "doenet-w0213": "list-item-type-unknown",
    "doenet-w0217": "attribute-ignored-in-mode",
    "doenet-w0218": "component-size-unreadable",
    "doenet-w0219": "component-size-em-is-percentage",
    "doenet-w0220": "component-size-past-all-the-space",
    "doenet-w0221": "award-list-compared-with-one-value",
    "doenet-w0222": "angle-not-a-number",
    "doenet-w0223": "update-value-list-not-set",
    "doenet-w0224": "reference-name-item-type-unreadable",
    "doenet-w0225": "interval-endpoints-too-many",
    "doenet-w0228": "matching-no-responses",
    "doenet-w0229": "matching-reference-not-response",
    "doenet-w0230": "matching-premise-multiple-matches",
    "doenet-w0231": "matching-group-multiple-responses",
    "doenet-w0240": "matching-nested-match",
    "doenet-w0241": "matching-all-premises-hidden",
    "doenet-w0242": "matching-no-premises",
    "doenet-w0243": "cardsort-no-cards",
    "doenet-w0244": "cardsort-no-piles",
    "doenet-w0245": "cardsort-empty-pile",
    "doenet-w0246": "cardsort-non-card-in-pile",
    "doenet-w0247": "cardsort-nested-pile",
    "doenet-w0248": "cardsort-indistinguishable-cards",
    "doenet-w0249": "function-argument-count",
    "doenet-w0250": "cardsort-response-in-pile",
    "doenet-w0251": "derivative-variables-drop-inputs",
    "doenet-w0252": "collect-component-type-missing",
    "doenet-w0254": "weight-ignored-without-aggregate-scores",
    "doenet-w0255": "parsons-no-solution-blocks",
    "doenet-w0256": "parsons-distractor-in-any-order",
    "doenet-w0257": "parsons-indent-out-of-range",
    "doenet-w0258": "parsons-nested-any-order",
    "doenet-w0259": "parsons-block-outside-parsons",
    "doenet-w0260": "parsons-horizontal-ignores-indent",
    "doenet-w0261": "parsons-horizontal-block-too-long",
    "doenet-w0262": "parsons-any-order-too-few",
    "doenet-w0263": "parsons-single-solution-block",
    "doenet-w0264": "parsons-empty-block",
    "doenet-w0265": "parsons-duplicate-blocks",
    "doenet-w0266": "tabular-column-cells-ignored",
    "doenet-w0267": "deprecated-typed-list-tag",
    "doenet-w0268": "operator-no-items",
    "doenet-w0269": "component-size-percentage-does-nothing",
    "doenet-w0270": "for-answer-not-an-answer",
    "doenet-w0271": "credit-not-a-number",
    "doenet-w0272": "aggregate-scores-false-with-check-work",
    "doenet-w0273": "variant-num-variants-limited",
    "doenet-w0274": "variant-names-unused",
    "doenet-w0275": "variant-seeds-no-effect",
    "doenet-w0276": "variant-seeds-too-few",
    "doenet-w0277": "attribute-empty-ignored",
    "doenet-w0278": "weight-below-zero-counts-zero",
    "doenet-w0279": "attribute-text-not-a-word",
    "doenet-w0280": "prefigure-field-line-opacity-ignored",

    "doenet-e0001": "pretzel-circuit-first-problem-distractor",
    "doenet-e0002": "component-type-invalid",
    "doenet-e0003": "attribute-repeated",
    "doenet-e0004": "attribute-invalid-for-component",
    "doenet-e0005": "composite-circular-dependency",
    "doenet-e0006": "doenetml-version-not-found",
    "doenet-e0007": "parse-invalid-doenetml",
    "doenet-e0008": "parse-tag-missing-close-tag",
    "doenet-e0009": "parse-tag-error",
    "doenet-e0010": "parse-attribute-missing-value",
    "doenet-e0011": "parse-attribute-invalid",
    "doenet-e0012": "parse-attribute-value-invalid",
    "doenet-e0013": "parse-attribute-value-quote-mismatch",
    "doenet-e0014": "parse-open-tag-name-missing",
    "doenet-e0015": "parse-tag-not-closed",
    "doenet-e0016": "parse-self-closing-tag-name-missing",
    "doenet-e0017": "parse-self-closing-tag-not-closed",
    "doenet-e0018": "parse-tag-invalid-attributes",
    "doenet-e0019": "parse-close-tag-name-missing",
    "doenet-e0020": "parse-attribute-value-unquoted",
    "doenet-e0021": "parse-close-tag-without-open-tag",
    "doenet-e0022": "parse-close-tag-mismatched",
    "doenet-e0023": "parser-node-unconvertible",
    "doenet-e0024": "component-name-invalid-start",
    "doenet-e0025": "name-attribute-invalid",
    "doenet-e0026": "answer-video-watched-missing-video",
    "doenet-e0027": "answer-video-watched-video-not-reference",
    "doenet-e0028": "answer-name-not-single-text",
    "doenet-e0029": "external-doenetml-recursion-limit",
    "doenet-e0030": "external-doenetml-unavailable",
    "doenet-e0031": "external-doenetml-type-mismatch",
    "doenet-e0032": "select-variant-name-option-count-mismatch",
    "doenet-e0033": "select-variant-name-without-options",
    "doenet-e0034": "select-variant-name-not-possible",
    "doenet-e0035": "select-too-few-options",
    "doenet-e0036": "select-from-sequence-too-few-values",
    "doenet-e0037": "select-from-sequence-indices-count-mismatch",
    "doenet-e0038": "select-from-sequence-indices-not-integers",
    "doenet-e0039": "select-from-sequence-index-excluded",
    "doenet-e0040": "select-from-sequence-indices-excluded-combination",
    "doenet-e0041": "select-from-sequence-coprime-not-positive-integers",
    "doenet-e0042": "select-from-sequence-coprime-common-factor",
    "doenet-e0043": "select-from-sequence-coprime-single-number",
    "doenet-e0044": "select-from-sequence-excluded-too-many-combinations",
    "doenet-e0045": "select-from-sequence-coprime-none-found",
    "doenet-e0046": "select-from-sequence-too-few-unique-values",
    "doenet-e0047": "select-prime-numbers-too-few-values",
    "doenet-e0048": "select-prime-numbers-values-count-mismatch",
    "doenet-e0049": "select-prime-numbers-values-not-prime",
    "doenet-e0050": "select-prime-numbers-values-excluded-combination",
    "doenet-e0051": "select-prime-numbers-excluded-too-many-combinations",
    "doenet-e0052": "select-random-combination-fluke",
    "doenet-e0053": "select-random-value-fluke",
    "doenet-e0054": "attribute-name-invalid-start",
    "doenet-e0055": "module-attribute-refers-to-itself",
    "doenet-e0056": "extend-attribute-changes-content",
    "doenet-e0057": "extend-children-change-content",
    "doenet-e0058": "extend-choice-input-choices",
    "doenet-e0059": "extend-choice-input-shuffle-order",
    "doenet-e0060": "extend-module-attribute",
    "doenet-e0061": "extend-part-of-choosing-tag",
    "doenet-e0062": "type-change-input-from-value",
    "doenet-e0063": "type-change-from-container",
    "doenet-e0064": "type-change-composite-not-one",
    "doenet-e0065": "type-change-unrelated",
    "doenet-e0066": "type-change-composite-types-differ",
    "doenet-e0067": "type-change-composite-type-unknown",
    "doenet-e0068": "copy-with-state-changes-choice",
    "doenet-e0069": "copy-with-state-adds-options",
    "doenet-e0070": "choice-parameter-reader-changeable",
    "doenet-e0071": "type-change-own-type-only",
    "doenet-e0072": "attribute-empty",
    "doenet-e0073": "choice-not-always-possible",
    "doenet-e0074": "choice-parameter-not-analysable",
    "doenet-e0075": "choice-parameter-not-a-number",
    "doenet-e0076": "reorder-items-of-several-types",
    "doenet-e0077": "sort-item-of-several",
    "doenet-e0078": "extend-award-or-choice",
    "doenet-e0079": "variant-name-unknown",
    "doenet-e0080": "sort-needs-sort-by-prop",
    "doenet-e0081": "repeat-for-items-of-several-types",
    "doenet-e0082": "answer-responses-of-several-types",
    "doenet-e0083": "extend-answer-grading-attribute",
    "doenet-e0084": "extend-answer-children",
    "doenet-e0085": "variant-control-reference",
    "doenet-e0086": "variant-name-repeated",
    "doenet-e0087": "variants-all-excluded",
    "doenet-e0088": "variant-control-made-from",
    "doenet-e0089": "attribute-not-a-number",
    "doenet-e0090": "attribute-written-as-reference",
    "doenet-e0091": "property-type-undecided",
    "doenet-e0092": "answer-type-disagrees-with-input",
    "doenet-e0093": "reference-name-missing-in-some-branch",
    "doenet-e0094": "reference-name-type-changes-with-branch",
    "doenet-e0095": "reference-index-into-branches",
    "doenet-e0096": "update-value-type-disagrees-with-target",
    "doenet-e0097": "update-value-targets-of-several-types",
    "doenet-e0098": "list-math-child-with-commas",
    "doenet-e0099": "list-type-unknown",
    "doenet-e0100": "input-written-where-not-shown",
    "doenet-e0101": "answer-response-field-names-nothing",
    "doenet-e0102": "answer-response-singular-of-several",
    "doenet-e0103": "reference-index-into-select-of-no-options",
    "doenet-e0104": "reference-names-nothing",
    "doenet-e0105": "reference-names-several",
    "doenet-e0106": "reference-property-not-on-component",
    "doenet-e0107": "style-definition-style-zero",
    "doenet-e0108": "graphical-style-number-zero",
    "doenet-e0109": "component-size-past-all-the-space-unusable",
    "doenet-e0110": "component-size-percentage-height-unusable",
    "doenet-e0111": "credit-out-of-range",
    "doenet-e0112": "graph-aspect-ratio-not-positive",
    "doenet-e0113": "references-are-responses-names-nothing",
    "doenet-e0114": "weight-below-zero",

    "doenet-a0001": "accessibility-short-description-or-decorative",
    "doenet-a0002": "accessibility-video-short-description",
    "doenet-a0003": "accessibility-input-short-description-or-label",
    "doenet-a0004": "accessibility-answer-input-short-description-or-label",
    "doenet-a0005": "accessibility-short-description-contains-math",
    "doenet-a0006": "accessibility-section-title-insufficient-contrast",
    "doenet-a0007": "style-definition-insufficient-contrast",
    "doenet-a0008": "style-definition-dark-mode-text-background-contrast",
    "doenet-a0009": "style-definition-dark-mode-text-canvas-contrast",
} as const satisfies Record<string, MessageKey>;

/**
 * The cells core's own codes (`cells-…`) that have an entry, in alphabetical
 * order. They are not yet in `diagnostic-codes.lock.json`: until a release
 * has that core, one may still be merged into another or renamed. The codes
 * with no entry yet are listed in `test/cellsDiagnosticCodes.test.ts`.
 */
export const CELLS_DIAGNOSTIC_CODES = {
    "cells-action-never-acts": "action-can-never-act",
    "cells-action-refused": "action-refused-now",
    "cells-action-unsupported": "action-changes-components",
    "cells-ambiguous-iteration": "reference-iteration-of-several",
    "cells-anchor-may-be-no-point": "anchor-may-be-no-point",
    "cells-annotation-ref": "annotation-ref-not-usable",
    "cells-annotation-unread": "annotation-never-read",
    "cells-answer-in-math": "answer-inside-math",
    "cells-arity-mismatch": "reference-value-count",
    "cells-attribute-ignored": "attribute-does-nothing",
    "cells-bad-attribute-value": "attribute-value-not-taken",
    "cells-bad-collect": "collect-missing-from-or-component-type",
    "cells-bad-keyword": "attribute-value-not-a-keyword",
    "cells-bad-math": "math-not-read",
    "cells-bad-size": "attribute-value-not-a-size",
    "cells-bad-style-value": "style-value-not-taken",
    "cells-banned": "not-allowed-here",
    "cells-boundary-values-empty": "region-boundary-values-written-empty",
    "cells-boxed-referent": "reference-to-component-in-error",
    "cells-choice-domain": "random-numbers-range-empty",
    "cells-choice-not-constant": "choice-parameter-may-change",
    "cells-circle-points-in-a-line": "circle-through-points-in-a-line",
    "cells-clamp-empty-range": "clamp-number-range-empty",
    "cells-cobweb-point": "cobweb-polyline-point-invalid",
    "cells-collect-gathers-nothing": "collect-gathers-nothing",
    "cells-collect-numbers-may-change": "collect-numbers-may-change",
    "cells-constraint-may-have-no-object": "constraint-may-have-no-object",
    "cells-coprime-one": "select-from-sequence-coprime-ignored-for-one",
    "cells-data-point-left-out": "best-fit-line-data-point-left-out",
    "cells-default-entry-from-a-reader": "matrix-default-entry-from-input",
    "cells-matrix-size-controls": "matrix-input-size-controls-not-drawn",
    "cells-matrix-size-from-a-reader": "matrix-input-size-from-input",
    "cells-dropped-coordinate": "coordinate-third-dropped",
    "cells-dynamic-index": "reference-index-form-unsupported",
    "cells-entry-name": "reference-entry-by-made-name",
    "cells-evaluates-nothing": "reference-evaluates-nothing",
    "cells-function-points-may-meet": "function-points-may-share-x",
    "cells-function-points-one-x": "function-points-share-x",
    "cells-graph-bounds-cross": "graph-bounds-cross",
    "cells-graph-bounds-may-cross": "graph-bounds-may-cross",
    "cells-is-response-outside-award": "is-response-outside-award",
    "cells-angle-lines-may-not-meet": "angle-lines-may-not-meet",
    "cells-angle-lines-never-meet": "angle-lines-never-meet",
    "cells-items-may-be-none": "operator-items-may-be-none",
    "cells-items-may-be-unsorted": "operator-items-may-be-unsorted",
    "cells-iterates-cannot": "function-iterates-none",
    "cells-label-labels-nothing": "label-labels-nothing",
    "cells-latex-from-input": "latex-from-input",
    "cells-legend-label-may-be-unpaired": "legend-label-may-not-be-drawn",
    "cells-legend-label-unpaired": "legend-label-not-drawn",
    "cells-limit-reached": "cells-limit-reached",
    "cells-line-one-point": "line-through-one-point-twice",
    "cells-function-variables-past-inputs": "function-variables-past-inputs",
    "cells-function-formula-ignored": "function-formula-ignored",
    "cells-curve-content-ignored": "curve-content-ignored",
    "cells-list-may-be-one": "list-compared-may-be-one",
    "cells-list-never-equal": "list-compared-never-equal",
    "cells-list-of-lists": "list-of-lists-unsupported",
    "cells-list-part-of-the-credit": "list-compared-part-of-the-credit",
    "cells-matching-premises-may-hide": "matching-premises-may-hide",
    "cells-misplaced-cascade-message": "cascade-message-not-shown",
    "cells-missing-attribute": "attribute-needed-missing",
    "cells-missing-operand": "math-operand-missing",
    "cells-no-constraint-object": "constraint-has-no-object",
    "cells-no-default-prop": "reference-has-no-value",
    "cells-no-entry": "reference-index-past-the-end",
    "cells-not-indexable": "reference-index-where-no-entries",
    "cells-not-a-subset": "subset-of-reals-not-a-subset",
    "cells-number-of-blank": "number-holds-blank",
    "cells-padded-coordinate": "coordinate-third-zero",
    "cells-parabola-above": "parabola-through-points-above-one-another",
    "cells-parabola-may-be-above":
        "parabola-through-points-may-stand-above-one-another",
    "cells-pattern-parameter-may-be-lacking":
        "pattern-parameter-may-be-lacking",
    "cells-parabola-too-many-points": "parabola-given-too-many-points",
    "cells-path-too-deep": "reference-goes-too-far",
    "cells-position-from-input": "position-from-input",
    "cells-coords-overridden-now": "coords-overridden-now",
    "cells-constraint-center-from-input": "constraint-center-from-input",
    "cells-constraint-angle-from-input": "constraint-angle-from-input",
    "cells-chart-value-from-input": "chart-value-from-input",
    "cells-chart-value-past-bound": "chart-value-past-bound",
    "cells-chart-bound-may-hide": "chart-bound-may-hide",
    "cells-chart-bounds-crossed": "chart-bounds-crossed",
    "cells-preselect-no-choice": "choice-input-preselect-names-none",
    "cells-quotes-compared": "text-compared-with-quotes",
    "cells-ref-no-text": "ref-no-text",
    "cells-reader-unmakes-shape": "shape-reader-can-unmake",
    "cells-shape-points-coincide": "shape-points-coincide",
    "cells-blank-coordinate": "point-blank-coordinate",
    "cells-radius-from-dragged-point": "radius-from-dragged-point",
    "cells-region-extra-function": "region-between-curves-function-ignored",
    "cells-ode-no-equation": "ode-system-no-equation",
    "cells-content-needed": "component-needs-content",
    "cells-region-needs-two-functions":
        "region-between-curves-needs-two-functions",
    "cells-fit-data-from-input": "fit-data-from-input",
    "cells-fit-variables-from-input": "fit-variables-from-input",
    "cells-input-may-be-held": "input-may-be-held",
    "cells-intersection-objects-vary": "intersection-objects-vary",
    "cells-renamed-prop": "reference-renamed-property",
    "cells-replaced-by-a-later-one": "replaced-by-a-later-one",
    "cells-radius-follows-drag": "radius-follows-drag",
    "cells-repeat-count-reads-iterations": "repeat-count-reads-iterations",
    "cells-request-lands-nowhere": "change-can-never-land",
    "cells-request-reaches-its-source-twice": "change-reaches-source-twice",
    "cells-parameter-may-empty": "parameter-empty-while-unusable",
    "cells-setting-default": "attribute-default-while-unusable",
    "cells-side-by-side-not-a-block": "side-by-side-child-not-a-block",
    "cells-slider-empty-range": "slider-range-empty",
    "cells-slider-reader-can-empty": "slider-reader-can-empty",
    "cells-sort-by-no-coordinate": "sort-by-no-coordinate",
    "cells-spreadsheet-cell-displaced": "spreadsheet-cell-displaced",
    "cells-style-definitions-not-needed": "style-definitions-not-needed",
    "cells-subset-may-be-none": "subset-of-reals-may-be-none",
    "cells-tally-category-may-repeat": "tally-category-may-repeat",
    "cells-tally-item-may-be-uncounted": "tally-item-may-be-uncounted",
    "cells-target-no-place": "search-sorted-target-not-a-number",
    "cells-too-large": "larger-than-can-be-built",
    "cells-type-cycle": "type-depends-on-itself",
    "cells-type-several": "type-from-several",
    "cells-uncopyable-type": "copy-unsupported",
    "cells-unknown-feedback-code": "feedback-codes-undefined",
    "cells-unsupported": "not-supported-yet",
    "cells-unsupported-attribute": "attribute-unsupported",
    "cells-value-does-not-fit": "reference-value-of-other-type",
    "cells-wrap-empty-range": "wrap-number-range-empty",
    "cells-atom-passed-over": "ion-atom-passed-over",
    "cells-no-element": "chemical-element-none-named",
    "cells-no-ionic-compound": "ionic-compound-charges-same-sign",
    "cells-ionic-compound-may-be-none": "ionic-compound-may-be-none",
    "cells-start-open-may-be-ignored": "start-open-may-be-ignored",
    "cells-not-used": "written-but-not-used",
    "cells-orbital-not-a-box": "orbital-diagram-entry-not-a-box",
    "cells-not-a-list-item": "list-draws-only-items",
    "cells-outside-cut-points": "bin-counts-items-outside",
    "cells-statistics-item-left-out": "statistics-item-left-out",
    "cells-pretzel-given-answer": "pretzel-given-answer-deprecated",
} as const satisfies Record<`cells-${string}`, MessageKey>;

/** Every code with a message: the registry's and the cells core's own. */
export const DIAGNOSTIC_CODES = {
    ...DOENET_DIAGNOSTIC_CODES,
    ...CELLS_DIAGNOSTIC_CODES,
} as const satisfies Record<string, MessageKey>;

export type DiagnosticCode = keyof typeof DIAGNOSTIC_CODES;

/**
 * Codes that are still reserved but no longer raised anywhere.
 *
 * A code outlives the call site that raised it: retiring one means the
 * situation stopped arising, not that the name became free. It stays in
 * {@link DIAGNOSTIC_CODES} so the lock keeps agreeing with the registry, and
 * it is listed here so `lint:i18n` knows the missing call site is deliberate.
 *
 * That check is the point of the list. Every other registered code must be
 * raised somewhere, so a consolidation that strands one — the renumbering
 * hazard, where a code survives in the registry after the last site that used
 * it moved to another number — fails the lint instead of shipping a name
 * nothing can ever produce. Retiring becomes an explicit line in a diff rather
 * than a silent consequence of deleting the last call site.
 *
 * `doenet-w0123` warned that a `<slopeField>`/`<vectorField>` child had
 * superseded the `function` attribute. That attribute was removed in favour of
 * a `<function>` child, so the two can no longer disagree and the situation
 * stopped arising.
 */
export const RETIRED_DIAGNOSTIC_CODES: ReadonlySet<DiagnosticCode> =
    new Set<DiagnosticCode>([
        "doenet-w0123",
        // Both named a remedy that no longer happens. Bare strings are read as
        // the type their content implies when none is written, so there is no
        // longer a reading to demand (`w0013`) nor a `math` to fall back to
        // (`w0014`, replaced by `w0145`, which says the value was ignored).
        "doenet-w0013",
        "doenet-w0014",
        // A `<pretzel extend>` given problems or a `mode` is an error now
        // (`e0056`, `e0057`), as any extend that would change what its
        // source makes (#2404).
        "doenet-w0178",
        // A field was given to PreFigure whole, and lost where its function
        // has no value. It is given the points where it has one (#5673).
        "doenet-w0172",
        // A select takes the choices a requested variant gives as given, and
        // never chooses again, so none of these can arise (#2389, DIAGNOSTICS-1.1).
        "doenet-e0037",
        "doenet-e0038",
        "doenet-e0039",
        "doenet-e0040",
        "doenet-e0048",
        "doenet-e0049",
        "doenet-e0050",
        // A choice never fails by chance (CHOICES-2.4): when its random draws
        // find nothing, a select draws among the valid choices exactly, and
        // whether any exists is decided before it draws.
        "doenet-e0052",
        "doenet-e0053",
        "doenet-i0057",
        // An index never selects a child of a container, with no deprecation
        // period (NAMES-1.3 revised): the reference names nothing, with `w0188`.
        "doenet-w0179",
        // Neither can be reached from authored DoenetML since names are
        // case-sensitive (NAMES-1.1, #2627 item 6). A tag that is no component
        // type, written with `copy` or `extend`, is `e0002` before a copy is
        // made; the parser keeps the first of an attribute written twice in
        // one case (with `w0201`, NAMES-1.1), so the core never sees both, and of one
        // written in two cases, one not given the component's spelling stays
        // an attribute the component doesn't have (`e0004`).
        "doenet-w0065",
        "doenet-e0003",
        // A name that is missing from a branch, or of different types in
        // two, is an error now (`e0093`, `e0094`, CHOICES-1.5): what it named would
        // change with the branch shown.
        "doenet-w0183",
        "doenet-w0184",
        // An attribute a tag doesn't have is the error `e0004` on a `copy`,
        // `copyWithState` or `extend` too, as written plainly (DIAGNOSTICS-2.8, #2675).
        "doenet-w0187",
        // How many build passes a repeat costs is the core's own work, which
        // no author can change, so it is no diagnostic (#4875).
        "cells-repeat-count-reads-iterations",
    ]);

/**
 * The shape every code has to match: `doenet-` + severity letter + 4 digits,
 * or `cells-` + words for one of the cells core's own.
 *
 * The rule `lint:i18n` holds a newly registered code to. Not re-exported from
 * the package index: a consumer should look a code up in
 * {@link DIAGNOSTIC_CODES}, never parse it.
 */
export const DIAGNOSTIC_CODE_PATTERN =
    /^(?:doenet-[weia]\d{4}|cells-[a-z]+(?:-[a-z]+)*)$/;

export function isDiagnosticCode(code: string): code is DiagnosticCode {
    return Object.prototype.hasOwnProperty.call(DIAGNOSTIC_CODES, code);
}

/**
 * Codes the cells core sends for a situation their catalog entry doesn't
 * describe (#4042): a diagnostic with one of these shows the core's own
 * `message` in every language, as one whose args leave a placeholder of
 * its entry empty does, since the entry, translated, would say what isn't
 * so. Each keeps its code; its entry is to choose the sentence for the
 * cells situation by an arg, today's sentence the default (#4800), and it
 * comes off this list when the core sends that arg.
 */
export const CORE_MESSAGE_ONLY_CODES: ReadonlySet<DiagnosticCode> =
    new Set<DiagnosticCode>([
        // A reference to a group or a list of several components, where one
        // value is read; the entry is about a number read as a boolean.
        "doenet-w0203",
        // An input in an answer with a label of its own, which the answer's
        // label doesn't show over; the entry is about an answer of several
        // inputs, which its label labels none of.
        "doenet-w0209",
        // A write to a target that can never take one, a fixed list among
        // them; the entry names only entries computed from other values.
        "doenet-w0223",
        // An interval whose endpoints include a list a reader counts, as an
        // info at load; the entry is about one written with a count of
        // endpoints, which it names (#3798).
        "doenet-w0225",
    ]);

/**
 * A list argument, joined by `Intl.ListFormat` at format time rather than by
 * the code that produced it.
 *
 * The `type` picks which join: `conjunction` is the "a, b, and c" of a
 * sentence, `unit` the bare "a, b, c" of an enumeration. English differs
 * between them and other languages differ again, which is exactly why the
 * join cannot happen where the diagnostic is raised — it happens once the
 * reader's language is known.
 */
export type DiagnosticListArg = {
    list: readonly string[];
    type?: "conjunction" | "disjunction" | "unit";
};

export type DiagnosticArgValue =
    string | number | boolean | readonly string[] | DiagnosticListArg;

/**
 * Arguments filling a diagnostic message's blanks.
 *
 * Structured-cloneable on purpose: these cross the worker boundary as data, so
 * the main thread can re-render the message in a language the worker never
 * saw.
 */
export type DiagnosticArgs = Record<string, DiagnosticArgValue>;

/**
 * The parts of a diagnostic record this module needs.
 *
 * `null` is accepted beside `undefined` for both optional halves, because some
 * of what gets formatted arrives as component state rather than as a record a
 * caller assembled — a state variable defaults to `null`, not to absent — and
 * either way it means "nothing to render from, use the English".
 */
export type FormattableDiagnostic = {
    message: string;
    code?: string | null;
    args?: DiagnosticArgs | null;
};

/**
 * The list a value stands for — a bare array, or `{list, type}` — or
 * `undefined` if it is not a list at all.
 *
 * The shape is tested for rather than asserted, because the call sites that
 * build these arguments are untyped JavaScript components:
 * {@link DiagnosticArgValue} says what they are meant to pass, not what they
 * can.
 */
function asListArg(value: unknown): DiagnosticListArg | undefined {
    if (Array.isArray(value)) {
        return { list: value };
    }
    if (typeof value === "object" && value !== null && "list" in value) {
        const candidate = value as DiagnosticListArg;
        return Array.isArray(candidate.list) ? candidate : undefined;
    }
    return undefined;
}

/**
 * Lower {@link DiagnosticArgs} to what Fluent accepts.
 *
 * Fluent has no list type, so every list becomes a joined string. Each one
 * also contributes `<name>Count`, because a message that names a list almost
 * always has to agree a verb with how many things are in it, and a count the
 * catalog derives itself can never disagree with the list beside it.
 *
 * Total over any value, not only the ones {@link DiagnosticArgValue} allows,
 * and over an absent bag of them. This runs inside the worker, at the point a
 * state variable raises the diagnostic, so a component that passes `null` for
 * `args` itself, or `undefined` for one argument, or an array of numbers, must
 * get a wrong-looking message rather than a `TypeError` out of its own
 * definition — the same reasoning that makes an unregistered code render as
 * itself. Anything unrecognized is stringified, which is visible in the
 * message and so gets noticed; a boolean lands there too, as `"true"` or
 * `"false"`, which is the form a Fluent selector would compare against anyway.
 */
function lowerArgs(
    args: DiagnosticArgs | null | undefined,
    locale: string,
): Record<string, string | number> | undefined {
    // `null` as well as `undefined`: an untyped call site can pass one as
    // easily as leave the property off, and `Object.entries(null)` throws.
    if (args == null) {
        return undefined;
    }
    const lowered: Record<string, string | number> = {};
    for (const [name, value] of Object.entries(args)) {
        if (typeof value === "string" || typeof value === "number") {
            lowered[name] = value;
            continue;
        }
        const listArg = asListArg(value);
        if (listArg === undefined) {
            lowered[name] = String(value);
            continue;
        }
        // `Intl.ListFormat` rejects a non-string element outright, so the
        // elements are coerced rather than trusted.
        lowered[name] = listFormatFor(locale, listArg.type).format(
            listArg.list.map((item) => String(item)),
        );
        lowered[`${name}Count`] = listArg.list.length;
    }
    return lowered;
}

/** Renders a diagnostic's message in one language. */
export type DiagnosticFormatter = (diagnostic: FormattableDiagnostic) => string;

/**
 * Build the formatter for a resolved UI locale.
 *
 * @param translate A translator over that locale's catalogs — the same one the
 *   surrounding chrome renders with.
 * @param locale The resolved `uiLocale`. Used for `Intl.ListFormat` when the
 *   translator can't say which locale a message resolved in.
 *
 * The English already on the record is passed as the fallback, so a code with
 * no message in the negotiated chain renders what the worker wrote rather than
 * a bare key.
 *
 * Lists are joined in the language of the message that actually resolves, not
 * of the reader: a partial translation is legitimate, and its untranslated
 * half falls back to English, which should not come out with its list joined
 * in the reader's language ("slope et length are ignored").
 */
export function createDiagnosticFormatter(
    translate: Translator,
    locale: string,
): DiagnosticFormatter {
    return (diagnostic) => {
        const { code } = diagnostic;
        if (code == null || !isDiagnosticCode(code)) {
            return diagnostic.message;
        }
        const key = DIAGNOSTIC_CODES[code];
        return translate(
            key,
            lowerArgs(diagnostic.args, translate.localeOf?.(key) ?? locale),
            diagnostic.message,
        );
    };
}

/**
 * The English translator diagnostics are written with, built on first use.
 *
 * Deferred rather than built at module scope for the same reason
 * `EN_CHROME_TRANSLATOR` in `./chrome` is: this module is bundled into the
 * worker, and a document that raises no diagnostics should not pay to parse
 * the catalogs.
 */
let enTranslator: Translator | undefined;

/**
 * Render a code's message in English.
 *
 * What the worker puts on the record as `message`. Deriving it from the
 * catalog rather than leaving the English at the call site is the point: the
 * two cannot drift, and everything reading `message` inside the worker — the
 * dedupe in `DiagnosticsManager`, the ~900 tests that assert exact strings —
 * keeps seeing the string it saw before.
 *
 * An unregistered code renders as itself rather than throwing. The call sites
 * are untyped JavaScript components, so `lint:i18n` is what catches a typo'd
 * code; until it does, a bad code must not take a state-variable definition
 * down with it. Hence {@link isDiagnosticCode} rather than an `undefined`
 * check: a code that happens to name something on `Object.prototype`
 * (`"toString"`) would otherwise resolve to a function and blow up in the
 * translator. `String` for the same reason: a call site that left `code` out
 * altogether still has to produce a `message`, and "undefined" on screen is
 * findable where a record with no message at all is a crash somewhere else.
 */
export function formatEnglishDiagnostic(
    code: DiagnosticCode,
    args?: DiagnosticArgs,
): string {
    if (!isDiagnosticCode(code)) {
        return String(code);
    }
    const key = DIAGNOSTIC_CODES[code];
    enTranslator ??= createTranslator([], {});
    return enTranslator(key, lowerArgs(args, DEFAULT_LOCALE), code);
}

/**
 * The English translator {@link missingDiagnosticArgs} formats with, and the
 * variables it last found missing: Fluent reports each it can't find, in a
 * message's text, its selectors and the terms it references, through
 * `onError`.
 */
let checkingTranslator: Translator | undefined;
let unknownVariables: string[] = [];

/**
 * The variables a code's English entry reads that `args` doesn't supply, in
 * its text, its selectors (`{ $hasSuggestion -> … }`, which fall to their
 * default branch without one) and the terms it references; empty when the
 * args fill it all, or the code is no registry code. A diagnostic whose
 * args leave one empty is shown by its core's `message` in every language
 * (#4042): the entry, translated, would say less than the message, or show
 * its blanks. Every locale's entry reads the variables the English one does.
 */
export function missingDiagnosticArgs(
    code: string,
    args?: DiagnosticArgs | null,
): string[] {
    if (!isDiagnosticCode(code)) {
        return [];
    }
    checkingTranslator ??= createTranslator(
        [],
        {},
        {
            useIsolating: false,
            onError: (error) => {
                const unknown = /Unknown variable: \$(\w+)/.exec(String(error));
                if (unknown) unknownVariables.push(unknown[1]);
            },
        },
    );
    unknownVariables = [];
    checkingTranslator(
        DIAGNOSTIC_CODES[code],
        lowerArgs(args, DEFAULT_LOCALE),
        code,
    );
    return [...new Set(unknownVariables)].sort();
}
