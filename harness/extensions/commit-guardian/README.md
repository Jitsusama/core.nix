# Commit Guardian Extension

Intercepts `git commit` commands and shows the commit message
with its validation marks (subject length, body wrap,
conventional format).

## What It Does

The `commit` guard reports by default: the commit runs, and the
message and its marks appear in the transcript. Switched to
block (`/guards commit block`), every commit opens a gate where
you can approve, edit, steer or reject it.

Before that, three guards read the commit:

- `public-commit` reads a commit bound for a remote its machine
  says is public against the list the machine tells for such
  commits, in the `publicCommits` key of its config's `workplace`
  section: patterns for the lines of its message and the lines it
  adds, and for the paths it adds or changes, and weighed rules,
  which refuse a line where the value their pattern takes is as
  mixed as a key is and holds none of the words the rule lets a
  made-up value pass by, as a guard's secret scan judges one. A match
  refuses the commit, naming the rule and the line or path, since
  after a push
  it is mended only by rewording commits already signed. A commit
  that stages as it is made has every change in the tree read, and
  every commit a call makes is read. One that concludes a merge of
  a commit a public remote already holds, by the branches the tree
  keeps of that remote, is read for what the join writes or
  changes: a line or a path that stands unchanged in the tree taken
  in is that tree's own, and is not read. A merge it can't judge so
  is read as any commit is. Those branches are the tree's own
  record, which a command run there can write, so this is no proof
  the remote holds them. Its folder is the session's, moved by each
  `cd` before it and each `git -C` it carries; one written with a
  tilde, or with a variable the call set to plain words before the
  commit by a command of its own, as `T=/work/tree; cd "$T" && git
  commit` does, is read as the shell fills it, and one written with
  any other variable or a substitution is not followed
  (`lib/command/variables.ts` says which are sure). A read git
  refuses, or a
  folder that isn't there, refuses the commit too, naming the read:
  a commit half read is not made. Its reads start no file monitor,
  and what a commit takes is read only where no fenced command
  could have written what git runs. No mode lifts it; a machine that tells no list never has it fire,
  and `work record` asks the same reading.
  `lib/internal/workplace/public-commits.ts` has the list's shape.
- `commit-verification` asks the verification workflow, at the
  moment of the commit, whether the tree the commit lands in has
  errors; it checks again rather than remembering. The commit is
  made, and its result names each problem, so a red build is not
  committed unheard. Until 2026-12-08 it refused the commit once
  and let the same commit through when sent again, which held a
  commit the person asked for until a second word.
  `/guards commit-verification block` refuses while the errors
  stand, and `off` stops it checking at all.
- `prose` refuses a message that breaks the prose standard, once.

See [guard-policy-workflow](../guard-policy-workflow/README.md)
for modes and how to set them.
