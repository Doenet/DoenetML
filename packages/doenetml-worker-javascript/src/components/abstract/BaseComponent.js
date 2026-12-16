import createStateProxyHandler from "../../StateProxyHandler";
import {
    BLANK_RENDERER_TYPE,
    missingWhenContentMissingDefinitions,
    missingWhileEntryEmptyDefinition,
    missingWhileSourceMissingDefinition,
    missingWhileAdaptedMissingDefinition,
    contentMissingDefinition,
} from "../../utils/missing";
import { SHARED_STATE_VARIABLE_DEFINITIONS } from "../../core/StateVariableDefinitionFactory";
import { flattenDeep, mapDeep } from "@doenet/utils";
import { deepClone, combinationAtIndex } from "@doenet/utils";
import { gatherVariantComponents } from "../../utils/variants";
import {
    defaultStyleNumber,
    styleNumbersNotInherited,
} from "../../utils/defaultStyleNumber";
import { variableRefSnapshot } from "../../utils/variableRefAttribute";
import { copyOfLiteralAttribute } from "../../utils/literalAttribute";
import { copyOfExpressionAttribute } from "../../utils/expressionAttributeNames";
import {
    addContextAttributeDefinitions,
    CONTEXT_ATTRIBUTES,
    pastedShadowSource,
    writtenEntryAttributeComponent,
} from "../../utils/contextAttribute";
import {
    returnDefaultArrayVarNameFromPropIndex,
    returnDefaultGetArrayKeysFromVarName,
} from "../../utils/stateVariables";
import {
    attributesAsProperties,
    stateVariablesAsProperties,
} from "../../utils/numItems";

export const SERIALIZE_ENCOUNTERED_COMPONENT_PREFIX = "Encountered ";

export default class BaseComponent {
    constructor({
        componentIdx,
        stateId,
        rootName,
        ancestors,
        serializedComponent,
        definingChildren,
        serializedChildren,
        attributes,
        stateVariableDefinitions,
        componentInfoObjects,
        coreFunctions,
        flags,
        shadow,
        numerics,
        parentSharedParameters,
        sharedParameters,
        refResolution,
    }) {
        this.numerics = numerics;
        this.parentSharedParameters = parentSharedParameters;
        this.sharedParameters = sharedParameters;

        this.componentIdx = componentIdx;
        this.stateId = stateId;
        this.rootName = rootName;
        this.ancestors = ancestors;
        this.counters = {};

        this.componentInfoObjects = componentInfoObjects;
        this.coreFunctions = coreFunctions;
        this.flags = flags;

        if (shadow === true) {
            this.isShadow = true;
        }

        this.definingChildren = definingChildren;
        if (this.definingChildren === undefined) {
            this.definingChildren = [];
        }

        this.serializedChildren = serializedChildren;

        this.attributes = attributes;

        if (refResolution) {
            this.refResolution = refResolution;
        }

        this.state = {};
        if (stateVariableDefinitions[SHARED_STATE_VARIABLE_DEFINITIONS]) {
            // The definitions are class-shared (see the cache in
            // StateVariableDefinitionFactory). Each state variable object is
            // a per-instance wrapper whose prototype is the definition:
            // reads of definition fields fall through to the shared
            // definition, while runtime writes create own properties on the
            // wrapper. This also isolates state variables whose definitions
            // are the same object. The runtime deletes
            // (`delete stateVarObj.value` etc.) only ever target runtime
            // fields, which live on the wrapper.
            // Per-instance copies of nested mutable fields and workspaces
            // are made when a state variable materializes
            // (`ensureStateVariableMaterialized`), not here.
            for (let stateVariable in stateVariableDefinitions) {
                this.state[stateVariable] = Object.create(
                    stateVariableDefinitions[stateVariable],
                );
            }
        } else {
            // Adapter / reference-shadow definitions: the factory already
            // produced per-instance prototype wrappers over the class
            // definitions and recorded (but did not yet apply) their
            // adapter/shadow modifications as own `isShadow` / `svShadow*`
            // markers. The nested mutable-field copies and the shadow
            // overrides are applied when each variable materializes
            // (`ensureStateVariableMaterialized`), so the wrappers can be
            // used directly as the state variable objects here.
            for (let stateVariable in stateVariableDefinitions) {
                this.state[stateVariable] =
                    stateVariableDefinitions[stateVariable];
            }
        }

        this.stateValues = new Proxy(this.state, createStateProxyHandler());

        this.essentialState = {};

        if (serializedComponent.state) {
            this.essentialState = deepClone(serializedComponent.state);
        }
        if (serializedComponent.authoredPrimitiveChildren) {
            // the text as authored of what it was made from (`serialize`)
            this.authoredPrimitiveChildren = deepClone(
                serializedComponent.authoredPrimitiveChildren,
            );
        }
        // What it was made with, before a reader's change or a value drawn
        // at random was kept, which a `copy` of it starts from
        // (`withoutReaderState` in `serialize`, COPIES-1.1). One made with state
        // carried from another component (a `copyWithState`, an `extend`, a
        // snapshot applied on a reload) is given the initial state of what
        // it was made from (`serialize`), so a `copy` of it starts as that
        // was written, not with the state carried.
        const initialEssentialState =
            serializedComponent.initialEssentialState ??
            serializedComponent.state;
        if (
            initialEssentialState &&
            Object.keys(initialEssentialState).length > 0
        ) {
            this.initialEssentialState = deepClone(initialEssentialState);
        }

        this.doenetAttributes = {};
        if (serializedComponent.doenetAttributes !== undefined) {
            Object.assign(
                this.doenetAttributes,
                serializedComponent.doenetAttributes,
            );
        }

        if (this.constructor.neverBlank) {
            // A boolean is never blank (VALUES-1.3, `neverBlank`): one made for a
            // reference that names nothing, or whose source is missing, has
            // no `valueMissing`, and holds the value `<boolean/>` holds.
        } else if (this.doenetAttributes.missing) {
            this.state.valueMissing = missingDefinition();
            // made for a reference that names nothing
            // (`contentNamesNothingDefinition`)
            this.state.namesNothing = {
                returnDependencies: () => ({}),
                definition: () => ({ setValue: { namesNothing: true } }),
            };
        } else if (this.doenetAttributes.missingWhileEntryEmpty) {
            this.state.valueMissing = missingWhileEntryEmptyDefinition();
        } else if (
            this.doenetAttributes.missingWhileSourceMissing ||
            this.doenetAttributes.missingWhileListEntryMissing
        ) {
            // A linked copy of one missing while what it shadows is missing
            // shadows it instead, as a whole.
            this.state.valueMissing = missingWhileSourceMissingDefinition();
        } else if (this.doenetAttributes.missingWhileAdaptedMissing) {
            this.state.valueMissing = missingWhileAdaptedMissingDefinition();
            // it names nothing while what it adapts does: the `coords` of
            // `<point>$pl[2]</point>` of a blank entry (#2544)
            this.state.namesNothing =
                missingWhileAdaptedMissingDefinition("namesNothing");
        } else if (
            this.doenetAttributes.missingWhenContentMissing &&
            !this.constructor.missingWhenContentMissing
        ) {
            const definitions = missingWhenContentMissingDefinitions();
            if (!this.state.contentMissing) {
                this.state.contentMissing = contentMissingDefinition();
            }
            this.state.valueMissing = definitions.valueMissing;
        }

        if (serializedComponent.variants !== undefined) {
            this.variants = serializedComponent.variants;
        }

        if (serializedComponent.position) {
            this.position = serializedComponent.position;
        }
        if (serializedComponent.sourceDoc !== undefined) {
            this.sourceDoc = serializedComponent.sourceDoc;
        }

        if (serializedComponent.childrenPosition) {
            this.childrenPosition = serializedComponent.childrenPosition;
        }

        if (serializedComponent.answerNumber) {
            this.answerNumber = serializedComponent.answerNumber;
        }

        this.actions = {
            copyDoenetMLToClipboard: this.copyDoenetMLToClipboard.bind(this),
        };
    }

    static componentType = "_base";

    /**
     * Whether the essential values this component's *definitions* compute are
     * reproduced by a fresh build of the same document under the same variant.
     *
     * Saved state keeps only the reader's work and drops what a definition
     * computed, on the premise that a fresh load recomputes it identically
     * (Doenet/DoenetML#1940). A component whose definition draws from a seed
     * the variant does not determine breaks that premise: its values exist
     * nowhere but in the saved state, and dropping them changes the numbers
     * under a reader who reloads. Such a component sets this to `false` and its
     * definition-set essential values are persisted like the reader's own.
     */
    static definitionEssentialValuesAreReproducible = true;

    /**
     * Whether this component draws in a style's line, marker or fill colors
     * (graphical objects, charts, buttons), which decides its default
     * `styleNumber`, and that it doesn't inherit style 0
     * (`utils/defaultStyleNumber.ts`).
     */
    static drawsInStyleColors = false;

    /**
     * Whether this graphical object is drawn as text outside a graph (a
     * point's coordinates, a vector, a line's equation, an angle, a
     * function's formula). That text is in the text color of its container's
     * style, as a `<text>` there would be, not its own (`textStyleWhereDrawn`,
     * made on demand where it is drawn so, `utils/defaultStyleNumber.ts`;
     * INHERITANCE-1.5).
     */
    static drawnAsTextOutsideGraph = false;

    /**
     * Set on a list component: one component that holds its entries as
     * arrays, but that a parent sees as one child of this type per entry,
     * and that the viewer draws as one renderer of this type per entry
     * (`RendererInstructionBuilder`). Its parent's child groups match it by
     * this type, and a child dependency gives one record per entry
     * (`childDependencies.ts`). Part of Doenet/DoenetML#2157.
     */
    static listEntryComponentType = undefined;

    /**
     * For a list component, the variable of its own that each variable of an
     * entry reads. An entry variable not named here is absent from an entry
     * that a parent reads, as an optional variable is.
     *
     * `listPerEntryVariables` names the variables of the list that hold one
     * value per entry, in an array; entry `j` reads the `j`th. Every other
     * variable is shared by all the entries. `listEntryCountVariable` names
     * the variable that holds the number of entries.
     */
    static listEntryStateVariables = {};
    static listPerEntryVariables = [];
    static listEntryCountVariable = undefined;

    /**
     * For a list component, the properties of an entry that a reference
     * computes from another entry property (`from`) with `compute`, as a
     * component of the entries' type computes them from its value
     * (`$l[2].numDimensions`), held in a component of `componentType`
     * (`utils/listEntryReference.ts`). One marked `isFrom` is the property it
     * derives from under another name (`$vl[2].displacement` is the entry's
     * value), so a write to it is a write to that property.
     */
    static listEntryDerivedProperties = {};

    /**
     * The derived property `name` of an entry
     * (`listEntryDerivedProperties`), or `undefined`.
     */
    static derivedEntryProperty(name) {
        return Object.hasOwn(this.listEntryDerivedProperties, name)
            ? this.listEntryDerivedProperties[name]
            : undefined;
    }

    /**
     * For a list component, the properties that a reference to the whole
     * list reads once, from the list (`$l.styleNumber`), where a reference
     * to the whole list reads every other entry property once per entry
     * (`utils/listEntryReference.ts`).
     */
    static listOwnProperties = [];

    /**
     * Whether the attributes of this component are properties an author
     * reads (`$P.draggable`). A collection's are not (LISTS-2.3,
     * LISTS-2.3): a property after a collection applies to each item, so an
     * attribute of the collection must not shadow the items' properties
     * (`$c.maxNumber` of a `<collect>`). The settings every component has
     * stay properties, with those in `attributePropertiesKept`
     * (`utils/numItems.ts`, `attributeNamesNotProperties`).
     */
    static attributesAreProperties = true;

    /**
     * For a collection, the properties named as its attributes that stay
     * properties, as they are documented for authors and computed beyond
     * what is written (a `<tally>`'s `categories`).
     */
    static attributePropertiesKept = [];

