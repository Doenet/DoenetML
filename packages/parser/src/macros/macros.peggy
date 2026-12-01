{
    function withPosition<const T>(node: T) {
        const { start, end } = location();
        return { ...node, position: { start, end } };
    }
}

top = (Macro / FunctionMacro / Text)*

// A second entry point, used by `gobblePropIndices` to carry on parsing a
// reference's path after an element index has been re-associated with it.
//
// An element between the brackets splits the text the macro parser is given, so
// `$a[<n/>].x` reaches this grammar as `$a`, then `[`, the element, `]`, and a
// separate `.x`. The post-pass attaches the index and then hands the text that
// follows the `]` to this rule, which parses as much of it as a path could have
// claimed and gives back what is left.
//
// `SimplePathPart`, not `PathPart`: only a simple path can still be open to an
// index, since `$(…)` and `$$(…)` have already closed theirs, and `Ident` would
// admit a part that `$a.3-b` cannot write.
//
// Every part is optional and `remainder` takes whatever is left, so this rule
// cannot fail. Nothing wraps the parser in a try/catch — which is safe today only
// because `top` cannot fail either — so a rule that could throw would be a new
// way for the whole document to stop parsing.
MacroTail
    = index:PropIndex*
      parts:("." @SimplePathPart)*
      remainder:$(.*) {
            return { type: "macroTail", index, parts, remainder };
        }

// Identifiers. Scoped identifiers can only be used inside of `$(..)` notation.
SimpleIdent = $([a-zA-Z_] [a-zA-Z0-9_]*)

Ident = $[a-zA-Z0-9_-]+

// A PathPart is an identifier followed by some amount of indexing
SimplePathPart
    = name:SimpleIdent index:PropIndex* {
            return withPosition({ type: "pathPart", name, index });
        }

PathPart
    = name:Ident index:PropIndex* {
            return withPosition({ type: "pathPart", name, index });
        }

// A full path looks like `foo.bar[1][3].baz`.
SimplePath
    = start:SimplePathPart rest:("." @SimplePathPart)* {
            return [start, ...rest];
        }

Path
    = start:PathPart rest:("." @PathPart)* {
            return [start, ...rest];
        }

//
// Macros
//
Macro
    = "$" "(" macro:FullAddressMacro ")" { return withPosition(macro) }
    / "$" macro:SimpleAddressMacro { return withPosition(macro) }

// A reference takes no `{…}` block. v0.6 wrote attributes there (`$x{link="false"}`);
// v0.7 gave them no meaning, and since D66 decision 3 the grammar does not read them
// either, so `$x{z}` is the reference `$x` followed by the text `{z}`. The v0.6
// grammar in `macros-v6/` keeps the rule, for the upgrade tool.
//
// `attributes` stays on the node, always empty: it is part of the DAST shape the
// Rust core deserializes (`DastRef`), and the v0.6 upgrade uses the same node type.
SimpleAddressMacro
    = path:SimplePath {
            return withPosition({
                type: "macro",
                path,
                attributes: {},
            });
        }
FullAddressMacro
    = path:Path {
            return withPosition({
                type: "macro",
                path,
                attributes: {},
            });
        }

//
// Functions
//

// Functions are very similar to macros, but they take comma-separated arguments.
FunctionMacro
    = "$$" "(" path:Path ")" input:FunctionInput? {
            return withPosition({
                type: "function",
                path,
                input,
            });
        }
    / "$$" path:SimplePath input:FunctionInput? {
            return withPosition({
                type: "function",
                path,
                input,
            });
        }

FunctionInput = "(" _? @FunctionArgumentList _? ")"

FunctionArgumentList
    = start:FunctionArgument rest:(_? "," _? @FunctionArgument)* {
            return [start, ...rest];
        }

// A function argument cannot contain commas unless those commas are inside of balanced parens.
// For example `$$f( (0,1) )` should be parsed as a function with a single argument.
FunctionArgument = BalancedParenTextNoComma

BalancedParenTextNoComma
    = x:(
        Macro
        / FunctionMacro
        / TextWithoutParenOrComma
        / a:OpenParen rest:BalancedParenText b:CloseParen {
                return [a, ...rest, b];
            }
    )* { return x.flat(); }
    / x:EmptyString { return [x]; }

BalancedParenText
    = x:(
        Macro
        / FunctionMacro
        / TextWithoutParen
        / a:OpenParen rest:BalancedParenText b:CloseParen {
                return [a, ...rest, b];
            }
    )* { return x.flat(); }
    / x:EmptyString { return [x]; }

PropIndex
    = "[" _? value:(@(FunctionMacro / Macro / TextWithoutClosingSquareBrace) _?)* "]" {
            return withPosition({ type: "index", value });
        }

// Different types of text with various restrictions
Text = value:($[^$]+ / .) { return withPosition({ type: "text", value }); }

EmptyString
    = "" {
            return withPosition({
                type: "text",
                value: "",
            });
        }

OpenParen = "(" { return withPosition({ type: "text", value: "(" }); }

CloseParen = ")" { return withPosition({ type: "text", value: ")" }); }

TextWithoutParenOrComma
    = value:($[^(),$]+ / [^(),]) {
            return withPosition({ type: "text", value });
        }

TextWithoutParen
    = value:($[^()$]+ / [^()]) { return withPosition({ type: "text", value }); }

TextWithoutClosingSquareBrace
    = value:$([^\]$]+ / [^\]]) { return withPosition({ type: "text", value }); }

_ = $[ \t\r\n]+

EOF = !.
