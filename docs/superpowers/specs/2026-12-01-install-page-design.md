# The Installation page: design

Slug: install-page
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`).

Status: written on 2026-12-01 by the hand install-page, working alone, from
the operator's decision of that day on how a stranger gets a face, and
revised the same day to an outside reading (a Claude session that wrote
none of it), whose findings the hand checked against the files, and again
to the review of the code. It was revised once more that day, by the hand
site-door, to the operator's second decision: the page names Pujie.

Superseded in part on 2026-12-20 by the operator's decision of 17:05Z,
[ADR 0043](../../adr/0043-the-faces-packages-are-not-published.md): the page offers no package and names no package's hash, an entry's
Installation line leads to the face's place on the page alone, and the
repository keeps no package. The facts of every package stand, read from
the record `face-unpack` writes of each in its face's manifest. Where this
design speaks of a package kept as the record, a Package row, or a SHA-256
row, it says what held until then.

## Intent

A reader who wants one of the Wheel's faces on a watch of their own finds
nothing on the site that helps. An entry's Installation line links
`package.apk`, and the link opens the forge's page about the file, not the
file. No page says which watches a face runs on, what a face reads from the
watch, or what kind of file the package is.

The Installation page answers those questions and sends the reader the one
way the site offers: the public library of Pujie, whose app the faces are
made in.
It keeps each face's package as the record, with its hash, and says plainly
that putting a package on a watch by hand is untested.

The page makes many statements of fact. Each one is either computed from
the packages and the faces' code when the site is rendered, or proven
against them by `site check`, so that a new face cannot make the page
untrue without the check stopping.

## The operator's decisions

Both are the operator's, of 2026-12-01, each with its reason.

**A stranger gets a face through the public library first; the package
stays as the record.** The Installation page states the facts (Wear OS 6
and later, what each face reads, no code, no permission, each package's
hash, who built and signed it) and points to the library. Steps for `adb`
are added only if a test on a clean watch passes. It is the route the site
was designed for, it needs no new machinery, and it promises nothing
untested.

**The page names Pujie.** It says in plain words, and as fact, whose app
built and signed the packages and whose public library holds the faces.
Today that library is the route by which a stranger gets a face; the
routes without it are untested (putting a package on a watch by hand) or
real work (building each face anew as a package of the operator's own), so
the page cannot be of use without the name.

Two earlier decisions of the sigil-library design bear on these:

- A package is never copied to the site; an entry links its face's package
  where it is kept, in the repository.
- Pujie was named nowhere on the site, since Pujie's terms reserve its
  trademarks.

The first stands. The second decision above replaces the second of these
for the Installation page alone: the sigil-library design now states the
rule with that exception. An entry's own link to the library is no part of
it and stays as it was, "In the public library", with the address showing
where it leads. The page names Pujie in words only, never with a logo or
mark.

(Superseded by the operator's decision of 2026-12-19, 14:58Z: the site may
name Pujie in plain text wherever it helps the reader, and no clause on a
logo or mark is kept, since the rule that Pujie is named nowhere else was
wider than its one stated reason, Pujie's reserved trademarks.
[ADR 0041](../../adr/0041-pujie-may-be-named-wherever-it-helps-the-reader.md)
records it.)

## What was checked

On 2026-12-01, against `main` at `0bbaa00` and the live forge:

- **Every package declares the same things.** All ten declare a minimum of
  API level 36, which is Wear OS 6, and Watch Face Format version 4. Each
  has `hasCode="false"`, declares no permission, and holds only its
  manifest, its resource table, its signature and files under `res/`: the
  face's XML, its images and, in seven, a font.
- **One certificate signed all ten,** whose subject is Pujie
  (PujieWatchFaces, Amsterdam).
- **Every package was copied off the watch.** Seven are originals, the
  package the watch already held, and three are re-sends, which Pujie built
  anew and sent to the watch for the copy (`docs/face-code.md`).
- **Each package's SHA-256 is the one its manifest records,**
  `faces/<face>/manifest.toml`, under `[face]`. `site check` proves it
  already: it makes each face's tree and manifest again from the package
  and refuses a difference.
- **Only Panthera reads more than the clock.** Its code names the heart
  rate, the step count and goal, and the battery's level. The other nine
  name sources of the time and date alone. No face has a complication slot
  or a user configuration.
- **The forge serves a file's bytes.** The seed answers
  `https://seed.weforge.build/raw/<rid>/head/<path>` with the file at the
  canonical head, under its own media type: for Panthera's package, the
  159,538 bytes whose hash the manifest records. The address the entries
  link today, `…/tree/faces/<face>/package.apk`, answers with a page of
  HTML.