    /**
     * Whether a linked copy of this component (a shadow, `serialize`
     * without `copyAll`) is made without its children, since everything it
     * shows is shadowed from the component it copies.
     */
    static serializeChildrenOnlyIfUnlinked = false;

    /**
     * The class a component serialized as `serializedComponent` is created
     * as: this one, unless a subclass decides it from the component's
     * primitive attributes, which the document fixes for the component's
     * life (`<sequence type="letters">` is a list of texts; see
     * `ValueListComponent.classForEntryType`). The subclass keeps this
     * class's `componentType`.
     */
    static classForSerializedComponent(serializedComponent) {
        return this;
    }

    static get rendererType() {
        return this.componentType;
    }

    get componentType() {
        return this.constructor.componentType;
    }

    get componentOrAdaptedIdx() {
        if (this.adaptedFrom) {
            return this.adaptedFrom.componentIdx;
        } else {
            return this.componentIdx;
        }
    }

    /**
     * The renderer this component is drawn by: its class's, or, for a
     * missing component (`isMissing`), the blank renderer, which shows `＿`
     * inline, is not drawn in a graph, and draws none of its children (REFERENCES-1.1,
     * VALUES-1.2).
     */
    get rendererType() {
        if (
            (this.isMissing || this.drawnMissing) &&
            this.constructor.rendererType !== undefined &&
            !this.constructor.neverBlank
        ) {
            return BLANK_RENDERER_TYPE;
        }
        return this.constructor.rendererType;
    }

    /**
     * Whether this component can be missing for a while and then not, so
     * whether it is drawn as a blank is decided each time its parent's
     * children are drawn (`RendererInstructionBuilder.updateDrawnMissing`,
     * which sets `drawnMissing`): a component of a type that is missing while
     * its content is only missing children (`missingWhenContentMissing`), or
     * made so by an `extend` of another type around what it extends
     * (`doenetAttributes.missingWhenContentMissing`), one made for an array
     * entry that is missing while the entry holds no value
     * (`doenetAttributes.missingWhileEntryEmpty`), and one that shadows a
     * property of a component that can be missing
     * (`doenetAttributes.missingWhileSourceMissing`), or an entry of a list
     * that can be a blank entry
     * (`doenetAttributes.missingWhileListEntryMissing`), or adapts one
     * (`doenetAttributes.missingWhileAdaptedMissing`). A missing component
     * (`isMissing`) is missing for as long as it exists.
     */
    get canBecomeMissing() {
        return (
            !this.isMissing &&
            !this.constructor.neverBlank &&
            (this.constructor.missingWhenContentMissing ||
                this.constructor.missingWhenComputedFromMissing ||
                this.constructor.missingWhenEntriesMissing.length > 0 ||
                this.constructor.missingWhenPointsMissing.length > 0 ||
                this.constructor.missingWhenContentNamesNothing ||
                Boolean(
                    this.doenetAttributes.missingWhenContentMissing ||
                    this.doenetAttributes.missingWhileEntryEmpty ||
                    this.doenetAttributes.missingWhileSourceMissing ||
                    this.doenetAttributes.missingWhileListEntryMissing ||
                    this.doenetAttributes.missingWhileAdaptedMissing,
                ))
        );
    }

    /**
     * Whether a component of this type is missing while its content is only
     * missing children (VALUES-2.3, VALUES-1.2, #2461; `missingWhenContentMissingDefinitions`):
     * `<number>$nothing</number>` is a missing number, `＿`, not `NaN`. Set
     * on the types whose value is made from their children (`<number>`,
     * `<function>` and the shapes), not on a `<math>` or a
     * `<text>`, in which a blank takes part (`<math>$nothing + 1</math>` is
     * `＿ + 1`), nor on a container (`<p>`), which shows the blank inline.
     */
    static missingWhenContentMissing = false;

    /**
     * Whether a component of this type is never blank (VALUES-1.3): set on
     * `<boolean>`, so on every tag whose value is a boolean, which is true or
     * false whatever it is computed from. It has no `valueMissing`, so it is
     * never drawn as a blank and equals what its value equals, also when it
     * is made for a reference that names nothing (`isMissing`).
     */
    static neverBlank = false;

    /**
     * Whether a component of this type takes `valueOnBlank` (VALUES-2.5):
     * the value it has instead of a blank, given by the attribute, so that
     * it is not missing while one is given
     * (`missingWhenContentMissingDefinitions`). Set on `<number>`,
     * `<integer>`, `<math>` and `<text>`.
     */
    static takesValueOnBlank = false;

    /**
     * Whether a component of this type is missing while its value is
     * computed from a missing input (VALUES-2.3, VALUES-1.2, #2460;
     * `missingWhenContentMissingDefinitions`): a number can't hold a blank,
     * so `<number>$nothing + 1</number>` is missing, not `NaN`. (A boolean
     * is never blank instead, `neverBlank`, VALUES-1.3.) A type that sets it
     * defines `computedFromMissing`.
     */
    static missingWhenComputedFromMissing = false;

    /**
     * The attributes giving a shape its points (`vertices`, `through`,
     * `endpoints`, each a `pointList`) whose missing entry makes it missing
     * (VALUES-2.3, VALUES-1.2): `<polygon vertices="(1,0) (0,0) $pl[3]"/>` while `pl` has
     * two points is a missing polygon, not drawn, rather than one with a
     * vertex at the origin, and is made from its points again when the
     * entry is there (`missingWhenContentMissingDefinitions`).
     */
    static missingWhenEntriesMissing = [];

    /**
     * The attributes giving a shape one point (`center`, `vertex`, a ray's
     * `endpoint` and `through`) whose missing point makes it missing (VALUES-2.3,
     * VALUES-1.2): `<circle center="$pl[3]"/>` while `pl` has two points is a
     * missing circle, as `missingWhenEntriesMissing` is for a list of points.
     */
    static missingWhenPointsMissing = [];

    /**
     * Whether a component of this type is missing while what it holds is
     * only references that name nothing now, or a blank entry of a list
     * (`contentNamesNothing`; VALUES-2.3, VALUES-1.2, #2544): `<point>$pl[$i]</point>`
     * while `i` is past the end of `pl` is a missing point, not `(＿, 0)`.
     * Set on `<point>` and `<vector>`, which can't use
     * `missingWhenContentMissing`: that reads whether a reference's source is
     * missing, which for a point and a vector defined from each other reads
     * each other's missingness, a real cycle.
     */
    static missingWhenContentNamesNothing = false;

    /**
     * Whether this component is missing (REFERENCES-1.1): a tag whose source is
     * missing (`<math extend="$nothing"/>`, `<p extend="$r[$i]">` while the
     * index names nothing, `<point extend="$m"/>` while `m` is not a tuple),
     * which a copy makes with `doenetAttributes.missing` (`Copy.js`,
     * `convertNormalizedDast.ts`). It is a component of its type, holding the
     * value `<T/>` holds, but it is not `<T/>`: its `valueMissing` is `true`,
     * so it never equals anything, a reference to it reads as missing, and it
     * is drawn as a blank. It is decided when it is made and does not change:
     * a copy makes it again from its source when the source is there again.
     */
    get isMissing() {
        return Boolean(this.doenetAttributes.missing);
    }

    /**
     * The renderer types that this component and everything reachable from it
     * could create, so the viewer knows which renderers to load.
     */
    get allPotentialRendererTypes() {
        // `_error` is seeded here rather than contributed by a component: the
        // viewer needs the error renderer available for any document at all.
        // So is the blank renderer, which draws whatever is missing (REFERENCES-1.1).
        const rendererTypes = new Set(["_error", BLANK_RENDERER_TYPE]);
        this.addPotentialRendererTypes(rendererTypes, new Set());
        return [...rendererTypes];
    }

    /**
     * Add to `rendererTypes` every renderer type that this component or its
     * descendants could create.
     *
     * Components form a directed acyclic graph rather than a tree: a
     * composite's replacements are spliced in as children of the composite's
     * parent while the composite keeps pointing at them as replacements, so
     * the same component is reachable along several paths. `visited` holds the
     * components already accounted for, so each is walked once; since every
     * path contributes to the same `rendererTypes` set, skipping a repeat
     * visit loses nothing. Without it, a chain of `k` nested composites — what
     * a repeat whose iterations reference the previous iteration builds — is
     * traversed exponentially many times.
     *
     * This is the guarded entry point that every step of the recursion goes
     * through. Subclasses must not override it; they override
     * `addOwnPotentialRendererTypes` instead.
     */
    addPotentialRendererTypes(rendererTypes, visited) {
        if (visited.has(this.componentIdx)) {
            return;
        }
        visited.add(this.componentIdx);

        this.addOwnPotentialRendererTypes(rendererTypes, visited);
    }

    /**
     * The body of `addPotentialRendererTypes`, called once per component.
     *
     * Subclasses override this to reach what the walk here does not: further
     * links out of the component (a composite's replacements) or renderer
     * types that no component reveals (a repeat's serialized template). An
     * override must call `super`, and must step to another component through
     * `addPotentialRendererTypes` (passing `visited` along) rather than
     * calling this method directly, so the guard is not bypassed.
     */
    addOwnPotentialRendererTypes(rendererTypes, visited) {
        if (this.rendererType) {
            rendererTypes.add(this.rendererType);
        }
        // A missing component is drawn as its type once its source is there
        // again, and one missing for a while (`canBecomeMissing`, drawn as a
        // blank now through `drawnMissing`) once it is not.
        if (
            (this.isMissing || this.canBecomeMissing) &&
            this.constructor.rendererType
        ) {
            rendererTypes.add(this.constructor.rendererType);
        }

        // include any potential renderer type that could be
        // created from a public state variable
        for (let varName in this.state) {
            let stateVarObj = this.state[varName];
            if (stateVarObj.public) {
                let componentTypes = stateVarObj.componentType;
                if (!Array.isArray(componentTypes)) {
                    componentTypes = [componentTypes];
                }
                if (stateVarObj.wrappingComponents) {
                    componentTypes.push(
                        ...flattenDeep(stateVarObj.wrappingComponents).map(
                            (x) =>
                                typeof x === "object" ? x.componentType : x,
                        ),
                    );
                }
                for (let componentType of componentTypes) {
                    let componentClass =
                        this.componentInfoObjects.allComponentClasses[
                            componentType
                        ];
                    if (componentClass) {
                        let rendererType = componentClass.rendererType;
                        if (rendererType) {
                            rendererTypes.add(rendererType);
                        }
                    }
                }
            }
        }

        // include renderers from components it could adapt to
        if (this.constructor.adapters) {
            for (let adapterInfo of this.constructor.adapters) {
                let componentType;
                if (typeof adapterInfo === "string") {
                    componentType = adapterInfo;
                } else {
                    componentType = adapterInfo.componentType;
                }
                let componentClass =
                    this.componentInfoObjects.allComponentClasses[
                        componentType
                    ];
                if (componentClass) {
                    let rendererType = componentClass.rendererType;
                    if (rendererType) {
                        rendererTypes.add(rendererType);
                    }
                }
            }
        }

        if (!this.rendererType) {
            return;
        }

        this.addPotentialRendererTypesFromChildren(rendererTypes, visited);
    }

    /**
     * Recurse into every child of this component.
     *
     * Split out because `CompositeComponent` has to run this walk itself: a
     * composite has no `rendererType`, so `addOwnPotentialRendererTypes`
     * returns above without reaching the children.
     */
    addPotentialRendererTypesFromChildren(rendererTypes, visited) {
        for (const childIdxStr in this.allChildren) {
            const child = this.allChildren[childIdxStr].component;
            if (typeof child === "object") {
                child.addPotentialRendererTypes(rendererTypes, visited);
            }
        }
    }

