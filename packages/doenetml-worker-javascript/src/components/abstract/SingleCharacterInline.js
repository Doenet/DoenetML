import InlineComponent from "./InlineComponent";

export default class SingleCharacter extends InlineComponent {
    static componentType = "_singleCharacterInline";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;

    // Note: this attribute is just for the text state variable, below.
    // It is ignored in the renderers themselves.
    static unicodeCharacter = "";

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();
        stateVariableDefinitions.text = {
            description: "The unicode character rendered by this component.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { text: this.unicodeCharacter } }),
        };

        return stateVariableDefinitions;
    }
}
