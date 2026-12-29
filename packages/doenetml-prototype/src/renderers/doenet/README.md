# Doenet Components

These components are for rendering interactive Doenet on a webpage.

## Adding a new renderer

A `create-renderer-stub` script is available, identical in usage to the one
in `doenetml-to-pretext` — see that package's
[renderer README](../../../packages/doenetml-to-pretext/src/renderers/pretext-xml/README.md)
for full instructions. Run it from the `doenetml-prototype` package root:

```
npm run create-renderer-stub -- <tagName> <RendererName> [children|nochildren]
```

## A renderer in a chunk of its own

For a renderer most documents don't draw, so the page fetches its code only
for a document that may draw it, write its entry in the renderer map
(`../renderers.ts`) as

```ts
myTag: { component: lazyRenderer("MyTag", () => import("./doenet/my-tag")) },
```

and take its module out of `index.ts`'s exports, so that no import from
`./doenet` brings it back into the main chunk (`npm run check:size` fails
when something does). A source that names the tag loads it as the document
loads, so it is drawn on the first frame, as one in the main chunk is
(`../lazy-renderers.ts`). For the tags of elements the core makes it for,
pass `{ alsoFor: [...] }`, as `MathInput` does for `answer`.