    /**
     * Add to `rendererTypes` the renderer types that `this.serializedChildren`
     * could create.
     *
     * Components that hold on to serialized children which are not (or not
     * yet) part of the component graph — a repeat's template, a `<case>` of a
     * conditional — call this from `addOwnPotentialRendererTypes`, since
     * walking the graph would not reach them. Only classes with a static
     * `keepChildrenSerialized` have anything here: `ComponentBuilder` gives
     * every other component an empty array. The guard below therefore does
     * not fire for a component Core built; it is there because
     * `ComponentInstance` declares the field optional.
     */
    addPotentialRendererTypesFromSerializedChildren(rendererTypes) {
        if (!this.serializedChildren) {
            return;
        }

        for (let rendererType of this.potentialRendererTypesFromSerializedComponents(
            this.serializedChildren,
        )) {
            rendererTypes.add(rendererType);
        }
    }

    potentialRendererTypesFromSerializedComponents(serializedComponents) {
        let potentialRendererTypes = [];

        for (let comp of serializedComponents) {
            let compClass =
                this.componentInfoObjects.allComponentClasses[
                    comp.componentType
                ];
            // a value reference may be drawn as the type it presents as
            const presentedClass =
                comp.componentType === "_ref"
                    ? this.componentInfoObjects.allComponentClasses[
                          comp.doenetAttributes?.presentedComponentType
                      ]
                    : undefined;
            if (
                presentedClass?.rendererType &&
                !potentialRendererTypes.includes(presentedClass.rendererType)
            ) {
                potentialRendererTypes.push(presentedClass.rendererType);
            }
            if (compClass) {
                let rendererType = compClass.rendererType;
                if (
                    rendererType &&
                    !potentialRendererTypes.includes(rendererType)
                ) {
                    potentialRendererTypes.push(rendererType);
                }

                // include any potential renderer type that could be
                // created from a public state variable

                let stateVariableDescriptions =
                    compClass.returnStateVariableInfo({
                        onlyPublic: true,
                    }).stateVariableDescriptions;

                for (let varName in stateVariableDescriptions) {
                    let stateDescrip = stateVariableDescriptions[varName];

                    let componentTypes =
                        stateDescrip.shadowingInstructions
                            ?.createComponentOfType;
                    if (!Array.isArray(componentTypes)) {
                        componentTypes = [componentTypes];
                    }
                    if (stateDescrip.wrappingComponents) {
                        componentTypes.push(
                            ...flattenDeep(stateDescrip.wrappingComponents).map(
                                (x) =>
                                    typeof x === "object" ? x.componentType : x,
                            ),
                        );
                    }
                    for (let componentType of componentTypes) {
                        let componentClass =
                            this.componentInfoObjects.allComponentClasses[
                                componentType
                            ];
                        if (componentClass) {
                            let rendererType = componentClass.rendererType;
                            if (
                                rendererType &&
                                !potentialRendererTypes.includes(rendererType)
                            ) {
                                potentialRendererTypes.push(rendererType);
                            }
                        }
                    }
                }

                // include renderers from components it could adapt to
                if (compClass.adapters) {
                    for (let adapterInfo of compClass.adapters) {
                        let componentType;
                        if (typeof adapterInfo === "string") {
                            componentType = adapterInfo;
                        } else {
                            componentType = adapterInfo.componentType;
                        }
                        let componentClass =
                            this.componentInfoObjects.allComponentClasses[
                                componentType
                            ];
                        if (componentClass) {
                            let rendererType = componentClass.rendererType;
                            if (
                                rendererType &&
                                !potentialRendererTypes.includes(rendererType)
                            ) {
                                potentialRendererTypes.push(rendererType);
                            }
                        }
                    }
                }
            }

            if (comp.children) {
                let childRenderTypes =
                    this.potentialRendererTypesFromSerializedComponents(
                        comp.children,
                    );
                for (let rendererType of childRenderTypes) {
                    if (!potentialRendererTypes.includes(rendererType)) {
                        potentialRendererTypes.push(rendererType);
                    }
                }
            }
        }

        return potentialRendererTypes;
    }

    get childrenMatched() {
        return (
            this.childrenMatchedWithPlaceholders &&
            !this.placeholderActiveChildrenIndices
        );
    }
    get matchedCompositeChildren() {
        return (
            this.matchedCompositeChildrenWithPlaceholders &&
            !this.placeholderActiveChildrenIndices
        );
    }

    static createAttributesObject() {
        return {
            name: {
                createPrimitiveOfType: "string",
                description:
                    "The name used to reference this component from elsewhere in the document.",
            },
            hide: {
                createComponentOfType: "boolean",
                createStateVariable: "hide",
                defaultValue: false,
                public: true,
                description:
                    "Whether to hide this component from the rendered output.",
            },
            disabled: {
                createComponentOfType: "boolean",
                createStateVariable: "disabledPreliminary",
                defaultValue: false,
                description:
                    "Whether this component is disabled and cannot be interacted with.",
            },
            fixed: {
                createComponentOfType: "boolean",
                createStateVariable: "fixedPreliminary",
                defaultValue: false,
                ignoreFixed: true,
                notFromReferenceSource: true,
                description:
                    "Whether this component's value is fixed and cannot be modified.",
            },
            fixLocation: {
                createComponentOfType: "boolean",
                createStateVariable: "fixLocationPreliminary",
                defaultValue: false,
                notFromReferenceSource: true,
                description:
                    "Whether this component's location is fixed (preventing it from being moved while still allowing other modifications).",
            },
            // With no `styleNumber` written on a component or around it, the
            // component's own default, decided in `utils/defaultStyleNumber.ts`
            // (INHERITANCE-1.5, #2695).
            styleNumber: {
                createComponentOfType: "integer",
                createStateVariable: "styleNumber",
                defaultValue: defaultStyleNumber(this),
                fallBackIgnoresValues: styleNumbersNotInherited(this),
                // a 0 reached through a reference (`styleNumber="$n"`) is
                // read as if `styleNumber` weren't written, with an info
                ...(this.drawsInStyleColors
                    ? { invalidValues: styleNumbersNotInherited(this) }
                    : {}),
                public: true,
                fallBackToParentStateVariable: "styleNumber",
                fallBackToSourceCompositeStateVariable: "styleNumber",
                description:
                    "The style number used to select this component's visual styling from the available style definitions. " +
                    (this.drawsInStyleColors
                        ? "Style 0, the page's text, draws no lines or markers, so it can't be used here."
                        : "Style 0 is the page's text."),
            },
            isResponse: {
                createPrimitiveOfType: "boolean",
                createStateVariable: "isResponse",
                defaultValue: false,
                public: true,
                description:
                    "Whether this component is treated as a response for the purposes of assessment.",
            },
            isPotentialResponse: {
                createPrimitiveOfType: "boolean",
                createStateVariable: "isPotentialResponse",
                defaultValue: false,
                excludeFromSchema: true,
                description:
                    "Whether this component is a candidate response that could be marked as a response.",
            },
            permid: {
                createPrimitiveOfType: "string",
                createStateVariable: "permid",
                defaultValue: "",
                public: true,
                excludeFromSchema: true,
                description:
                    "A persistent identifier for this component, stable across edits (currently unused but present for compatibility).",
            },

            // Adding `extend`, `copy` and `copyWithState` attributes so they are in the schema for all components.
            // These attributes are unused, as the `extend`, `copy` and `copyWithState` attributes are removed
            // from the dast when references are expanded.
            extend: {
                createReferences: true,
                description:
                    "Extend another component by reference, inheriting its children and attributes. Enter a reference as `$name`.",
            },
            copy: {
                createReferences: true,
                description:
                    "Create an independent copy of another component by reference, as if its DoenetML were written here: it starts fresh, without the reader's changes, and makes its own random choices. Enter a reference as `$name`.",
            },
            copyWithState: {
                createReferences: true,
                description:
                    "Create an independent copy of another component by reference that starts with that component's current state, including the reader's changes and its random choices. Enter a reference as `$name`.",
            },
        };
    }

    static returnSugarInstructions() {
        return [];
    }

    static returnChildGroups() {
        return [
            {
                group: "errors",
                componentTypes: ["_error"],
            },
        ];
    }

    static get childGroups() {
        if (this.hasOwnProperty("childGroupsData")) {
            return this.childGroupsData;
        } else {
            this.childGroupsData = this.returnChildGroups();
            return this.childGroupsData;
        }
    }

    static childGroupOfComponentTypeData;

    static get childGroupOfComponentType() {
        if (this.hasOwnProperty("childGroupOfComponentTypeData")) {
            return this.childGroupOfComponentTypeData;
        } else {
            this.childGroupOfComponentTypeData = {};
            return this.childGroupOfComponentTypeData;
        }
    }

    static childGroupIndsByNameData;

    static get childGroupIndsByName() {
        if (this.hasOwnProperty("childGroupIndsByNameData")) {
            return Object.assign({}, this.childGroupIndsByNameData);
        }

        this.childGroupIndsByNameData = {};
        for (let [ind, group] of this.childGroups.entries()) {
            if (group.group in this.childGroupIndsByNameData) {
                throw Error(
                    `Invalid childGroups for componentClass ${this.componentType}: ${group} is repeated`,
                );
            }
            this.childGroupIndsByNameData[group.group] = ind;
        }

        return Object.assign({}, this.childGroupIndsByNameData);
    }

