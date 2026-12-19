Each face of the Wheel is a watch face for Wear OS, made in Pujie's app for
watch faces. Pujie keeps a
[public library](https://pujie.io/watch-face-library), and the library is
the way a face reaches a watch of one's own. No face of the Wheel is in
the library yet. Each face's place below links its page there once it
has one, as its entry does. How a face is taken from the library to a
watch is the library's own to say.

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
