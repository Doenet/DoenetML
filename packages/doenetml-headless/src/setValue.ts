import type {
    HeadlessAction,
    HeadlessComponent,
    HeadlessCore,
} from "@doenet/utils";
import { HeadlessError } from "./errors";

/**
 * What `setValue` drives: either a path from the document root (`"x"`,
 * `"$r[3].g.mi"`), or an answer's path and the position of one of the
 * answer's own inputs, numbered from 1. The second form reaches an input that
 * has no name of its own, such as the one `<answer name="ans">x</answer>`
 * makes for itself.
 *
 * Either way the path must reach exactly one component from the root, each
 * step resolving uniquely from the one before: that is the component's stable
 * key. A name that is not unique from the root is no key, so its component
 * cannot be driven, and neither can an input of an answer that has none.
 */
export type ValueTarget = string | { answer: string; position: number };

/**
 * The raw value `setValue` gives a component, by its type: what a student
 * enters or drags to, not the response an answer makes of it.
 *
 * - `mathInput`: the LaTeX typed, a string.
 * - `textInput`: the text, a string.
 * - `booleanInput`: a boolean.
 * - `choiceInput`: the selected choices' positions, numbered from 1 (an array,
 *   or one number), in the order the reader sees the choices: one unless the
 *   input has `selectMultiple`, each at most once, none of a disabled choice.
 *   A list of choices selects them in increasing position, as its checkboxes
 *   do; an inline one in the order given, as its dropdown keeps the order
 *   they were picked.
 * - `fractionInput`: `{ numerator, denominator }`, each the LaTeX typed.
 * - `matrixInput`: the LaTeX of each cell, as an array of rows; its shape must
 *   be the matrix's.
 * - `point`: its coordinates, `[x, y]` or `[x, y, z]` as the point has,
 *   moved as a drag does.
 */
export type ValueToSet =
    | string
    | boolean
    | number
    | number[]
    | string[][]
    | { numerator: string; denominator: string };

/** The component types `setValue` sets: the inputs it knows, and `<point>`. */
export const SETTABLE_COMPONENT_TYPES = [
    "mathInput",
    "textInput",
    "booleanInput",
    "choiceInput",
    "fractionInput",
    "matrixInput",
    "point",
] as const;

/**
 * Give an input or a point a raw value, with the actions its renderer would
 * send, and wait for the document to settle.
 *
 * Refuses, with a `HeadlessError`, a target with no stable key (`noStableKey`)
 * or that names nothing (`notFound`), a component of a type it does not know
 * (`unsupportedTarget`, never a guess), a disabled or fixed input, a point that
 * cannot be moved, or a disabled choice (`targetDisabled`), and a value of the wrong
 * shape (`invalidValue`). Refuses as `targetDisabled`, too, a value that was
 * sent and not taken: an input bound to a fixed component keeps its value,
 * and a point that extends one with a fixed location stays put. A value the
 * target already has is not refused for coming from a fixed source. Where the
 * document refuses part of the
 * change, the rest of it may have been made. Not caught: a value the document
 * turns into exactly the value the input already has is refused, and a point
 * whose coordinates come from a fixed `<math>` or `<number>` stays put without
 * a refusal (see the README).
 */
