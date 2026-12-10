import { deepClone } from "@doenet/utils";
import {
    expandUnflattenedToSerializedComponents,
    unwrapSource,
} from "../utils/dast/convertNormalizedDast";
import CompositeComponent from "./abstract/CompositeComponent";
import { applySugar } from "../utils/dast/sugar";
import { codedDiagnostic } from "../utils/diagnostics";
import { setUnflattenedReferenceOrigins } from "../utils/componentIndices";
import { moduleAttributesWritten } from "../utils/moduleAttributeNames";

export default class ModuleAttributes extends CompositeComponent {
    static componentType = "moduleAttributes";

    static componentDocs = {
        summary: "Declares attributes accepted by an enclosing `<module>`",
    };
    static keepChildrenSerialized({ serializedComponent }) {
        if (serializedComponent.children === undefined) {
            return [];
        } else {
            return Object.keys(serializedComponent.children);
        }
    }

    // since don't have child groups, tell schema about children here
    static additionalSchemaChildren = ["_base"];

    // The components in the `<setup>` this makes are its serialized children,
    // with their indices, which is how `$a` finds the `a` it makes. An extend
    // of a `<module>` renumbers the serialized children of its
    // `<moduleAttributes>`, so its `<setup>` gives them the same indices.
    static mapShadowedReplacementIndicesThroughSerializedChildren = true;

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // `<moduleAttributes>` must be contained in a `<module>`
        // so that this `<moduleAttributes>` will be a replacement of the `<module>`.
        stateVariableDefinitions.moduleIdx = {
            returnDependencies: () => ({
                sourceCompositeIdentity: {
                    dependencyType: "sourceCompositeIdentity",
                },
            }),
            definition({ dependencyValues }) {
                let moduleIdx = null;
                if (
                    dependencyValues.sourceCompositeIdentity &&
                    dependencyValues.sourceCompositeIdentity.componentType ===
                        "module"
                ) {
                    moduleIdx =
                        dependencyValues.sourceCompositeIdentity.componentIdx;
                }
                return { setValue: { moduleIdx } };
            },
        };

        stateVariableDefinitions.serializedChildren = {
            returnDependencies: () => ({
                serializedChildren: {
                    dependencyType: "serializedChildren",
                    doNotProxy: true,
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        serializedChildren: dependencyValues.serializedChildren,
                    },
                };
            },
        };

        stateVariableDefinitions.readyToExpandWhenResolved = {
            returnDependencies: () => ({
                componentIdentity: {
                    dependencyType: "stateVariable",
                    variableName: "moduleIdx",
                },
            }),
            definition() {
                return { setValue: { readyToExpandWhenResolved: true } };
            },
        };

