# Song upload implementation plan

**Goal.** Leave a smaller timer job that sends each approved song once.

1. In `tools/song-release/src/working.rs`, verify the regular file's
   bytes against its recorded SHA-256. In `tests/reading.rs`, show that
   replacement bytes of the same length are refused for both inputs.
2. In `tools/song-release/src/ledger.rs`, read the earlier ledger and
   write one record per entry with its current state and notice. In
   `src/run.rs`, save the pending record before sending a complete video.
   Check pending records first using both description closings. With no
   single public match, park and notify. Prove recovery and migration with
   synthetic ledgers in `tests/doubt.rs` and `tests/ledger.rs`.
3. Trim `src/google.rs`, `src/frame.rs`, and `src/main.rs` to the remaining
   operations. Use a library for the loopback HTTP and OAuth machinery in
   `src/authorize.rs`. Keep the actual FFmpeg proof and the loopback
   grant and wire tests.
4. Update `docs/song-release.md` and ADR 0023 with the handoff and
   rollback procedure. Run the song crate tests and `bin/check` under the
   site's run lock. Have another model family hold the elegance gate and
   review the patch before it merges.
