# Guided Practice leaves main

The operator decided on December 24, 2026 to design Guided Practice anew. The
first implementation belongs under a tag because it may inform that design,
and carrying it on `main` adds work to every full check and change to the
Wheel. This replaces the December 16 decision to keep the merged code on
`main`. The course stays deferred until the Wheel has evolved further and a
mailing list has grown. The First Turn is the Wheel's first paid offer.

The archive is one canonical `main` commit after the Map switch. It holds the
course service, authoring tool, site integration, checks, and operating guides
together. The tag and commit are recorded with the work to bring the course
back before the removal merges.

The published practice, The First Turn, and public Statistics remain available
as before. The member service, dormant offer and course Statistics support,
and their build and tests leave the working tree. Verify the lack of a live
course offer or member service before merging, and compare the public output
against the same base with the course in place. Course deployment and counting
infrastructure belong to weforge-infra.
