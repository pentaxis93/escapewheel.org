# The First Turn Site Support Implementation Plan

**Goal:** Give The First Turn a discoverable site page with a checkout link placed in its copy and backed by site configuration.

**Spec:** `docs/superpowers/specs/2026-12-17-first-turn-site-support-design.md`

Slug: `sales-page-builder`

**Requirements**

1. Optional, checked site configuration and text-only copy at the reserved `/first-turn/` route, one Approaches link while enabled, and a single checkout setting.
2. HTML and a Markdown twin with copy-controlled checkout placement and wording, the checkout confined to them, no third-party requests on load, and Guided Practice's confinement kept.
3. Found through the site's listings, with glossary uses, search records, and Statistics. The home page and the header stay clear of the offer.
4. Positive and negative fixtures, the site's documentation, and ADR 0026. The offer stays inactive on `main`.

**Checks:** `bin/check`, and a render outside the checkout with no `/first-turn/` output.
