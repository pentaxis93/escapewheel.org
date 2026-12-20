Each face of the Wheel is a watch face for Wear OS, made in Pujie's app for
watch faces. Pujie keeps a
[public library](https://pujie.io/watch-face-library), and the library is
the way a face reaches a watch of one's own. The faces of the Wheel are
in the library under their maker's name there, pentaxis93. In Pujie's
app, a search of the library for that name leads to the maker's profile,
which lists every face, and a search for a face's own name finds that
face. How a face is chosen there and taken to a watch is the app's own to
say.

A face reaches a watch as a Watch Face Push package, which Pujie's app
builds and Pujie signs, and which the watch receives from that app. The
package bears Pujie's signature, so the site offers none and the repository
keeps none. The repository keeps each face's design whole: its code and
images, unpacked from the package copied off the watch, and that package's
SHA-256, the record that they are what the watch ran.

A package is a face and nothing else. It holds the face's Watch Face Format
code, its images, and any font it sets. It holds no program, and it declares
no permission. What a face reads, it reads through the watch's own system,
which may ask its wearer before it gives a reading. Each face's place below
says what its code reads.
