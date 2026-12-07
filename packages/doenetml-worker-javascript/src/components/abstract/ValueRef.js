import me from "math-expressions";
import { deepClone } from "@doenet/utils";
import BaseComponent from "./BaseComponent";
import {
    pathHasIndexComponents,
    referenceSlotDefinitions,
    emptyValueOfType,
    missingResponseValue,
    referentOrFallback,
    unorderedDefinition,
    valueMissingDefinition,
} from "./referenceSlotDefinitions";
import { currentReferentValue } from "../../utils/referentDescription";
import { BLANK_RENDERER_TYPE } from "../../utils/missing";
import { LIST_ENTRY_PREFIX } from "../../utils/listEntryReference";
import {
    CONTEXT_ATTRIBUTES,
    contextAttributeDefinition,
} from "../../utils/contextAttribute";
import {
    attributeShadowIsReference,
    shadowAttributeReference,
} from "../../utils/variableRefAttribute";
import {
    hiddenMadeForName,
    isNameAlone,
    madeForNameDependencies,
    parentDrawsValueReferences,
    variableOfCopiedReferentVariable,
    variableOfReferentVariable,
} from "../../utils/valueReference";

/**
 * A value reference: the component a bare `$n` becomes when it stands where
 * only a value is read, such as inside `<math>$n+1</math>` or in the content
 * of an attribute (`displayDigits="$n"`), or where its value is drawn, as in
 * `<p>The value is $n.</p>` (below).
 *
 * It reads one state variable of its referent and takes the place, in its
 * parent's child groups, of a component of `presentedComponentType`:
 * `number` for `$n` in a `<number>`, `math` for the same `$n` in a `<math>`,
 * where it reads `n.math` instead of `n.value`. `ChildMatcher` matches it by
 * the presented type. Written between the brackets of another reference's
 * path (`$i` of `$l[$i]`), it presents as an `integer` and gives that
 * reference its index (`refResolutionDependencies.ts`).
 *
 * It resolves its own reference. Made from the document
 * (`utils/dast/valueReferences.ts`), it carries the reference's
 * `refResolution` and resolves it the way a `_copy` does, re-resolving as
 * the index of `$P.xs[$i]` changes; made by a `_copy` that expanded
 * (`replacementFromProp` in `Copy.js`, for the references whose type is
 * only known at run time), its target is fixed in `doenetAttributes`. Either
 * way `referentInfo` names the referent and the variable, and `value` reads
 * that variable through a dependency determined by it, so a change of target
 * swaps the dependency and creates no component.
 *
 * It defines almost no state of its own. Whatever its parent asks of it that
 * it does not define (`displayDigits`, `text`, `latex`, …) is made on demand
 * from the presented type's definitions, redirected to the referent for the
 * settings that travel with the referenced variable
 * (`createOnDemandStateVariableDefinitions`), so a reference costs the
 * variables that are actually read and nothing else. Its `fixed` and
 * `fixLocation`, made when asked, are its referent's alongside where it sits
 * (`utils/contextAttribute.js`); a write through it lands on the referent,
 * whose own `fixed` refuses it there. It declares no attributes. The only attributes it can
 * hold are the marks by which an `<answer>` records what a reference in its
 * awards reads as a response (`isPotentialResponse`, `isResponse`); the
 * answer asks for them, and they are made on demand like the rest and read
 * the reference's own marks. The answer then records the referenced value
 * as it is on the referent (`valueAsResponse`).
 *
 * In a parent that renders its children (`$n` in
 * `<p>The value is $n.</p>`, `parentDrawsValueReferences`), it is drawn by
 * the renderer of the type it presents as (`isDrawn`), from the few of its
 * variables that renderer reads outside a graph (`rendererVariables`):
 * `text` or `latex` with the referent's display settings, a boolean's
 * `value`, `selectedStyle` and `hidden`. `renderAsMath`, `renderMode` and
 * `clickTarget` are sent at the value a component of that type has by
 * default (`rendererConstants`), unless it stands for a copy of its referent
 * (`copiesReferent`), when they and `selectedStyle` are read from the
 * referent, and `fixed` is sent too. Nothing that places it in a graph is
 * sent.
 *
 * Part of Doenet/DoenetML#2128.
 */
export default class ValueRef extends BaseComponent {
    static componentType = "_ref";
    static rendererType = undefined;
    static excludeFromSchema = true;
    static primaryStateVariableForDefinition = "value";

    constructor(args) {
        super(args);

        // The type that holds values of this reference's kind is the
        // presented one, for whoever asks: `_emptyPrimaryValue` in
        // `StateVariableDefinitionFactory`, when this reference is itself
        // shadowed by a copy's reference and has no value.
        this.state.value.shadowingInstructions = {
            createComponentOfType: this.presentedComponentType,
        };

        // A drawn reference that stands for a copy of its referent is
        // clicked and focused as its referent is: the copy made for it was
        // a click target when the referent was. The action is passed to the
        // referent the reference reads when it is performed, so it follows
        // the reference if that changes.
        if (this.doenetAttributes.copiesReferent && this.isDrawn) {
            for (const actionName of this._referentActionNames()) {
                this.actions[actionName] = (args = {}) =>
                    this._performOnReferent(actionName, args);
            }
        }

        // What is known at construction trims the resolution chain. A
        // reference whose referent a copy fixed (`fixedReferent`) resolves
        // nothing: `referentInfo` is that constant, and the variables that
        // would be determined by it read it directly. One whose path has no
        // component between its brackets has no index values to wait for
        // before resolving. Only a drawn reference's `hidden` reads its
        // referent.
        if (this.doenetAttributes.fixedReferent || !this.isDrawn) {
            this.state.hidden.stateVariablesDeterminingDependencies = undefined;
        }
        if (this.doenetAttributes.fixedReferent) {
            for (const name of [
                "referentInfo",
                "value",
                "canBeModified",
                "unordered",
                "isNumber",
            ]) {
                this.state[name].stateVariablesDeterminingDependencies =
                    undefined;
            }
        } else if (!pathHasIndexComponents(this.refResolution)) {
            for (const name of [
                "extendIdx",
                "unresolvedPath",
                "originalPath",
            ]) {
                this.state[name].stateVariablesDeterminingDependencies =
                    undefined;
            }
        }
    }

    /**
     * The referent and variable this reference reads, when a copy fixed
     * them as it made the reference (`Copy.js`); `undefined` for a
     * reference that resolves itself, whose `referentInfo` works them out.
     */
    get fixedReferent() {
        return this.doenetAttributes.fixedReferent;
    }

    static createAttributesObject() {
        return {};
    }

    static returnChildGroups() {
        return [];
    }

    /**
     * The component type this reference stands in for when its parent matches
     * children to child groups, and that its parent's definitions see as its
     * `componentType`.
     */
    get presentedComponentType() {
        return this.doenetAttributes.presentedComponentType;
    }