export async function setValue(
    core: HeadlessCore,
    target: ValueTarget,
    value: ValueToSet,
): Promise<void> {
    const component = await resolveValueTarget(core, target);
    const where = describeTarget(target);

    if (
        !(SETTABLE_COMPONENT_TYPES as readonly string[]).includes(
            component.componentType,
        )
    ) {
        throw new HeadlessError(
            "unsupportedTarget",
            `${where} is a <${component.componentType}>, which setValue does not set. It sets ${SETTABLE_COMPONENT_TYPES.map((t) => `<${t}>`).join(", ")}.`,
        );
    }

    await refuseIfDisabled(core, component, where, value);

    switch (component.componentType) {
        case "mathInput":
            await typeMath(
                core,
                component.componentIdx,
                expectString(value, where),
                where,
            );
            return;
        case "textInput": {
            const text = expectString(value, where);
            const before = await readProperty(
                core,
                component.componentIdx,
                "value",
            );
            const alreadyHas = same(text, before);
            await send(
                core,
                where,
                {
                    componentIdx: component.componentIdx,
                    actionName: "updateImmediateValue",
                    args: { text },
                },
                { alreadyHas },
            );
            await send(
                core,
                where,
                {
                    componentIdx: component.componentIdx,
                    actionName: "updateValue",
                },
                { alreadyHas },
            );
            await expectTaken(
                core,
                component.componentIdx,
                "value",
                text,
                before,
                where,
            );
            return;
        }
        case "booleanInput": {
            if (typeof value !== "boolean") {
                throw invalid(where, "a <booleanInput> takes true or false");
            }
            const before = await readProperty(
                core,
                component.componentIdx,
                "value",
            );
            await send(
                core,
                where,
                {
                    componentIdx: component.componentIdx,
                    actionName: "updateBoolean",
                    args: { boolean: value },
                },
                { alreadyHas: same(value, before) },
            );
            await expectTaken(
                core,
                component.componentIdx,
                "value",
                value,
                before,
                where,
            );
            return;
        }
        case "choiceInput":
            await selectChoices(core, component, value, where);
            return;
        case "fractionInput":
            await typeFraction(core, component, value, where);
            return;
        case "matrixInput":
            await typeMatrix(core, component, value, where);
            return;
        case "point":
            await movePoint(core, component, value, where);
            return;
    }
}

/**
 * Submit an answer, a `<pretzel>`, everything under a section-wide check
 * work (any container with a check-work button for what is inside it), as that
 * button does, or everything in the `<document>`. Rejects for any other
 * component.
 * `target` is a path from the root, with the same stable-key rule as
 * `setValue`.
 */
export async function submit(
    core: HeadlessCore,
    target: string,
): Promise<void> {
    const component = await resolveStable(core, target);
    const actionName =
        component.componentType === "answer" ||
        component.componentType === "pretzel"
            ? "submitAnswer"
            : "submitAllAnswers";
    await core.dispatchAction({
        componentIdx: component.componentIdx,
        actionName,
    });
}

async function resolveStable(
    core: HeadlessCore,
    path: string,
): Promise<HeadlessComponent> {
    const resolution = await core.resolvePath(path);
    switch (resolution.status) {
        case "resolved":
            return resolution.component;
        case "notFound":
            throw new HeadlessError(
                "notFound",
                `Nothing in the document answers to "${path}".`,
            );
        case "notUnique":
            throw new HeadlessError(
                "noStableKey",
                `"${path}" names more than one component from the document root, so it is not a stable key and cannot be driven. Give the component (or a container on its path) a name that is unique from the root.`,
            );
    }
}

async function resolveValueTarget(
    core: HeadlessCore,
    target: ValueTarget,
): Promise<HeadlessComponent> {
    if (typeof target === "string") {
        return resolveStable(core, target);
    }
    const { answer: answerPath, position } = target;
    const answer = await resolveStable(core, answerPath);
    if (answer.componentType !== "answer") {
        throw new HeadlessError(
            "notFound",
            `"${answerPath}" is a <${answer.componentType}>, not an <answer>.`,
        );
    }
    const inputs =
        (await core.getAnswers()).find(
            (a) => a.componentIdx === answer.componentIdx,
        )?.inputs ?? [];
    if (
        !Number.isInteger(position) ||
        position < 1 ||
        position > inputs.length
    ) {
        throw new HeadlessError(
            "notFound",
            `The answer "${answerPath}" has ${inputs.length} input${inputs.length === 1 ? "" : "s"} of its own; there is none at position ${position}.`,
        );
    }
    return inputs[position - 1];
}

function describeTarget(target: ValueTarget) {
    return typeof target === "string"
        ? `"${target}"`
        : `Input ${target.position} of the answer "${target.answer}"`;
}

