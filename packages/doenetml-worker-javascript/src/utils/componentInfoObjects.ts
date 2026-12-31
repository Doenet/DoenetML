import * as ComponentTypes from "../ComponentTypes";
import { DoenetMLComponentClass } from "./dast/types";

/**
 * `ComponentInfoObjects` is a collection of data structures that describe the components
 * available in DoenetML and their properties.
 */
export type ComponentInfoObjects = {
    /** A record of all the actual component classes, keyed by component type */
    allComponentClasses: Record<string, DoenetMLComponentClass<any>>;
    /** A subset of `allComponentClasses`, filtered to just include those components that create variants */
    componentTypesCreatingVariants: Record<string, DoenetMLComponentClass<any>>;
    /** A mapping from a lower-cased version of `componentType` to the actual `componentType`
     * of each component available in DoenetML. For a component type an author
     * writes as an attribute's *value* (`<collect componentType="Point">`),
     * which is read without case. A tag is matched exactly (NAMES-1.1): use
     * `componentTypeAsWritten`. */
    componentTypeLowerCaseMapping: Record<string, string>;
    /** `written` if it is a component type, matched exactly as a tag is
     * (NAMES-1.1), else `undefined`. */
    componentTypeAsWritten: (written: string) => string | undefined;
    /** A function that returns `true` if `inheritedComponentType` is inherited from `baseComponentType` */
    isInheritedComponentType: ({
        inheritedComponentType,
        baseComponentType,
    }: {
        inheritedComponentType: string;
        baseComponentType: string;
    }) => boolean;
    /** A function that returns true if `componentType` is a composite component.
     *
     * TODO: determine the criteria for `non-standard` and whether or not that distinction is still relevant.
     */
    isCompositeComponent: ({
        componentType,
        includeNonStandard,
    }: {
        componentType: string;
        includeNonStandard?: boolean;
    }) => boolean;
    /** A record of information about the state variables of a component, keyed by component type */
    stateVariableInfo: Record<string, StateVariableInfo>;
    /** A record of information about the public state variables of a component, keyed by component type */
    publicStateVariableInfo: Record<string, StateVariableInfo>;
    /** A generalization of `isInheritedComponentType` that checks if either a component's componentType
     * or its `_createComponentOfType` attribute represent a component that is inherited from `specifiedCType`.
     */
    componentIsSpecifiedType: (
        comp: {
            componentType: string;
            attributes?: {
                createComponentOfType?: {
                    primitive: { type: "string"; value: string };
                };
            };
        },
        specifiedCType: string,
    ) => boolean;
};

/**
 * Information about the state variables of a single component type
 */
type StateVariableInfo = {
    stateVariableDescriptions: Record<string, StateVariableDescription>;
    aliases: Record<string, AliasDescription>;
    arrayEntryPrefixes: Record<string, ArrayEntryPrefixDescription>;
};

/**
 * Information about an alias state variable
 */
export type AliasDescription = {
    target: string;
    description?: string;
    /**
     * If `true`, this alias is excluded from the author-facing schema even
     * though it still resolves at runtime. Mirrors `excludeFromSchema` on
     * regular state variables; see `StateVariableDescription` for the
     * broader rationale.
     */
    excludeFromSchema?: boolean;
};

/**
 * Information about a particular state variable
 */
type StateVariableDescription = {
    public: boolean;
    isArray: boolean;
    createComponentOfType?: string;
    numDimensions?: number;
    schemaSubarrays?: Record<string, SchemaSubarrayDescription>;
    /** See description of returnWrappingComponents in Core.js */
    wrappingComponents?: (
        string | { componentType: string; isAttributeNamed: string }
    )[][];
    entryPrefixes: string[];
    /**
     * The name the state variable's essential value is kept under, where it
     * is not the state variable's own (`essentialVarName` on its state def).
     */
    essentialVarName?: string;
    /**
     * Resting value the runtime falls back to when nothing else (attribute,
     * child, parent) sets this state variable. Populated by
     * `BaseComponent.returnStateVariableInfo` from each state def's
     * `hasEssential` + `defaultValue` pair so the docs schema can surface
     * it as the effective default of a matching attribute (e.g. `padZeros`,
     * `displayDigits`, whose default lives on the state variable rather
     * than the attribute declaration).
     */
    defaultValue?: unknown;
    /**
     * If `true`, this state variable is excluded from the author-facing
     * schema even though it remains usable at runtime. Set on a state def
     * (in `returnStateVariableDefinitions`) when the variable is plumbing —
     * a renamed-aside `Original`/`Preliminary` form, or an internal
     * coordination state — that authors should not see in autocomplete or
     * context-help. Mirrors `excludeFromSchema` on attributes (which hides
     * both the attribute and its companion state variable, #1090); this
     * field is the standalone analogue for state variables that are not
     * attribute-derived, addressing the second scope item of #1089.
     */
    excludeFromSchema?: boolean;
    /**
     * Docs-only: the functional group this property belongs to in the
     * reference docs. Propagated by `BaseComponent.returnStateVariableInfo`
     * either from the backing attribute or, for pure-output properties, from
     * the state def itself. See `AttributeDefinition.groupName`.
     */
    groupName?: string;
    /**
     * Docs-only: when `true`, this property is hand-picked as one of the most
     * useful and is surfaced in the "Highlighted" section of the reference
     * docs. See `AttributeDefinition.highlighted`.
     */
    highlighted?: boolean;
};

