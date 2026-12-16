#!/bin/sh
# Build the course tool remotely or locally, then run the fetched binary here.

set -eu
if [ "$#" -ne 1 ]; then
	echo "usage: sh tools/build-course.sh {course|course-author|course-db-test|course-fixture}" >&2
	exit 2
fi
binary=$1
shift
case "$binary" in
	course) set -- --no-default-features ;;
	course-author) set -- --features author ;;
	course-db-test) set -- --features db-test ;;
	course-fixture) set -- --features fixtures ;;
	*)
		echo "usage: sh tools/build-course.sh {course|course-author|course-db-test|course-fixture}" >&2
		exit 2
		;;
esac
cargo build --locked --release -p course --bin "$binary" "$@"
mkdir -p target/bin
if [ -x "target/release/$binary" ]; then
	cp "target/release/$binary" "target/bin/$binary"
else
	client=$(readlink -f "$(command -v cargo)")
	"$client" fetch "target/release/$binary" "target/bin/$binary"
fi
status=0
"target/bin/$binary" >/dev/null 2>&1 || status=$?
[ "$status" -eq 2 ]
echo "target/bin/$binary"