    /**
     * Whether this reference is drawn: its parent renders its children and
     * draws value references there (`parentDrawsValueReferences`).
     */
    get isDrawn() {
        // a reference that is an attribute's component (`hide="$b"`,
        // `referenceAttributeComponent`) is not drawn, whatever the
        // component that has the attribute draws
        if (this.doenetAttributes.isAttributeChildFor !== undefined) {
            return false;
        }
        const parentClass = this.ancestors?.[0]?.componentClass;
        if (this._drawnInParentClass !== parentClass) {
            this._drawnInParentClass = parentClass;
            this._isDrawn = parentDrawsValueReferences(
                parentClass,
                this.componentInfoObjects,
            );
        }
        return this._isDrawn;
    }

    /**
     * The renderer of the type this reference presents as, when it is
     * drawn; none otherwise.
     */
    get rendererType() {
        if (!this.isDrawn) {
            return undefined;
        }
        // While it has nothing to read, it is drawn as a blank (D37), as
        // `RendererInstructionBuilder.updateDrawnMissing` records.
        if (this.drawnMissing) {
            return BLANK_RENDERER_TYPE;
        }
        return this.componentInfoObjects.allComponentClasses[
            this.presentedComponentType
        ]?.rendererType;
    }

    /**
     * The state variables a drawn reference sends its renderer, as an
     * object keyed by their names (the shape of
     * `Core.rendererVariablesByComponentType`, which these take the place
     * of): those of the presented type's renderer variables
     * (`rendererVariablesByComponentType`) that it reads outside a graph and
     * that vary, `DRAWN_REFERENCE_VARIABLES`. None when the reference is not
     * drawn, so no change to it queues a renderer update.
     */
    get rendererVariables() {
        if (!this.isDrawn) {
            return NO_RENDERER_VARIABLES;
        }
        if (this._rendererVariables === undefined) {
            this._rendererVariables = {};
            for (const name of this._presentedRendererVariableNames()) {
                if (
                    DRAWN_REFERENCE_VARIABLES.has(name) ||
                    (this.doenetAttributes.copiesReferent &&
                        COPIED_REFERENT_VARIABLES.has(name))
                ) {
                    this._rendererVariables[name] = true;
                }
            }
        }
        return this._rendererVariables;
    }

    /**
     * What a drawn reference sends its renderer for the rest of the
     * presented type's renderer variables: the value a component of that
     * type with no attributes has (`DRAWN_REFERENCE_CONSTANTS`), except
     * those it reads from its referent when it stands for a copy of it
     * (`copiesReferent`). A reference is not drawn in a graph, so what
     * places it on one is not sent.
     */
    get rendererConstants() {
        const constants = {};
        for (const name of this._presentedRendererVariableNames()) {
            if (
                name in DRAWN_REFERENCE_CONSTANTS &&
                !(name in this.rendererVariables)
            ) {
                constants[name] = DRAWN_REFERENCE_CONSTANTS[name];
            }
        }
        return constants;
    }

    /**
     * Do for `actionName` (a click or a focus) what the referent this
     * reference reads now does for it (`numberClicked` in `Number.js`, …):
     * nothing when the reference is fixed (`fixed`: its referent's alongside
     * where the reference sits, `utils/contextAttribute.js`), and otherwise
     * trigger the actions chained to a click or focus on the referent.
     */
    async _performOnReferent(
        actionName,
        {
            actionId,
            gestureId,
            sourceInformation = {},
            skipRendererUpdate = false,
        } = {},
    ) {
        const referentInfo =
            this.fixedReferent ?? (await this.stateValues.referentInfo);
        if (!referentInfo || (await this.stateValues.fixed)) {
            return;
        }
        await this.coreFunctions.triggerChainedActions({
            triggeringAction: actionName.endsWith("Clicked")
                ? "click"
                : "focus",
            componentIdx: referentInfo.componentIdx,
            actionId,
            gestureId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    /**
     * The actions by which the renderer of the presented type reports a
     * click or a focus (`REFERENT_ACTIONS`).
     */
    _referentActionNames() {
        for (const baseType in REFERENT_ACTIONS) {
            if (
                this.componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: this.presentedComponentType,
                    baseComponentType: baseType,
                })
            ) {
                return REFERENT_ACTIONS[baseType];
            }
        }
        return [];
    }

    /** The names of the renderer variables of the presented type. */
    _presentedRendererVariableNames() {
        if (this._presentedRendererNames === undefined) {
            const presentedClass =
                this.componentInfoObjects.allComponentClasses[
                    this.presentedComponentType
                ];
            this._presentedRendererNames = Object.keys(
                presentedClass?.returnStateVariableInfo({
                    onlyForRenderer: true,
                }).stateVariableDescriptions ?? {},
            );
        }
        return this._presentedRendererNames;
    }

    /**
     * Whether this reference stands in for an adapter of its referent: it
     * presents as a type the referent adapts to and reads the adapter's
     * variable (`n.math` for `$n` in a `<math>`), so for anything that asks
     * about an adapter's source, the referent is that source.
     */
    get presentsAsAdapter() {
        return this.doenetAttributes.adapterVariable !== undefined;
    }

    static returnStateVariableDefinitions() {
        const baseDefinitions = super.returnStateVariableDefinitions();
        const stateVariableDefinitions = {};

        // The variables that resolve the reference and read its value, as
        // for a reference an attribute holds (`referenceSlotDefinitions`).
        const slotDefinitions = referenceSlotDefinitions({
            fixedReferentOf: (component) => component.fixedReferent,
            readPlanOf: (component) => component.doenetAttributes,
            emptyValueOf: (component, componentInfoObjects) =>
                emptyValueOfType(
                    component.presentedComponentType,
                    componentInfoObjects,
                ),
        });
        Object.assign(stateVariableDefinitions, slotDefinitions);

        // A reference is hidden with its parent or with the composite that
        // made it. One that is read for its value is never hidden with its
        // referent: `<math>$n+1</math>` uses the value of a hidden `n`. One
        // that is drawn is hidden, when it stands for a copy of its referent
        // (`copiesReferent`), with the referent's `hide`, which that copy
        // shadowed (`$t` of `<text hide>`; not `$t.value`), and when it
        // reads the value of a graphical component in place of a copy of it
        // (`hiddenWithReferent`: `$P` in a `<label>`, `valueInPlaceOfCopy`
        // in `Copy.js`). One that has nothing to read (`valueMissing`) is
        // not hidden but drawn as a blank (D37); `hidden` reads it so that a
        // change to it updates the children its parent renders
        // (`markStale`), which then draws it as a blank or as its type
        // (`RendererInstructionBuilder`).
        stateVariableDefinitions.hidden = {
            stateVariablesDeterminingDependencies: [
                "referentInfo",
                "originalPath",
            ],
            returnDependencies({ stateValues = {} }) {
                const dependencies = {
                    parentHidden: {
                        dependencyType: "parentStateVariable",
                        variableName: "hidden",
                    },
                    sourceCompositeHidden: {
                        dependencyType: "sourceCompositeStateVariable",
                        variableName: "hidden",
                    },
                };
                const component = this.svComponent;
                if (!component.isDrawn) {
                    return dependencies;
                }
                dependencies.valueMissing = {
                    dependencyType: "stateVariable",
                    variableName: "valueMissing",
                };
                const referentInfo =
                    component.fixedReferent ?? stateValues.referentInfo;
                if (
                    (component.doenetAttributes.copiesReferent ||
                        component.doenetAttributes.hiddenWithReferent) &&
                    referentInfo
                ) {
                    dependencies.referentHide = {
                        dependencyType: "stateVariable",
                        componentIdx: referentInfo.componentIdx,
                        variableName: "hide",
                        variablesOptional: true,
                    };
                    // by the name alone, also by the composites made for
                    // the name (`hideMadeForName`, #2750 item 5)
                    if (
                        component.doenetAttributes.copiesReferent &&
                        isNameAlone(stateValues.originalPath)
                    ) {
                        Object.assign(
                            dependencies,
                            madeForNameDependencies(referentInfo.componentIdx),
                        );
                    }
                }
                // An entry of a list that shows each entry as its source
                // (`<collect>`, `<sort>`) is hidden as the copy of the entry
                // was: by the source's own `hide`, unless the list sets one.
                // Not a property of the entry (`$c[1].hidden`).
                Object.assign(
                    dependencies,
                    listEntryHideDependencies(referentInfo),
                );
                return dependencies;
            },
            definition: ({ dependencyValues }) => {
                const entryHide = listEntryHide(dependencyValues);
                return {
                    setValue: {
                        hidden: Boolean(
                            dependencyValues.parentHidden ||
                            dependencyValues.sourceCompositeHidden ||
                            dependencyValues.referentHide ||
                            hiddenMadeForName(dependencyValues) ||
                            entryHide,
                        ),
                    },
                };
            },
            markStale: () => ({ updateParentRenderedChildren: true }),
        };

        // Whether the reference is hidden for a parent that reads its
        // children while ignoring its own hiding (a `<label>`'s value, a
        // `<choice>`'s text): as `hidden`, but not with its parent, and with
        // the composite that made it only by that composite's own hiding.
        // So `$P` in the `<label>` of another point is left out of the label
        // when `P` is hidden, as it is not drawn there, and kept when the
        // label's object is hidden (#571).
        const hiddenDefinition = stateVariableDefinitions.hidden;
        stateVariableDefinitions.hiddenIgnoreParent = {
            stateVariablesDeterminingDependencies: [
                "referentInfo",
                "originalPath",
            ],
            returnDependencies(args) {
                const dependencies = hiddenDefinition.returnDependencies.call(
                    this,
                    args,
                );
                delete dependencies.parentHidden;
                delete dependencies.valueMissing;
                dependencies.sourceCompositeHidden = {
                    ...dependencies.sourceCompositeHidden,
                    variableName: "hiddenIgnoreParent",
                };
                return dependencies;
            },
            definition: (args) => {
                const result = hiddenDefinition.definition(args);
                return {
                    setValue: { hiddenIgnoreParent: result.setValue.hidden },
                };
            },
        };

        // The composite expander sets this directly on every replacement of
        // a composite that withholds some of them, so it must exist here.
        stateVariableDefinitions.isInactiveCompositeReplacement =
            baseDefinitions.isInactiveCompositeReplacement;

        // Three variables a parent reads from every `math` or `number` child
        // before using it. When the reference is to the referent's own value
        // and the referent has the variable, the referent answers; otherwise
        // the reference answers as a component of the presented type holding
        // this value would.

        // `canBeModified`, whether a write through this reference can
        // succeed, is among the slot's definitions above.

        // A `math` with no `unordered` attribute and no math children is
        // ordered.
        stateVariableDefinitions.unordered = unorderedDefinition();

        // `Math.js`: whether the value is a finite number.
        stateVariableDefinitions.isNumber = referentOrFallback({
            stateVariable: "isNumber",
            fallbackDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
            }),
            fallback: ({ value }) =>
                Number.isFinite(
                    typeof value === "number" ? value : value?.tree,
                ),
        });

