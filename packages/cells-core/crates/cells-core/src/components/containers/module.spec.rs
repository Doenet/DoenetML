//! `<module>` and `<moduleAttributes>`: a group whose attributes, on it
//! or on a copy of it, are the content of the components its
//! `<moduleAttributes>` holds (ADR 0117).

use crate::spec;

spec! {
    module;

    // The current core's "module with sentence".
    case "a copy's attribute is the content of the component of its name" {
        doenet r#"<module name="m">
                    <moduleAttributes>
                      <text name="item">who?</text>
                    </moduleAttributes>
                    <p><text name="p">Hello $item!</text></p>
                  </module>
                  <p><text name="p2">Hello $item!</text></p>
                  <p><text name="p2a">Hello $m.item!</text></p>
                  <module copy="$m" item="plant" name="m2" />
                  <p><textInput name="item2" prefill="animal" /></p>
                  <module copy="$m" item="$item2" name="m3" />
                  <module copy="$m" name="m4" />"#;
        expect {
            "m.p.value" = "Hello who?!",
            "p2.value" = "Hello who?!",
            "p2a.value" = "Hello who?!",
            "m2.p.value" = "Hello plant!",
            "m3.p.value" = "Hello animal!",
            "m4.p.value" = "Hello who?!",
        }
        request { "item2.value" = "rock" }
        expect { "m3.p.value" = "Hello rock!", "m2.p.value" = "Hello plant!" }
    }

    // The docs' "References" concept: a copy's attribute is read where
    // the copy is written, so `$xmin` there never finds the copy's own
    // `xmin`, but the one nearest the copy.
    case "a copy's attribute is read where the copy is written" {
        doenet r#"<setup>
                    <module name="g">
                      <moduleAttributes><number name="xmin">-10</number><math name="f">x</math></moduleAttributes>
                      <p><number name="shown" extend="$xmin"/> <math name="fs" extend="$f"/></p>
                    </module>
                  </setup>
                  <module copy="$g" name="g1" />
                  <section>
                    <setup><number name="xmin">-3</number><math name="f">y</math></setup>
                    <module copy="$g" xmin="$xmin" f="$f" name="g2" />
                  </section>"#;
        expect { "g1.shown.value" = -10, "g2.shown.value" = -3 }
        expect { "g1.fs.expr" = "x", "g2.fs.expr" = "y" }
    }

    // A copy inside a copied module reads its attribute in the copy that
    // holds it: `$a` in `o2` is `o2`'s `a`, not `o`'s.
    case "a module copied inside a copied module reads its attribute in that copy" {
        doenet r#"<module name="in">
                    <moduleAttributes><text name="item">who?</text><math name="f">x</math></moduleAttributes>
                    <text name="p">Hello $item!</text>
                    <math name="g">$f^2</math>
                  </module>
                  <module name="o">
                    <moduleAttributes><text name="a">A</text><math name="h">y</math></moduleAttributes>
                    <module copy="$in" item="$a" f="$h+1" name="c" />
                  </module>
                  <module copy="$o" a="Z" h="z" name="o2" />"#;
        expect {
            "o.c.p.value" = "Hello A!", "o2.c.p.value" = "Hello Z!",
            "o.c.g.expr" = "(y + 1)^2", "o2.c.g.expr" = "(z + 1)^2",
        }
    }

    // An unnamed copy names its clones in the scope around it, so when
    // the module around it is copied, its attribute is read in that copy.
    case "an unnamed module copy inside a module that is copied" {
        doenet r#"<module name="in">
                    <moduleAttributes><text name="item">who?</text><math name="f">x</math></moduleAttributes>
                    <text name="p">Hello $item!</text>
                    <math name="g">$f^2</math>
                  </module>
                  <text name="a">top</text>
                  <module name="o">
                    <moduleAttributes><text name="a">A</text><math name="h">y</math></moduleAttributes>
                    <module copy="$in" item="$a" f="$h+1" />
                  </module>
                  <module copy="$o" a="Z" h="z" name="o2" />"#;
        expect {
            "o.p.value" = "Hello A!", "o2.p.value" = "Hello Z!",
            "o.g.expr" = "(y + 1)^2", "o2.g.expr" = "(z + 1)^2",
        }
    }

    // A copy of the outer module gives the outer module's component, not
    // the inner copy's of the same name.
    case "an attribute of the same name on the module around a copy" {
        doenet r#"<module name="in">
                    <moduleAttributes><text name="item">who?</text></moduleAttributes>
                    <text name="p">Hello $item!</text>
                  </module>
                  <module name="o">
                    <moduleAttributes><text name="item">OI</text></moduleAttributes>
                    <text name="t">outer $item</text>
                    <module copy="$in" item="X" name="c" />
                  </module>
                  <module copy="$o" item="Z" name="o2" />"#;
        expect {
            "o.c.p.value" = "Hello X!", "o2.c.p.value" = "Hello X!",
            "o.t.value" = "outer OI", "o2.t.value" = "outer Z",
        }
    }

    // A module copy inside a group that is copied keeps its attribute,
    // read in the group's copy.
    case "a module copy inside a copied group" {
        doenet r#"<module name="m">
                    <moduleAttributes><text name="item">who?</text></moduleAttributes>
                    <text name="p">Hello $item!</text>
                  </module>
                  <text name="w">top</text>
                  <group name="g">
                    <text name="w">W</text>
                    <module copy="$m" item="$w" name="m2" />
                  </group>
                  <group copy="$g" name="g2" />"#;
        expect { "g.m2.p.value" = "Hello W!", "g2.m2.p.value" = "Hello W!" }
    }

    // An attribute a copy keeps from its referent is read where it was
    // written, not where the copy is: `$w` in `c1` is `s`'s `w`, in `c2`
    // and `c3` too.
    case "a copy of a module copy reads the attribute where it was written" {
        doenet r#"<module name="m">
                    <moduleAttributes><text name="item">who?</text></moduleAttributes>
                    <text name="p">Hello $item!</text>
                  </module>
                  <section name="s"><text name="w">sec</text><module copy="$m" item="$w" name="c1" /></section>
                  <section name="s2"><text name="w">s2</text><module copy="$s.c1" name="c2" /></section>
                  <module name="o">
                    <moduleAttributes><text name="w">ow</text></moduleAttributes>
                    <module copy="$s.c1" name="c3" />
                  </module>
                  <module copy="$o" w="Z" name="o2" />"#;
        expect {
            "s.c1.p.value" = "Hello sec!", "s2.c2.p.value" = "Hello sec!",
            "o.c3.p.value" = "Hello sec!", "o2.c3.p.value" = "Hello sec!",
        }
    }

    // An extend of a module copy shows that copy; a copy of it, or of
    // the group around both, keeps what the copy was given.
    case "an extend of a module copy, and copies of it" {
        doenet r#"<module name="m">
                    <moduleAttributes><text name="item">who?</text></moduleAttributes>
                    <text name="p">Hello $item!</text>
                  </module>
                  <group name="g">
                    <text name="w">W</text>
                    <module copy="$m" item="$w" name="c" />
                    <module extend="$c" name="e" />
                  </group>
                  <group copy="$g" name="g2" />
                  <module copy="$g.e" name="c2" />"#;
        expect {
            "g.e.p.value" = "Hello W!", "g2.e.p.value" = "Hello W!",
            "c2.p.value" = "Hello W!",
        }
    }

    // The current core's "copy module and overwrite attribute values": a
    // copy of a copy keeps what the copy was given.
    case "a copy of a copy keeps what the copy was given" {
        doenet r#"<module name="md">
                    <moduleAttributes>
                      <number name="n">2</number>
                      <number name="m">1</number>
                    </moduleAttributes>
                    <p><number name="pm" extend="$m"/> <number name="pn" extend="$n"/></p>
                  </module>
                  <module copy="$md" name="md1" />
                  <module copy="$md1" n="10" name="md2" />
                  <module copy="$md2" m="100" name="md3" />
                  <module copy="$md3" n="0" name="md4" />
                  <module copy="$md" m="13" n="17" name="md5" />
                  <module copy="$md5" m="b" n="a" name="md6" />"#;
        // No numbers: read as not written (module.types).
        diagnostics["doenet-i0051", "doenet-i0051"]
        expect {
            "md.pm.value" = 1, "md.pn.value" = 2,
            "md1.pm.value" = 1, "md1.pn.value" = 2,
            "md2.pm.value" = 1, "md2.pn.value" = 10,
            "md3.pm.value" = 100, "md3.pn.value" = 10,
            "md4.pm.value" = 100, "md4.pn.value" = 0,
            "md5.pm.value" = 13, "md5.pn.value" = 17,
            "md6.pm.value" = 13, "md6.pn.value" = 17,
        }
    }

    case "the module's own attribute is the content too" {
        doenet r#"<module name="m" item="tree">
                    <moduleAttributes><text name="item">who?</text></moduleAttributes>
                    <text name="t">Hello $item!</text>
                  </module>
                  <module copy="$m" name="m2" />
                  <module copy="$m" item="bush" name="m3" />"#;
        expect {
            "m.t.value" = "Hello tree!",
            "m2.t.value" = "Hello tree!",
            "m3.t.value" = "Hello bush!",
        }
    }

    case "a math, from a value its copy names" {
        doenet r#"<module name="m">
                    <moduleAttributes><math name="x">3</math><math name="y">5</math></moduleAttributes>
                    <graph><point name="P" x="$x" y="$y" /></graph>
                  </module>
                  <mathInput name="px" prefill="7" />
                  <module copy="$m" x="$px" y="2y" name="m2" />"#;
        diagnostics["cells-setting-default"]
        expect {
            "m.P.x" = 3, "m.P.y" = 5,
            "m2.x.value" = 7, "m2.y.expr" = "2 y", "m2.P.x" = 7,
        }
        request { "px.expr" = "4" }
        expect { "m2.P.x" = 4, "m.P.x" = 3 }
    }

    // The value an input is bound to is no entry: no info (#5761).
    case "a number, from a math an input is bound to" {
        doenet r#"<module name="m">
                    <moduleAttributes><number name="x">3</number></moduleAttributes>
                    <number name="n">$x</number>
                  </module>
                  <math name="v">4</math><mathInput name="mi" bindValueTo="$v" />
                  <module copy="$m" x="-$v" name="m2" />"#;
        expect { "m2.n.value" = -4 }
        request { "mi.expr" = "7" }
        expect { "m2.n.value" = -7 }
    }

    // An extend shows the same module, so it can't change an attribute
    // the module declares: an error, and the extend is boxed
    // (REFERENCES-1.9).
    case "an extend of a module can't set its attribute" {
        doenet r#"<module name="m">
                    <moduleAttributes><text name="item">who?</text></moduleAttributes>
                    <text name="t">Hello $item!</text>
                  </module>
                  <module extend="$m" item="plant" name="m2" />"#;
        expect { "m.t.value" = "Hello who?!" }
        diagnostics ["doenet-e0060"]
    }

    // An attribute the module doesn't declare is one it doesn't have
    // (DIAGNOSTICS-2.8): the copy is made without it.
    case "an attribute its moduleAttributes does not declare is an error" {
        doenet r#"<module name="m">
                    <moduleAttributes><text name="item">who?</text></moduleAttributes>
                    <text name="t">Hello $item!</text>
                  </module>
                  <module copy="$m" thing="plant" name="m2" />"#;
        expect { "m2.t.value" = "Hello who?!" }
        diagnostics ["doenet-e0004"]
    }

    // A supplied value is the whole value: the default's `xs` gives way to
    // it, and its other attributes stay (PLACEMENT-1.3).
    case "a supplied point replaces the default's coordinates" {
        doenet r#"<module name="m">
                    <moduleAttributes><point name="P" xs="1 2" displayDigits="2"/></moduleAttributes>
                    <point name="shown" copy="$P"/>
                  </module>
                  <module copy="$m" P="(3, 4)" name="m2" />"#;
        expect { "m.P.x" = 1, "m.P.y" = 2, "m2.P.x" = 3, "m2.P.y" = 4 }
    }

    // A copy of a module's attribute pastes the module copy's value of it:
    // what the copy was given, here a reference, so a change to the copy
    // writes to what was passed (COPIES-1.5).
    case "a copy of an attribute pastes what the module copy was given" {
        doenet r#"<number name="initial">3</number>
                  <module name="m">
                    <moduleAttributes><number name="x0">5</number></moduleAttributes>
                    <number name="x" copy="$x0"/>
                    <graph><point name="P">($x, 0)</point></graph>
                  </module>
                  <module name="m2" copy="$m" x0="$initial"/>"#;
        expect { "m.x.value" = 5, "m2.x.value" = 3 }
        request { "m2.P.x" = 9 }
        expect { "initial.value" = 9, "m2.x.value" = 9, "m.x.value" = 5 }
    }

    // An attribute whose reference is its own name would read the
    // component it gives the content of: an error, and the attribute is
    // ignored (NAMES-1.5).
    case "an attribute naming itself is ignored, with an error" {
        doenet r#"<module name="g" xmin="$xmin">
                    <moduleAttributes><number name="xmin">1</number></moduleAttributes>
                    <number name="shown">$xmin</number>
                  </module>"#;
        expect { "g.shown.value" = 1 }
        diagnostics ["doenet-e0055"]
    }

    // One that reaches it by a longer path is a cycle, and the rest of
    // the document is made (NAMES-1.7).
    case "a copy's attribute reading the copy's own is a cycle" {
        doenet r#"<module name="g">
                    <moduleAttributes><number name="xmin">1</number></moduleAttributes>
                    <number name="shown">$xmin</number>
                  </module>
                  <module copy="$g" name="m4" xmin="$m4.xmin"/>
                  <number name="after">2</number>"#;
        expect { "g.shown.value" = 1, "after.value" = 2 }
        diagnostics ["doenet-e0005"]
    }

    // A declared boolean written with no value is true, as any boolean
    // attribute written bare is (PLACEMENT-1.3).
    case "a declared boolean written bare is true" {
        doenet r#"<module name="m">
                    <moduleAttributes><boolean name="b">false</boolean></moduleAttributes>
                    <boolean name="shown">$b</boolean>
                  </module>
                  <module copy="$m" b name="m2" />"#;
        expect { "m.shown.value" = 0, "m2.shown.value" = 1 }
    }

    // Any other declared attribute needs a value: written empty, it is an
    // error at the module, which keeps the default (PLACEMENT-1.3,
    // DIAGNOSTICS-2.8).
    case "a declared number written empty keeps its default, with an error" {
        doenet r#"<module name="m">
                    <moduleAttributes><number name="n">1</number></moduleAttributes>
                    <number name="shown">$n</number>
                  </module>
                  <module copy="$m" n="" name="m2" />"#;
        expect { "m2.shown.value" = 1 }
        diagnostics ["doenet-e0072"]
    }

    // The current core's "a module attribute replaces a default whose
    // content is a reference or a tag", for a point and a boolean.
    case "a point and a boolean" {
        doenet r#"<module name="m">
                    <moduleAttributes>
                      <point name="P">(1,2)</point>
                      <boolean name="b">true</boolean>
                    </moduleAttributes>
                    <graph><point name="Q" extend="$P" /></graph>
                    <boolean name="nb">not $b</boolean>
                  </module>
                  <module copy="$m" P="(3,4)" b="false" name="m2" />"#;
        expect {
            "m.Q.x" = 1, "m.Q.y" = 2, "m.nb.value" = 0,
            "m2.Q.x" = 3, "m2.Q.y" = 4, "m2.nb.value" = 1,
        }
    }

    case "the moduleAttributes are not shown, and a container among them takes no attribute" {
        doenet r#"<module name="m">
                    <moduleAttributes>
                      <graph name="g"><point name="A">(1,2)</point></graph>
                    </moduleAttributes>
                    <text name="t">shown</text>
                  </module>
                  <module copy="$m" g="(3,4)" name="m2" />"#;
        expect { "m.t.value" = "shown", "m.A.x" = 1, "m2.A.x" = 1 }
        diagnostics ["cells-unsupported-attribute"]
    }

    // The attribute's content is the label's children (#4207), but for one
    // whose default holds a component by a name, which it would lose.
    case "a label among them takes the attribute as its children" {
        doenet r#"<module name="m">
                    <moduleAttributes><label name="lab">Def</label></moduleAttributes>
                    <text name="t">[$lab]</text>
                  </module>
                  <number name="k">4</number>
                  <module name="c" copy="$m" lab="k is $k" />
                  <module name="d" copy="$c" />
                  <module name="e" extend="$c" />
                  <module name="f" copy="$e" lab="F" />"#;
        expect {
            "m.t.value" = "[Def]", "c.t.value" = "[k is 4]", "d.t.value" = "[k is 4]",
            "e.t.value" = "[k is 4]", "f.t.value" = "[F]",
        }
    }

    case "a label whose default holds a component by a name takes no attribute" {
        doenet r#"<module name="m">
                    <moduleAttributes><label name="lab"><math name="mm">x</math></label></moduleAttributes>
                    <text name="t">$mm</text>
                  </module>
                  <module name="c" copy="$m" lab="One" />"#;
        expect { "c.t.value" = "x" }
        diagnostics ["cells-unsupported-attribute"]
    }

    // A copy in an iteration of a module outside it: its clones' originals
    // are in the outer template (COPIES-1.12, #3801).
    case "a copy in an iteration sets its attribute from the iteration's value" {
        doenet r#"<module name="mod"><moduleAttributes><number name="num">1</number></moduleAttributes><number name="n">$num</number></module>
                  <repeat name="r" for="5 6" valueName="v" type="number"><module name="c" copy="$mod" num="$v" /></repeat>
                  <repeatForSequence name="s" from="7" to="8" valueName="w"><module name="c" copy="$mod" num="$w" /></repeatForSequence>"#;
        expect {
            "mod.n.value" = 1,
            "r[1].c.n.value" = 5, "r[2].c.n.value" = 6,
            "s[1].c.n.value" = 7, "s[2].c.n.value" = 8,
        }
    }

    // A list a copy's attribute gives replaces the default's entries
    // (#4206), and a list in the copy, reached through it, is spliced as
    // a list where a text joins it (`$a.binary`, the benchmark's
    // hardware-assignment-2).
    case "a module copy's list attribute replaces the default, and its list joins" {
        doenet r#"<setup><module name="convert"><moduleAttributes><list type="number" name="x">0 0 1</list></moduleAttributes>
                    <list type="text" name="binary">0b $x[1] $x[2] $x[3]</list></module></setup>
                  <module copy="$convert" name="a" x="1 0 1"/>
                  <text name="t">is $a.binary</text><text name="t2">$a.binary[2]</text>"#;
        expect {
            "t.value" = "is 0b, 1, 0, 1",
            "t2.value" = "1",
        }
    }
}
