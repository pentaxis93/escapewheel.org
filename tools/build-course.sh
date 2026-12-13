#!/bin/sh
# Build the course tool remotely or locally, then run the fetched binary here.

set -eu
if [ "$#" -ne 1 ] || [ "$1" != course-author ]; then
	echo "usage: sh tools/build-course.sh course-author" >&2
	exit 2
fi
cargo build --locked --release -p course --bin "$1" --features author
mkdir -p target/bin
if [ -x "target/release/$1" ]; then
	cp "target/release/$1" "target/bin/$1"
else
	client=$(readlink -f "$(command -v cargo)")
	"$client" fetch "target/release/$1" "target/bin/$1"
fi
status=0
"target/bin/$1" >/dev/null 2>&1 || status=$?
[ "$status" -eq 2 ]
echo "target/bin/$1"