        return stateVariableDefinitions;
    }

    /**
     * Serialize this reference. It is copied as a value reference, which
     * reads what this one reads: within a component being copied (a `<p>` or
     * `<math>` holding it), and as the replacement of a copy of the
     * composite that made it, which stands where that composite does. Asked
     * for as a component (`valueReferenceAsComponent`), when it is what a
     * `<collect>` found or what a reference names (`<text extend="$cc"/>` of
     * a composite that made it, `$s[2]` of a `<sort>`), it is copied as a
     * component of the type it presents as, as the component a `_copy` made
     * for it was. What a linked copy of it shadows is set below: the
     * referent's variable when the referent cannot move, this reference when
     * it can. The component a `_copy` made took the settings that travel
     * with the referenced value (`fixed`, the display settings) from the
     * referent (`addAttributeComponentsShadowingStateVariables` in
     * `Copy.js`), and so does this copy, from the variables of the referent
     * this reference reads them from (`companions`). A linked copy takes a
     * single-value attribute as a reference to that variable
     * (`variableRefAttribute.ts`) and any other as an attribute component
     * shadowing it (`shadowsVariableOf`, `utils/copy.js`); an unlinked copy
     * takes each as a component holding its value now, when the referent is
     * among the components it is given.
     */
    async serialize(parameters = {}) {
        const serialized = await super.serialize(parameters);
        if (
            !parameters.valueReferenceAsComponent ||
            parameters.serializingDescendant
        ) {
            return serialized;
        }
        serialized.componentType = this.presentedComponentType;
        delete serialized.extending;
        for (const name of VALUE_REFERENCE_DOENET_ATTRIBUTES) {
            delete serialized.doenetAttributes[name];
            delete serialized.originalDoenetAttributes[name];
        }

        const referentInfo =
            this.fixedReferent ?? (await this.stateValues.referentInfo);
        const attributesObject =
            this.componentInfoObjects.allComponentClasses[
                this.presentedComponentType
            ]?.createAttributesObject() ?? {};
        // An unlinked copy (`copyAll`) takes the settings as they are now,
        // read from the referent among the `components` its caller passes.
        const referent = parameters.copyAll
            ? parameters.components?.[referentInfo?.componentIdx]
            : undefined;
        for (const name in referentInfo?.companions ?? {}) {
            const attributeComponentType =
                attributesObject[name]?.createComponentOfType;
            if (!attributeComponentType || name in serialized.attributes) {
                continue;
            }
            if (
                !parameters.copyAll &&
                attributeShadowIsReference(attributeComponentType)
            ) {
                // a reference to the referent's variable in the attribute
                // slot, in place of a component shadowing it
                // (`variableRefAttribute.ts`)
                serialized.attributes[name] = shadowAttributeReference({
                    attrName: name,
                    attributeComponentType,
                    target: { componentIdx: referentInfo.componentIdx },
                    stateVariableToShadow: referentInfo.companions[name],
                });
                continue;
            }
            const component = {
                type: "serialized",
                componentType: attributeComponentType,
                // no component of its own to copy; given an index with the
                // copy's others (`createNewComponentIndices`)
                componentIdx: -1,
                attributes: {},
                doenetAttributes: {},
                state: {},
                children: [],
            };
            if (parameters.copyAll) {
                if (!referent) {
                    continue;
                }
                component.state.value = await currentReferentValue(
                    referent,
                    referentInfo.companions[name],
                );
                // it has no original to be an unlinked copy of
                component.dontShadowOriginalIndex = true;
            } else {
                component.shadowsVariableOf = {
                    componentIdx: referentInfo.componentIdx,
                    variableName: referentInfo.companions[name],
                };
            }
            serialized.attributes[name] = {
                type: "component",
                name,
                component,
            };
        }
        // When what it reads cannot move to another referent or variable
        // (its path has no component between its brackets), it is copied as
        // the component a `_copy` made for it was: shadowing the variable it
        // reads on the referent rather than this reference, so that an
        // unlinked copy of it has a value to copy. One that stands for a copy
        // of its referent (`copiesReferent`) shadows it as that copy did, as
        // its implicit prop, and so takes the referent's attributes too
        // (`hide`, `styleNumber`, `renderMode`, …). One whose referent moves
        // (`$l[$i]`) shadows this reference, which follows it.
        if (
            referentInfo &&
            (this.fixedReferent || !pathHasIndexComponents(this.refResolution))
        ) {
            serialized.shadowsVariableOf = {
                componentIdx: referentInfo.componentIdx,
                variableName: referentInfo.variableName,
            };
            if (this.doenetAttributes.copiesReferent) {
                serialized.shadowsVariableOf.fromImplicitProp = true;
                serialized.doenetAttributes.fromImplicitProp = true;
            }
        }
        // An unlinked copy (`<number copy="$s[2]"/>`) shadows nothing, so it
        // is given the value this reference reads now, as an unlinked copy
        // of the component a `_copy` made for it was given that component's.
        if (parameters.copyAll) {
            // One that stands for a copy of its referent (`copiesReferent`)
            // also takes the referent's settings that are not their
            // defaults (`hide`, `styleNumber`, `simplify`, …): the copy a
            // `_copy` made shadowed all of the referent's attributes, and an
            // unlinked copy of it took their values
            // (`copyEssentialStateIfShadow`).
            if (this.doenetAttributes.copiesReferent && referent) {
                for (const varName in referent.state) {
                    const stateVar = referent.state[varName];
                    // the writes over the referent's literal attributes
                    // belong to those literals, which the copy does not have
                    if (
                        !stateVar.hasEssential ||
                        varName === "literalAttributeWrites"
                    ) {
                        continue;
                    }
                    const value = await referent.stateValues[varName];
                    if (!referent.state[varName].usedDefault) {
                        serialized.state[varName] = value;
                    }
                }
            }
            serialized.state.value = await this.stateValues.value;
            // Made from the value it reads, not DoenetML of its own, so a
            // `copy` holds that value through a reload (`copySnapshotOf`,
            // CPY-5), as it holds what it made from a property
            serialized.holdsValue = true;
            // What it captured is what the component made from this with
            // the state carried (a `copyWithState`) was made with, so a
            // `copy` of that one starts from it (`initialEssentialState`,
            // D33), not from a reader's later change to it. The baseline
            // inherited from the reference itself has none of it.
            if (!parameters.withoutReaderState) {
                serialized.initialEssentialState = {
                    ...(serialized.initialEssentialState ?? {}),
                    ...deepClone(serialized.state),
                };
            }
        }
        return serialized;
    }

    /**
     * A value reference has no children, so a child dependency of a
     * definition it borrows from its presented type finds none, whatever the
     * group.
     */
    returnMatchedChildIndices() {
        return [];
    }

    /**
     * The definitions to give this reference for a state variable it was not
     * built with, asked for by a dependency of its parent. Returned as
     * `[name, definition]` pairs: usually the one variable, sometimes more
     * (the array an entry name belongs to, or a whole group of variables one
     * definition computes together); empty when nothing fits.
     *
     * The definition is the presented type's own
     * (`classDefinitions(presentedClass)`), so the reference derives `text`,
     * `latex`, `isNumber`, a `matrixEntry`, … from its value exactly as a
     * component of that type would, with no attributes and no children. A
     * definition of one scalar is made to look at `referentInfo` first: when
     * the referenced variable's shadowing instructions name a companion for
     * the variable on the referent (`companions`), it reads that instead and
     * writes there, the way a shadow would, mirroring the referent's
     * `usedDefault`; the `displayDigits` of `$n` are then `n`'s, so a parent
     * falling through to a sole child's display settings sees what it would
     * see on the referent. Only those companions redirect: the referent's own
     * `text` describes the referent's value, not `$m.styleDescription`, and
     * does not take a write, whereas the borrowed `text` inverts to `value`
     * and so to the referent. Arrays and definitions of several variables
     * are borrowed as they are.
     *
     * A name made by `referentVariableName` (`utils/valueReference.ts`) asks
     * instead for a variable of the referent as it is there
     * (`readsReferentVariable`): what a dependency on this reference's
     * adapter source reads (`adapterDependencies.ts`), since the referent is
     * that source.
     * A name made by `copiedReferentVariableName` asks for it only when the
     * reference stands for a copy of its referent (`copiesReferent`), and is
     * `null` otherwise.
     *
     * `valueMissing`, whether the reference has nothing to read, is its own
     * (`valueMissingDefinition`). The parents that treat such a reference
     * differently ask for it, and so do the reference's own `valueAsResponse`
     * and `componentTypeAsResponse` (`valueAsResponseDefinition`), which only
     * an `<answer>` (of the references in its awards) and a
     * `<considerAsResponses>` (of its children) ask for. A reference a copy
     * made at run time is missing only when its referent is a missing
     * component (`fixedReferentMissingDefinition`). `namesNothing`
     * (`namesNothingDefinition`), which a `<point>` or `<vector>` asks of
     * what it holds (`contentNamesNothingDefinition`, #2596), is likewise the
     * reference's own.
     */
    createOnDemandStateVariableDefinitions({
        stateVariable,
        classDefinitions,
    }) {
        if (stateVariable === "valueMissing") {
            return [
                [
                    stateVariable,
                    this.fixedReferent
                        ? fixedReferentMissingDefinition(this.fixedReferent)
                        : valueMissingDefinition(),
                ],
            ];
        }
        if (stateVariable === "namesNothing") {
            return [
                [
                    stateVariable,
                    namesNothingDefinition(
                        this.fixedReferent,
                        this.componentInfoObjects,
                    ),
                ],
            ];
        }
        if (stateVariable === "valueAsResponse") {
            return [
                [
                    stateVariable,
                    valueAsResponseDefinition(
                        this.doenetAttributes.referencedComponentType,
                        this.fixedReferent,
                    ),
                ],
            ];
        }
        if (stateVariable === "componentTypeAsResponse") {
            return [
                [
                    stateVariable,
                    componentTypeAsResponseDefinition(
                        this.doenetAttributes.referencedComponentType,
                        this.fixedReferent,
                    ),
                ],
            ];
        }
        if (stateVariable === "responseMadeBy") {
            return [[stateVariable, responseMadeByDefinition()]];
        }
        // A reference to a boolean's own value (`<when>$b</when>`) reads a
        // blank when its referent does (`readsBlank` of a `<boolean>`), so
        // that an award with credit doesn't credit it (D88 item 9).
        if (
            stateVariable === "readsBlank" &&
            this.componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: this.presentedComponentType,
                baseComponentType: "boolean",
            })
        ) {
            const definition = referentOrFallback({
                stateVariable,
                fallback: () => false,
            });
            if (this.fixedReferent) {
                definition.stateVariablesDeterminingDependencies = undefined;
            }
            return [[stateVariable, definition]];
        }
        // `fixed` and `fixLocation` are the referent's alongside where the
        // reference sits, as for any reference (`utils/contextAttribute.js`).
        if (CONTEXT_ATTRIBUTES.includes(stateVariable)) {
            return [
                [
                    stateVariable,
                    contextAttributeDefinition({
                        attributeName: stateVariable,
                        base: { hasEssential: true, defaultValue: false },
                        ownAttribute: false,
                        sourceDependency:
                            referentContextDependency(stateVariable),
                        listEntrySourceOf: referentListEntrySource,
                        stateVariablesDeterminingDependencies: this
                            .fixedReferent
                            ? undefined
                            : ["referentInfo"],
                    }),
                ],
            ];
        }
        // A drawn reference that stands for a copy of its referent shows as
        // the referent does: the copy made for it shadowed the referent's
        // attributes.
        if (
            this.doenetAttributes.copiesReferent &&
            this.isDrawn &&
            COPIED_REFERENT_VARIABLES.has(stateVariable)
        ) {
            return [
                [
                    stateVariable,
                    readsReferentVariable(
                        stateVariable,
                        stateVariable,
                        this.fixedReferent,
                    ),
                ],
            ];
        }
        // A name made by `copiedReferentVariableName` reads the referent's
        // variable only when this reference stands for a copy of it.
        const copiedVariable = variableOfCopiedReferentVariable(stateVariable);
        if (copiedVariable !== undefined) {
            return [
                [
                    stateVariable,
                    this.doenetAttributes.copiesReferent
                        ? readsReferentVariable(
                              stateVariable,
                              copiedVariable,
                              this.fixedReferent,
                          )
                        : {
                              returnDependencies: () => ({}),
                              definition: () => ({
                                  setValue: { [stateVariable]: null },
                              }),
                          },
                ],
            ];
        }
        const referentVariable = variableOfReferentVariable(stateVariable);
        if (referentVariable !== undefined) {
            return [
                [
                    stateVariable,
                    readsReferentVariable(
                        stateVariable,
                        referentVariable,
                        this.fixedReferent,
                    ),
                ],
            ];
        }

        const presentedClass =
            this.componentInfoObjects.allComponentClasses[
                this.presentedComponentType
            ];
        if (!presentedClass) {
            return [];
        }
        const presentedDefinitions = classDefinitions(presentedClass);

        // The name of an array entry (`matrixEntry1_1`) asks for its array.
        let name = stateVariable;
        if (!presentedDefinitions[name]) {
            const arrayEntryPrefixes =
                this.componentInfoObjects.stateVariableInfo[
                    this.presentedComponentType
                ].arrayEntryPrefixes;
            const prefix = Object.keys(arrayEntryPrefixes)
                .filter((p) => name.startsWith(p))
                .sort((a, b) => b.length - a.length)[0];
            if (prefix !== undefined) {
                name = arrayEntryPrefixes[prefix].arrayVariableName;
                if (name in this.state) {
                    return [];
                }
            }
        }

        const classDef = presentedDefinitions[name];
        if (!classDef || classDef.isAlias) {
            // an alias is substituted by the dependency before it gets here;
            // one that was not is left missing rather than built from a
            // definition that has no dependencies of its own
            return [];
        }

        const group = [
            name,
            ...(classDef.additionalStateVariablesDefined ?? []),
        ];
        if (group.length === 1 && !classDef.isArray) {
            return [
                [name, companionOrBorrowed(name, classDef, this.fixedReferent)],
            ];
        }
        return group.map((varName) => [
            varName,
            Object.create(presentedDefinitions[varName]),
        ]);
    }
}

