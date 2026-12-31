# `<insert>`

What an `<insert>` does: it marks its content as added to a text, drawn underlined. With a `<delete>` ([delete.md](delete.md)), drawn
struck through, it shows an edit. This is a tag spec ([README](README.md)): each statement has an id from what it
says, `insert.content`, and under it the cases that check it, run on the JavaScript core and the cells core.

How it is styled is the viewer's; the spec checks that its content is drawn, in its place.

## Content

### insert.content: an `<insert>` draws its content inline, in its place

**Statement.** An `<insert>` draws what it holds, text and values, inline where it is written, and follows them as they
change. It changes nothing of what it marks: a math added is the same math, by its name.

```yaml case
name: its content is drawn in its place, with the other tag in it or beside it
doenetML: <p>It <delete>is <m>3x^3</m></delete> <insert>was <em>only</em> <m>3x^2</m></insert>, <insert>a <delete>b</delete> c</insert>.</p>
expect: { shows: "It is 3x^3 was only 3x^2, a b c." }
```

```yaml case
name: what it holds is read by its name and follows a change, and nothing in it draws nothing
doenetML: <mathInput name="mi" prefill="2"/><p><insert name="t">so <math name="m">$mi+1</math></insert>|$m|<insert/>|<insert hide>h</insert>|<insert extend="$t"/></p>
expect: { shows: "[2] so 2 + 1|2 + 1|||so 2 + 1" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "[5] so 5 + 1|5 + 1|||so 5 + 1" } }
```
