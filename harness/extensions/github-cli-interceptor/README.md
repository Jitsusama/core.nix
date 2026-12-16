# GitHub CLI Interceptor

Enforces the `github-cli-convention` skill's formatting
rules. Blocks gh pr/issue commands whose inline body the
shell would mangle, and says the form to use instead. It also
sends a merge typed in the shell to `review_offer merge`.

These refusals belong to the `github-cli` guard, a redirect that
blocks by default. See
[guard-policy-workflow](../guard-policy-workflow/README.md).

## What It Catches

- `gh pr/issue create/edit` with `--body` instead of
  `--body-file -` with heredoc
- `gh pr/issue create/edit` with `--body-file -` but no
  heredoc to feed it (would hang waiting for stdin)
- `gh pr/issue create/edit` with an unquoted heredoc
  delimiter (`<<EOF` instead of `<<'EOF'`), which allows
  shell variable expansion to corrupt the body
- `gh pr merge`, auto-merge included, and `gh api` on a pull
  request's merge path or with a mutation that merges, on
  github.com: a session merges its own change without asking and
  the person is told after by the landing `review_offer merge`
  says, with what changed for them and what undoes it. A merge
  typed here says none, and passes the head guard and the
  repository's merge gate besides
- `gh pr merge --delete-branch` on any host, which permanently
  closes every open pull request based on the branch

## What It Allows

- `gh pr/issue create/edit` with `--body-file -` and a
  quoted heredoc (`<<'EOF'`)
- `gh pr/issue create/edit` with `--body-file <path>`: the
  file is read for the content gates and sent from a copy
  that ends with the attribution footer
- `gh pr/issue create` or `edit` with labels, assignees,
  projects or milestones (reviewers are the council-first
  guard's to turn down)
- `gh pr/issue create` with structural flags (`--base`,
  `--head`, `--draft`, `--repo`)
- a merge on a host other than github.com, which `review_offer`
  doesn't reach, where the command names the host itself:
  `GH_HOST=HOST` before `gh`, `--hostname`, a `--repo` written
  `HOST/OWNER/REPO` or the pull request's URL; and
  `gh pr merge --disable-auto`, which merges nothing
- the one merge `review_offer merge` was making in this session
  when it failed, as a fault and not a refusal, typed as that
  tool's answer writes it: `gh pr merge` of the pull request by
  its page on github.com, with `--match-head-commit` and the head
  the tool's merge was held to, and at most `--merge`, `--squash`
  or `--rebase` beside. Once, within five minutes of the failure:
  letting it through spends it, whatever comes of the command, a
  merge typed later is sent back to the tool, and a merge that
  fails in the tool again opens it again. It is said taken, which
  marks the landing as the tool's fault, only where the command
  ends clean. Any other flag, `--admin`
  and `--auto` among them, is refused as any merge is, and the
  refusal names the command