/**
 * The `doenetAttributes` that make a component a value reference, which a
 * copy of one made as a component of its presented type does not keep.
 */
const VALUE_REFERENCE_DOENET_ATTRIBUTES = [
    "presentedComponentType",
    "referencedComponentType",
    "adapterVariable",
    "fixedReferent",
    "copiesReferent",
    "hiddenWithReferent",
    "listEntryAdapterProperty",
    "readsReferentAdapter",
];

/** The renderer variables of a reference that is not drawn. */
const NO_RENDERER_VARIABLES = Object.freeze({});

/**
 * The renderer variables of `<number>`, `<math>`, `<text>` and `<boolean>`
 * that a drawn reference sends from its own state (`rendererVariables`).
 * Its `hidden` is its own; the rest are made on demand from the presented
 * type's definitions, with the referent's display settings.
 */
const DRAWN_REFERENCE_VARIABLES = new Set([
    "hidden",
    "text",
    "latex",
    "value",
    "selectedStyle",
]);

/**
 * The renderer variables, read outside a graph, that a drawn reference
 * sends at the value a component of its presented type with no attributes
 * has (`rendererConstants`): a reference takes no attributes, and these are
 * not among the settings that travel with a value. One that stands for a
 * copy of its referent (`copiesReferent`) reads them from the referent
 * instead (`COPIED_REFERENT_VARIABLES`).
 */
