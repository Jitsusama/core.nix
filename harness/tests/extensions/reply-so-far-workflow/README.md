# Reply So Far Workflow Tests

The tests of `extensions/reply-so-far-workflow`, a session's keeping
of the message its model is writing for whoever follows its log.

- **`kept.test.ts`**: the keeping driven through pi's events, over a
  real folder and a clock the test holds. A session nobody follows
  writes nothing. A followed one writes its message whole, at most
  once a second, and only touches the file where nothing changed. It
  takes the file away when the message lands, when a run is stopped
  or settles and when the session ends, clears what an earlier run
  left as it starts, and carries on where it can't write.
