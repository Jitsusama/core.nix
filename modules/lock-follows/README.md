# lock-follows

Opens a pull request, every 15 minutes, moving core's lock on each followed input
(mycelium by default) to the commit its upstream's green branch names, the newest whose
checks all passed; it opens it ready for the merge train, which lands it with no person
reading it, and opens no other while one of its own is open ready. It never merges itself.