const DRAWN_REFERENCE_CONSTANTS = Object.freeze({
    renderAsMath: false,
    renderMode: "inline",
    clickTarget: false,
});

/**
 * The renderer variables a drawn reference that stands for a copy of its
 * referent (`copiesReferent`) sends: the style and how it is typeset, read
 * from the referent as they are there, because the copy made for it
 * shadowed the attributes they come from, and whether it takes clicks
 * (`fixed`), the referent's alongside where the reference sits
 * (`utils/contextAttribute.js`).
 */
const COPIED_REFERENT_VARIABLES = new Set([
    "selectedStyle",
    "fixed",
    ...Object.keys(DRAWN_REFERENCE_CONSTANTS),
]);

/**
 * The dependency by which a reference reads `attributeName` (`fixed` or
 * `fixLocation`) of its referent, given its `referentInfo` (or the referent
 * a copy fixed): none when it reads that variable itself. An entry of a list
 * is fixed as the list's entries are (`entriesFixed`).
 */
function referentContextDependency(attributeName) {
    return (component, stateValues) => {
        const referentInfo =
            component.fixedReferent ?? stateValues.referentInfo;
        if (!referentInfo || referentInfo.variableName === attributeName) {
            return null;
        }
        return {
            dependencyType: "stateVariable",
            componentIdx: referentInfo.componentIdx,
            variableName:
                attributeName === "fixed" &&
                referentInfo.listEntryPosition !== undefined
                    ? "entriesFixed"
                    : attributeName,
            variablesOptional: true,
        };
    };
}

