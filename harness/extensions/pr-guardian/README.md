# PR Guardian

Gates `gh pr create` and `gh pr edit` commands, showing the
formatted PR description (title + body) for your review before
execution.

## What It Does

When the agent runs a `gh pr create` or `gh pr edit --body`
command, PR Guardian intercepts it. The `pr` guard redirects by
default: the command runs and the title and body appear in the
transcript. Switched to block (`/guards pr block`), it presents
the content in a review gate with four options:

- **Approve**: execute the command as-is (or with edits).
- **Edit**: open an inline editor to modify the title and body.
- **Steer**: provide feedback and send the agent back to revise.
- **Reject**: block execution entirely.

The `sections`, `titles`, `prose` and `host` form guards refuse a
body, title or host that breaks the convention, whatever mode
`pr` is in. See
[guard-policy-workflow](../guard-policy-workflow/README.md).
The `sections` guard holds a body to its headings and to its
shape: the word, sentence, code-span and bullet limits the
`github-pr-format` skill sets for each section.

## Our Council First

The `council-first` guard refuses a shell `gh pr` that puts a
change in front of people: `gh pr create` without `--draft` or
with `--reviewer`, `gh pr ready`, and `gh pr edit --add-reviewer`.
Its refusal names the `review_offer` action that makes the same
move, which goes ahead once a council of ours has read one of
the change's own commits, or was started on it within two hours. A draft with no reviewers,
`gh pr ready --undo`, `gh pr create --web` or `--dry-run`, and
every other `gh pr` pass through.

It reads flags as gh does, so `--draft=false` is no draft and
`-fdr evan` asks a reviewer, and it sees through `timeout`,
`env` and the like. A `gh pr` in a subshell or control flow is
asked for in a simpler form, so that none the guard holds runs
unread inside it. Such a line runs where it asks nobody: each
command on it is a `gh pr` that only reads (`view`, `list`,
`diff`, `checks`, `status`), a `gh` of another kind, or one
of a short list that runs nothing it is given (`jq`, `grep`,
`head`, `echo` and the like). A shell, `eval`, `xargs` or a
variable where a word should be is still asked for in a simple
form.

A line in such a shape whose every `gh` stands where a command
starts, between the line's `;`, `&&`, `||`, `|` and line ends,
is read as a line in a simple form is, whatever stands beside
it: a loop that waits on a file, a `cd`, a `git`. A `gh pr
ready` in a loop is then refused by name, and a `gh` that only
reads runs. Not read that way: a `gh` inside a group or behind
a variable; a `gh pr create` or `gh pr edit`, whose title and
description the pr guard reads only in a simple form; and a
line with a comment, a function, a backslash outside its
quotes, or a program that is a quoted word or a variable.

What a command substitution holds is read as a line of its own,
in a double-quoted word as outside one, since the shell runs it
either way. So `url="$(gh pr create --fill)"` and
`gh pr view "$(gh pr ready 2)"` are refused by name, and
`h=$(gh pr view 12 --json headRefOid -q .headRefOid); git log -1 $h`
runs. A bare substitution may stand after the verb of a `gh pr`
that only reads, as `gh pr view $(git branch --show-current)`;
ahead of the verb, or among the words of any other `gh pr`, it
is asked for in a simple form, since what it gives is split into
words gh may read as the verb or as flags. The words a heredoc's
opening line holds after its delimiter are read as well. Not
read: a substitution in a heredoc's body; a double-quoted one
that gives gh a flag, as `gh pr edit 12 "$(cat flag)"`; one in a
double-quoted word that holds a `case` whose pattern closes a
bracket it never opened, on a line in a simple form; and bash
5.3's `${ ...; }`.

The refusal of a line for its shape names this guard and says
why it can't read `gh` there, quoting the command, so the `gh`
can be given a call of its own. It doesn't read
`gh api` calls, a command quoted for another shell
(`bash -c '...'`), or gh aliases. It runs before the description panel, so nobody reads
a description for a create it then refuses.

## The Audit After Publishing

A form guard switched to off or redirect, or one that relents on
a repeat, lets a description through that breaks its shape. So once a
`gh pr create` or `gh pr edit` has run, the guardian reads the
description it published and, when it is out of shape, tells the
agent in the same run to fix it with `review_offer edit`. It never
blocks, since the command has already run, which is why it works
in every guard mode. Each description's problems are said once.
`gh api` calls that write a body are not read.

## Supported Command Formats

- `gh pr create --title "..." --body-file - <<'EOF'...EOF`
- `gh pr create --title "..." --body "..."`
- `gh pr edit N --title "..." --body-file - <<'EOF'...EOF`
- `gh pr edit N --body "..."`

A title-only edit (e.g., `gh pr edit N --title "..."`) is gated
on its title. Commands with neither a body nor a title (e.g.,
`gh pr edit --add-label`), and bodyless creates, pass through
without a gate.