    returnMatchedChildIndices(childGroups) {
        let matchedIndices = [];
        for (let groupName of childGroups) {
            let matches = this.childMatchesByGroup[groupName];
            if (!matches) {
                return undefined;
            }
            matchedIndices.push(...matches);
        }
        return matchedIndices.sort((a, b) => a - b);
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = {};

        // The values a reader wrote over this component's literal attributes
        // (`literalAttribute.ts`), by attribute name. A literal is not a
        // component, so a write to it is kept here, where it is saved and
        // restored as essential state, and where the `attributeComponent`
        // dependency that reads the literal finds it, for this component and
        // for a copy reading the attribute from it. A shadow keeps its own:
        // a copy with a literal of its own does not take its source's writes.
        stateVariableDefinitions.literalAttributeWrites = {
            hasEssential: true,
            doNotShadowEssential: true,
            defaultValue: {},
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { literalAttributeWrites: true },
            }),
            async inverseDefinition({
                desiredStateVariableValues,
                stateValues,
                workspace,
            }) {
                // merged in the workspace, so that several attributes written
                // in one update (a graph's `xMin` and `xMax`) all stay
                workspace.literalAttributeWrites = {
                    ...(workspace.literalAttributeWrites ??
                        (await stateValues.literalAttributeWrites)),
                    ...desiredStateVariableValues.literalAttributeWrites,
                };
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "literalAttributeWrites",
                            value: workspace.literalAttributeWrites,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.hidden = {
            description:
                "Whether this component is hidden from the rendered output.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            returnDependencies: () => ({
                hide: {
                    dependencyType: "stateVariable",
                    variableName: "hide",
                    variablesOptional: true,
                },
                parentHidden: {
                    dependencyType: "parentStateVariable",
                    variableName: "hidden",
                },
                sourceCompositeHidden: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "hidden",
                },
                adapterSourceHidden: {
                    dependencyType: "adapterSourceStateVariable",
                    variableName: "hidden",
                },
                parentChildrenToHide: {
                    dependencyType: "parentStateVariable",
                    variableName: "childrenToHide",
                },
                sourceCompositeReplacementsToHide: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "replacementsToHide",
                },
            }),
            definition: ({ dependencyValues, componentIdx }) => {
                return {
                    setValue: {
                        hidden: Boolean(
                            dependencyValues.parentHidden ||
                            dependencyValues.sourceCompositeHidden ||
                            dependencyValues.sourceCompositeReplacementsToHide?.includes(
                                componentIdx,
                            ) ||
                            dependencyValues.adapterSourceHidden ||
                            dependencyValues.hide ||
                            (Array.isArray(
                                dependencyValues.parentChildrenToHide,
                            ) &&
                                dependencyValues.parentChildrenToHide.includes(
                                    componentIdx,
                                )),
                        ),
                    },
                };
            },
            markStale: () => ({ updateParentRenderedChildren: true }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "hide",
                            desiredValue: desiredStateVariableValues.hidden,
                        },
                    ],
                };
            },
        };

        // `hiddenIgnoreParent` is whether the component is hidden by its own
        // `hide` attribute (or by an explicitly hidden source composite/adapter
        // source), ignoring the visibility it inherits from its parent.
        //
        // It deliberately recurses through `hiddenIgnoreParent` (rather than
        // `hidden`) of the source composite and adapter source so that it never
        // depends on the visibility of ancestor sections. If it depended on the
        // source composite's `hidden`, then for a component created by a
        // composite (e.g. inside a `<repeat>`), the dependency would still climb
        // up to ancestor sections through the composite's parent. That matters
        // because `<choice>`'s `text` uses `hiddenIgnoreParent`, and a choice's
        // text can be a credit-achieved dependency of an answer: if the choice
        // is inside a `<cascade>`, ancestor `hidden` changes after submission,
        // which would otherwise make the answer's `justSubmitted` immediately
        // become false.
        stateVariableDefinitions.hiddenIgnoreParent = {
            returnDependencies: () => ({
                hide: {
                    dependencyType: "stateVariable",
                    variableName: "hide",
                    variablesOptional: true,
                },
                sourceCompositeHidden: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "hiddenIgnoreParent",
                },
                adapterSourceHidden: {
                    dependencyType: "adapterSourceStateVariable",
                    variableName: "hiddenIgnoreParent",
                },
                sourceCompositeReplacementsToHide: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "replacementsToHide",
                },
            }),
            definition: ({ dependencyValues, componentIdx }) => {
                return {
                    setValue: {
                        hiddenIgnoreParent: Boolean(
                            dependencyValues.sourceCompositeHidden ||
                            dependencyValues.sourceCompositeReplacementsToHide?.includes(
                                componentIdx,
                            ) ||
                            dependencyValues.adapterSourceHidden ||
                            dependencyValues.hide,
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.disabled = {
            description:
                "Whether this component is disabled and cannot be interacted with.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            hasEssential: true,
            doNotShadowEssential: true,
            defaultValue: false,
            returnDependencies: () => ({
                disabledPreliminary: {
                    dependencyType: "stateVariable",
                    variableName: "disabledPreliminary",
                    variablesOptional: true,
                },
                readOnly: {
                    dependencyType: "flag",
                    flagName: "readOnly",
                },
                parentDisabled: {
                    dependencyType: "parentStateVariable",
                    variableName: "disabled",
                },
                sourceCompositeDisabled: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "disabled",
                },
                adapterSourceDisabled: {
                    dependencyType: "adapterSourceStateVariable",
                    variableName: "disabled",
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                if (dependencyValues.readOnly) {
                    return { setValue: { disabled: true } };
                }

                if (!usedDefault.disabledPreliminary) {
                    return {
                        setValue: {
                            disabled: Boolean(
                                dependencyValues.disabledPreliminary,
                            ),
                        },
                    };
                }

                let disabled = false;
                let useEssential = true;

                if (
                    dependencyValues.parentDisabled !== null &&
                    !usedDefault.parentDisabled
                ) {
                    disabled = disabled || dependencyValues.parentDisabled;
                    useEssential = false;
                }
                if (
                    dependencyValues.sourceCompositeDisabled !== null &&
                    !usedDefault.sourceCompositeDisabled
                ) {
                    disabled =
                        disabled || dependencyValues.sourceCompositeDisabled;
                    useEssential = false;
                }
                if (
                    dependencyValues.adapterSourceDisabled !== null &&
                    !usedDefault.adapterSourceDisabled
                ) {
                    disabled =
                        disabled || dependencyValues.adapterSourceDisabled;
                    useEssential = false;
                }

                if (useEssential) {
                    return {
                        useEssentialOrDefaultValue: {
                            disabled: true,
                        },
                    };
                } else {
                    return { setValue: { disabled } };
                }
            },
            inverseDefinition({
                dependencyValues,
                desiredStateVariableValues,
            }) {
                if (dependencyValues.disabledPreliminary !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "disabledPreliminary",
                                desiredValue:
                                    desiredStateVariableValues.disabled,
                            },
                        ],
                    };
                } else {
                    return {
                        success: true,
                        instructions: [
                            {
                                setEssentialValue: "disabled",
                                value: desiredStateVariableValues.disabled,
                            },
                        ],
                    };
                }
            },
        };

        // If fixed is set to true, then the inverseDefinition
        // of any state variable, except those marked with ignoreFixed, will fail.
        // Note that fixed does not influence the forward definition,
        // so that if state variables of a fixed component are based other state variables,
        // and those state variables change, the fixed component's state variable
        // will change to reflect those new values.
        stateVariableDefinitions.fixed = {
            description:
                "Whether this component's value is fixed and cannot be modified.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            defaultValue: false,
            hasEssential: true,
            doNotShadowEssential: true,
            ignoreFixed: true,
        };
        addContextAttributeDefinitions({
            stateVariableDefinitions,
            attributeName: "fixed",
        });

        // If fixLocation is set to true, then the inverseDefinition
        // of any state variable marked with isLocation will fail.
        // The intent is that any variables specifying the location of a graphical object
        // will be marked with isLocation so that authors can set the fixLocation attribute
        // on components that should stay in the same location but should be modifiable
        // in other respects.
        // Note that fixLocation does not influence the forward definition,
        // so that if an component with fixedLocation set has a location state variable
        // that is based on other state variables,
        // and those state variables change, the location state variable
        // will change to reflect those new values.
        stateVariableDefinitions.fixLocation = {
            description:
                "Whether this component's location is fixed (preventing it from being moved while still allowing other modifications).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            defaultValue: false,
            hasEssential: true,
            doNotShadowEssential: true,
        };
        addContextAttributeDefinitions({
            stateVariableDefinitions,
            attributeName: "fixLocation",
        });

        stateVariableDefinitions.isInactiveCompositeReplacement = {
            defaultValue: false,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    isInactiveCompositeReplacement: true,
                },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: {
                                variableName: "isInactiveCompositeReplacement",
                                value: desiredStateVariableValues.isInactiveCompositeReplacement,
                            },
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.doenetML = {
            description:
                "The DoenetML source code that produced this component.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                doenetML: {
                    dependencyType: "doenetML",
                },
            }),
            definition({ dependencyValues }) {
                let doenetML = dependencyValues.doenetML;
                if (!doenetML) {
                    doenetML = "";
                }
                return { setValue: { doenetML } };
            },
        };

        if (
            this.missingWhenContentMissing ||
            this.missingWhenComputedFromMissing ||
            this.missingWhenEntriesMissing.length > 0 ||
            this.missingWhenPointsMissing.length > 0 ||
            this.missingWhenContentNamesNothing
        ) {
            Object.assign(
                stateVariableDefinitions,
                missingWhenContentMissingDefinitions({
                    contentMissing: this.missingWhenContentMissing,
                    entriesAttributes: this.missingWhenEntriesMissing,
                    pointAttributes: this.missingWhenPointsMissing,
                    computedMissing: this.missingWhenComputedFromMissing,
                    contentNamesNothing: this.missingWhenContentNamesNothing,
                    valueOnBlank: this.takesValueOnBlank,
                }),
            );
        }

        return stateVariableDefinitions;
    }

    static returnNormalizedStateVariableDefinitions(numerics) {
        // return state variable definitions
        // where have added additionalStateVariablesDefined

        //  add state variable definitions from component class
        let newDefinitions = this.returnStateVariableDefinitions(numerics);

        if (!newDefinitions) {
            throw Error(
                `Error in state variable definitions of ${this.componentType}: returnStateVariableDefinitions did not return anything`,
            );
        }

        let cleanAdditionalStateVariableDefined = function (
            additionalStateVariablesDefined,
        ) {
            for (let [
                ind,
                varObj,
            ] of additionalStateVariablesDefined.entries()) {
                if (typeof varObj === "object") {
                    additionalStateVariablesDefined[ind] = varObj.variableName;
                }
            }
        };

        let defAttributesToCopy = [
            "returnDependencies",
            "definition",
            "inverseDefinition",
            "stateVariablesDeterminingDependencies",
            "stateVariablesDeterminingArraySizeDependencies",
            "isArray",
            "numDimensions",
            "returnArraySizeDependencies",
            "returnArraySize",
            "returnArrayDependenciesByKey",
            "arrayDefinitionByKey",
            "inverseArrayDefinitionByKey",
            "basedOnArrayKeyStateVariables",
            "markStale",
            "getPreviousDependencyValuesForMarkStale",
            "determineDependenciesImmediately",
            "createWorkspace",
            "workspace",
            "provideEssentialValuesInDefinition",
            "providePreviousValuesInDefinition",
            "isLocation",
        ];

        let stateVariableDefinitions = {};

        for (let varName in newDefinitions) {
            let thisDef = newDefinitions[varName];
            stateVariableDefinitions[varName] = thisDef;

            if (thisDef.createWorkspace) {
                thisDef.workspace = {};
            }

            if (thisDef.additionalStateVariablesDefined) {
                for (let [
                    ind,
                    otherVarObj,
                ] of thisDef.additionalStateVariablesDefined.entries()) {
                    let defCopy = {};
                    for (let attr of defAttributesToCopy) {
                        if (attr in thisDef) {
                            defCopy[attr] = thisDef[attr];
                        }
                    }
                    defCopy.additionalStateVariablesDefined = [
                        ...thisDef.additionalStateVariablesDefined,
                    ];
                    defCopy.additionalStateVariablesDefined[ind] = varName;
                    cleanAdditionalStateVariableDefined(
                        defCopy.additionalStateVariablesDefined,
                    );

                    let otherVarName = otherVarObj;

                    // if otherVarObj is actually an object (rather than a string)
                    // then get variableName and assign other attributes
                    // to the copied state variable definition
                    if (typeof otherVarObj === "object") {
                        otherVarName = otherVarObj.variableName;
                        otherVarObj = Object.assign({}, otherVarObj);
                        delete otherVarObj.variableName;
                        Object.assign(defCopy, otherVarObj);
                    }

                    stateVariableDefinitions[otherVarName] = defCopy;
                }

                cleanAdditionalStateVariableDefined(
                    thisDef.additionalStateVariablesDefined,
                );
            }
        }

        // A collection's attributes are not properties (LISTS-2.3).
        stateVariablesAsProperties(this, stateVariableDefinitions);

        return stateVariableDefinitions;
    }

    static returnStateVariableInfo({
        onlyPublic = false,
        onlyForRenderer = false,
    } = {}) {
        let attributeObject = attributesAsProperties(
            this,
            this.createAttributesObject(),
        );

        let stateVariableDescriptions = {};
        let arrayEntryPrefixes = {};
        let aliases = {};

        for (let attrName in attributeObject) {
            let attrObj = attributeObject[attrName];
            let varName = attrObj.createStateVariable;
            if (varName) {
                if (
                    (!onlyPublic || attrObj.public) &&
                    (!onlyForRenderer || attrObj.forRenderer)
                ) {
                    if (attrObj.public) {
                        let attributeFromPrimitive =
                            !attrObj.createComponentOfType;
                        let createComponentOfType;
                        if (attributeFromPrimitive) {
                            createComponentOfType =
                                attrObj.createPrimitiveOfType;
                            if (createComponentOfType === "string") {
                                createComponentOfType = "text";
                            }
                        } else {
                            createComponentOfType =
                                attrObj.createComponentOfType;
                        }
                        stateVariableDescriptions[varName] = {
                            createComponentOfType,
                            public: true,
                            isArray: false,
                        };
                    } else {
                        stateVariableDescriptions[varName] = {
                            public: false,
                            isArray: false,
                        };
                    }
                    if (attrName === varName) {
                        stateVariableDescriptions[varName].fromAttribute = true;
                    }
                    if (attrObj.description !== undefined) {
                        stateVariableDescriptions[varName].description =
                            attrObj.description;
                    }
                    // Propagate the docs-only grouping flags onto the
                    // attribute-derived state variable so a property whose
                    // backing attribute has a different name (i.e.
                    // `createStateVariable !== attrName`) still lands in the
                    // same docs group as its attribute. For the common case
                    // where attribute and state variable share a name, the
                    // docs pipeline also derives the group from the attribute
                    // (see `getPropInfo` in `compute-optimized-schema.ts`).
                    if (attrObj.groupName !== undefined) {
                        stateVariableDescriptions[varName].groupName =
                            attrObj.groupName;
                    }
                    if (attrObj.highlighted !== undefined) {
                        stateVariableDescriptions[varName].highlighted =
                            attrObj.highlighted;
                    }
                    // Note: `stateVarExcludeFromSchema` (the
                    // "keep-attribute / hide-companion-state-var" lever
                    // for #1089) is handled in `get-schema.ts` by scanning
                    // attribute objects directly — see the
                    // `excludedStateVariableNames` loop in
                    // `buildHelpPayloadForClass`. We intentionally do not
                    // propagate it onto the state variable description
                    // here, to keep attribute-derived flags in the
                    // attribute layer and state-def-derived flags (handled
                    // below) in the state-def layer.
                }
            }
        }

        let stateDef = this.returnNormalizedStateVariableDefinitions();

        for (let varName in stateDef) {
            let theStateDef = stateDef[varName];
            if (theStateDef.isAlias) {
                aliases[varName] = {
                    target: theStateDef.targetVariableName,
                };
                if (theStateDef.description !== undefined) {
                    aliases[varName].description = theStateDef.description;
                }
                // Surface the alias's own `excludeFromSchema` flag so the
                // schema generator can drop the alias without forcing its
                // (still-author-facing) target to be hidden too. Used for
                // aliases that exist only as a runtime convenience. No
                // production state defs set this today; the lever is
                // exercised synthetically in
                // `packages/static-assets/test/schema-exclude-state-vars.test.ts`
                // ("drops an alias marked excludeFromSchema …"), which is
                // the contract for future callers.
                if (theStateDef.excludeFromSchema) {
                    aliases[varName].excludeFromSchema = true;
                }
                continue;
            }
            if (
                (!onlyPublic || theStateDef.public) &&
                (!onlyForRenderer || theStateDef.forRenderer)
            ) {
                if (theStateDef.public) {
                    stateVariableDescriptions[varName] = {
                        createComponentOfType:
                            theStateDef.shadowingInstructions
                                .createComponentOfType,
                        public: true,
                        isArray: Boolean(theStateDef.isArray),
                    };
                } else {
                    stateVariableDescriptions[varName] = {
                        public: false,
                        isArray: Boolean(theStateDef.isArray),
                    };
                }
                if (theStateDef.description !== undefined) {
                    stateVariableDescriptions[varName].description =
                        theStateDef.description;
                }
                // The variable naming the component a reference to this one
                // copies in place of making one from its value
                // (`componentToCopyVariable`, `Copy.js`).
                if (
                    theStateDef.shadowingInstructions?.componentToCopyVariable
                ) {
                    stateVariableDescriptions[varName].componentToCopyVariable =
                        theStateDef.shadowingInstructions.componentToCopyVariable;
                }
                // The name its essential value is kept under, where it is not
                // its own (`primaryEssentialStateVariableOf`).
                if (theStateDef.essentialVarName !== undefined) {
                    stateVariableDescriptions[varName].essentialVarName =
                        theStateDef.essentialVarName;
                }
                // Propagate the state def's `excludeFromSchema` flag so the
                // schema generator can drop this state variable from the
                // author-facing properties list while leaving it usable at
                // runtime. Used for plumbing state vars (renamed-aside
                // `Original`/`Preliminary` forms, internal coordination
                // state) that should not appear in autocomplete or context
                // help. Companion to the attribute-level
                // `excludeFromSchema` (which hides both attribute and
                // state var, #1090).
                if (theStateDef.excludeFromSchema) {
                    stateVariableDescriptions[varName].excludeFromSchema = true;
                }
                // Propagate the docs-only grouping flags for pure-output
                // properties (public state vars with no backing attribute,
                // e.g. `creditAchieved`), so they can be placed in a docs
                // group or highlighted directly on the state definition.
                if (theStateDef.groupName !== undefined) {
                    stateVariableDescriptions[varName].groupName =
                        theStateDef.groupName;
                }
                if (theStateDef.highlighted !== undefined) {
                    stateVariableDescriptions[varName].highlighted =
                        theStateDef.highlighted;
                }
                // Surface the resting/default value the runtime falls back to
                // when nothing else (attribute, child, parent) sets the
                // variable. This is what consumers like the docs schema treat
                // as the effective default of the corresponding attribute,
                // because attributes for these state variables (e.g.
                // `padZeros`, `displayDigits`) don't declare their own
                // `defaultValue` — the default lives here.
                //
                // The `hasEssential` guard is a deliberate narrowing:
                // non-essential state defs may carry a `defaultValue` field
                // for purposes unrelated to "this is the resting value if
                // nothing else sets it" (e.g. a fallback used by an internal
                // definition function). Only essential state vars are
                // semantically "the value the runtime falls back to," so only
                // they donate a default here.
                //
                // We assign `theStateDef.defaultValue` by reference. The
                // existing callers downstream — `get-schema.ts` and the docs
                // pipeline — treat the value as read-only. If a future state
                // def declares an object or array default, callers must not
                // mutate it through this surface, or they'll corrupt the
                // state def's own copy.
                if (
                    theStateDef.hasEssential &&
                    theStateDef.defaultValue !== undefined
                ) {
                    stateVariableDescriptions[varName].defaultValue =
                        theStateDef.defaultValue;
                }
                if (theStateDef.isArray) {
                    stateVariableDescriptions[varName].isArray = true;
                    stateVariableDescriptions[varName].numDimensions =
                        theStateDef.numDimensions === undefined
                            ? 1
                            : theStateDef.numDimensions;
                    stateVariableDescriptions[varName].schemaSubarrays =
                        theStateDef.schemaSubarrays;
                    stateVariableDescriptions[varName].wrappingComponents =
                        theStateDef.shadowingInstructions
                            ?.returnWrappingComponents
                            ? theStateDef.shadowingInstructions.returnWrappingComponents()
                            : [];

                    stateVariableDescriptions[varName].indexAliases =
                        theStateDef.indexAliases;

                    let entryPrefixes;
                    if (theStateDef.entryPrefixes) {
                        entryPrefixes = theStateDef.entryPrefixes;
                    } else {
                        entryPrefixes = [varName];
                    }
                    for (let prefix of entryPrefixes) {
                        arrayEntryPrefixes[prefix] = {
                            arrayVariableName: varName,
                            numDimensions: theStateDef.returnEntryDimensions
                                ? theStateDef.returnEntryDimensions(prefix)
                                : 0,
                            wrappingComponents: theStateDef
                                .shadowingInstructions?.returnWrappingComponents
                                ? theStateDef.shadowingInstructions.returnWrappingComponents(
                                      prefix,
                                  )
                                : [],
                        };
                    }
                    if (theStateDef.getArrayKeysFromVarName) {
                        stateVariableDescriptions[
                            varName
                        ].getArrayKeysFromVarName =
                            theStateDef.getArrayKeysFromVarName;
                    } else {
                        stateVariableDescriptions[
                            varName
                        ].getArrayKeysFromVarName =
                            returnDefaultGetArrayKeysFromVarName(
                                stateVariableDescriptions[varName]
                                    .numDimensions,
                            );
                    }
                    if (theStateDef.arrayVarNameFromPropIndex) {
                        stateVariableDescriptions[
                            varName
                        ].arrayVarNameFromPropIndex =
                            theStateDef.arrayVarNameFromPropIndex;
                    } else {
                        stateVariableDescriptions[
                            varName
                        ].arrayVarNameFromPropIndex =
                            returnDefaultArrayVarNameFromPropIndex(
                                stateVariableDescriptions[varName]
                                    .numDimensions,
                                entryPrefixes[0],
                            );
                    }
                }
            }
        }

        return { stateVariableDescriptions, arrayEntryPrefixes, aliases };
    }

    get parentIdx() {
        if (this.ancestors === undefined || this.ancestors.length === 0) {
            return;
        }
        return this.ancestors[0].componentIdx;
    }

    get allDescendants() {
        let descendants = [];
        for (let name in this.allChildren) {
            let child = this.allChildren[name].component;
            descendants = [...descendants, name, ...child.allDescendants];
        }
        return descendants;
    }

    /**
     * Whether a name is given to one of this component's defining children
     * or anything beneath them, also to a child written with `extend` or
     * `copy` (`<math name="h" extend="$m"/>`), whose `_copy` passes its name
     * on (`_createComponentName`). The `_copy` that fills a list written with
     * `extend` or `copy` (`forList`) counts as holding one, as the copy of
     * the list it makes may hold the names of that list's children
     * (`$E.e.h` for a `<mathList name="e" extend="$l"/>` in `E`'s source).
     * Whether it does is not read from what it made, as it may not have
     * expanded yet, and the answer must not depend on when it is asked: a
     * shadow must be made with the same children as the copy holding it
     * (`namesReachedThroughCopy`, `utils/copy.js`).
     */
    childrenHoldAName() {
        const holdsAName = (component) =>
            typeof component === "object" &&
            component !== null &&
            (component.attributes?.name !== undefined ||
                component.attributes?._createComponentName !== undefined ||
                (component.componentType === "_copy" &&
                    component.doenetAttributes?.forList !== undefined) ||
                component.definingChildren?.some(holdsAName));
        return this.definingChildren.some(holdsAName);
    }

    async serialize(parameters = {}) {
        if (parameters.errorIfEncounterComponent?.includes(this.componentIdx)) {
            throw Error(
                `${SERIALIZE_ENCOUNTERED_COMPONENT_PREFIX}${this.componentIdx}`,
            );
        }

        // A component whose linked copy reads everything it shows from the
        // component it copies (`serializeChildrenOnlyIfUnlinked`) is copied
        // without its children unless the copy is unlinked (`copyAll`), or
        // the copy is made in an `extend`, whose descendants are reached
        // through its name (`namesReachedThroughCopy`, `utils/copy.js`), and
        // a child holds a name: the copy's children are then where that
        // name is reached (`$e.h` of `<mathList name="e" extend="$l"/>`), as
        // for `<p extend>`. A reference (`$l`) has no name to reach them
        // through, so it is still made without them.
        let includeDefiningChildren =
            !this.constructor.serializeChildrenOnlyIfUnlinked ||
            Boolean(parameters.copyAll) ||
            (Boolean(parameters.namesReachedThroughCopy) &&
                this.childrenHoldAName());
        // let stateVariablesToInclude = [];

        const serializedComponent = {
            type: "serialized",
            componentType: this.componentType,
            componentIdx: this.componentIdx,
            children: [],
            attributes: {},
            doenetAttributes: {},
            state: {},
            sourceDoc: this.sourceDoc,
        };

        let serializedChildren = [];

        let parametersForChildren = {
            ...parameters,
            serializingDescendant: true,
        };

        let primitiveSourceAttributesToIgnore;
        if (parameters.primitiveSourceAttributesToIgnore) {
            primitiveSourceAttributesToIgnore =
                parameters.primitiveSourceAttributesToIgnore;
        } else {
            primitiveSourceAttributesToIgnore = [];
        }

        let componentSourceAttributesToIgnore;
        if (parameters.componentSourceAttributesToIgnore) {
            componentSourceAttributesToIgnore =
                parameters.componentSourceAttributesToIgnore;
        } else {
            componentSourceAttributesToIgnore = [];
        }

        if (includeDefiningChildren) {
            if (
                this.constructor.serializeReplacementsForChildren &&
                this.isExpanded &&
                (!("rendered" in this.state) ||
                    (await this.state.rendered.value))
            ) {
                for (let repl of this.replacements) {
                    if (typeof repl !== "object") {
                        serializedChildren.push(repl);
                    } else {
                        serializedChildren.push(
                            await repl.serialize(parametersForChildren),
                        );
                    }
                }
            } else {
                for (const [ind, child] of this.definingChildren.entries()) {
                    if (typeof child !== "object") {
                        // A `copy` takes the text as authored, not as a
                        // reader rewrote it (dragging `<point>(1,2)</point>`)
                        serializedChildren.push(
                            parameters.withoutReaderState &&
                                this.authoredPrimitiveChildren &&
                                ind in this.authoredPrimitiveChildren
                                ? this.authoredPrimitiveChildren[ind]
                                : child,
                        );
                    } else {
                        serializedChildren.push(
                            await child.serialize(parametersForChildren),
                        );
                    }
                }

                // The text as authored, for a component made from this
                // serialization with the text as the reader rewrote it, so a
                // `copy` of that one takes the text as authored (COPIES-1.1)
                if (
                    !parameters.withoutReaderState &&
                    this.authoredPrimitiveChildren
                ) {
                    serializedComponent.authoredPrimitiveChildren = deepClone(
                        this.authoredPrimitiveChildren,
                    );
                }

                if (this.serializedChildren !== undefined) {
                    // if this component has `_copyInChildren` set,
                    // then its serialized children will have actual components made from them,
                    // so they should be shadowed.
                    let shadowComponents =
                        this.attributes._copyInChildren?.primitive?.value;
                    for (let child of this.serializedChildren) {
                        serializedChildren.push(
                            this.copySerializedComponent(
                                child,
                                shadowComponents,
                                parameters.copyVariants,
                            ),
                        );
                    }
                }
            }

            if (serializedChildren.length > 0) {
                serializedComponent.children = serializedChildren;
            }
        }

        for (let attrName in this.attributes) {
            let attribute = this.attributes[attrName];
            if (attribute.component) {
                // only copy attribute components if copy all and not set to be ignored
                // Note that, unlike for the primitive case, below,
                // attributeToIgnore supersedes copyAll.
                // As of Nov 2024, the only componentSourceAttributesToIgnore
                // is labelIsName when copying without link.
                if (
                    parameters.copyAll &&
                    !componentSourceAttributesToIgnore.includes(attrName)
                    //  || this.constructor.copyComponentAttributes?.includes(attrName)
                ) {
                    serializedComponent.attributes[attrName] =
                        await serializeAttributeComponent(
                            attribute,
                            parametersForChildren,
                        );
                }
            } else if (attribute.type === "literal") {
                // Like the attribute component it stands for: a linked copy
                // reads it from its source (`AttributeComponentDependency`),
                // where a reader's write to it is kept, so only an unlinked
                // copy takes it, with any value written over it
                if (
                    parameters.copyAll &&
                    !componentSourceAttributesToIgnore.includes(attrName)
                ) {
                    serializedComponent.attributes[attrName] =
                        copyOfLiteralAttribute(
                            attribute,
                            this,
                            !parameters.withoutReaderState,
                        );
                }
            } else if (attribute.type === "expression") {
                // Like the attribute component it stands for: a linked copy
                // reads it from its source (`AttributeComponentDependency`),
                // so only an unlinked copy takes it, with its references,
                // resolved from where the copy is, and the text written to it
                if (
                    parameters.copyAll &&
                    !componentSourceAttributesToIgnore.includes(attrName)
                ) {
                    serializedComponent.attributes[attrName] =
                        copyOfExpressionAttribute(
                            attribute,
                            this,
                            !parameters.withoutReaderState,
                        );
                }
            } else if (attribute.type === "variableRef") {
                // Like the attribute component it stands for: copied only
                // when copying all, and then as the value it has now, since
                // an unlinked copy keeps what it showed (Doenet/DoenetML#2127,
                // decision 4)
                if (
                    parameters.copyAll &&
                    !componentSourceAttributesToIgnore.includes(attrName)
                ) {
                    const snapshot = await variableRefSnapshot({
                        attribute,
                        components: parameters.components,
                    });
                    if (snapshot) {
                        serializedComponent.attributes[attrName] = snapshot;
                    }
                }
            } else if (attribute.references) {
                const references = [];

                for (const refComp of attribute.references) {
                    references.push(
                        await refComp.serialize(parametersForChildren),
                    );
                }

                serializedComponent.attributes[attrName] = {
                    type: "references",
                    references,
                    stringChildren: attribute.stringChildren,
                    sourceDoc: attribute.sourceDoc,
                };
            } else {
                // copy others if copy all or not set to be ignored
                if (
                    !primitiveSourceAttributesToIgnore.includes(attrName) ||
                    parameters.copyAll
                ) {
                    serializedComponent.attributes[attrName] = JSON.parse(
                        JSON.stringify(attribute),
                    );
                    // What was written on a `_copy` in place of a value a
                    // `copyWithState` kept (`authoredChildren`, as
                    // `authoredComponent` of an attribute component, in
                    // `Copy.js`), which a `copy` writes again (COPIES-1.1)
                    const serializedAttribute =
                        serializedComponent.attributes[attrName];
                    if (
                        serializedAttribute.type === "unresolved" &&
                        serializedAttribute.authoredChildren &&
                        parameters.withoutReaderState
                    ) {
                        serializedAttribute.children =
                            serializedAttribute.authoredChildren;
                        delete serializedAttribute.authoredChildren;
                    }
                    // // set to create a new componentIdx
                    // if (attrName === "_createComponentIdx") {
                    //     serializedComponent.attributes._createComponentIdx.primitive.value =
                    //         nComponents++;
                    // }
                }
            }
        }

        if (parameters.copyAll) {
            await serializeShadowedAttributes({
                component: this,
                serializedComponent,
                parametersForChildren,
                componentSourceAttributesToIgnore,
            });
        }

        // always copy essential state, except, for the component a copy is
        // made of, that of an attribute a reference does not take from its
        // source (`notFromReferenceSource`): a write to the source's `fixed`
        // would otherwise decide over where a reference made after it sits,
        // as one made before it is not given it. A component inside the copy
        // keeps it, as one made before it does (`EssentialValueWriter`).
        // A `copy` (`withoutReaderState`) starts as written content does,
        // from the essential state its source was made with
        // (`initialEssentialState`), not what the reader did since or what
        // was drawn at random (COPIES-1.1).
        const essentialState = parameters.withoutReaderState
            ? this.initialEssentialState
            : this.essentialState;
        if (essentialState && Object.keys(essentialState).length > 0) {
            serializedComponent.state = deepClone(essentialState);
            for (const varName in serializedComponent.state) {
                if (
                    !parameters.serializingDescendant &&
                    this.state[varName]?.notFromReferenceSource
                ) {
                    delete serializedComponent.state[varName];
                }
            }
            // except the writes over literal attributes, which belong to
            // those literals: a linked copy reads them from this component,
            // and an unlinked one takes them with the literals (above)
            delete serializedComponent.state.literalAttributeWrites;
        }

        // What this component was made with, which a component made from
        // this serialization with the state carried keeps as its own
        // (`initialEssentialState` in the constructor), so a `copy` of that
        // one starts as this one was written (COPIES-1.1)
        if (!parameters.withoutReaderState) {
            serializedComponent.initialEssentialState = deepClone(
                this.initialEssentialState ?? {},
            );
        }

        // An unlinked copy of a reference (`copyPrimaryEssentialIfShadow`)
        // holds the referent's value as it is, unless it was given an
        // attribute of the referent's that defines that value
        // (`attributesDefiningPrimaryValue`, the `xs` of
        // `<point>($a, 0)</point>`): pasted as the referent's DoenetML, it
        // computes the value from that attribute, as the referent does.
        // A `copy` (`withoutReaderState`) holds it only for a reference to
        // a property or a list entry, which has no DoenetML of its own
        // (COPIES-1.5); of a reference to a component, it is that component's
        // DoenetML written again, which starts as that was written (COPIES-1.1).
        const definedByAttribute =
            this.constructor.attributesDefiningPrimaryValue?.some(
                (name) => serializedComponent.attributes?.[name],
            );
        const shadowsValue =
            this.shadows &&
            (this.shadows.propVariable !== undefined ||
                this.doenetAttributes.listEntrySource !== undefined);
        if (
            parameters.copyPrimaryEssential ||
            (parameters.copyPrimaryEssentialIfShadow &&
                this.shadows &&
                !definedByAttribute &&
                (!parameters.withoutReaderState || shadowsValue))
        ) {
            let primaryEssentialStateVariable = "value";
            if (this.constructor.primaryEssentialStateVariable) {
                primaryEssentialStateVariable =
                    this.constructor.primaryEssentialStateVariable;
            } else if (this.constructor.primaryStateVariableForDefinition) {
                primaryEssentialStateVariable =
                    this.constructor.primaryStateVariableForDefinition;
            }

            if (this.state[primaryEssentialStateVariable]) {
                // primaryEssentialStateVariable is the state variable we want to set in the copy,
                // but it might have a differently named essential state variable
                // associated with it.
                if (
                    this.state[primaryEssentialStateVariable].essentialVarName
                ) {
                    primaryEssentialStateVariable =
                        this.state[primaryEssentialStateVariable]
                            .essentialVarName;
                }

                let stateVariableToBeShadowed = "value";
                if (this.constructor.stateVariableToBeShadowed) {
                    stateVariableToBeShadowed =
                        this.constructor.stateVariableToBeShadowed;
                } else if (this.constructor.primaryStateVariableForDefinition) {
                    stateVariableToBeShadowed =
                        this.constructor.primaryStateVariableForDefinition;
                }

                if (this.state[stateVariableToBeShadowed]) {
                    // copy the value of stateVariableToBeShadowed of source
                    // to the state of primaryEssentialStateVariable of the copy
                    if (!serializedComponent.state) {
                        serializedComponent.state = {};
                    }

                    serializedComponent.state[primaryEssentialStateVariable] =
                        await this.stateValues[stateVariableToBeShadowed];
                }
            }
        }

        // A component made from a property or a list entry has no DoenetML
        // of its own: what it holds is the value, which a `copy` takes too
        // (COPIES-1.5, `snapshotListEntrySource`)
        const holdsValue = parameters.copyAll && shadowsValue;
        if (holdsValue) {
            // which a `copy` holds through a reload (`copySnapshotOf`)
            serializedComponent.holdsValue = true;
        }
        if (
            parameters.copyEssentialState ||
            (parameters.copyEssentialStateIfShadow && this.shadows) ||
            holdsValue
        ) {
            for (let varName in this.state) {
                let stateVar = this.state[varName];
                // held under the name its essential value has, which may
                // be another variable's own name (a vector's `tail` array
                // holds its essential value as `tail2`, as `tailShadow`
                // holds its own as `tail`)
                const essentialName = stateVar?.essentialVarName ?? varName;
                if (
                    !(essentialName in serializedComponent.state) &&
                    // carried by the literals (above)
                    varName !== "literalAttributeWrites"
                ) {
                    if (stateVar.hasEssential) {
                        const value = await this.stateValues[varName];
                        if (!stateVar.usedDefault) {
                            serializedComponent.state[essentialName] = value;
                        }
                    }
                }
            }
        }

        // The value captured from a property or a list entry (COPIES-1.5) is what
        // a component made from this with the state carried is defined
        // with, not a reader's change to it: it keeps it as what it was
        // made with (`initialEssentialState`), which a `copy` of it starts
        // from (COPIES-1.1)
        if (
            !parameters.withoutReaderState &&
            shadowsValue &&
            serializedComponent.state
        ) {
            for (const varName in serializedComponent.state) {
                if (!(varName in (this.essentialState ?? {}))) {
                    serializedComponent.initialEssentialState[varName] =
                        deepClone(serializedComponent.state[varName]);
                }
            }
        }

        if (this.position) {
            serializedComponent.position = JSON.parse(
                JSON.stringify(this.position),
            );
        }

        if (this.childrenPosition) {
            serializedComponent.childrenPosition = JSON.parse(
                JSON.stringify(this.childrenPosition),
            );
        }

        if (parameters.copyVariants) {
            if (this.state.generatedVariantInfo) {
                serializedComponent.variants = {
                    desiredVariant: await this.stateValues.generatedVariantInfo,
                };
            }
        }

        serializedComponent.originalIdx = this.componentIdx;
        serializedComponent.originalDoenetAttributes = deepClone(
            this.doenetAttributes,
        );
        serializedComponent.doenetAttributes = deepClone(this.doenetAttributes);
        serializedComponent.originalAttributes = deepClone(
            serializedComponent.attributes,
        );
        // XXX: lost whether this was a Ref, an ExtendAttribute or a CopyAttribute
        if (this.refResolution) {
            serializedComponent.extending = {
                Ref: {
                    nodeIdx: this.refResolution.nodeIdx,
                    unresolvedPath: deepClone(
                        this.refResolution.unresolvedPath,
                    ),
                    originalPath: await this.serializePath(
                        this.refResolution.originalPath,
                        parametersForChildren,
                    ),
                    nodesInResolvedPath: deepClone(
                        this.refResolution.nodesInResolvedPath,
                    ),
                    ...(this.refResolution.standIn
                        ? { standIn: { ...this.refResolution.standIn } }
                        : {}),
                    ...(this.refResolution.responseSlot
                        ? {
                              responseSlot: {
                                  ...this.refResolution.responseSlot,
                              },
                          }
                        : {}),
                },
            };
        }

        // delete serializedComponent.attributes.name;
        delete serializedComponent.doenetAttributes.prescribedName;
        if (
            parameters.copyAll &&
            (this.doenetAttributes.missingWhileEntryEmpty ||
                this.doenetAttributes.missingWhileSourceMissing ||
                this.doenetAttributes.missingWhileListEntryMissing)
        ) {
            // An unlinked copy follows neither the entry nor the source, so
            // it is missing if this is now, and for good (VALUES-1.2).
            delete serializedComponent.doenetAttributes.missingWhileEntryEmpty;
            delete serializedComponent.doenetAttributes
                .missingWhileSourceMissing;
            delete serializedComponent.doenetAttributes
                .missingWhileListEntryMissing;
            if (await this.stateValues.valueMissing) {
                serializedComponent.doenetAttributes.missing = true;
            }
        }
        if (parameters.copyAll) {
            await snapshotListEntrySource(
                serializedComponent,
                parametersForChildren,
            );
        } else {
            dropListEntryLabel(serializedComponent.doenetAttributes);
        }

        return serializedComponent;
    }

    async serializePath(path, parametersForChildren) {
        if (path == null) {
            return path;
        }

        let newPath = [];

        for (const pathPart of path) {
            const newPathPart = {
                name: pathPart.name,
                position: pathPart.position,
                sourceDoc: pathPart.sourceDoc,
                index: [],
            };

            for (const index of pathPart.index) {
                const newIndex = {
                    position: index.position,
                    sourceDoc: index.sourceDoc,
                    value: [],
                };
                for (let comp of index.value) {
                    if (typeof comp !== "object") {
                        newIndex.value.push(comp);
                    } else {
                        newIndex.value.push(
                            await comp.serialize(parametersForChildren),
                        );
                    }
                }
                newPathPart.index.push(newIndex);
            }

            newPath.push(newPathPart);
        }
        return newPath;
    }

    /**
     * A copy of `serializedComponent`, one of this component's serialized
     * children, made into a new component of its own. With `copyVariants`, it
     * keeps the variant the component was given (`variants.desiredVariant`),
     * as `serialize` gives a created component its `generatedVariantInfo`:
     * the children of a composite not yet expanded (a `<group>`) hold the
     * random choices that composite's own `generatedVariantInfo` does not yet
     * report, so an unlinked copy of it makes the same choices.
     */
    copySerializedComponent(
        serializedComponent,
        shadowComponents = false,
        copyVariants = false,
    ) {
        if (typeof serializedComponent !== "object") {
            return serializedComponent;
        }

        let serializedChildren = [];
        if (serializedComponent.children !== undefined) {
            // XXX: should we set `shadowComponents` recursively here?
            for (let child of serializedComponent.children) {
                serializedChildren.push(
                    this.copySerializedComponent(child, false, copyVariants),
                );
            }
        }

        let serializedCopy = {
            type: "serialized",
            componentType: serializedComponent.componentType,
            componentIdx: serializedComponent.componentIdx,
            originalIdx: serializedComponent.componentIdx,
            dontShadowOriginalIndex: !shadowComponents,
            children: serializedChildren,
            state: {},
            doenetAttributes: {},
            attributes: {},
            sourceDoc: serializedComponent.sourceDoc,
        };

        if (serializedComponent.doenetAttributes != undefined) {
            serializedCopy.originalDoenetAttributes = deepClone(
                serializedComponent.doenetAttributes,
            );
            serializedCopy.doenetAttributes = deepClone(
                serializedComponent.doenetAttributes,
            );
            delete serializedCopy.doenetAttributes.prescribedName;
            dropListEntryLabel(serializedCopy.doenetAttributes);
        }

        if (serializedComponent.attributes != undefined) {
            serializedCopy.attributes = deepClone(
                serializedComponent.attributes,
            );
            // an attribute component is copied as a child is, so that one
            // in the template of a reference to a `<repeat>`, which shadows
            // the template of what it references, does not keep that link
            for (const attribute of Object.values(serializedCopy.attributes)) {
                if (attribute.component) {
                    attribute.component = this.copySerializedComponent(
                        attribute.component,
                    );
                }
            }
            serializedCopy.originalAttributes = deepClone(
                serializedComponent.attributes,
            );
        }

        if (serializedComponent.extending != undefined) {
            serializedCopy.extending = deepClone(serializedComponent.extending);
        }

        if (serializedComponent.position !== undefined) {
            serializedCopy.position = deepClone(serializedComponent.position);
        }

        if (serializedComponent.state !== undefined) {
            // shallow copy of state
            Object.assign(serializedCopy.state, serializedComponent.state);
        }
        for (const field of [
            "initialEssentialState",
            "authoredPrimitiveChildren",
        ]) {
            if (serializedComponent[field] !== undefined) {
                serializedCopy[field] = deepClone(serializedComponent[field]);
            }
        }

        if (
            copyVariants &&
            serializedComponent.variants?.desiredVariant !== undefined
        ) {
            serializedCopy.variants = {
                desiredVariant: deepClone(
                    serializedComponent.variants.desiredVariant,
                ),
            };
        }

        return serializedCopy;
    }

    // TODO: this function is not being used (7/13/2025). Delete it?
    copySerializedComponentToDast(serializedComponent) {
        if (typeof serializedComponent !== "object") {
            return { type: "text", value: serializedComponent };
        }

        let dastChildren = [];
        if (serializedComponent.children !== undefined) {
            for (let child of serializedComponent.children) {
                dastChildren.push(this.copySerializedComponentToDast(child));
            }
        }

        let dastCopy = {
            type: "element",
            name: serializedComponent.componentType,
            attributes: {
                originalIdx: {
                    type: "attribute",
                    name: "originalIdx",
                    children: [
                        {
                            type: "text",
                            value: serializedComponent.componentIdx.toString(),
                        },
                    ],
                },
            },
            children: dastChildren,
        };

        if (serializedComponent.attributes.name) {
            dastElement.attributes.name = {
                type: "attribute",
                name: "name",
                children: [
                    {
                        type: "text",
                        value: serializedComponent.attributes.name.primitive
                            .value,
                    },
                ],
            };
        }

        if (serializedComponent.position !== undefined) {
            dastCopy.position = deepClone(serializedComponent.position);
        }

        return dastCopy;
    }

    static adapters = [];

    static get numAdapters() {
        return this.adapters.length;
    }

    getAdapter(ind) {
        if (ind >= this.constructor.adapters.length) {
            return;
        }

        let adapter = this.constructor.adapters[ind];

        let adapterStateVariable;
        let adapterComponentType;
        let substituteForPrimaryStateVariable;
        let stateVariablesToShadow;

        // adapter could be either
        // - a string specifying a public state variable, or
        // - an object specify a public state variable and, optionally
        //   a component type and a state variable for the new component
        if (typeof adapter === "string") {
            adapterStateVariable = adapter;
        } else {
            adapterStateVariable = adapter.stateVariable;
            adapterComponentType = adapter.componentType;
            substituteForPrimaryStateVariable =
                adapter.substituteForPrimaryStateVariable;
            stateVariablesToShadow = adapter.stateVariablesToShadow;
        }

        // look in state for matching public value
        let stateFromAdapter = this.state[adapterStateVariable];
        if (
            stateFromAdapter === undefined ||
            (!stateFromAdapter.public && !adapterComponentType)
        ) {
            throw Error(
                "Invalid adapter " +
                    adapterStateVariable +
                    " in " +
                    this.componentType,
            );
        }

        if (adapterComponentType === undefined) {
            // if didn't override componentType, use componentType from state variable
            adapterComponentType =
                stateFromAdapter.shadowingInstructions.createComponentOfType;
        }

        return {
            type: "serialized",
            componentType: adapterComponentType,
            attribute: {},
            children: [],
            doenetAttributes: [],
            downstreamDependencies: {
                [this.componentIdx]: [
                    {
                        dependencyType: "adapter",
                        adapterVariable: adapterStateVariable,
                        adapterTargetIdentity: {
                            componentIdx: this.componentIdx,
                            componentType: this.componentType,
                        },
                        substituteForPrimaryStateVariable,
                        stateVariablesToShadow,
                    },
                ],
            },
        };
    }

    static getAdapterComponentType(ind, publicStateVariableInfo) {
        if (ind >= this.adapters.length) {
            return;
        }

        let adapter = this.adapters[ind];

        let adapterStateVariable;
        let adapterComponentType;

        // adapter could be either
        // - a string specifying a public state variable, or
        // - an object specify a public state variable and, optionally
        //   a component type and a state variable for the new component
        if (typeof adapter === "string") {
            adapterStateVariable = adapter;
        } else {
            adapterStateVariable = adapter.stateVariable;
            adapterComponentType = adapter.componentType;
        }

        if (adapterComponentType === undefined) {
            // if didn't override componentType, use createComponentOfType from state variable

            let stateVarInfo = publicStateVariableInfo[this.componentType];

            let varInfo =
                stateVarInfo.stateVariableDescriptions[adapterStateVariable];
            if (!varInfo) {
                throw Error(
                    "Invalid adapter " +
                        adapterStateVariable +
                        " in " +
                        this.componentType,
                );
            }

            adapterComponentType = varInfo.createComponentOfType;

            if (!adapterComponentType) {
                throw Error(
                    `Couldn't get adapter component type for ${adapterStateVariable} of componentType ${this.componentType}`,
                );
            }
        }

        return adapterComponentType;
    }

    static determineNumberOfUniqueVariants({
        serializedComponent,
        componentInfoObjects,
        infoDiagnostics,
    }) {
        let numVariants = serializedComponent.variants?.numVariants;

        if (numVariants !== undefined) {
            return { success: true, numVariants };
        }

        let descendantVariantComponents = [];

        if (serializedComponent.children) {
            descendantVariantComponents = gatherVariantComponents({
                serializedComponents: serializedComponent.children,
                componentInfoObjects,
            });
        }

        if (serializedComponent.variants === undefined) {
            serializedComponent.variants = {};
        }

        serializedComponent.variants.descendantVariantComponents =
            descendantVariantComponents;

        // number of variants is the product of
        // number of variants for each descendantVariantComponent
        numVariants = 1;

        let numVariantsByDescendant = [];
        for (let descendant of descendantVariantComponents) {
            let descendantClass =
                componentInfoObjects.allComponentClasses[
                    descendant.componentType
                ];
            let result = descendantClass.determineNumberOfUniqueVariants({
                serializedComponent: descendant,
                componentInfoObjects,
                infoDiagnostics,
            });
            if (!result.success) {
                return { success: false };
            }
            numVariantsByDescendant.push(result.numVariants);
            numVariants *= result.numVariants;
        }

        if (!(numVariants > 0)) {
            return { success: false };
        }

        serializedComponent.variants.numVariants = numVariants;
        serializedComponent.variants.uniqueVariantData = {
            numVariantsByDescendant,
        };

        return { success: true, numVariants };
    }

    static getUniqueVariant({
        serializedComponent,
        variantIndex,
        componentInfoObjects,
    }) {
        let numVariants = serializedComponent.variants?.numVariants;
        if (numVariants === undefined) {
            return { success: false };
        }

        if (
            !Number.isInteger(variantIndex) ||
            variantIndex < 1 ||
            variantIndex > numVariants
        ) {
            return { success: false };
        }

        let haveNontrivialSubvariants = false;

        let numVariantsByDescendant =
            serializedComponent.variants.uniqueVariantData
                .numVariantsByDescendant;
        let descendantVariantComponents =
            serializedComponent.variants.descendantVariantComponents;

        let subvariants = [];

        if (descendantVariantComponents.length > 0) {
            let indicesForEachDescendant = combinationAtIndex({
                numberOfOptionsByIndex: numVariantsByDescendant,
                index: variantIndex - 1,
            }).map((x) => x + 1);

            // for each descendant, get unique variant corresponding
            // to the selected variant number and include that as a subvariant

            for (
                let descendantNum = 0;
                descendantNum < numVariantsByDescendant.length;
                descendantNum++
            ) {
                if (numVariantsByDescendant[descendantNum] > 1) {
                    let descendant = descendantVariantComponents[descendantNum];
                    let compClass =
                        componentInfoObjects.allComponentClasses[
                            descendant.componentType
                        ];
                    let result = compClass.getUniqueVariant({
                        serializedComponent: descendant,
                        variantIndex: indicesForEachDescendant[descendantNum],
                        componentInfoObjects,
                    });
                    if (!result.success) {
                        return { success: false };
                    }
                    subvariants.push(result.desiredVariant);
                    haveNontrivialSubvariants = true;
                } else {
                    subvariants.push({});
                }
            }
        }

        let desiredVariant = { index: variantIndex };
        if (haveNontrivialSubvariants) {
            desiredVariant.subvariants = subvariants;
        }

        return { success: true, desiredVariant };
    }

    // An action that can be called from DoenetML with a `<callAction>`
    // that will copy the DoenetML of the targeted component to the clipboard
    // (assuming the component was in the original source file).
    // TODO: add test
    // TODO: add documentation
    async copyDoenetMLToClipboard({ actionId }) {
        let doenetML = await this.stateValues.doenetML;

        if (doenetML) {
            this.coreFunctions.copyToClipboard({ text: doenetML, actionId });
        }
    }
}

