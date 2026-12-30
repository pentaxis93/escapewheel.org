# Evidence: each Escape Wheel song on YouTube (song-release)

## Summary

`song-release` uploads each live song of the Escape Wheel to the Escape
Wheel channel on YouTube once. A video carries its song's cover and
master, and it links to its entry. The
spec (`docs/superpowers/specs/2026-12-06-song-release-design.md` at commit `f012467843f1`) gives the
design, the plan (`docs/superpowers/plans/2026-12-06-song-release.md` at commit `fe313b54bcf9`) gives
the build, and [docs/song-release.md](../song-release.md) gives the
operations. The job has run on Babbie every ten minutes since 9 December
2026. Its first run put three songs on the channel, each public, with its
cover, its description whole, its link to its entry, and YouTube's label
for the AI declaration.

What follows takes each item of the spec's
How it is proven (`docs/superpowers/specs/2026-12-06-song-release-design.md` at commit `f012467843f1`, section `#how-it-is-proven`)
in turn and says where its proof is. The record closes with what the live
system answered otherwise than the build expected, and with the two
corrections this change makes for it.

## The checks

`bin/check` passes in escapewheel.org with the job's and the take tool's
tests. The crate came to `main` in commits `bbb3e2c` to `298c730`, and
its 175 tests run under `cargo test`. The take tool's tests are
`tools/test/test-take-release.sh`, from `c265fed`. On 9 December 2026,
`bin/check` passed on this change's tip.

The keeper's tests pass in sigil-workings, a private repository:
`node --test .agents/plugins/keeper/keep.test.mjs`. `keep_cover` came in
`9f521f5`. On 9 December 2026 at `ab2b435`, 19 tests passed and none
failed.

## The job

Tests run the job against a stand-in feed and a stand-in YouTube, typed
from Google's pages as they stood at the build. Each spec item has its
tests, named in the crate's `tests/` folder.

- **The match by the MP3's hash, with no working and with two:**
  `a_song_matches_the_one_working_of_its_hash`,
  `no_working_and_two_workings_both_wait_on_the_working`, and
  `a_song_with_no_working_or_with_two_waits_and_the_mayor_is_told_once`.
- **The feed's order reversed:**
  `the_feeds_order_reversed_is_publications_order_whatever_the_dates_say`.
- **The package held to the live entry:**
  `a_package_level_with_its_entry_passes`,
  `a_title_or_a_description_that_differs_waits_on_the_entry`, and
  `a_sung_language_on_a_wordless_song_or_none_on_a_song_with_lyrics_waits_on_the_entry`.
- **YouTube's limits, counted as the Video resource counts them:**
  `the_limits_are_youtubes`.
- **The ledger's atomic writes:** `a_write_leaves_one_file_and_no_temporary_one`,
  `a_write_that_cannot_finish_leaves_the_last_ledger`,
  `a_failed_rename_leaves_no_temporary_file`, and
  `a_second_lock_is_refused_while_the_first_is_held_and_given_after`.
- **A run killed during an upload:**
  `a_run_killed_at_any_call_loses_no_song_and_uploads_none_twice`, and
  `the_ledger_says_in_doubt_before_the_session_is_opened`.
- **A song in doubt, resolved by its session (200, 308, and 404):**
  `a_song_in_doubt_is_settled_where_its_session_is_whole`,
  `a_song_in_doubt_is_resumed_from_where_its_session_holds_it`, and
  `a_song_in_doubt_whose_session_is_gone_is_found_on_the_channel`. On the
  wire, `a_session_asked_is_whole_holds_some_holds_none_or_is_gone`.
- **And by the channel, found and not found:**
  `a_song_in_doubt_with_no_session_is_asked_of_the_channel`, and
  `a_song_in_doubt_whose_session_is_gone_and_is_not_on_the_channel_goes_up_anew`.
- **Two unresolved attempts parking a song:**
  `two_unresolved_attempts_park_a_song_and_the_mayor_is_told`.
- **A song not ready, with the songs after it going on:**
  `a_song_that_waits_does_not_hold_the_songs_after_it`.
- **A song that goes up private:**
  `a_song_that_goes_up_private_is_parked_and_the_mayor_told_and_not_the_liaison`.
