# 26. The starter kit is built outside the public site

Date: 2026-12-12

## Status

Accepted, amended 2026-12-15 and 2026-12-23.

## Context

The seven songs of the second casting form a sequence. Each already
has a free player on its entry. The repository keeps the title,
length, and digest of each recording, and the site serves the audio
separately, by [ADR 0011](0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md).
A number alone cannot select a song. More than one face can stand
at the same station.

On December 12, 2026, the operator replaced the proposed free album
and prepaid year in the design (`docs/superpowers/specs/2026-12-12-wheel-revenue-design.md` at commit `f012467843f1`, section `#decisions-of-december-12-2026`)
with one song to begin with and a small first purchase. The song gives
a visitor a way in, and the modest price makes a first transaction
easier. The operator set the price of the guide and album at US$0.93
once. Later that day the operator dropped hosting. A separate Wheel
for each buyer would add complexity the practice does not require.

## Decision

Use the existing song on Calx for the first listen. Leave every
entry song and the means of turning the Wheel at home free.

Build the kit separately with a Rust program that reads the entries
of one published revision. Select the seven faces by station, slug,
name, and song title. Check each published recording against its
entry and keep its bytes unchanged. Write the reviewed guide, a
relative playlist, and the numbered tracks to a reproducible ZIP.
Read it back before releasing it under a new name. The seller keeps
the guide, recordings, archive, and release record privately.

Amended 2026-12-15. The operator chose to include PDF and text editions
of their guide so each can be used on its own. This supersedes the
December 12 decision that kept the editable source with the seller.
The repository keeps the HTML and fonts for future revision. Generate
both editions from the same committed source before packing. The seller
keeps the exported editions and archive privately. The packer still
accepts text alone for the earlier build procedure and synthetic trials.

The operator chose a merchant of record to handle sales tax and VAT,
and Approaches for the invitation so that the home page remains the
operator's. The liaison chose Polar for checkout and delivery. The
site's part is an ordinary link. Sales can open only after the
[release checks](../starter-kit.md) pass.

Amended 2026-12-23. The operator chose on December 17, 2026, that The First
Turn have a page of its own, `/first-turn/`, so that a newcomer exploring
the site can find it: linked from Approaches, the colophon, Search, the
sitemap, Statistics, `llms.txt`, and the footer's Site group, and kept off
the welcome and the header. This supersedes the December 12 choice of
Approaches as the place of the invitation. Approaches links the page once it
is activated, and the home page stays the operator's. The page's copy places
the purchase link and words it, and the renderer gives it the merchant's
address from `site/site.toml`. The site's part is still an ordinary link, and
the change that adds the page's support leaves the page inactive
([site.md](../site.md#the-first-turns-page)).

## Consequences

The site can build and publish without any kit inputs, merchant
credentials, or purchase records. A reader can listen without
contacting the merchant. A change to the release tool needs no site
publication. A correction to a recording goes through publication
before the kit can use it.

The seller checks both the archive and what a buyer can recover
from the merchant. Closing sales leaves earlier purchases, help,
and the free songs available.
