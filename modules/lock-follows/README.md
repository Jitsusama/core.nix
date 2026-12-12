# lock-follows

Opens a pull request, every 15 minutes, moving core's lock on each followed input
(none by default, and then nothing runs) to the commit its upstream's green branch names,
the newest whose checks all passed;
it opens it ready and opens no other while one of its own is open ready.
It is that pull request's writer, so it lands it: it runs the gate once at its head and
merges it once `merge-net ready` passes there, with no person reading it. A head whose gate
failed is marked beside the record (`gated/HEAD`) and gated again once that file is removed;
a gate that judged nothing is tried again on the next run: with no bound where no builder
answered or nowhere took it, and four times where its command couldn't be run or a signal
ended it, after which the head is marked as failed too. Each such run is counted as it
begins, so one the unit's stop ended is counted, and a VM test's are counted apart from the
gate's and from each other's.
