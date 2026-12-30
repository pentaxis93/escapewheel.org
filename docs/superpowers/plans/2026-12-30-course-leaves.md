# Guided Practice removal plan

The [design](../specs/2026-12-30-course-leaves-design.md) defines the checkout
that the next course designer needs and the site that visitors use today.

1. Check live offer, reading, and Statistics routes against the deployment.
   Compare the course code on canonical `main` with the scope of the archive.
   Push `guided-practice-archive`, read it back from the forge, and record its
   commit with the deferred redesign.
2. Remove `tools/course/`, its workspace membership, the course build and
   database scripts, and its browser and counts fixtures. Update `Cargo.lock`
   with the remaining workspace dependencies. Keep the public counts fixture
   and the regular site browser checks.
3. Remove the dormant course settings, offer renderer, course Statistics rows,
   and the course-only tests. Keep The First Turn's checkout confinement and
   the public render, link, and counts checks. Record the new decision alongside
   the original architecture record and remove the retired operating guides.
4. Run `bin/check` under the site lock. Compare a full render from the candidate
   with a full render from its base, and account for any changed bytes. Verify
   that the forge holds the archive before merging the reviewed patch.