/**
 * For an unlinked copy (`copyAll`) of `component`, which is pasted as the
 * DoenetML it is linked to: when `component` is a reference or a component
 * inside one (a shadow, not of a prop), give `serializedComponent` the
 * attributes `component` takes from what it shadows and does not write
 * itself, as they are written there, so that one given as a reference
 * (`hide="$h"`) keeps following it. These include `fixed` and `fixLocation`,
 * which a reference reads alongside where it sits instead
 * (`notFromReferenceSource`).
 */
async function serializeShadowedAttributes({
    component,
    serializedComponent,
    parametersForChildren,
    componentSourceAttributesToIgnore,
}) {
    const components = parametersForChildren.components;
    const attributesObj = component.constructor.createAttributesObject();
    // an extend of a list that names itself makes a cycle
    // (`pastedShadowSource`)
    const visited = new Set([component]);
    // each step from `component` along what it shadows, as [from, comp]
    const hops = [];
    for (
        let from = component,
            comp = await pastedShadowSource(component, components);
        comp && !visited.has(comp);
        from = comp, comp = await pastedShadowSource(comp, components)
    ) {
        visited.add(comp);
        hops.push([from, comp]);
        // past a list made by an `extend` of what it names, which may not
        // be a list (`<mathList extend="$P"/>`), only the attributes it has
        // too, as it takes only those
        const onlyOwnAttributes = !from.shadows;
        // what the copy already has, from `component` or a component
        // between it and `comp`, and what those replace on a reference
        // (`replacesOnReference`): a reference that writes `variable` does
        // not read the `variables` of what it shadows, so neither does its
        // copy
        const written = new Set();
        for (const name in serializedComponent.attributes) {
            written.add(name);
            for (const replaced of attributesObj[name]?.replacesOnReference ??
                []) {
                written.add(replaced);
            }
        }
        for (const attrName in comp.attributes) {
            const attribute = comp.attributes[attrName];
            if (
                !(
                    attribute.component ||
                    attribute.type === "literal" ||
                    attribute.type === "expression"
                ) ||
                (onlyOwnAttributes && !(attrName in attributesObj)) ||
                written.has(attrName) ||
                componentSourceAttributesToIgnore.includes(attrName)
            ) {
                continue;
            }
            if (attribute.type === "literal") {
                // a literal written on `comp`, with what a reader wrote over
                // it, as an attribute component is copied with its state,
                // except for a `copy`, which carries no reader state (COPIES-1.1)
                serializedComponent.attributes[attrName] =
                    copyOfLiteralAttribute(
                        attribute,
                        comp,
                        !parametersForChildren.withoutReaderState,
                    );
                continue;
            }
            if (attribute.type === "expression") {
                // text and references held by `comp`, with the text written
                // to it (not for a `copy`), its references resolved from the
                // copy
                serializedComponent.attributes[attrName] =
                    copyOfExpressionAttribute(
                        attribute,
                        comp,
                        !parametersForChildren.withoutReaderState,
                    );
                continue;
            }
            serializedComponent.attributes[attrName] =
                await serializeAttributeComponent(
                    attribute,
                    parametersForChildren,
                    // what was written for a value a `copyWithState` kept
                    // refers to components around `comp` (its module
                    // attributes), which, for `component`, are their shadows
                    // around it
                    shadowIdxMap([...hops], components),
                );
        }
    }
}