/**
 * Information about a subarray of a state variable
 */
export type SchemaSubarrayDescription = {
    numDimensions: number;
    description?: string;
};

/**
 * Information about a particular array entry prefix of a component type
 */
type ArrayEntryPrefixDescription = {
    arrayVariableName: string;
    numDimensions: number;
    wrappingComponents: (
        string | { componentType: string; isAttributeNamed: string }
    )[][];
};

/**
 * Create the `componentInfoObjects` collection of data structures that describe the components
 * available in DoenetML and their properties.
 */
export function createComponentInfoObjects(): ComponentInfoObjects {
    /** A record of all the actual component classes, keyed by component type */
    const allComponentClasses: Record<
        string,
        DoenetMLComponentClass<any>
    > = ComponentTypes.allComponentClasses() as Record<
        string,
        DoenetMLComponentClass<any>
    >;
    /** A subset of `allComponentClasses`, filtered to just include those components that create variants */
    const componentTypesCreatingVariants: Record<
        string,
        DoenetMLComponentClass<any>
    > = ComponentTypes.componentTypesCreatingVariants() as Record<
        string,
        DoenetMLComponentClass<any>
    >;

    /** A mapping from a lower-cased version of `componentType` to the actual `componentType`
     * of each component available in DoenetML */
    const componentTypeLowerCaseMapping: Record<string, string> = {};
    for (const componentType in allComponentClasses) {
        componentTypeLowerCaseMapping[componentType.toLowerCase()] =
            componentType;
    }

    function componentTypeAsWritten(written: string): string | undefined {
        return Object.hasOwn(allComponentClasses, written)
            ? written
            : undefined;
    }

    /** A record of information about the state variables of a component, keyed by component type */
    const stateVariableInfo: Record<string, StateVariableInfo> = {};
    for (const componentType in allComponentClasses) {
        Object.defineProperty(stateVariableInfo, componentType, {
            get: function () {
                const info =
                    allComponentClasses[
                        componentType
                    ].returnStateVariableInfo();
                delete stateVariableInfo[componentType];
                return (stateVariableInfo[componentType] = info);
                //@ts-ignore
            }.bind(this),
            configurable: true,
        });
    }

    /** A record of information about the public state variables of a component, keyed by component type */
    const publicStateVariableInfo: Record<string, any> = {};
    for (const componentType in allComponentClasses) {
        Object.defineProperty(publicStateVariableInfo, componentType, {
            get: function () {
                const info = allComponentClasses[
                    componentType
                ].returnStateVariableInfo({
                    onlyPublic: true,
                });
                delete publicStateVariableInfo[componentType];
                return (publicStateVariableInfo[componentType] = info);
                //@ts-ignore
            }.bind(this),
            configurable: true,
        });
    }

    /** A function that returns `true` if `inheritedComponentType` is inherited from `baseComponentType` */
    function isInheritedComponentType({
        inheritedComponentType,
        baseComponentType,
    }: {
        inheritedComponentType: string;
        baseComponentType: string;
    }): boolean {
        if (inheritedComponentType === baseComponentType) {
            return true;
        }
        if (inheritedComponentType === "string") {
            return (
                baseComponentType === "_base" || baseComponentType === "_inline"
            );
        } else if (baseComponentType === "string") {
            return false;
        }

        let baseClass = allComponentClasses[baseComponentType];
        if (!baseClass) {
            return false;
        }
        return baseClass.isPrototypeOf(
            allComponentClasses[inheritedComponentType],
        );
    }

    /** A function that returns true if `componentType` is a composite component.
     *
     * TODO: determine the criteria for `non-standard` and whether or not that distinction is still relevant.
     */
    function isCompositeComponent({
        componentType,
        includeNonStandard = true,
    }: {
        componentType: string;
        includeNonStandard?: boolean;
    }): boolean {
        const componentClass = allComponentClasses[componentType];
        if (!componentClass) {
            return false;
        }

        const isComposite = isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: "_composite",
        });

        return (
            isComposite &&
            (includeNonStandard ||
                !componentClass.treatAsComponentForRecursiveReplacements)
        );
    }

    const componentTypeIsSpecifiedType = (
        cType: string,
        specifiedCType: string,
    ) =>
        isInheritedComponentType({
            inheritedComponentType: cType,
            baseComponentType: specifiedCType,
        });

    /** A generalization of `isInheritedComponentType` that checks if either a component's componentType
     * or its `_createComponentOfType` attribute represent a component that is inherited from `specifiedCType`.
     */
    const componentIsSpecifiedType = (
        comp: {
            componentType: string;
            attributes?: {
                createComponentOfType?: {
                    primitive: { type: "string"; value: string };
                };
            };
        },
        specifiedCType: string,
    ) =>
        componentTypeIsSpecifiedType(comp.componentType, specifiedCType) ||
        (comp.attributes?._createComponentOfType?.primitive !== undefined &&
            componentTypeIsSpecifiedType(
                comp.attributes?._createComponentOfType?.primitive.value,
                specifiedCType,
            ));

    return {
        allComponentClasses,
        componentTypesCreatingVariants,
        componentTypeLowerCaseMapping,
        componentTypeAsWritten,
        isInheritedComponentType,
        isCompositeComponent,
        stateVariableInfo,
        publicStateVariableInfo,
        componentIsSpecifiedType,
    };
}
