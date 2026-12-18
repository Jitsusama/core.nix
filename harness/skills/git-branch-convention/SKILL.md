---
name: git-branch-convention
description: >
  Branch naming, creation and safe transitions. Use when
  creating a branch, switching branches, moving commits
  between branches or starting new work.
---

# Branch Management

## Naming

- Format: `username/short-description`
- Keep total length under 40 characters
- Lowercase, hyphens between words
- Be specific: `username/oauth-refresh` not `username/fix`

The `username` prefix is the person's own on that remote,
and a name that is theirs on one remote may be other
people's on another. Where the repository's guide or its own
convention skill says what the prefix is, take it from there.
On GitHub, where neither says, it is the authenticated user's
login:
`gh api user --jq .login | tr '[:upper:]' '[:lower:]'`.
Do not copy it from an example, infer it from existing
branches or ask.

## Name Conflicts

When a branch name already exists, add specificity instead of
appending numbers:

- `oauth` taken → `oauth-refresh` (narrow the scope)
- `fix-leak` taken → `parser-memory-leak` (add the component)
- `api-fix` taken → `api-auth-fix` (add the area)

If the existing branch is doing the same work, ask whether
to use it instead of creating a new one.

## Before Creating

Assess the situation first:

- Is the working directory clean? Stash if dirty.
- Are there unpushed commits? They may need to move.
- What's the right base: main, a release branch, another
  feature branch?
- Is the current branch in a detached HEAD state?

## Safe Transitions

When moving work to a new branch:

1. Create the new branch from the current HEAD.
2. Push the new branch.
3. Return to the original branch.
4. Reset the original to its remote tracking branch.
5. Switch back to the new branch.

If stashed changes conflict when restoring, don't force it;
flag the conflict for manual resolution.

## What Not to Do

- Don't create branches from stale bases without pulling first.
- Don't leave the person on a detached HEAD.
- Don't lose commits; always verify after moving work.
- Don't force-push without discussion.
