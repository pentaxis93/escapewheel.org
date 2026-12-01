# The Escape Wheel

This directory is the Escape Wheel, the operator's own prayer wheel, in
[Prayer Wheel](https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw)'s
format. Each prayer is a face: the bytes of its Watch Face Format XML,
`faces/<face>/face/watchface.xml`, named by their SHA-256 with the
extension `.xml`. A prayer joins the wheel when its face's entry is
published.

`manifest` lists the prayers in the Wheel's order, each under its face's
name: by the station's number, and at one station in the order its faces
were cast. A station's faces therefore stand on adjacent lines, and pass on
consecutive beats of a circuit. A face cast at a station that already holds
one takes its line after that station's earlier faces, not at the end of
the manifest; Prayer Wheel's `add` appends, so the line is placed by hand,
as Prayer Wheel's README gives for ordering a manifest. Every later prayer's
number, its line's position, then moves by one, which nothing reads but
Prayer Wheel's own log. Each face keeps its own prayer, whole: a chord's
faces turn side by side, and none stands in for another.

`site check` proves that each published entry's prayer is here, byte for
byte its face's XML, in the Wheel's order, and that the wheel holds nothing
else. `prayer-wheel check --wheel wheel` reads it as Prayer Wheel does.