function invalid(where: string, rule: string) {
    return new HeadlessError("invalidValue", `${where}: ${rule}.`);
}

function expectString(value: ValueToSet, where: string): string {
    if (typeof value !== "string") {
        throw invalid(where, "this input takes a string");
    }
    return value;
}

async function refuseIfDisabled(
    core: HeadlessCore,
    component: HeadlessComponent,
    where: string,
    value: ValueToSet,
) {
    // An input or point that cannot change ignores the actions sent to it, so
    // a value set on one would silently not be there. A fixed input (`fixed`
    // on it or on a container) is one, though it is not disabled.
    const { disabled, fixed, fixLocation, draggable } =
        await core.readProperties(component.componentIdx, [
            "disabled",
            "fixed",
            "fixLocation",
            "draggable",
        ]);
    if (component.componentType === "point") {
        if (
            (fixed === true || fixLocation === true || draggable === false) &&
            !(await pointHas(core, component, value))
        ) {
            throw new HeadlessError(
                "targetDisabled",
                `${where} is a point that cannot be moved (fixed, its location fixed, or not draggable).`,
            );
        }
    } else if (disabled === true) {
        throw new HeadlessError(
            "targetDisabled",
            `${where} is disabled (for example, its answer has no attempts left), so it does not take a value.`,
        );
    } else if (fixed === true) {
        throw new HeadlessError(
            "targetDisabled",
            `${where} is fixed, so it does not take a value.`,
        );
    }
}

/** Whether point `component` is where `value` would put it: a move that
 * changes nothing, which a fixed point, or one whose location comes from a
 * fixed one (INHERITANCE-1.6), does not refuse. */
async function pointHas(
    core: HeadlessCore,
    component: HeadlessComponent,
    value: ValueToSet,
) {
    const { xs } = await core.readProperties(component.componentIdx, ["xs"]);
    return same(value, xs);
}

/**
 * Send an action for `setValue`, and refuse (`targetDisabled`) if the core
 * refused a change it asked for because a component is `fixed` or has
 * `fixLocation`: the target itself, or one it is bound to or extends, such as
 * the location-fixed point a `<point extend>` takes its location from. When
 * the target `alreadyHas` the value sent, a refusal changes nothing, so it is
 * not refused.
 */
async function send(
    core: HeadlessCore,
    where: string,
    action: HeadlessAction,
    { alreadyHas = false }: { alreadyHas?: boolean } = {},
) {
    const { refusedChanges } = await core.dispatchAction(action);
    const refusal = refusedChanges[0];
    if (refusal && !alreadyHas) {
        throw new HeadlessError(
            "targetDisabled",
            refusal.reason === "fixLocation"
                ? `${where} did not take the value: its location comes from a component whose location is fixed.`
                : `${where} did not take the value: it is bound to, or extends, a component that is fixed.`,
        );
    }
}

function same(a: unknown, b: unknown) {
    return JSON.stringify(a) === JSON.stringify(b);
}

async function readProperty(
    core: HeadlessCore,
    componentIdx: number,
    propertyName: string,
) {
    return (await core.readProperties(componentIdx, [propertyName]))[
        propertyName
    ];
}

/**
 * Refuse (`targetDisabled`) if an input did not take the value it was sent:
 * `propertyName` still has the value it had `before`, though the value sent
 * was another. An input whose value comes from a component that does not
 * change, such as one `bindValueTo` a fixed component, keeps that
 * component's value. An input whose value changed took the value, even if
 * the document made something else of it (a bound `<math simplify>`
 * simplifying it, or a bound `<number>` writing it its own way).
 */
async function expectTaken(
    core: HeadlessCore,
    componentIdx: number,
    propertyName: string,
    sent: unknown,
    before: unknown,
    where: string,
) {
    const after = await readProperty(core, componentIdx, propertyName);
    if (same(after, before) && !same(sent, before)) {
        throw new HeadlessError(
            "targetDisabled",
            `${where} did not take the value: it kept ${JSON.stringify(after)}, so its value comes from something that did not change (for example, it is bound to a fixed component).`,
        );
    }
}

