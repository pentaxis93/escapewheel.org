# Working placement evidence

## The reading of the graph

The circle reads the whole destination TOML files to see the concepts and
images of each destination. This proof ran on December 16, 2026, from
`931a29820076547c21d0ceaad6da2d42656cc80d`.

### Domain files

The site's domain loader sets `layers.toml` and `apart.toml` aside. The
two commands listed the same five domain files.

```console
$ ls site/wheel/ | grep -v -E '^(layers|apart)\.toml$' | grep '\.toml$'
0-hub.toml
1-east.toml
2-south.toml
3-west.toml
4-north.toml
$ ls site/wheel/[0-9]*-*.toml
site/wheel/0-hub.toml
site/wheel/1-east.toml
site/wheel/2-south.toml
site/wheel/3-west.toml
site/wheel/4-north.toml
```

### Destination files and glossary

The destination read printed 21 entries, five domain files, and
`site/copy/philosophy.toml`. The glossary read printed one name and one
`lineage` or `own` line per term. A TOML parse checked those keys in
each term and found none of them in its source tables.

```console
$ tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml | wc -c
55350
$ tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml | grep -c '^==> '
27
$ grep -c '^\[\[term\]\]' site/glossary.toml
154
$ grep -c -E '^name = ' site/glossary.toml
154
$ grep -c -E '^(lineage|own) = ' site/glossary.toml
154
$ grep -E '^(name|lineage|own) = ' site/glossary.toml | wc -c
5851
```

### Scratch readback

A scratch archive held a multiline `concepts` list and a one-line
`images` list in the Isobar entry and in the Hub's Banishing station.
The whole-file command printed both lists through their closing
brackets. The one-file command printed the entry's path header.

```console
$ tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml | grep -A4 -E '^concepts = \['
concepts = [
  "Banishing",
  "Solve",
]
images = ["A test image."]
--
concepts = [
  "Banishing",
]
images = ["A clear place for the work to begin."]
text = '''
$ tail -v -n +1 -- entries/0-isobar/entry.toml | head -n 1
==> entries/0-isobar/entry.toml <==
```

`sh tools/build-tool.sh site` built the site tool. From the scratch
archive, `"$repo/target/bin/site" check` exited 0. The unmodified tree
also printed the 16 operation-reference notices. The scratch entry's
chosen concepts produced the lineage notice.

```text
site check: notice: site/wheel/0-hub.toml: set 3 (Clearing, by solve): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 4 (Charging, by the five vāyus): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 5 (Clearing, by the vimokkhamukha): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 6 (Charging, by the iddhipāda): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 7 (Clearing, by the Stoics' calm): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 8 (Charging, by tonos): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 9 (Clearing, by takhliya): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 10 (Charging, by taḥliya): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 11 (Clearing, by abandoning the nīvaraṇa): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 12 (Charging, by the bala): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 13 (Clearing, by madhya): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 14 (Charging, by spanda): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 15 (Clearing, by the three veils of negative existence): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 16 (Charging, by tzimtzum and inflow): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 17 (Clearing, by wu): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 18 (Charging, by sanbao): operation has no reference
site check: notice: entries/0-isobar/entry.toml: lineage tags {"chaos-magic", "spare"} differ from concept lineages {"alchemy", "thelema"}
site check: 21 entries, every rule holds
```