- **The library could not be read from the city's host.** Its site refuses
  automated clients, it shows no face to the open web, and no search engine
  lists one of the ten. Its own pages say a face is listed once it is
  public, approved by a review, and fit for Wear OS 6. Whether the ten are
  listed, and each one's address there, are the operator's to see, and were
  asked of them.
- **Android documents no way to put a Watch Face Push package on a watch by
  hand.** Its guidance has the app that owns the package's name install it
  through the Watch Face Push API, with a validation token. Whether
  `adb install` yields a usable face is untested, and the test is the
  operator's hand.
- **No entry has `library` set.** The page is therefore designed to be
  true and of use in that state, and to gain each face's link as its entry
  gains the address. (Superseded on 2026-12-20: no entry gains an address,
  by the operator's decision of that day; [ADR 0042](../../adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md).)
- **The library has a page on the open web,**
  `https://pujie.io/watch-face-library`, which a search engine lists under
  the title "Watch Face Library: community-made Wear OS watch faces". It
  refuses the city's host as it refuses any automated client, so it was
  not read; the operator is asked to open it once.

## The page

Its address is `/install/` and its name is Installation, the word an
entry's data list already uses. It has three parts, in this order.

### The copy

`site/copy/install.md`, rendered as the method's and the colophon's copy
is, with glossary terms linked; the block quote below is this document's
way of showing it, and the file holds plain paragraphs. It carries no
number and no name of a data source, since those are computed below it.

> Each face of the Wheel is a watch face for Wear OS, made in Pujie's app
> for watch faces. Pujie keeps a
> [public library](https://pujie.io/watch-face-library), and the library is
> the way a face reaches a watch of one's own. Each face's place below
> links its page there once it has one, as its entry does. How a face is
> taken from the library to a watch is the library's own to say.
>
> The repository keeps each face's package as its record: the file copied
> off the watch, byte for byte, named below by its SHA-256. It is a Watch
> Face Push package, which Pujie's app built and Pujie signed, and which a
> watch receives from that app. Whether one can be put on a watch by hand
> has not been tested, and no steps for it are given here.
>
> A package is a face and nothing else. It holds the face's Watch Face
> Format code, its images, and any font it sets. It holds no program, and
> it declares no permission. What a face reads, it reads through the
> watch's own system, which may ask its wearer before it gives a reading.
> Each face's place below says what its code reads.

(The copy's first paragraph was rewritten on 2026-12-20, by the operator's
decision of that day, to say that the faces are in the library and how a
search in Pujie's app finds them; [ADR 0042](../../adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md). The paragraph below
records the first design.)

The first paragraph claims of the library only what holds whether or not a
face is listed there. Each face's block says whether its page there is
linked, so that a reader of the page as it first goes live, with no
address yet given, is told so of each face and is not sent looking for a
link. The page says nothing of how a working closes or when a face is
released, which the site does not write of.

That Pujie's app built the packages is known from how a face is made
(`docs/face-code.md`), not from the package; the check below proves only
that the certificates bear the name Pujie, which is what the copy and the
signer's line state of the signing. Whether a watch asks
its wearer before it gives a face the heart rate is not documented for the
format, so the copy says only that it may.

### Every package

A data list under the label "Every package", computed from the packages:

| Label | Value | From |
|---|---|---|
| Requires | Wear OS 6 or later (API level 36) | each package's `minSdkVersion` |
| Format | Watch Face Format, version 4 | each package's format property |
| Code | None | `hasCode="false"`, and the files a package holds |
| Permissions | None declared | the package's manifest |
| Signed by | Pujie | the package's certificates, which bear that name |

"Every package" means every package the page lists: each face that has an
entry.

The render computes the first two. Where every listed package declares the
same, the line stands here; where two differ, it leaves this list and
stands in each face's block, so that a face from a later version of the
format or of Wear OS changes the page and breaks nothing. The words for an
API level come from a small table in the render (33 is Wear OS 4, 34 is 5,
35 is 5.1, 36 is 6); a level the table lacks is written as "API level 37
or later", with no version named. "None", "None declared" and the signer's line are
words in the render that `site check` proves of every package, since
Android's own rule for a Watch Face Push package requires the first two.

### The faces

Under the label "The faces", one block for each entry whose face is kept,
in the order of the entries' numbers. An entry whose face is not kept yet
has no block. A block's anchor is the face's directory name, as
`#panthera`; the two labels' own ids hold an underscore, which no face's
name can, so that neither is ever a face's anchor. Its heading is the
entry's number and name, linked to the entry. Its data list:

| Label | Value |
|---|---|
| Reads | what the face's code reads, in words: "The clock" or "The clock, heart rate, steps, and battery" |
| Library | "In the public library", linked, where the entry has `library`; otherwise "Not linked yet" |
| Package | `package.apk`, linked to its bytes on the forge, and the words "the record" |
| SHA-256 | the package's hash |

(Superseded on 2026-12-20 as to the Library row, by the operator's decision
of that day (11:33Z): the row is gone, and no face is linked into Pujie's
library one by one. The copy says instead that every face is in the
library under the name pentaxis93, found by a search in Pujie's app for
that name or a face's own. Their reason: one route for the whole set takes
the place of an address per face that only their own hand can capture, the
repository stays each face's one home, and the app is better placed than
the site to let a visitor choose and install. Pujie's website has no public
page for a designer, so the search in the app is the route for now.
[ADR 0042](../../adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md) records it.)

A hash is 64 characters. The site's data lists already break a long word
anywhere, so the hash wraps on a phone.

The page draws no face. A face is the heaviest thing a page carries, and
each block's heading leads to the entry that draws it.

A phone shows the blocks one under another, each a short list. A table of
ten rows would not fit a phone's width with a hash in it, and the site
allows no page that scrolls sideways.

## What a face reads

The render reads every data source a face's code names: each `[NAME]` that
begins with an upper-case letter, in any text or attribute of its
`watchface.xml`. It sorts each into a family and says the family's word.

| Family | Sources | Word |
|---|---|---|
| The clock | a name that begins `UTC_TIMESTAMP`, `MILLISECOND`, `SECOND`, `MINUTE`, `HOUR`, `DAY`, `FIRST_DAY_OF_WEEK`, `MONTH`, `YEAR`, `WEEK_IN_`, `IS_24_HOUR_MODE`, `IS_DAYLIGHT_SAVING_TIME`, `TIMEZONE`, `AMPM_` or `MOON_PHASE_`: Android's time and day sources, and the moon's phase, which the format computes from the date | The clock |
| Language | `LANGUAGE_LOCALE_NAME` | language |
| Heart rate | `HEART_RATE…` | heart rate |
| Steps | `STEP_…` | steps |
| Battery | `BATTERY_…` | battery |
| Motion | `ACCELEROMETER_…` | motion |
| Notifications | `UNREAD_NOTIFICATION_COUNT` | notifications |
| Weather | `WEATHER…` | weather |

A word is true of any member of its family, so the line never claims more
than the code reads. The families' words follow the clock in the table's
order. Every face reads the clock, since a watch face draws the time, and
its line begins there. `CONFIGURATION.…` is the wearer's own setting of
the face and is not a reading. The families are a closed list: a source in
none of them, a `COMPLICATION` source among them, is refused by
`site check`, with a message that names it. The table gains the family
before such a face is published.

Some elements of the format read the watch with no source named. A `Gyro`
moves its part by the watch's tilt, so a face that holds one reads motion,
and its line says so. A `ComplicationSlot` shows what another app supplies,
and photos are the wearer's own. So the render also keeps a closed list of
the elements that read nothing but the clock: the face's structure, its
texts, images and drawing, its conditions, its clocks and hands, and the
wearer's settings. An element in neither list is refused, by name: someone
reads what it does, and either lists it or teaches the page to say what it
reads.

## The link that delivers the file

`site/site.toml` gains one setting, `raw`: the address under which the
forge serves a file of the repository's canonical head as its bytes. A
package's link is `<raw>/faces/<face>/package.apk`. The Installation page
and each entry use it, in the page and in its Markdown twin. No package is
copied to the site, so that rule of the design stands.

The link follows the head and not a commit. A face's package is kept once
and does not change. Were one replaced, its manifest's hash and the page's
source would change in the same commit, and the link would deliver the new
bytes from the merge while the page showed the old hash until it was
published: a mismatch that lasts as long as the publishing waits, and is
accepted.

The forge serves a package under the media type of an Android package, so
a phone that follows the link may offer to install it. Wherever the link
stands, the words beside it say it is the record.

## The pages that change

- **An entry.** Its Installation line reads: the library's link where the
  entry has one, then `package.apk`, linked to the bytes, "kept as the
  record". The label "Installation" links to the face's place on the
  Installation page, as the label "Prayer" links to its term. The twin's
  line links the page's twin whole, since a twin's headings carry no
  anchors. (Since 2026-12-20 the line has no library link, by the
  operator's decision of that day; [ADR 0042](../../adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md).)
- **The colophon.** Its data list gains a line, Installation, linked to the
  page. The colophon's copy is not touched: another change is revising it.
- **`llms.txt`, the sitemap and the twins.** The page is listed in each,
  and has a Markdown twin: its copy, then each of its lists as a list of
  Markdown items, a label and its value to an item.
- **The glossary.** The page's copy links the glossary's terms as any
  page's does, and the glossary lists the page among those that use a
  term.
- **Search.** The page's record holds its copy. The site's search leaves
  every page's data lists out, and this page's blocks of faces whole, so a
  face's name or a hash does not lead to this page, and the face's own
  entry answers such a search.
- **The home page** gains its link to the page in the change that owns the
  home page's opening, once this page is live.
- **The navigation and the footer** stay as they are.

## What `site check` proves

For every face that has an entry:

1. `package.apk` exists, and its SHA-256 is the one its manifest records.
   The check proves this today.
2. Its manifest holds only the elements Android allows a Watch Face Push
   package: `manifest`, `uses-feature`, `uses-sdk`, `application`,
   `property` and `meta-data`. None of them declares a permission. Its
   `application` has `hasCode="false"`, and it declares a minimum API
   level and a format version.
3. It holds only `AndroidManifest.xml`, `resources.arsc`, files under
   `META-INF/`, XML under `res/raw/` and `res/xml/`, images under
   `res/drawable/`, and fonts under `res/font/`.
4. Every common name its certificates bear, in its signing block and under
   `META-INF/`, is Pujie. The check reads the names; it does not verify
   the signature, which the watch did when it took the package.
5. Every data source its code names is in a family, and every element it
   holds is one the render knows: one that reads nothing but the clock, or
   one whose reading has a word.

And of the settings: `raw` is an `https` address with no slash at its end.

## How it is proven

- **The render's tests:** the page's three parts from a made-up site; a
  face's line for each family; the block's library link with a made-up
  address and its absence without one; the package's link from `raw`; the
  entry's line and label; the colophon's line; the twin, `llms.txt` and the
  sitemap. (Since 2026-12-20 the tests prove the library link absent
  everywhere, and the check's tests that a `library` key is refused;
  [ADR 0042](../../adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md).)
- **The check's tests:** each refusal above, from a made-up package or face
  that breaks it. The packages are written by the writer face-unpack's
  tests keep, so that each refusal is proven through a package's bytes.
- **In the browser,** on the rendered site at a phone's width: the page
  does not scroll sideways.
- **By hand, once live:** each of the ten package links delivers bytes
  whose SHA-256 is the one beside it. Nothing proves this again later: a
  change to the forge's addresses would break the links with no check to
  say so.

## Non-goals

- **No steps for `adb`,** and no word on whether two faces of one package
  name can share a watch. Both wait on the test on a clean watch.
- **No steps for the library's app,** which its own documentation gives and
  the Wheel has not tested on a stranger's watch.
- **No package built anew** under the operator's own key.
- **No `library` address is invented.** Each is the operator's to give, and
  an entry gains it by the routine for a new entry. (Superseded on
  2026-12-20: no entry carries one, by the operator's decision of that day;
  [ADR 0042](../../adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md).)
- **No change to the navigation, the home page or the colophon's copy.**

## The parts a plan should have

1. The package's facts and the face's readings: read, with the check's
   refusals and their tests.
2. The setting `raw`, and the package's link on an entry and its twin.
3. The page: its copy, its two computed parts, its twin, and its place in
   the colophon's list, `llms.txt` and the sitemap.
4. The documents: `docs/site.md`, `docs/new-entry.md`, and the
   sigil-library design, brought into line.
5. The proof in the browser, and `bin/check`.