- **A parked song and its unparking:**
  `a_parked_song_is_left_alone_until_it_is_unparked`,
  `unpark_of_a_song_with_a_video_has_the_liaison_hear_at_the_next_run_by_the_ledgers_title`,
  `unpark_of_a_song_without_one_takes_it_afresh`, and
  `unpark_of_a_song_that_is_not_parked_is_refused`.
- **The liaison told once of each song:**
  `a_live_song_goes_up_once_and_the_liaison_hears_once`, and
  `the_liaison_hears_in_the_run_that_settles_a_song_by_each_of_the_three_ways`.
- **The order of a backlog:** `a_backlog_goes_up_in_publications_order`.
- **An idle run that calls nothing:**
  `an_idle_run_reads_the_feed_and_calls_nothing_else`, and
  `an_idle_cli_run_does_not_read_the_grant_or_call_the_take_tool`.
- **The weekly renewal:**
  `the_grant_is_renewed_at_six_days_on_an_idle_run_and_on_a_first_run_and_not_before`.
- **A refused grant, which stops the run and mails once a day:**
  `a_refused_grant_ends_the_run_and_is_told_once_a_day`, and
  `no_grant_is_a_refused_grant`.
- **A passing failure told after a day:**
  `the_feed_failing_ends_the_run_and_is_told_once_after_a_day`, its
  siblings for the take, the listing, and the token's endpoint, and
  `a_passing_failure_that_passes_is_forgotten`.
- **`quotaExceeded` and `uploadLimitExceeded`:**
  `quota_exceeded_at_any_call_closes_youtube_until_eight_utc_and_mails_no_one`,
  and `the_upload_limit_stops_uploads_for_a_day_and_is_told_at_the_second_in_a_row_alone`.
- **A rotated refresh token written before use:**
  `a_rotated_refresh_token_is_on_disk_before_the_next_call`.
- **No secret in any mail, log, or ledger:**
  `no_secret_is_in_any_mail_line_or_ledger_and_no_session_in_a_mail_or_a_line`,
  and `no_error_and_no_line_holds_a_token_a_secret_a_session_or_a_request`.

## `authorize`

Tests run `authorize` against a stand-in Google, in `tests/authorize.rs`.

- **A scope left unticked is refused:**
  `a_scope_left_unticked_is_refused_and_named`, and
  `a_missing_or_empty_scope_names_both_permissions_left_unticked`.
- **The channel is shown:**
  `the_channel_is_shown_and_anything_but_yes_writes_nothing`, and
  `an_account_with_no_channel_is_refused`.
- **The file is written whole with its modes:**
  `the_grant_is_written_whole_at_mode_0600_in_a_folder_of_0700`, and
  `an_unanswered_or_invalid_token_answer_preserves_the_old_grant`.