/**
 * Renumber, by `idxMap`, the components the references in `serialized` (a
 * serialized component, which nothing is made from yet) resolve to: each
 * reference resolution (`nodeIdx`, `nodesInResolvedPath`) in it, wherever it
 * is held (an `extending`, an expression's slots, an index). Its own
 * components are renumbered when it is copied (`createNewComponentIndices`).
 */
function remapReferents(serialized, idxMap) {
    if (Array.isArray(serialized)) {
        for (const item of serialized) {
            remapReferents(item, idxMap);
        }
        return;
    }
    if (typeof serialized !== "object" || serialized === null) {
        return;
    }
    if (
        typeof serialized.nodeIdx === "number" &&
        Array.isArray(serialized.nodesInResolvedPath)
    ) {
        serialized.nodeIdx = idxMap[serialized.nodeIdx] ?? serialized.nodeIdx;
        serialized.nodesInResolvedPath = serialized.nodesInResolvedPath.map(
            (idx) => idxMap[idx] ?? idx,
        );
    }
    for (const value of Object.values(serialized)) {
        remapReferents(value, idxMap);
    }
}

/**
 * An index map (for `remapReferents`), looked up lazily, from a component
 * shadowed along `hops` (each a component and what it shadows, starting at
 * the component being copied), such as the module attribute `$k` of the last
 * `comp` refers to, to its shadow made with the first, by following its
 * shadows back along `hops`. An index with no such shadow is left as it is.
 */
