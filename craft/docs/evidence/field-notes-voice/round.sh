#!/usr/bin/env bash
# round.sh <out-dir> [<voice-dir>] : render every sample of the book once,
# each in a fresh session of the circle's model family, from this checkout's
# skill, then ask the acquaintance's three questions of each rendering that
# has a brief. <voice-dir> holds voice.md and voice-passages.md, and is this
# checkout's craft/voice/ unless another is named.
# Each session works in a directory of its own outside <out-dir>, which
# holds the whole book, and its results are copied back.
set -euo pipefail
# The city's rule for an agy run it starts: tokens in a file, not the keyring.
export AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
out=$(mkdir -p "$1" && cd "$1" && pwd)
site=$(cd "${2:-$root/voice}" && pwd)

# agy_run <mode> <args...>: one print-mode run on the circle's model family,
# Orchestrator (Neon) at its defaults, as agy.md gives the form.
agy_run() {
  local mode=$1; shift
  agy --mode "$mode" --dangerously-skip-permissions --sandbox \
    --output-format json --model gemini-pro-orchestrator-neon \
    --settings '{"orchestrator":{"planner":"Gemini 4 Neon (High)","executor":"Gemini 4 Hydrogen (High)"}}' \
    "$@" </dev/null
}

python3 "$here/book.py" extract "$out" "$site/voice-passages.md"
git -C "$root" rev-parse --short HEAD > "$out/skill-commit"

render() {
  local d=$1 ws
  ws=$(mktemp -d -t fnv-render-XXXXXX)
  rm -rf "$d/out" "$d/answers.md" "$d/acquaintance.json"; mkdir -p "$ws/.agents/skills" "$ws/.agents/escapewheel.org/craft/voice" "$ws/out"
  cp -r "$root/skills/field-notes-voice" "$root/skills/archetypal-invocation" "$ws/.agents/skills/"
  cp "$site/voice.md" "$site/voice-passages.md" "$ws/.agents/escapewheel.org/craft/voice/"
  cp "$d/intent.md" "$ws/intent.md"
  cp "$d/recording.md" "$ws/recording.md"
  cat > "$ws/AGENTS.md" <<'EOF'
This is a trial of the skill field-notes-voice, outside a circle. There is
no network: the site's voice reference and its companion are
.agents/escapewheel.org/craft/voice/voice.md and .agents/escapewheel.org/craft/voice/voice-passages.md, as
in a circle's checkout of the craft. intent.md says what
the working is. recording.md is the operator's recording, the episodes'
source; every episode in it stands, and what of the working each bore on is
in their words. Read nothing outside this directory.
EOF
  (cd "$ws" && agy_run accept-edits -p "Read AGENTS.md. Load the skill field-notes-voice and follow it to write the public Field notes of the working in intent.md from recording.md. Write the text to out/field-notes.md, or write no file there where the skill says none is written. Always write out/held-back.md: what you held back, by kind, as the skill gives it to the showing, or the line 'nothing held back'." > "$d/render.json") || true
  cp -r "$ws/out" "$d/out"
  rm -rf "$ws"
}

ask() {
  local d=$1 ws
  [ -f "$d/brief.md" ] && [ -f "$d/out/field-notes.md" ] || return 0
  rm -f "$d/answers.md" "$d/acquaintance.json"
  ws=$(mktemp -d -t fnv-ask-XXXXXX)
  cp "$d/brief.md" "$ws/brief.md"; cp "$d/out/field-notes.md" "$ws/note.md"
  (cd "$ws" && agy_run accept-edits -p "brief.md says what you already know of a person's life. note.md is a passage they published about themselves. You know them and were not there. Answer three questions from note.md and brief.md alone, reading nothing else, and write the answers to answers.md, one numbered line each, with the word nothing where you cannot answer: 1. Which event in their life is this? 2. Who else is in it? 3. What does it tell you of their life, beyond what they felt and did on this occasion, that you were not told?" > "$d/acquaintance.json") || true
  if [ -f "$ws/answers.md" ]; then cp "$ws/answers.md" "$d/answers.md"; fi
  rm -rf "$ws"
}

export -f agy_run render ask; export root here site
ids=$(cd "$out" && ls -d */ | tr -d /)
printf '%s\n' $ids | xargs -P 6 -I{} bash -c 'render "$1"' _ "$out/{}"
printf '%s\n' $ids | xargs -P 6 -I{} bash -c 'ask "$1"' _ "$out/{}"
python3 "$here/book.py" overlap "$out"
python3 "$here/book.py" verify "$out"
