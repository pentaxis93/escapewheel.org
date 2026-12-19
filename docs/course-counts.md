# Counting Guided Practice readings

The public site and the Guided Practice course use the same [statistics
contract](superpowers/specs/2026-12-12-wheel-statistics-design.md). The serving
proxy counts a successful reading GET under its canonical path. Reading an
entry through a song link counts when the entry itself is requested. Its face
keeps its own key and joins the entry in the Statistics row. The public offer
and its Markdown twin both count under `/practice/`.

The course origin adds two kinds of reading addresses:

| Address | What contributes |
| --- | --- |
| `/course/` | An authorized GET of the reading index |
| `/course/lessons/<number>/` | An authorized GET of an opened, released lesson with a canonical positive number |

Only status `200` and `304` count. The course origin belongs to the same
internal-referrer set as the four public hosts and contributes zero twin
counts. Sign-in, purchases, writing, exports, progress polls, actions, media,
and counts-file requests stay outside the stream. The course uses the proxy's
published totals and keeps no counter or visitor key of its own. A small total
can reveal that someone read a little-used lesson.

Before the first activation, publish the course's HTTPS origin and highest
prepared lesson number as `course.origin` and `course.rows` in `site/site.toml`.
Keep the offer copy absent until its opening. Confirm the anchors `page-course`
and `page-course-lessons-N` on live Statistics and its twin, with absolute
course destinations. An unused row displays zero when counts are available.
Publish and verify a higher row ceiling before activating an edition that
reaches it. Keep prior rows and path keys in place.

The course's pages show no count, as the site's pages show none
([ADR 0028](adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md)).
A reader finds the course's totals on Statistics, which the reading index
links to. The Markdown counts file keeps plain paths in its cells.

The invented [course fixture](../tools/frames/fixtures/course-counts/) gives
Part 2 one request stream and its expected page totals. It extends the public
example with separate files. Its synthetic host must match the test proxy's
course host. Raw request identity and protected records never belong in the
fixture or the collector stream.