function shadowIdxMap(hops, components) {
    return new Proxy(
        {},
        {
            get(_target, key) {
                let idx = Number(key);
                if (typeof key !== "string" || !Number.isInteger(idx)) {
                    return undefined;
                }
                for (let i = hops.length - 1; i >= 0; i--) {
                    const shadow = shadowAround(components[idx], hops[i][0]);
                    if (!shadow) {
                        return undefined;
                    }
                    idx = shadow.componentIdx;
                }
                return idx;
            },
        },
    );
}

/**
 * The shadow of `component` made with `from`, by the same composite (a
 * reference, such as `<module extend="$mw"/>`, whose `$k` stands in place
 * of the `$k` of `mw`).
 */
function shadowAround(component, from) {
    const compositeIdx = from.shadows?.compositeIdx;
    if (!component || compositeIdx === undefined) {
        return undefined;
    }
    return component.shadowedBy?.find(
        (shadow) => shadow.shadows?.compositeIdx === compositeIdx,
    );
}

/**
 * Serialize the attribute component `attribute`. A value a `copyWithState`
 * kept in place of what was written (`authoredComponent` in `Copy.js`) a
 * `copy` (`withoutReaderState`) writes again, so computes the value from it
 * (COPIES-1.1); otherwise it is serialized as it is, keeping what was written with
 * it, for a `copy` of what is made from it. `idxMap`, for an attribute taken
 * from what the component shadows, renumbers what that refers to.
 */