async function typeMath(
    core: HeadlessCore,
    componentIdx: number,
    latex: string,
    where: string,
) {
    const before = await readProperty(core, componentIdx, "value");
    // A keystroke of what the input already holds changes nothing, so a
    // refusal of it (an input bound to a fixed component) is no refusal.
    const holds =
        String(before) === latex.trim() ||
        same(latex, await readProperty(core, componentIdx, "latex"));
    await send(
        core,
        where,
        {
            componentIdx,
            actionName: "updateRawValue",
            args: { rawRendererValue: latex },
        },
        { alreadyHas: holds },
    );
    // What was typed, as the math the input makes of it
    const typed = await readProperty(core, componentIdx, "immediateValue");
    await send(
        core,
        where,
        { componentIdx, actionName: "updateValue" },
        { alreadyHas: holds || same(typed, before) },
    );
    // What it held already it keeps, taken or refused.
    if (holds) return;
    await expectTaken(core, componentIdx, "value", typed, before, where);
}

/**
 * Which of a `<choiceInput>`'s choices are disabled, in the order the reader
 * sees them, which is the order the positions given to `setValue` count in.
 * The input draws its choices in that order (shuffled, with `shuffleOrder`),
 * each drawn disabled or not, so this reads what the input draws: the
 * document as flat DAST. Nothing it reads is the core's own state.
 */
async function shownChoicesDisabled(
    core: HeadlessCore,
    input: HeadlessComponent,
): Promise<unknown[] | undefined> {
    const flatDast = await core.getFlatDast();
    const element = flatDast.elements.find(
        (element) =>
            element?.type === "element" &&
            element.data.id === input.componentIdx,
    );
    const choicesDisabled =
        element?.type === "element"
            ? element.data.props?.choicesDisabled
            : undefined;
    return Array.isArray(choicesDisabled) ? choicesDisabled : undefined;
}

async function selectChoices(
    core: HeadlessCore,
    input: HeadlessComponent,
    value: ValueToSet,
    where: string,
) {
    const selectedIndices = typeof value === "number" ? [value] : value;
    const { numChoices, selectMultiple, inline } = await core.readProperties(
        input.componentIdx,
        ["numChoices", "selectMultiple", "inline"],
    );
    if (
        !Array.isArray(selectedIndices) ||
        !selectedIndices.every(
            (index) =>
                typeof index === "number" &&
                Number.isInteger(index) &&
                index >= 1 &&
                (typeof numChoices !== "number" || index <= numChoices),
        )
    ) {
        throw invalid(
            where,
            `a <choiceInput> takes the positions of the selected choices, whole numbers from 1 to ${numChoices}`,
        );
    }
    const indices = selectedIndices as number[];
    // What a reader can select: one choice at most unless the input selects
    // several, each once, and none that is disabled. The input itself would
    // take any list, and grade a selection no reader could make.
    if (new Set(indices).size !== indices.length) {
        throw invalid(where, "a <choiceInput> takes each choice at most once");
    }
    if (selectMultiple !== true && indices.length > 1) {
        throw invalid(
            where,
            "this <choiceInput> selects one choice; it takes one position",
        );
    }
    const choicesDisabled = await shownChoicesDisabled(core, input);
    const disabledIndex = indices.find(
        (index) => Array.isArray(choicesDisabled) && choicesDisabled[index - 1],
    );
    if (disabledIndex !== undefined) {
        throw new HeadlessError(
            "targetDisabled",
            `${where}: choice ${disabledIndex} is disabled, so it cannot be selected.`,
        );
    }
    // A list of checkboxes sends the selected positions in increasing order;
    // an inline dropdown sends them in the order they were picked, so for it
    // the order given here is the order picked.
    const sent = inline === true ? indices : [...indices].sort((a, b) => a - b);
    const before = await readProperty(
        core,
        input.componentIdx,
        "selectedIndices",
    );
    await send(
        core,
        where,
        {
            componentIdx: input.componentIdx,
            actionName: "updateSelectedIndices",
            args: { selectedIndices: sent },
        },
        { alreadyHas: same(sent, before) },
    );
    await expectTaken(
        core,
        input.componentIdx,
        "selectedIndices",
        sent,
        before,
        where,
    );
}