/**
 * The entry of a list a reference to one entry reads `fixed` and
 * `fixLocation` of the entry's source from, given its `referentInfo` (or the
 * referent a copy fixed): the list's arrays holding them for each entry
 * (`listEntryContextArrays`), so that `$c[1]` of a `<collect>` is fixed when
 * the component it collected is (#2239). None for a reference to a list
 * that holds no such arrays, or to something else.
 */
function referentListEntrySource(component, stateValues) {
    const referentInfo = component.fixedReferent ?? stateValues.referentInfo;
    if (referentInfo?.listEntryPosition === undefined) {
        return undefined;
    }
    const variables =
        component.componentInfoObjects.allComponentClasses[
            referentInfo.componentType
        ]?.listEntryContextArrays;
    if (!variables) {
        return undefined;
    }
    const index = referentInfo.listEntryPosition - 1;
    return {
        componentIdx: referentInfo.componentIdx,
        index,
        variables,
        // its own entry, where the list holds one per entry (D79)
        entryVariables: referentInfo.listEntryContextVariables,
    };
}

/**
 * The actions by which the renderer of a type reports a click or a focus,
 * which a drawn reference that stands for a copy of its referent passes on
 * to the referent (`_performOnReferent`).
 */
const REFERENT_ACTIONS = {
    number: ["numberClicked", "numberFocused"],
    math: ["mathClicked", "mathFocused"],
    text: ["textClicked", "textFocused"],
};

/**
 * The definition of `responseMadeBy`, made on demand: the index of the
 * composite (a `_copy`) that made this reference, or `null` for one written
 * in the document. The value references one reference made for each entry of
 * a list (`$mi` of a `<mathInput list>`) share it, so an `<answer>` records
 * them as one response holding the list (D84); those a `<repeat>` makes in
 * its iterations (`$mi[$v]`), written at one place, don't.
 */
function responseMadeByDefinition() {
    return {
        returnDependencies: () => ({
            sourceComposite: {
                dependencyType: "sourceCompositeIdentity",
            },
        }),
        definition: ({ dependencyValues }) => ({
            setValue: {
                responseMadeBy:
                    dependencyValues.sourceComposite?.componentIdx ?? null,
            },
        }),
    };
}

/**
 * The definition of `valueAsResponse`, made on demand: the value an
 * `<answer>` records when it records this reference as a response
 * (`currentResponses` in `Answer.js`), in an award or as a child of a
 * `<considerAsResponses>`. That is the referenced variable as it
 * is on the referent, not what the reference presents: `$n` inside
 * `<math>$n+1</math>` presents as a math and reads `n.math`, but is recorded
 * as `n`'s number, as the copy it replaced was, whose adapter the answer's
 * search skips over. A blank math when there is nothing to read
 * (`valueMissing`), as a copy with nothing to read made in a comparison or a
 * `<math>` at the top of the document. It is one too where that copy made
 * nothing (in a repeat iteration, a `<group>` or a copy, directly in an
 * `<award>`, among a `<considerAsResponses>`'s children, or among the
 * operands of an operator such as `<sum>` or `<and>`) or an empty text (in a
 * `<text>`), so that the number of responses does not depend on where the
 * answer is or whether an entry is there. A reference a copy made at run
 * time is missing only when its referent is a missing component (D37,
 * `fixedReferentMissingDefinition`): the copy makes no reference for an
 * entry that is not there.
 *
 * A variable that is there but holds no value is recorded as the empty value
 * of the referenced type (`referencedComponentType`), as the copy's
 * component holding it was: `null` for an attribute with no default (an
 * `<award>`'s `feedbackText`), or `undefined` for a variable a copy made the
 * reference for and that has lost its value since (`$c.selectedValue` once
 * the selected choice is withheld). Submitting an answer fails on a
 * response of `null` or `undefined`.
 */
function valueAsResponseDefinition(referencedComponentType, fixedReferent) {
    const definition = {
        returnDependencies({ stateValues = {} }) {
            const referentInfo = fixedReferent ?? stateValues.referentInfo;
            // A reference a copy made at run time is missing when its
            // referent is (`fixedReferentMissingDefinition`).
            const dependencies = {
                valueMissing: {
                    dependencyType: "stateVariable",
                    variableName: "valueMissing",
                },
            };
            if (referentInfo?.referencedWholeComponent) {
                dependencies.wholeReferent =
                    wholeReferentResponseDependency(referentInfo);
            } else if (referentInfo) {
                dependencies.referenced = {
                    dependencyType: "stateVariable",
                    componentIdx: referentInfo.componentIdx,
                    variableName: referentInfo.referencedVariable,
                    variablesOptional: true,
                };
            }
            return dependencies;
        },
        definition({ dependencyValues, componentInfoObjects }) {
            if (dependencyValues.valueMissing) {
                // a missing value of its type (D52 decision 1)
                return {
                    setValue: {
                        valueAsResponse: missingResponseValue(
                            missingResponseType(
                                dependencyValues,
                                referencedComponentType,
                            ),
                            componentInfoObjects,
                        ),
                    },
                };
            }
            if (dependencyValues.wholeReferent) {
                return {
                    setValue: {
                        valueAsResponse: wholeReferentResponse(
                            dependencyValues.wholeReferent,
                        ).value,
                    },
                };
            }
            let valueAsResponse = dependencyValues.referenced;
            if (valueAsResponse === undefined || valueAsResponse === null) {
                valueAsResponse = emptyValueOfType(
                    referencedComponentType,
                    componentInfoObjects,
                );
            }
            return { setValue: { valueAsResponse } };
        },
    };
    if (!fixedReferent) {
        definition.stateVariablesDeterminingDependencies = ["referentInfo"];
    }
    return definition;
}

/**
 * The definition of `componentTypeAsResponse`, made on demand: the type of
 * `valueAsResponse`. That is the type of the referenced variable
 * (`referencedComponentType`, `$P.x` a `math`), or `math` for the blank math
 * recorded when there is nothing to read (for a reference a copy made at
 * run time, only when its referent is a missing component). For a reference
 * to a whole component, it is the type the referent is recorded as
 * (`wholeReferentResponse`).
 */
function componentTypeAsResponseDefinition(
    referencedComponentType,
    fixedReferent,
) {
    const definition = {
        returnDependencies({ stateValues = {} }) {
            const referentInfo = fixedReferent ?? stateValues.referentInfo;
            const dependencies = {
                valueMissing: {
                    dependencyType: "stateVariable",
                    variableName: "valueMissing",
                },
            };
            if (referentInfo?.referencedWholeComponent) {
                dependencies.wholeReferent =
                    wholeReferentResponseDependency(referentInfo);
            }
            return dependencies;
        },
        definition({ dependencyValues }) {
            let componentTypeAsResponse = referencedComponentType;
            if (dependencyValues.valueMissing) {
                componentTypeAsResponse = missingResponseType(
                    dependencyValues,
                    referencedComponentType,
                );
            } else if (dependencyValues.wholeReferent) {
                componentTypeAsResponse = wholeReferentResponse(
                    dependencyValues.wholeReferent,
                ).componentType;
            }
            return { setValue: { componentTypeAsResponse } };
        },
    };
    if (!fixedReferent) {
        definition.stateVariablesDeterminingDependencies = ["referentInfo"];
    }
    return definition;
}

