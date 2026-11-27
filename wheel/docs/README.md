# The Escape Wheel

This directory is the Escape Wheel, the operator's own prayer wheel, in
[Prayer Wheel](https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw)'s
format. Each prayer is a working's face: the bytes of its Watch Face Format
XML, `faces/<face>/face/watchface.xml`, named by their SHA-256 with the
extension `.xml`. `manifest` lists the prayers in the Wheel's order, each
under its face's name. A prayer joins the wheel when its entry is published.

`site check` proves that each published entry's prayer is here, byte for
byte its face's XML, in entry order, and that the wheel holds nothing else.
`prayer-wheel check --wheel wheel` reads it as Prayer Wheel does.
