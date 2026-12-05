# lock-follows

Opens a pull request, every 15 minutes, moving core's lock on each followed input
(mycelium by default) to the commit its upstream's green branch names, the newest whose
checks all passed; it opens it ready for the merge train, and never merges.