/**
 * The type a reference with nothing to read is recorded as by an `<answer>`
 * (D52 decision 1: a missing response has its entry's type): the type of
 * what it reads (`referencedComponentType`), or, for a reference to a whole
 * component, the type that component is recorded as. A blank math when no
 * type is known (a reference that names nothing).
 */
function missingResponseType(dependencyValues, referencedComponentType) {
    if (dependencyValues.wholeReferent) {
        return (
            dependencyValues.wholeReferent.stateValues?.componentType ??
            dependencyValues.wholeReferent.componentType ??
            "math"
        );
    }
    // `_missing` is what a reference that names nothing is made as
    return referencedComponentType === undefined ||
        referencedComponentType === "_missing"
        ? "math"
        : referencedComponentType;
}

/**
 * The dependency on the variables of a whole referent from which it is
 * recorded as a response (`wholeReferentResponse`).
 */
function wholeReferentResponseDependency(referentInfo) {
    return {
        dependencyType: "multipleStateVariables",
        componentIdx: referentInfo.componentIdx,
        variableNames: ["value", "formula", "componentType"],
        variablesOptional: true,
    };
}

/**
 * What an `<answer>` records for a reference to a whole component read
 * through the referent's adapter (`readsReferentAdapter`, `$P` in a
 * comparison reads `P.coords`): the referent itself, as it records the copy
 * of the referent that such a reference keeps when the answer's award names
 * it in `referencesAreResponses` (`utils/dast/valueReferences.ts`), and as in
 * `currentResponses` (`Answer.js`): its `value` as its type, else its
 * `formula` as a math, else an empty text. A reference made in the source of
 * an award that `extend` or `copy` copies is such a reference.
 */
function wholeReferentResponse(referent) {
    const stateValues = referent.stateValues ?? {};
    if (stateValues.value !== undefined) {
        return {
            value: stateValues.value,
            componentType: stateValues.componentType ?? referent.componentType,
        };
    }
    if (stateValues.formula instanceof me.class) {
        return { value: stateValues.formula, componentType: "math" };
    }
    return { value: "", componentType: "text" };
}

/**
 * The definition of `valueMissing` of a reference a copy made at run time
 * (`fixedReferent`): whether its referent is a missing component (D37,
 * `BaseComponent.isMissing`), as `$r[1].n.value` of an iteration whose `n`
 * is missing, or, of an entry of a list, whether the entry is a blank entry
 * (D40). Its other ways of having nothing to read are the copy's, which
 * makes no reference for an entry that is not there.
 */
function fixedReferentMissingDefinition(fixedReferent) {
    return {
        returnDependencies: () => ({
            targetMissing: {
                dependencyType: "stateVariable",
                componentIdx: fixedReferent.componentIdx,
                variableName: "valueMissing",
                variablesOptional: true,
            },
            // A blank entry of a list (D40), which the copy does make a
            // reference for: `$r[1].a[1]` of `<numberList name="a">$l[5]
            // 2</numberList>`.
            ...(fixedReferent.listEntryPosition === undefined
                ? {}
                : {
                      entryMissing: {
                          dependencyType: "stateVariable",
                          componentIdx: fixedReferent.componentIdx,
                          variableName: `entryMissing${fixedReferent.listEntryPosition}`,
                          variablesOptional: true,
                      },
                  }),
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    valueMissing:
                        Boolean(dependencyValues.targetMissing) ||
                        Boolean(dependencyValues.entryMissing),
                },
            };
        },
    };
}

/**
 * The definition of `namesNothing` of a value reference: whether it names
 * nothing now, which makes a `<point>` or `<vector>` holding only it missing
 * (`contentNamesNothingDefinition` in `utils/missing.ts`, D40, D49, #2596).
 * It does so with no referent, at an entry of a list past its end or blank
 * (`<point>$ml[3]</point>` of a two-entry `<mathList>`, `$mb[2]` of
 * `<mathList name="mb">1 $nothing</mathList>`), and, as a reference to a
 * whole component (`$Q`), while that component is made for a reference that
 * names nothing, or holds only such references, itself
 * (`<point name="Q">$nothing</point>`).
 *
 * Unlike `valueMissing`, it never reads whether its referent is missing
 * (`valueMissing`): a vector's `valueMissing` reads its `head` and `tail`,
 * so reading it here would make a cycle of a point and a vector defined
 * from each other (`head="$(v1.tail)"`). Of a property (`$(v.tail)`), it
 * reads only whether the referent names nothing, or holds only missing
 * content where that makes its type missing (`contentMissing`), never what a
 * point or vector holds (`contentNamesNothing`), which of a vector whose
 * `displacement` is its own `head` would read itself. What a whole
 * component holds is read only through its content, which is a cycle only
 * where its value is too.
 */
function namesNothingDefinition(fixedReferent, componentInfoObjects) {
    return {
        ...(fixedReferent
            ? {}
            : { stateVariablesDeterminingDependencies: ["referentInfo"] }),
        returnDependencies({ stateValues = {} }) {
            const referentInfo = fixedReferent ?? stateValues.referentInfo;
            if (!referentInfo) {
                return {};
            }
            const dependencies = {
                hasReferent: { dependencyType: "value", value: true },
            };
            if (referentInfo.listEntryPosition !== undefined) {
                // past the end, the entry holds no value; blank, it is
                // marked missing (`entryMissing2`)
                dependencies.entry = {
                    dependencyType: "stateVariable",
                    componentIdx: referentInfo.componentIdx,
                    variableName: referentInfo.variableName,
                    variablesOptional: true,
                };
                dependencies.entryMissing = {
                    dependencyType: "stateVariable",
                    componentIdx: referentInfo.componentIdx,
                    variableName: `entryMissing${referentInfo.listEntryPosition}`,
                    variablesOptional: true,
                };
            } else {
                // A component made for a reference that names nothing
                // (`namesNothing`), or one missing while its content is only
                // missing children (`contentMissing`, a
                // `<circle>$nothing</circle>`), whatever is read of it
                // (`center="$(c.center)"`); of the whole component (`$Q`),
                // also one missing while it holds only references that name
                // nothing (`contentNamesNothing`, a
                // `<point>$nothing</point>`). Each is read only of a type it
                // makes missing: a `<math>` holds the blank, and reading what
                // an `<evaluate>` holds would read a `<math>` written in it
                // that holds this reference. Never a point's or vector's
                // `contentNamesNothing` through a property of it: a vector
                // whose `displacement` is its own `head` would read itself.
                const referentClass =
                    componentInfoObjects.allComponentClasses[
                        referentInfo.componentType
                    ];
                const variableNames = ["namesNothing"];
                if (referentClass?.missingWhenContentMissing) {
                    variableNames.push("contentMissing");
                }
                if (
                    referentClass?.missingWhenContentNamesNothing &&
                    (referentInfo.referencedWholeComponent ||
                        referentInfo.referencedPrimaryValue)
                ) {
                    variableNames.push("contentNamesNothing");
                }
                for (const variableName of variableNames) {
                    dependencies[variableName] = {
                        dependencyType: "stateVariable",
                        componentIdx: referentInfo.componentIdx,
                        variableName,
                        variablesOptional: true,
                    };
                }
            }
            return dependencies;
        },
        definition({ dependencyValues }) {
            return {
                setValue: {
                    namesNothing:
                        !dependencyValues.hasReferent ||
                        ("entry" in dependencyValues &&
                            dependencyValues.entry == null) ||
                        Boolean(dependencyValues.entryMissing) ||
                        Boolean(dependencyValues.namesNothing) ||
                        Boolean(dependencyValues.contentMissing) ||
                        Boolean(dependencyValues.contentNamesNothing),
                },
            };
        },
    };
}

