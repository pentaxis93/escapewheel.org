// On the home page a listener can move from one working to the next.
// Pause the previous song where it was left.
const songs = document.querySelectorAll(".latest audio, .workings audio");
for (const song of songs) {
  song.addEventListener("play", () => {
    if (song.paused) return;
    for (const other of songs) {
      if (other !== song && !other.paused) other.pause();
    }
  });
}
