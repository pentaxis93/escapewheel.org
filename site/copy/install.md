Each face of the Wheel is a watch face for Wear OS, made in Pujie's app for
watch faces. Pujie keeps a
[public library](https://pujie.io/watch-face-library), and the library is
the way a face reaches a watch of one's own. The faces of the Wheel are
in the library under their maker's name there, pentaxis93. In Pujie's
app, a search of the library for that name leads to the maker's profile,
which lists every face, and a search for a face's own name finds that
face. How a face is chosen there and taken to a watch is the app's own to
say.

The repository keeps each face's package as its record: the file copied off
the watch, byte for byte, named below by its SHA-256. It is a Watch Face
Push package, which Pujie's app built and Pujie signed, and which a watch
receives from that app. Whether one can be put on a watch by hand has not
been tested, and no steps for it are given here.

A package is a face and nothing else. It holds the face's Watch Face Format
code, its images, and any font it sets. It holds no program, and it declares
no permission. What a face reads, it reads through the watch's own system,
which may ask its wearer before it gives a reading. Each face's place below
says what its code reads.
