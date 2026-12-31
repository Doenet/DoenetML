# Eight fixes to review

Each patch applies on its own to c22e65e9b (`git apply review/N.patch`). Review each one separately, not one on top of another.

## 1. #5534, #5589

Cases in `docs/tags/cobwebPolyline.md`:

- a numPoints that isn't whole is rounded
- a numPoints below 0 is an error, read as not written
- a numPoints that is no number is an error, read as not written
- a numPoints from an empty input is read as not written

## 2. #5465

Cases in `docs/tags/bestFitLine.md`:

- a variable from a math
- numbers for variables are an error, and they are x and y

## 3. #4825

Cases in `docs/tags/derivative.md`:

- a derivative of a reference that names nothing shows a blank, then the error box
- a derivative with nothing to differentiate is a blank

## 4. #5870

Cases in `docs/tags/function.md`:

- a formula beside points is ignored, with a warning at the function, and a function whose formula evaluates that one has its points

## 5. #5459

Cases in `docs/tags/intersection.md`:

- a point of an intersection, and one extending it, stay where the lines meet

## 6. #5841

Cases in `docs/tags/functionIterates.md`:

- a numerical function's iterates from an initial value with a symbol in it are NaN
- the iterates of a numerical function whose formula has a symbol that isn't its variable are NaN

## 7. #5472

Cases in `docs/tags/angle.md`:

- two lines that don't meet, or one with no value, make no angle until they do
- two lines that are the same line, whichever way each goes, have no angle, and have one once a reader turns one
- horizontal parallel lines have no angle

## 8. #5869

Cases in `docs/tags/matching.md`:

- a matching whose every premise is hidden is a warning at it, and one that an input hides an info at load
