// How long the keys stay in a window before he counts as having been at
// it, read for the starts he was shown (StartsLeft.qml). What a session
// asks him is brought back by no being there: only what it asks being
// new does (WantsLeft.js).
.pragma library

// That long, in milliseconds: the pointer crossing a window gives it the
// keys here, and so does each column a walk passes, for less than this.
const STAYED = 3000;
