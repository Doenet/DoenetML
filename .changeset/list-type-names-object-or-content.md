---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<list>`'s `type` names a value type, the tag of an object, or `content` (D83). The value types are `math`, `number`, `text` and `boolean`; integers, numbers and maths are one type, so a `<number>` or `<integer>` in a math list, or a `<math>` in a number list (holding its numerical value), is no error, as before. The tag of any object is a type, such as `point`, `line`, `polygon` or `atom`: the list takes that tag and the tags built on it, by the tag written, so `type="polygon"` takes a `<triangle>` and a `<rectangle>`, and `type="triangle"` refuses a `<rectangle>` and a three-vertex `<polygon>` (`doenet-e0076`). The items of a list with such a `type` are of that type wherever they are read, so a reference to a `<list type="polygon">` holding a `<triangle>`, or such a list written inside, in a list with `type="triangle"` is `doenet-e0076`. `type="content"` takes paragraphs, sections and other content. A list with such a `type` and nothing in it is of that type where it is an item, so `$e` of an empty `<list name="e" type="atom"/>` beside a `<p>` is `doenet-e0076`. `type="integer"` is `doenet-e0099` suggesting `type="number"`, and a content tag (`type="p"`, `type="section"`) is `doenet-e0099` suggesting `type="content"`; another tag that is no type (`type="group"`, an input, a `<repeat>`) is `doenet-e0099` as before. **Changed:** `type="line"` and other object tags were `doenet-e0099` and ignored; they now type the list, so an item of another type is `doenet-e0076`. `type="Atom"` and `type="Content"` are applied with `doenet-w0197`. A `type` that names no type no longer also gives `doenet-e0004` on a list of objects or content. The editor checks a list's `type` the same way, offers `content` among its values, and gives the same suggestions.