/**
 * The empty values of the four kinds of value a reference can present as,
 * for a presented type whose `value` declares no default of its own (a
 * `math` computes its value from `unnormalizedValue`, which is where its
 * default lives).
 */
/**
 * The definition `classDef` of the scalar `name`, made to read the
 * referent's companion for `name` when `referentInfo` (or the referent a
 * copy fixed, `fixedReferent`) names one, and to run as the presented type's
 * own definition otherwise. In the first case the value is the companion's,
 * the referent's `usedDefault` is mirrored the way `shadowDefinition` in the
 * factory mirrors it, and a write goes to the companion.
 */
function companionOrBorrowed(name, classDef, fixedReferent) {
    const definition = Object.create(classDef);
    if (!fixedReferent) {
        definition.stateVariablesDeterminingDependencies = [
            ...(classDef.stateVariablesDeterminingDependencies ?? []),
            "referentInfo",
        ];
    }

    definition.returnDependencies = function (args) {
        const referentInfo = fixedReferent ?? args.stateValues?.referentInfo;
        const companion = referentInfo?.companions?.[name];
        if (companion) {
            return {
                fromReferent: {
                    dependencyType: "stateVariable",
                    componentIdx: referentInfo.componentIdx,
                    variableName: companion,
                    variablesOptional: true,
                },
            };
        }
        return classDef.returnDependencies.call(this, args);
    };

    definition.definition = function (args) {
        if (!("fromReferent" in args.dependencyValues)) {
            return classDef.definition.call(this, args);
        }
        const value = args.dependencyValues.fromReferent;
        if (
            args.usedDefault.fromReferent &&
            this.hasEssential &&
            this.defaultValue !== undefined
        ) {
            return {
                useEssentialOrDefaultValue: {
                    [name]: { defaultValue: value },
                },
            };
        }
        return { setValue: { [name]: value } };
    };

    definition.inverseDefinition = async function (args) {
        const referentInfo = await args.stateValues.referentInfo;
        if (!referentInfo?.companions?.[name]) {
            if (classDef.inverseDefinition) {
                return classDef.inverseDefinition.call(this, args);
            }
            return { success: false };
        }
        return {
            success: true,
            instructions: [
                {
                    setDependency: "fromReferent",
                    desiredValue: args.desiredStateVariableValues[name],
                    shadowedVariable: true,
                },
            ],
        };
    };

    return definition;
}

/**
 * The dependencies of `listEntryHide` for a reference whose referent is
 * `referentInfo`: none unless it reads an entry of a list.
 */
function listEntryHideDependencies(referentInfo) {
    if (referentInfo?.listEntryPosition === undefined) {
        return {};
    }
    return {
        entryPosition: {
            dependencyType: "value",
            value: referentInfo.listEntryPosition,
        },
        referentVariable: {
            dependencyType: "value",
            value: referentInfo.variableName,
        },
        referentEntryPrefix: {
            dependencyType: "stateVariable",
            componentIdx: referentInfo.componentIdx,
            variableName: "listEntryVariablePrefix",
            variablesOptional: true,
        },
        referentEntryHides: {
            dependencyType: "stateVariable",
            componentIdx: referentInfo.componentIdx,
            variableName: "entryHides",
            variablesOptional: true,
        },
    };
}

/**
 * Whether the entry a reference reads (`$c[1]`, not `$c[1].hidden`) is
 * hidden as the copy of the entry was, from `listEntryHideDependencies`: by
 * the entry's `hide` (`entryHides`) in a list that shows each entry as its
 * source (`<collect>`, `<sort>`); `undefined` for any other reference.
 */
function listEntryHide(dependencyValues) {
    const position = dependencyValues.entryPosition;
    if (
        !dependencyValues.referentEntryHides ||
        (dependencyValues.referentVariable !==
            `${dependencyValues.referentEntryPrefix}${position}` &&
            dependencyValues.referentVariable !==
                `${LIST_ENTRY_PREFIX}value_${position}`)
    ) {
        return undefined;
    }
    return Boolean(dependencyValues.referentEntryHides[position - 1]);
}

/**
 * A definition of `name` that reads `variableName` of the referent as it is
 * there, mirroring the referent's `usedDefault` and passing a write on to
 * it; `null` while there is no referent or the referent lacks the variable.
 * Made on demand under `referentVariableName(variableName)` for the
 * adapter-source dependencies (`adapterDependencies.ts`), which read the
 * source's variables through the reference. Its dependency is determined by
 * `referentInfo`, so it follows a retargeting, and names the referent, so it
 * is re-attached when the referent is deleted and remade.
 */
function readsReferentVariable(name, variableName, fixedReferent) {
    const definition = {
        // for `useEssentialOrDefaultValue`, which mirrors `usedDefault`
        hasEssential: true,
        defaultValue: null,
        returnDependencies({ stateValues = {} }) {
            const referentInfo = fixedReferent ?? stateValues.referentInfo;
            if (!referentInfo) {
                return {};
            }
            return {
                fromReferent: {
                    dependencyType: "stateVariable",
                    componentIdx: referentInfo.componentIdx,
                    variableName,
                    variablesOptional: true,
                },
            };
        },
        definition({ dependencyValues, usedDefault }) {
            const value = dependencyValues.fromReferent;
            if (value === undefined || value === null) {
                return { setValue: { [name]: null } };
            }
            if (usedDefault.fromReferent) {
                return {
                    useEssentialOrDefaultValue: {
                        [name]: { defaultValue: value },
                    },
                };
            }
            return { setValue: { [name]: value } };
        },
        async inverseDefinition({ desiredStateVariableValues, stateValues }) {
            if (!(await stateValues.referentInfo)) {
                return { success: false };
            }
            return {
                success: true,
                instructions: [
                    {
                        setDependency: "fromReferent",
                        desiredValue: desiredStateVariableValues[name],
                    },
                ],
            };
        },
    };
    if (!fixedReferent) {
        definition.stateVariablesDeterminingDependencies = ["referentInfo"];
    }
    return definition;
}
