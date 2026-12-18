# Crash Record Workflow Tests

The tests of `extensions/crash-record-workflow` that load the extension
whole, as plain pi does, or one of its watches alone.

- **`calls-out.test.ts`**: a pi that ends for want of work with a tool
  call out says which on stderr and in its session's log and ends with
  status 70; it says nothing once every call has ended, keeps a status
  set before it, and leaves no listener once its session has ended.

- **`carries-on.test.ts`**: a held pi names the command that carries its
  record on. It opens with the seeded case: a pi begun again under the
  same hold carries on its record and says its seed no second time.
  After it come a start on a record before any run, a sprout's first
  pi, whose hold is asked for and named nothing, and a pi whose record
  is not yet written.