async function typeFraction(
    core: HeadlessCore,
    input: HeadlessComponent,
    value: ValueToSet,
    where: string,
) {
    if (
        typeof value !== "object" ||
        value === null ||
        Array.isArray(value) ||
        typeof value.numerator !== "string" ||
        typeof value.denominator !== "string"
    ) {
        throw invalid(
            where,
            "a <fractionInput> takes { numerator, denominator }, each the LaTeX typed",
        );
    }
    const [numerator, denominator] = await core.getChildren(input.componentIdx);
    // Its two boxes are math inputs of an internal type of their own.
    const isBox = (part?: HeadlessComponent) =>
        part?.componentType === "_fractionInputComponent";
    if (!isBox(numerator) || !isBox(denominator)) {
        throw Error(
            `${where}: the <fractionInput> does not have the two math inputs it is expected to.`,
        );
    }
    await typeMath(
        core,
        numerator.componentIdx,
        value.numerator,
        `${where} (its numerator)`,
    );
    await typeMath(
        core,
        denominator.componentIdx,
        value.denominator,
        `${where} (its denominator)`,
    );
}

async function typeMatrix(
    core: HeadlessCore,
    input: HeadlessComponent,
    value: ValueToSet,
    where: string,
) {
    const { numRows, numColumns } = await core.readProperties(
        input.componentIdx,
        ["numRows", "numColumns"],
    );
    if (
        !Array.isArray(value) ||
        value.length !== numRows ||
        !value.every(
            (row) =>
                Array.isArray(row) &&
                row.length === numColumns &&
                row.every((cell) => typeof cell === "string"),
        )
    ) {
        throw invalid(
            where,
            `a <matrixInput> takes the LaTeX of each cell as ${numRows} rows of ${numColumns} strings, its current size`,
        );
    }
    const cells = await core.getChildren(input.componentIdx);
    const rows = value as string[][];
    for (const [rowInd, row] of rows.entries()) {
        for (const [colInd, latex] of row.entries()) {
            const cell = cells[colInd + (numColumns as number) * rowInd];
            if (!cell) {
                throw Error(
                    `${where}: the <matrixInput> has no cell (${rowInd + 1}, ${colInd + 1}).`,
                );
            }
            await typeMath(
                core,
                cell.componentIdx,
                latex,
                `${where} (its cell in row ${rowInd + 1}, column ${colInd + 1})`,
            );
        }
    }
}

async function movePoint(
    core: HeadlessCore,
    component: HeadlessComponent,
    value: ValueToSet,
    where: string,
) {
    if (
        !Array.isArray(value) ||
        value.length < 2 ||
        value.length > 3 ||
        !value.every((x) => typeof x === "number" && Number.isFinite(x))
    ) {
        throw invalid(
            where,
            "a <point> takes [x, y] or [x, y, z], finite numbers",
        );
    }
    const { numDimensions, xs } = await core.readProperties(
        component.componentIdx,
        ["numDimensions", "xs"],
    );
    if (typeof numDimensions === "number" && value.length !== numDimensions) {
        // A drag moves every coordinate: a coordinate left out would keep its
        // value, and one past the point's dimensions would be dropped.
        throw invalid(
            where,
            `this <point> has ${numDimensions} coordinates; it takes ${numDimensions} numbers`,
        );
    }
    const [x, y, z] = value as number[];
    await send(
        core,
        where,
        {
            componentIdx: component.componentIdx,
            actionName: "movePoint",
            args: z === undefined ? { x, y } : { x, y, z },
        },
        { alreadyHas: same(value, xs) },
    );
}
