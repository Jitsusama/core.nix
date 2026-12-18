# Job Test Helpers

What the jobs' tests share.

- **`calls.ts`**: a job host that records what it is asked to hold,
  a call that runs until it is told to end, what a call answered, and
  how long a call waits before it moves, for the tests of a call moved
  to the background.