async function serializeAttributeComponent(attribute, parameters, idxMap) {
    let authoredComponent;
    if (attribute.authoredComponent) {
        authoredComponent = deepClone(attribute.authoredComponent);
        if (idxMap) {
            remapReferents(authoredComponent, idxMap);
        }
    }
    if (authoredComponent && parameters.withoutReaderState) {
        return {
            type: "component",
            component: authoredComponent,
            sourceDoc: attribute.component.sourceDoc,
        };
    }
    const serialized = {
        type: "component",
        component: await attribute.component.serialize(parameters),
        sourceDoc: attribute.component.sourceDoc,
    };
    if (authoredComponent) {
        serialized.authoredComponent = authoredComponent;
    }
    return serialized;
}

/**
 * Remove, from the `doenetAttributes` of a linked copy of a component made
 * from a list entry (`listEntrySourceDoenetAttributes` in `Copy.js`), the
 * label it reads from the list: the copy is labeled as that component is
 * (through its shadow source). The other variables it reads from the list
 * (`fixed`, `fixLocation`, a vector's draggable head and tail), which it has
 * no attributes for and so are not copied with it, it keeps reading there.
 * An unlinked copy drops the link instead (`snapshotListEntrySource`).
 */
function dropListEntryLabel(doenetAttributes) {
    const listEntrySource = doenetAttributes.listEntrySource;
    if (!listEntrySource) {
        return;
    }
    const { label, labelHasLatex, ...variables } = listEntrySource.variables;
    if (Object.keys(variables).length === 0) {
        delete doenetAttributes.listEntrySource;
    } else {
        doenetAttributes.listEntrySource = { ...listEntrySource, variables };
    }
}

/**
 * For an unlinked copy (`copyAll`) of a component made from a list entry,
 * remove the `listEntrySource` it would read from the list, so that it does
 * not follow the list after it is made. The values it read there are carried
 * by its essential state (`copyEssentialStateIfShadow`), except `fixed` and
 * `fixLocation`, for which it takes the attributes written on the list or
 * the entry's source, as an unlinked copy of the entry does (`Copy.js`).
 */
async function snapshotListEntrySource(serializedComponent, parameters) {
    const listEntrySource =
        serializedComponent.doenetAttributes.listEntrySource;
    if (!listEntrySource) {
        return;
    }
    delete serializedComponent.doenetAttributes.listEntrySource;
    const components = parameters.components;
    const list = components?.[listEntrySource.componentIdx];
    if (!list) {
        return;
    }
    for (const attributeName of CONTEXT_ATTRIBUTES) {
        if (
            !listEntrySource.variables[attributeName] ||
            attributeName in serializedComponent.attributes
        ) {
            continue;
        }
        const attribute = await writtenEntryAttributeComponent({
            list,
            index: listEntrySource.index,
            attributeName,
            components,
        });
        if (attribute?.literal) {
            serializedComponent.attributes[attributeName] = attribute.literal;
        } else if (attribute) {
            serializedComponent.attributes[attributeName] = {
                type: "component",
                component: await attribute.serialize(parameters),
                sourceDoc: attribute.sourceDoc,
            };
        }
    }
}

/**
 * The definition of `valueMissing` of a missing component (`isMissing`):
 * always `true`. A component that is not missing has no `valueMissing`, and
 * a dependency that asks for it optionally reads it as `undefined`.
 */
function missingDefinition() {
    return {
        returnDependencies: () => ({}),
        definition: () => ({ setValue: { valueMissing: true } }),
    };
}
