#!/bin/sh
# Builds one of the repository's Rust tools and puts its binary in target/bin/.
# On Babbie, `cargo` is the city's compute client, which builds in a mirror
# of the tree on the compute host; the binary is fetched back from there, so
# that the tool runs on Babbie, beside the sitting's files, which never leave
# it. Elsewhere the binary is copied from target/release/.
#
# Usage, from the repository's root: sh tools/build-tool.sh <face-check|face-unpack|face-measure|tokens|site|song-release|song-map|starter-kit>

set -eu
[ $# -eq 1 ] || { echo "usage: sh tools/build-tool.sh <tool>" >&2; exit 2; }
cargo build --locked --release -p "$1"
mkdir -p target/bin
if [ -x "target/release/$1" ]; then
	cp "target/release/$1" "target/bin/$1"
else
	client=$(readlink -f "$(command -v cargo)")
	"$client" fetch "target/release/$1" "target/bin/$1"
fi
"target/bin/$1" > /dev/null 2>&1 || [ $? -eq 2 ]
echo "target/bin/$1"
