# History Guardian Extension

Intercepts git commands that rewrite history or discard work,
as two guards, one per severity. Each segment of a chained
command is judged on its own, and text inside quotes (a commit
message, say) is never mistaken for a command.

## What It Does

- `history` covers what the reflog can undo: `git rebase`,
  `git stash drop` and `git push --force-with-lease`. It
  reports by default, so the command runs and a note appears
  in the transcript. In block mode it asks first.
- `history-destructive` covers what cannot be undone:
  `git reset --hard`, `git clean -f`, a bare `git push --force`,
  `git branch -D` and `git checkout -- .`. It never asks.
  - A bare `--force` push is rewritten to `--force-with-lease`
    and run, with a note saying so.
  - A hard reset, a checkout of every path, a forced branch
    delete and a forced clean run by default, each behind a
    step that keeps what it throws away. See
    [A Copy Kept First](#a-copy-kept-first).
  - A request for shallow history is refused even in a lone
    tree. A fetch in one linked tree cuts history for all of
    them, and a lone checkout can become a shared one. The
    guard reads explicit depth and shallow options on `git fetch`,
    `fetch-pack`, `pull`, `clone` and `submodule update`, not
    aliases, scripts or flags expanded from variables. A fetch
    of a named ref and `git fetch --unshallow` still run, and
    so does a shallow fetch into a repository of the session's
    own. See [A Shallow Fetch of the Session's Own](#a-shallow-fetch-of-the-sessions-own).
  - Git's upkeep (`git gc`, `prune`, `repack` and their kin)
    is refused where it would act on a store several trees
    share, and runs as written anywhere else. See
    [Upkeep of a Shared Store](#upkeep-of-a-shared-store).

Set to block with `/guards history-destructive block`, the
guard refuses all of them but the force push, as it did before.
Set to off, they run as written and the person is told. See
[guard-policy-workflow](../guard-policy-workflow/README.md).

## A Copy Kept First

Refusing a hard reset held work the person had asked for and
handed it back to them to run by hand. What the refusal gave
was that no work went with no copy kept, and a copy gives that
without the refusal.

So the command is rewritten with a step before it, joined by
`&&`, and left as written after it (`aside.ts`). The step
(`aside.sh`) runs in the same folder with the same words:

- Before a reset, a checkout, a restore or a forced switch it
  keeps the uncommitted work in tracked files, staged or not, as
  `refs/kept-aside/<run>/work`. That is a stash commit no stash
  list names. Where no stash can hold it (the index is unmerged,
  there is no commit yet, or a file is flagged assume-unchanged,
  which a stash never looks at) it is a commit of the tracked
  files as they stand, and what was staged and differs from the
  file is not in that one.
- Before a forced branch delete it keeps each branch's tip as
  `refs/kept-aside/<run>/branch/<name>`, a branch named as
  `@{-1}` under the name git reads it as.
- Before a forced clean it moves what the clean would remove
  into `kept-aside/<run>/` in the repository's own folder,
  laid out as it was, and the clean then finds nothing left.
  What would go is what `git clean -n` lists for the same
  words, so ignored files, excluded names, named paths and a
  repository inside this one are judged by git. Every name is
  read before any is moved. A clean that is a dry run moves
  nothing. A worktree's files go to the folder of the
  repository it belongs to, which outlasts the worktree, or to
  the worktree's own entry where that folder can't be written,
  as inside a fence, and the step says so. Only its owner can
  read the folder, and it is named before the first move. An
  untracked `.gitignore` is copied and left for the clean to
  remove: moved, it would stop ignoring, and the clean would
  remove what it ignored with no copy kept.

It prints what it kept and the command that brings it back,
with the one that brings a single file back
(`git checkout <ref> -- FILE`), since a stash is not applied
over a file that has changed again. The result of the call names
`git for-each-ref refs/kept-aside`, which lists every copy.
Where the tree is clean it keeps and prints nothing. Where a
copy can't be kept it fails with git's own reason, and the git
command after it does not run. What follows that command after
a `;` or a newline still runs, as it would after a git command
that failed.

The step goes only before a plain `git` step: first on the
line or after `&&`, `;` or a newline. After `||`, a pipe or a
lone `&`, under a variable set for it alone, inside a
substitution, a group or a loop, or fed a heredoc, the command
is refused every time. So is one with a word the shell reads
anew each time, a substitution or `$RANDOM`: the step is
handed the command's words as written, and such a word would
name one thing to keep and another to throw away. A comment
after the command is left where it is and not handed on.

What the rest of the line holds changes nothing for a command
that is a plain step of it (`nested.ts`). A variable set from
a substitution, a subshell, a group or a loop may stand before
the command or after it, and the command may name such a
variable: `old=$(git branch --show-current); git switch main;
git branch -D $old` runs, the tip kept first. Each such part
is read from where it opens to where it closes, past quoted
text, comments and heredoc bodies, and a command is inside one
only where it stands between the two. Where the brackets or
the keywords of a line don't pair up as written, as in a
`case` whose patterns end in a lone `)`, the whole line is
read as one part and nothing on it takes the step.

A refusal for where a command is written opens with what to
write: that nothing on the line ran, which command no step can
go before and why, and the shape that runs, since the line is
sent again by those words. It then says what the command
loses and what the refusal gives. Set to block, where no
shape runs, it opens as it did.

Every command on the line that can't be brought back must take
the step, or the line is refused whole: a reset that could
take it beside a force push with no lease to give is not run.

A restore, a checkout of paths or a forced one, a forced
switch and a reset that merges throw away uncommitted work
too, in the files they name. They were never refused and are
not now. The same step goes before each where it can, in block
mode as well and beside a force push that is leased, and where
it can't they run as written, as they did. Where the step runs
and can't write its copy, the command is not run and the step
says why: what that gives is that nothing is thrown away with
no copy kept.

A checkout names a branch or a path in the same place, so a
word that is a path in the folder the command runs in is read
as a path, and so is one the shell works out: a variable, a
pattern, a word in quotes, braces with a comma or a range
between them, a tilde or a colon it opens with. That folder
is the session's, then
wherever a plain `cd` to an unquoted path that is there moves
the line; after any other move every word is read as a path,
and so it is past a `cd` after `&&` once the run of `&&` ends,
since that `cd` may not have run.
That keeps a copy too often, never too seldom. One given an
option of git's own before its verb (`git -C`) takes no step.

Beside one of those a clean takes the step too, forced or
not, and the step asks git which removes anything: for one
that only lists, or one with no force, it moves nothing,
unless git's own setting (`clean.requireForce`) lets a clean
go with none. A clean alone with no force is not read at all,
and one with a pattern the shell reads runs as written.

The result of a call, and what the person is shown, count the
commands on the line that throw work away and ran as written,
with no copy, being written where no step can go; where there
is none they say nothing of it. Where another session has
unsaved work in the checkout, a line is let through as kept
first only where each command on it that throws work away has
its own step, in whichever checkout it runs; a `cd` that may
not have run leaves every checkout word after it read as a
path there too.

A copy holds whatever the files held. A secret pasted into a
tracked file and then restored away stays in the repository
until its ref is removed (`git update-ref -d REF`) and git
prunes what no ref holds.

A forced clean is not run, and nothing is moved, where git
writes a name it would remove in quotes (one holding a tab, a
quote or a backslash), since such a name can't be read back
for certain, where a path lies above the folder the clean runs
in, or where git is pointed at a tree that folder is not in.
The step says which, and what to do.

A clean with a pattern the shell reads among its words
(`git clean -f *.o`) is refused: the shell would read it once
for the step and again for git, after the step had moved what
it matched, and the second reading can hand git the pattern
itself, which reaches into folders. In quotes git reads it
both times, and it runs.

Not kept: untracked files a reset or a forced checkout
overwrites, and what a stash does not hold, such as a
submodule's own uncommitted work. Nothing removes a kept ref;
`git update-ref -d` does once the copy is no longer wanted.
Nothing removes a folder under `kept-aside/` either, so what
a clean of build output moved stays on the disk until that
folder is removed.

## Upkeep of a Shared Store

A repository's linked trees all read one store of objects,
and a clone made to lean on that store reads from it objects
no ref of the store's own names. The machine's upkeep of such
a store never drops one. Upkeep a session types acts on the
store itself, from whichever tree it is typed in, and can drop
what another tree or such a clone still reads. Nothing brings
those back and no step can keep a copy first.

So these are refused, the whole line with them, in a
repository whose git folder holds a record under `worktrees/`
and in each of its linked trees (`upkeep.ts`):

- `git gc`, `git prune`, `git prune-packed` and `git repack`
- `git maintenance run`, `start` and `register`
- `git reflog expire`
- `git multi-pack-index expire` and `repack`

Each is read past git's own options (`git -C PATH`,
`git -c KEY=VALUE`), in every segment of a chained line, and
never in quoted data. The refusal comes with no panel and
waits on nobody's yes: sent again it is refused again, in
redirect as in block. It says the machine does this upkeep
itself, and that what the machine's does not meet goes to the
network as a need about git upkeep. With the guard off the
line runs and the person is shown it, as for every refusal.

In a clone that keeps no linked trees the same words run as
written. Which it is turns on the folder the command would
run in, read from the line and the files with no git started:
the session's folder, then wherever a `cd` joined by `&&`
moves to, then what `git -C` names. Where the line leaves
that unsaid the command is refused in any repository, and the
refusal says so and names the form that is read: `git -C` as
a step of its own, the folder's path written out. That is so
of a folder named by a variable or a substitution, a `cd`
that may not have run (after `;`, or once its run of `&&`
has ended), a
`pushd`, a group, a loop or a substitution around the command,
git behind another program (`sudo`, `time`, `xargs`), a
variable of git's set before it, and a git folder named by
`--git-dir` or `GIT_DIR`.

Two variables are read, since a session keeps its scratch
under one: `$TMPDIR` and `$HOME`, plain or in braces, opening
a path, bare or in double quotes. Each is written out as the
value a command of the session starts with. Neither is read
in a sandbox, which hands its commands folders of its own,
nor on a line that names the variable anywhere but to read
it, nor where its value is one the shell would split.

Not held: the gc or maintenance git starts by itself after a
fetch or a commit, where its settings don't shut it; the words
in a script's file, in quoted data (`bash -c 'git gc'`) or
behind an alias of git's; a store other clones lean on that
keeps no linked tree; and a line the person types, or any
program that is not a session's bash.

## A Shallow Fetch of the Session's Own

A run that can't reach the remote is handed a small copy of
one commit, and only a shallow fetch makes one that keeps the
commit's name. Refused everywhere, it was refused in a fresh
repository under a session's temporary folder too, which
shares nothing with any tree.

So a request for shallow history runs as written where the
repository it would cut is the session's own (`shallow.ts`):

- The folder git would run in really lies under `$TMPDIR`, as
  a command of the session starts with it, links followed.
- The git folder above it lies there too and holds no record
  under `worktrees/`. A folder there in no repository yet
  counts, as one a `git init` on the line is about to make.
- A clone makes a repository, so it runs where the folder it
  lands in lies under `$TMPDIR`: the one its words name, or
  the folder it runs in where they name only what to clone.

The folder is read as upkeep's is (`places.ts`), and where
the line leaves it unsaid the request is refused. So is one
in a sandbox, on a line that sets `TMPDIR` or names git's
folder (`GIT_DIR`, `--git-dir`), in a session started with
`GIT_DIR`, `GIT_COMMON_DIR` or `GIT_WORK_TREE` set, and a
clone with an option this does not read, `--separate-git-dir`
among them, since its value could be taken for the folder.

The refusal names the road: `git init -q "$TMPDIR/copy"`,
then `git -C "$TMPDIR/copy" fetch --depth 1` with the
repository as a `file://` address and the commit. Where
`$TMPDIR` can't be read for the line it says that instead.

Not held: a repository under `$TMPDIR` that is given linked
trees after its history was cut, which is the session's own
to mend.