        return stateVariableDefinitions;
    }

    static async createSerializedReplacements({
        component,
        components,
        componentInfoObjects,
        nComponents,
        workspace,
    }) {
        if (workspace.replacementsCreated === undefined) {
            workspace.replacementsCreated = 0;
        }

        const stateIdInfo = {
            prefix: `${component.stateId}|`,
            num: workspace.replacementsCreated,
        };

        const diagnostics = [];

        const moduleIdx = await component.stateValues.moduleIdx;

        if (moduleIdx === null) {
            return { replacements: [], diagnostics, nComponents };
        }

        const module = components[moduleIdx];

        const existingModuleAttrNames = Object.keys(
            module.constructor.createAttributesObject(),
        ).map((x) => x.toLowerCase());
        existingModuleAttrNames.push("name");

        const componentsForModuleAttributes = [];

        const children = deepClone(
            await component.state.serializedChildren.value,
        );

        // Matched exactly (NAMES-1.1, D51): an attribute written on the
        // `<module>` sets the module attribute of its name. For one release,
        // one written in another case (`A` for a declared `a`) still sets it,
        // with `doenet-w0197`, as for any other attribute. A declared name
        // that is one of the `<module>`'s own attributes (`hide`) is
        // `doenet-w0075` below instead.
        const { writtenFor, corrections } = moduleAttributesWritten({
            written: Object.keys(module.attributes),
            declared: children
                .map((child) => child.attributes.name?.primitive?.value)
                .filter(Boolean),
        });
        for (const { written, corrected } of corrections) {
            const attribute = module.attributes[written];
            if (
                attribute.type !== "unresolved" ||
                existingModuleAttrNames.includes(corrected.toLowerCase())
            ) {
                continue;
            }
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0197",
                    args: {
                        attribute: written,
                        suggestion: corrected,
                        componentType: "module",
                    },
                    position: attribute.position ?? module.position,
                    sourceDoc: attribute.sourceDoc ?? module.sourceDoc,
                }),
            );
        }

        for (const child of children) {
            const childName = child.attributes.name?.primitive?.value;

            if (!childName) {
                // If the child does not have a name, we can't do anything with it.
                // Add it to the replacements untouched with a warning
                componentsForModuleAttributes.push(child);
                diagnostics.push(
                    codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0074",
                        args: { component: child.componentType },
                        position: child.position,
                    }),
                );

                continue;
            }

            const attributeName = writtenFor.get(childName);
            let attributeFromModule =
                attributeName === undefined
                    ? undefined
                    : module.attributes[attributeName];

            // If the attribute corresponding to the child's name is not present in the `<module>`,
            // then the child is used as is
            if (attributeFromModule === undefined) {
                componentsForModuleAttributes.push(child);
                continue;
            }

            // check if the attribute name is already defined in a module
            // in which case it won't work to use it as a custom module attribute
            // (compared without case: one written in another case is given
            // the `<module>`'s own spelling for now, with `doenet-w0197`)
            if (existingModuleAttrNames.includes(childName.toLowerCase())) {
                diagnostics.push(
                    codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0075",
                        args: {
                            component: child.componentType,
                            name: childName,
                        },
                        position: child.position,
                    }),
                );
                componentsForModuleAttributes.push(child);
                continue;
            }

            if (attributeFromModule.type !== "unresolved") {
                throw Error(
                    "A module attribute that isn't an existing attribute must be unresolved!",
                );
            }

            // `xmin="$xmin"` on a module whose own `xmin` it names would make that `xmin`
            // depend on itself. Report that, rather than the circular dependency it would become,
            // and keep the module attribute's own value.
            if (
                referencesComponent(
                    attributeFromModule.children,
                    child.componentIdx,
                )
            ) {
                diagnostics.push(
                    codedDiagnostic({
                        type: "error",
                        code: "doenet-e0055",
                        args: { name: childName },
                        position: attributeFromModule.position,
                    }),
                );
                componentsForModuleAttributes.push(child);
                continue;
            }

            // The attribute's content was written on the `<module>`, so its references must resolve
            // as an attribute's do: as if written in a child of the `<module>`. Left to resolve
            // from their new position inside `child`, they would find `child` itself first.
            // This `<moduleAttributes>` is such a child, so they resolve from it.
            // They see what is written inside the module, so `xmin="$xmin"` on a module that
            // defines `xmin` refers to the module's own `xmin`. They don't see what a copy made,
            // so on `<module copy="$m">` the copied module attributes are out of their reach.
            const attributeChildren = deepClone(attributeFromModule.children);
            setUnflattenedReferenceOrigins(
                attributeChildren,
                component.componentIdx,
            );

            // Use the children from the attribute to replace the child's children
            const expandResult = expandUnflattenedToSerializedComponents({
                serializedComponents: attributeChildren,
                componentInfoObjects,
                nComponents,
                stateIdInfo,
            });
            diagnostics.push(...expandResult.diagnostics);
            nComponents = expandResult.nComponents;

            child.children = expandResult.components;

            // What the earlier sugar made of the original children (a
            // point's `xs` from `(1,2)`) is replaced with them: left, it
            // would read as an attribute the author wrote, which comes
            // before the new children (a written `xs`, D67).
            child.attributes = { ...child.attributes };
            for (const attrName of child.doenetAttributes
                ?.attributesFromSugar ?? []) {
                delete child.attributes[attrName];
            }
            // The default's attributes that give what its content gives (a
            // point's `x`, `y`, `z`, `xs` and `coords`) are its value too,
            // which the value passed replaces (PLACEMENT-1.3, as a copy's written
            // children replace them, D78 decision 2): `P="(3,4)"` for
            // `<point name="P" xs="1 2"/>` is (3,4).
            for (const attrName of componentInfoObjects.allComponentClasses[
                child.componentType
            ]?.attributesGivingContent ?? []) {
                delete child.attributes[attrName];
            }
            if (child.doenetAttributes?.attributesFromSugar) {
                child.doenetAttributes = { ...child.doenetAttributes };
                delete child.doenetAttributes.attributesFromSugar;
            }

            // Since sugar has already been applied before we get here, we need to manually apply sugar
            // in case the new children need to be modified.
            const sugarResult = applySugar({
                serializedComponents: [child],
                componentInfoObjects,
                nComponents,
                stateIdInfo,
            });

            diagnostics.push(...sugarResult.diagnostics);
            nComponents = sugarResult.nComponents;

            componentsForModuleAttributes.push(sugarResult.components[0]);
        }

        // enclose everything in a `<setup>` so they won't be displayed

        const setup = {
            type: "serialized",
            componentType: "setup",
            componentIdx: nComponents++,
            stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
            children: componentsForModuleAttributes,
            attributes: {},
            doenetAttributes: {},
            state: {},
        };

        workspace.replacementsCreated = stateIdInfo.num;

        return {
            replacements: [setup],
            diagnostics,
            nComponents,
        };
    }
}

/**
 * Whether a reference among `unflattenedComponents`, or among their descendants and attributes,
 * resolved to the component with index `componentIdx`.
 */
function referencesComponent(unflattenedComponents, componentIdx) {
    for (const component of unflattenedComponents) {
        if (typeof component !== "object" || component === null) {
            continue;
        }
        if (
            component.extending &&
            unwrapSource(component.extending).nodeIdx === componentIdx
        ) {
            return true;
        }
        if (referencesComponent(component.children ?? [], componentIdx)) {
            return true;
        }
        for (const attrName in component.attributes) {
            if (
                referencesComponent(
                    component.attributes[attrName].children ?? [],
                    componentIdx,
                )
            ) {
                return true;
            }
        }
    }
    return false;
}
