# The insights pass

This routine carries a reader's insights from `sigil-workings`, the operator's
private workshop, to the site, and keeps those there true
([ADR 0048](adr/0048-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md)).
[site.md](site.md#the-insights) is the reference for a record. When a casting's
live notice ([new-entry.md](new-entry.md#9-merge-and-publish)) names the pass as
due, a hand other than the entry's runs it on Babbie, under a charge of its own
to read the private files.

## The steps

1. **Read and list.** No private file's text goes into a commit or patch here, a
   bead, a mail, or a shared machine; name a raw insight by its file and place.
   Clone outside every repository, as
   [`tools/take-entry.sh`](../tools/take-entry.sh) does:

   ```sh
   unset GIT_SSH_COMMAND # it would take the deploy key's place
   scratch=$(mktemp -d)
   ssh="ssh -F /dev/null -o IdentityFile=$HOME/.ssh/id_ed25519_workings -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=/etc/github-mirrors/known_hosts"
   git clone -c "core.sshCommand=$ssh" --filter=blob:none --no-checkout --depth 1 \
       git@github.com:pentaxis93/sigil-workings.git "$scratch/private"
   git -C "$scratch/private" sparse-checkout set --no-cone \
       '/workings/*/formulation-insights.*' /research/
   git -C "$scratch/private" checkout
   ```

   Where the key fails, clone over HTTPS with the `gh` sign-in, as that script
   does. Read the captures of every working at the casting's station (folders
   named by its slug, alone or with a casting's number); in every file of
   `research/`, capture or not, each raw insight with no ledger line (step 7); any capture with a line that waits;
   every standing record in `site/insights/`; and the published entries;
   nothing else of a working's folder. A
   [capture](../craft/skills/circle-closing/SKILL.md#formulation-insights) has a
   heading for each insight, and in `research/` says that its formulation closed
   with no lock. List every raw insight with no ledger line, and those that wait.

2. **Sort** each: a reader's; waiting, for a casting to be published or for room
   at its home; for the craft, a note to the liaison; held by its entry, being
   about its working alone, or a comparison that an entry already draws; or
   private. One that a record already shows, as
   after a pass that merged and wrote no ledger, gets no second record: its line
   is `shown` with that record's id. Ask whether the new casting bears out each
   standing record, calls for new words, or goes against it.

   - **Held** takes a casting formulated after the one in `reworded_after`, or
     after `raised` where there is none, since the present words date from that
     formulation whenever they were typed; the private record shows the order.
     The casting's published entry shows what the `test` asks about, and the
     casting could have gone against the statement and did not. **Not held**
     takes the same evidence, or a correction's re-reading. A `wear` is recorded
     only at the operator's word, since what was observed is the operator's
     ([ADR 0036](adr/0036-published-entries-are-revised-under-change-warrant.md)).
   - **Room**, as guidance: six standing insights on a station's page, four on
     each wider home, and three not held on any. A further one joins another
     that says the same, or waits, and the liaison is told the home is full.
     Nothing leaves for age but the oldest not held where a fourth comes, and an
     untested insight never makes room for a held one.

3. **Write** the records. Where no record changes, go to step 7. A record's
   wording is private until the second reader has passed it, so work in your
   own worktree, render only into scratch, and never run `site preview`, which
   serves other devices and renders again on any change to `site/`. Before
   writing a record, build the tool, since a build sends the tree to another
   machine, and list the links the site has without the change:

   ```sh
   sh tools/build-tool.sh site
   target/bin/site render --preview --out "$scratch/render"
   target/bin/site links "$scratch/render" > "$scratch/before.txt"
   ```

   Then write each reader's insight fresh in `site/insights/`, its evidence from
   the published entries; the raw insight says where to look. Link no glossary
   term by hand, since the render links it. One that the record's form cannot
   tell plainly waits, and the liaison is told, as the reason to open the form
   again.

4. **Check** the records, render them, and read each on its page:

   ```sh
   target/bin/site check
   target/bin/site render --preview --out "$scratch/render"
   target/bin/site links "$scratch/render" > "$scratch/after.txt"
   ```

   Then run the [glossary pass](../craft/glossary/glossary-pass/SKILL.md) on the
   records' text, but not `tools/glossary-links.sh`, which renders into
   `target/`. After the pass, and after any later change, run the three again,
   and read on every page each link that
   `diff "$scratch/before.txt" "$scratch/after.txt"` shows made or unmade. Where
   a record's word is linked to a term it does not mean, and the term's form is
   right elsewhere, change the record's words. Published words cannot be called
   back, and a reader can miss copied ones that a machine surely finds, so list
   what words each record written or changed shares with a private capture:

   ```sh
   for record in site/insights/one-id.toml site/insights/another-id.toml; do
       echo "== $record"
       find "$scratch/private" -name '*.md' \
           -exec target/bin/site crossing "$record" {} +
   done > "$scratch/crossing.txt"
   ```

   The list holds private words and stays in scratch.

5. **Second reader.** A model of another family reads those records on this host
   beside the captures you read, any other file `crossing.txt` names, and the
   published entries, and changes no file. The list shows it where to look and
   decides nothing: a run that a published entry also holds is no fault, and a
   close rewording shares no run. It answers:

   1. Is all that is said of a casting in its published entry, in those terms?
   2. Is the conclusion the Wheel's own (it may go beyond any one entry), with a
      test that could go against it, its particulars kept and no general caution?
   3. Is a private file quoted or closely reworded, or a voice named?
   4. Does it tell only how faces, stations, and passes stand to each other in
      what was made: no cause, wearer effect, benefit, or wear's finding?
   5. Is it free of the Map's numbers, which move, and of Morphology and
      Cognitive instructions
      ([ADR 0031](adr/0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md))?
   6. Does it hold to the [voice reference](../craft/voice/voice.md), with
      traditions attributed to their sources and crossings declared?
   7. Is its sentence already told by a [claim](site.md#claims) at the same
      destinations?
   8. Was each casting in `borne_out` formulated after the one in
      `reworded_after`, or after `raised` where there is none?

6. **Approve, patch, and publish.** A record reworded after its second reading
   goes through steps 4 and 5 again. The liaison approves the text in your
   worktree. Run `bin/check`, commit, open the patch, merge it, and
   [publish](site.md#publishing) from a clean checkout of the seed's canonical
   `main`. The operator sees the result live and corrects it.

7. **Write the ledger** after the merge, or at once where there is no patch.
   Beside each capture read, `formulation-insights.carried` has a line for each
   raw insight, by its place counted from the top of the file (a file may hold
   two captures, and places run on through them): `shown` with the id of each
   record that shows it, `waits`, `craft`, `entry`, or `private`. A place never
   changes; a line does when its insight no longer waits. A working's line
   begins with the place. In `research/`, which holds several captures, it
   begins with the capture's file name. A research file that is not a capture
   has no heading for each insight: where it has second-level headings that
   begin with "Observations", a place counts each item under them and nothing
   else, and otherwise each second-level heading. A made-up one
   of `research/`:

   ```text
   horizon-lines.md 1 shown alder-birch-horizon moth-kiln-horizon
   horizon-lines.md 2 waits
   ```

   A circle pushes to the same branch, so push outside its hours, once the
   liaison confirms that none is open:

   ```sh
   unset GIT_SSH_COMMAND # as in step 1
   # the sparse clone has no submodules to recurse into
   git -C "$scratch/private" pull --ff-only --no-recurse-submodules
   # write the ledger lines
   git -C "$scratch/private" add '*/formulation-insights.carried' &&
       git -C "$scratch/private" commit -m 'Record what the insights pass did' &&
       git -C "$scratch/private" push &&
       rm -rf "$scratch"
   ```

   Where a command fails, keep scratch, which holds the lines not yet pushed,
   and get them pushed before you report. Where no line is new or changed, run
   only `rm -rf "$scratch"`.

8. **Report** to the liaison what was shown, what changed standing, what waits,
   and what went to the craft.

## After a change to an entry

A correction of a published entry, or a pass of one against the voice, reads
again each record that names its face, and in the same change rewords it or
sets it aside as not held. When the Map moves, run `target/bin/site check` and
read again each record whose home moved. Neither needs a private file. New words
in a record are read by a second reader and approved by the liaison before they
land. From the repository's root, find the records that name a face, by its
directory, or a station, by its slug:

```sh
grep -rliw ember site/insights/
```

Words can name a face in ways a search misses, so after a change to an entry
also read the `statement`, `text`, `test`, and `not_held.text` of every other
record, those not held too.
