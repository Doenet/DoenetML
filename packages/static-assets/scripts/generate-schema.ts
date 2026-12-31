import * as fs from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { getSchema } from "./get-schema";

const destUrl = new URL("../src/generated/doenet-schema.json", import.meta.url);

const schema = getSchema();
console.log(
    "Writing",
    schema.elements.length,
    "schema items to",
    fileURLToPath(destUrl),
);
await fs.writeFile(destUrl, JSON.stringify(schema, null, 4) + "\n");

// Each tag's attribute names alone, aliases included, for the parser's
// correction of an attribute written in another case (NAMES-1.1,
// `attribute-name-case.ts` in `@doenet/parser`). It runs in the viewer's
// main thread, where the whole schema (descriptions and all) would add
// hundreds of kB to the bundle every embed loads. Each name is stored once,
// and each tag lists indices into the names.
const attributeNamesUrl = new URL(
    "../src/generated/attribute-names.json",
    import.meta.url,
);
const tagEntries: [string, string[]][] = [
    ...schema.elements.map(
        (element) =>
            [element.name, element.attributes.map((attr) => attr.name)] as [
                string,
                string[],
            ],
    ),
    ...Object.entries(schema.aliasedElements ?? {}).map(
        ([alias, element]) =>
            [alias, element.attributes.map((attr) => attr.name)] as [
                string,
                string[],
            ],
    ),
];
const attributeNames: string[] = [];
const indexOfName = new Map<string, number>();
// Without a prototype, so that no tag name can be read as one of its keys.
const tags: Record<string, number[]> = Object.create(null);
for (const [tag, names] of tagEntries) {
    tags[tag] = names.map((name) => {
        let index = indexOfName.get(name);
        if (index === undefined) {
            index = attributeNames.length;
            attributeNames.push(name);
            indexOfName.set(name, index);
        }
        return index;
    });
}
await fs.writeFile(
    attributeNamesUrl,
    JSON.stringify({ names: attributeNames, tags }) + "\n",
);

// Each component type's public properties alone (name, type, whether an
// array), for the cells worker, which reads them to list what a request may
// change (`writable`) and to read a property's value
// (`doenetml-core/src/cells/bridge/properties.ts`), where the whole schema would be
// ~65 kB brotli of its bundle. Each property is stored once, and each type
// lists indices into them.
const componentPropertiesUrl = new URL(
    "../src/generated/component-properties.json",
    import.meta.url,
);
const properties: [string, string, number][] = [];
const indexOfProperty = new Map<string, number>();
// Without a prototype, so that no tag name can be read as one of its keys.
const propertyTags: Record<string, number[]> = Object.create(null);
for (const element of schema.elements) {
    propertyTags[element.name] = (element.properties ?? []).map((p) => {
        const entry: [string, string, number] = [
            p.name,
            p.type ?? "",
            p.isArray === true ? 1 : 0,
        ];
        const key = JSON.stringify(entry);
        let index = indexOfProperty.get(key);
        if (index === undefined) {
            index = properties.length;
            properties.push(entry);
            indexOfProperty.set(key, index);
        }
        return index;
    });
}
await fs.writeFile(
    componentPropertiesUrl,
    JSON.stringify({ properties, tags: propertyTags }) + "\n",
);
