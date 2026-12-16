# Line Needs Workflow Tests

The tests of `extensions/line-needs-workflow`, which sends a line the
person types as a need on the mesh where it asks beyond its session's
mission.

- **`carry.test.ts`**: one line's road, with every port a stand-in.
  It opens with the seeded case: a line typed to a session about one
  thing that asks how the system of cells should work goes out as a
  need whose words are the person's byte for byte, is counted by its
  sum, and the session is told where it went. After it come a line
  within the mission, the lines never read for a need, a line no model
  could judge, a line that asks beyond and goes nowhere, and the most
  one session sends in an hour.
- **`judge.test.ts`**: the two models: which is asked, that both must
  say a line asks beyond, and that a model that fails or answers in
  another's place leaves the line unjudged.
- **`mission.test.ts`**: what a line is judged against, read from a
  quest's README on disk and from a session's log.
- **`settings.test.ts`**: which sessions' lines may be carried, by
  realm and by room, and the section of the config that says so.
- **`index.test.ts`**: the wiring, driven through pi's events with the
  model call stood in for: the session's own quest, address and model
  reach the road, pi is answered before any model is, and a session's
  end waits on a road under way.
