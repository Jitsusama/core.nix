# Firings Workflow Tests

The tests of `extensions/firings-workflow`, the count of how often a
mechanism fired beside how often its condition held.

- **`warmer.test.ts`**: the cache warmer's count, driven through pi's
  events with the clock moved by hand. It opens with the seeded
  cases: an hour's session that rests an hour is warmed and counted
  as fired, and a machine whose requests ask for five minutes is
  never warmed and says so once. After them come which rests are
  counted and which are not, and that the count writes no entry,
  sends no message, changes no request and breaks no turn where its
  file or the session's log can't be read.
- **`classifier.test.ts`**: the compaction classifier's count, driven
  through pi's event for a compaction applied. Its seeded cases are
  a machine whose compactions have no classifier, which says so
  once, and a compaction that had one, which ends the silence. After
  them come which compactions are counted, that two lines counted in
  one moment are both kept, and that pi is answered before anything
  is kept and without waiting on the desktop.
- **`line-need.test.ts`**: the counts of the lines the person types,
  said on the bus as `line-needs-workflow` says them: each is kept
  by its sum, lines that ask beyond and keep going nowhere are said
  once, and so are lines that go unjudged.
