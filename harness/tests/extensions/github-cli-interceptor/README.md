# GitHub CLI Interceptor Tests

The tests of `extensions/github-cli-interceptor`, driven through the
tool call it hears. The rules it applies are tested where they live,
in `tests/core/github-cli/`.

- `fault-road.test.ts`: the one merge the shell lets through, which
  `review_offer merge` was making in the session when it failed: once,
  within five minutes of the failure, only on the tool's own word, and
  said taken only where its command ends clean.