The operator's grant, given by
[the grant's steps](../song-release.md#give-the-grant-from-oreb), was
verified on 8 December 2026, and the first run renewed it.

## The take tool

`tools/test/test-take-release.sh` proves that the take tool takes
`working.toml` and `release/`, one level under `workings/`, and no other
path. No other file's bytes reach the clone, and the tool refuses a folder
that is not empty. `what_was_taken_is_removed_when_the_run_ends_and_when_it_fails`
proves that the job removes what it took. The unit's `ExecStopPost` removes
it again under the job's lock. After the first run, the state folder held
no `take` folder.

## The frame

`song-release prove` makes covers and a master with ffmpeg, frames them,
and reads each result with ffprobe. It holds a frame of 1920 by 1080, the
cover whole at its center, black at the sides, and audio of the master's
length. `bin/check` runs it. On Babbie at 06:35Z on 9 December 2026, the
deployed `song-release prove` ran with the unit's own ffmpeg-headless
8.1.2. It exited 0, and each cover held: square at 600 by 600, wide at 800
by 300, and tall at 300 by 800.

The tests in `tests/frame.rs` need no ffmpeg. Among them are
`the_arguments_fit_the_cover_whole_and_pad_with_the_fill`,
`the_master_duration_bounds_the_looped_cover`,
`the_video_is_h264_yuv420p_for_a_still_at_24_frames`, and
`the_audio_is_aac_at_384_kbit_48_khz_and_two_channels`.

The first cover, After the Squall's, is 1024 by 1024, as the job's ffmpeg
read it. The other two covers are the same size.

## `keep_cover`

The keeper's tests in sigil-workings prove the following:

- `keep_cover` refuses another host, at any hop of a redirect: "a cover on
  another host is refused, and so is a redirect to one at the second hop".
- It refuses a file that is not a JPEG: "a cover that is not a JPEG is
  refused, and nothing is stored".
- It refuses a file above its ceiling: "a cover over its ceiling is
  refused, by its length and by its bytes".
- It keeps a cover by its hash: "a cover is kept whole under its hash, and
  its hash and size are answered".
- `keep_song` still refuses the cover's host: "keep_song refuses the
  cover's host, and keep_cover the audio's".

## The first run

On 9 December 2026, the job's settings were written and its drill's mail
reached the Mayor from a unit of the account at 06:25Z. Its first run
started at 06:25:54Z and ended at 06:27:25Z. Three songs were due, not
the one the plan expected. The entries of Marrow and Calx had gone live
with songs after the plan was written, and the backlog's covers came
before the first run. The three went up in Publication's order:

| Entry | Song | Video |
|---|---|---|
| [No 0 Isobar](https://escapewheel.org/entries/0-isobar/) | After the Squall | <https://www.youtube.com/watch?v=gOiJYiMce1U> |
| [No 1 Marrow](https://escapewheel.org/entries/1-marrow/) | Sun on the Hide | <https://www.youtube.com/watch?v=-gMDdF2as8o> |
| [No 2 Calx](https://escapewheel.org/entries/2-calx/) | White in the Kiln | <https://www.youtube.com/watch?v=i7jEeyL71Z0> |

After the Squall is on the channel, public, in the category Music. It is
1920 by 1080 at 24 frames a second, H.264 with AAC stereo, and 84 seconds
long, the master's length. Its thumbnail shows the cover whole, centered,
on black. Its title is the song's. Its description holds the credit, the
lyrics whole, and the closing line, whose address links to the entry. Its
watch page shows YouTube's label: "How this was made: Sounds or visuals
were altered or fully generated." The other two are the same in form, at
their masters' lengths.

The liaison had one mail for each song, and the ledger holds each song as
uploaded with its video's id. The next run, at 06:30Z, read the feed and
did nothing else. `song-release channel` printed the three entries with
their videos.

Every moment the run wrote, each attempt's time and each liaison's mail,
is the run's start, 06:25:54Z, not the moment of the act. No check reads
those moments more finely than that.

## What the live system answered otherwise

**The live API.** Its answers held every field the job reads as the typed
fixtures hold them, so nothing in the crate was mended:

- The token's answer adds a `scope` field, which the job does not read.
- A video's status is read without `containsSyntheticMedia`. The job does
  not read it, and the label shows on the watch page.

**The mail's sender.** The plan named this as a question that might come
back from the first run. The settings' sender was `song-release`, and `gc
mail send` refused it as no session's. gc takes as sender `human`,
`controller`, an open session, or a configured named session. On 9
December 2026 (06:24Z), the Mayor decided that the sender is `controller`.
Their reason: Gas City keeps that name for its own machinery, and the
WeForge pack's orders, which run in no session, send as `controller` for
the same reason. The job is machinery, so `controller` names no session in
its stead. A named session made only to own a sender would run a session
for nothing. The job's subjects already open with `song-release`, so a
reader knows what sent each mail. This change sets `from = "controller"`
in [docs/song-release.md](../song-release.md#settings), where the example
had `song-release`.

**The check's ffmpeg.** The plan has `tools/song-release/ffmpeg-pin` name
the commit of nixpkgs that Babbie's configuration is locked to. It named
`4fe25e12`, a nixpkgs that the configuration locks only for one of its
inputs, which gives ffmpeg-headless 9.0.2. The configuration's own
nixpkgs is `7993f34`, which gives the 8.1.2 the unit runs. Their store
paths were compared. This change sets the pin to `7993f34`, so that
`bin/check` proves the frame against the ffmpeg the job runs. At this
change's tip, `bin/check` took ffmpeg by Nix at that pin, and all three of
`prove`'s covers held.
