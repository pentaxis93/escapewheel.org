# The Installation page: design

Slug: install-page
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`).

Status: written on 2026-12-01 by the hand install-page, working alone, from
the operator's decision of that day on how a stranger gets a face. One
ruling is open and is marked where it bears: whether the page names Pujie.

## Intent

A reader who wants one of the Wheel's faces on a watch of their own finds
nothing on the site that helps. An entry's Installation line links
`package.apk`, and the link opens the forge's page about the file, not the
file. No page says which watches a face runs on, what a face reads from the
watch, or what kind of file the package is.

The Installation page answers those questions and sends the reader the one
way the site offers: the public library of the app the faces are made in.
It keeps each face's package as the record, with its hash, and says plainly
that putting a package on a watch by hand is untested.

The page makes many statements of fact. Each one is either computed from
the packages and the faces' code when the site is rendered, or proven
against them by `site check`, so that a new face cannot make the page
untrue without the check stopping.

## The operator's decision

It is the operator's, of 2026-12-01, with its reason.

**A stranger gets a face through the public library first; the package
stays as the record.** The Installation page states the facts (Wear OS 6
and later, what each face reads, no code, no permission, each package's
hash, who built and signed it) and points to the library. Steps for `adb`
are added only if a test on a clean watch passes. It is the route the site
was designed for, it needs no new machinery, and it promises nothing
untested.

Two earlier decisions of the sigil-library design bear on it:

- A package is never copied to the site; an entry links its face's package
  where it is kept, in the repository.
- Pujie is named nowhere on the site, since Pujie's terms reserve its
  trademarks.

The second collides with the decision above, which has the page say who
built and signed each package and point to a library that a reader cannot
reach without the app's name. This design names Pujie on the Installation
page alone, in plain words and as fact, with no logo, mark or word of
endorsement, and leaves every other page as it is. The collision is put to
the operator, and the page is not published with the name before they rule.
Should they rule against the name, the copy says "the app the faces are
made in" and the list of facts drops its line on the signer; nothing else
changes.

## What was checked

On 2026-12-01, against `main` at `0bbaa00` and the live forge:

- **Every package declares the same things.** All ten declare a minimum of
  API level 36, which is Wear OS 6, and Watch Face Format version 4. Each
  has `hasCode="false"`, declares no permission, and holds only its
  manifest, its resource table, its signature and files under `res/`: the
  face's XML, its images and, in seven, a font.
- **One certificate signed all ten,** whose subject is Pujie
  (PujieWatchFaces, Amsterdam).
- **Each package's SHA-256 is the one its manifest records,**
  `faces/<face>/manifest.toml`, under `[face]`.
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
- **No entry has `library` set.**

## The page

Its address is `/install/` and its name is Installation, the word an
entry's data list already uses. It has three parts, in this order.

### The copy

`site/copy/install.md`, rendered as the method's and the colophon's copy
is, with glossary terms linked. It carries no number and no name of a
data source, since those are computed below it.

> Each face of the Wheel is a watch face for Wear OS, made in Pujie Watch
> Faces. That app keeps a public library, and the library is the way a
> face reaches a watch of one's own. A face published there is linked from
> its entry, and from its place below, as "In the public library." How a
> face is taken from the library to a watch is the library's own to say.
>
> The repository keeps each face's package as its record: the file copied
> off the watch, byte for byte, named below by its SHA-256. It is a Watch
> Face Push package, which Pujie built and signed, and which a watch
> receives from Pujie's app. Whether one can be put on a watch by hand has
> not been tested, and no steps for it are given here.
>
> A package is a face and nothing else. It holds the face's Watch Face
> Format code, its images, and its fonts. It holds no program, and it
> declares no permission. What a face reads, it reads through the watch's
> own system, and each face's place below says what that is.

The first paragraph claims of the library only what holds whether or not a
face is listed there: a face's link appears when its entry names its
address. The page says nothing of how a working closes or when a face is
released, which the site does not write of.

### Every package

A data list under the label "Every package", computed from the packages:

| Label | Value | From |
|---|---|---|
| Requires | Wear OS 6 or later (API level 36) | each package's `minSdkVersion` |
| Format | Watch Face Format, version 4 | each package's format property |
| Code | None | `hasCode="false"`, and the files a package holds |
| Permissions | None | the package's manifest |
| Signed by | Pujie | the package's certificates |

The render computes the first two from the packages and refuses to render
where two packages differ. The words for an API level come from a small
table in the render (33 is Wear OS 4, 34 is 5, 35 is 5.1, 36 is 6), and a
level the table lacks is refused. "None" twice and "Pujie" are words in the
render that `site check` proves of every package.

### The faces

Under the label "The faces", one block for each entry whose face is kept,
in the Wheel's order. A block's anchor is the face's directory name, as
`#panthera`. Its heading is the entry's number and name, linked to the
entry. Its data list:

| Label | Value |
|---|---|
| Reads | what the face's code reads, in words: "The clock" or "The clock, heart rate, steps, and battery" |
| Library | "In the public library", linked, only where the entry has `library` |
| Package | `package.apk`, linked to its bytes on the forge |
| SHA-256 | the package's hash |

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
| The clock | the time and day sources, the time zone, and the moon's phase, which the format computes from the date | The clock |
| Language | `LANGUAGE_LOCALE_NAME` | language |
| Heart rate | `HEART_RATE…` | heart rate |
| Steps | `STEP_…` | steps |
| Battery | `BATTERY_…` | battery |
| Motion | `ACCELEROMETER_…` | motion |
| Notifications | `UNREAD_NOTIFICATION_COUNT` | notifications |
| Weather | `WEATHER…` | weather |

A word is true of any member of its family, so the line never claims more
than the code reads. Every face reads the clock, since a watch face draws
the time, and its line begins there. `CONFIGURATION.…` is the wearer's own
setting of the face and is not a reading. A source in no family, a
`COMPLICATION` source and a `ComplicationSlot` element are each refused by
`site check`, with a message that names it: the table gains the family, or
the page learns to say what a complication shows, before such a face is
published.

## The link that delivers the file

`site/site.toml` gains one setting, `raw`: the address under which the
forge serves a file of the repository's canonical head as its bytes. A
package's link is `<raw>/faces/<face>/package.apk`. The Installation page
and each entry use it, in the page and in its Markdown twin. No package is
copied to the site, so that rule of the design stands.

The link follows the head and not a commit. A face's package is kept once
and does not change; were one replaced, its manifest's hash and the page
would change in the same commit.

## The pages that change

- **An entry.** Its Installation line reads: the library's link where the
  entry has one, then `package.apk`, linked to the bytes. The label
  "Installation" links to the face's place on the Installation page, as the
  label "Prayer" links to its term. The twin's line does the same.
- **The colophon.** Its data list gains a line, Installation, linked to the
  page. The colophon's copy is not touched: another change is revising it.
- **`llms.txt`, the sitemap and the twins.** The page is listed in each,
  and has a Markdown twin.
- **The home page** gains its link to the page in the change that owns the
  home page's opening, once this page is live.
- **The navigation and the footer** stay as they are.

## What `site check` proves

For every face that has an entry:

1. `package.apk` exists, and its SHA-256 is the one its manifest records.
2. Its manifest holds only the elements a Watch Face Push package may hold,
   so no permission; its `application` has `hasCode="false"`; its minimum
   API level is in the render's table.
3. It holds only `AndroidManifest.xml`, `resources.arsc`, and files under
   `res/` and `META-INF/`.
4. Its certificates name Pujie.
5. Every data source its code names is in a family, and it has no
   complication.

Across the faces: one minimum API level and one format version. And of the
settings: `raw` is an `https` address.

## How it is proven

- **The render's tests:** the page's three parts from a made-up site; a
  face's line for each family; the block's library link with a made-up
  address and its absence without one; the package's link from `raw`; the
  entry's line and label; the colophon's line; the twin, `llms.txt` and the
  sitemap.
- **The check's tests:** each refusal above, from a made-up package or face
  that breaks it.
- **In the browser,** on the rendered site at a phone's width: the page
  does not scroll sideways.
- **By hand, once live:** each of the ten package links delivers bytes
  whose SHA-256 is the one beside it.

## Non-goals

- **No steps for `adb`,** and no word on whether two faces of one package
  name can share a watch. Both wait on the test on a clean watch.
- **No steps for the library's app,** which its own documentation gives and
  the Wheel has not tested on a stranger's watch.
- **No package built anew** under the operator's own key.
- **No `library` address is invented.** Each is the operator's to give, and
  an entry gains it by the routine for a new entry.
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
