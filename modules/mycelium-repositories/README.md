# The Repositories a Machine Lays Commits Of

What lets a command asked on one machine run on another at a commit:
`mycelium run --need machine=MACHINE --commit NAME@ID -- COMMAND`. The
machine named lays commit `ID` of the repository it declares as `NAME` in
a scratch folder of its own and runs the command there, strictly fenced.
A machine declares a repository in its account's configuration:

```nix
jitsusama.mycelium.repositories.some-work = {
  source = "https://example.org/someone/some-work.git";
  says = "the work this machine builds and tests";
};
```

| File                    | What it holds                                    |
| ----------------------- | ------------------------------------------------ |
| `home.nix`              | the option, and the words the declaration hands  |
|                         | the node for each repository: one program, which |
|                         | commits it lays and the source; mycelium's own   |
|                         | home module takes it in, so a machine imports    |
|                         | nothing more                                     |
| `lays-a-commit.sh`      | that program: it fetches one commit of a source, |
|                         | one its trunk holds or one any branch of it      |
|                         | holds, as it is told, and lays it in a folder    |
|                         | that isn't there yet                             |
| `lays-a-commit-test.sh` | the cases the program is held to, over a         |
|                         | repository made up in a folder                   |
| `checks.nix`            | what a machine declares, read from its           |
|                         | evaluation, and the program's cases              |

Whoever asks names a repository by the machine's name for it alone, so
where a commit is fetched from, and by what, is the machine's word. The
node runs no git of its own: it runs the declared words exactly, in the
root folder with an empty environment, and adds the commit's id and a new
folder after them.

Any session of the realm may ask for a commit of the source, and the
command it names then runs on this machine with what that commit holds.
The strict fence bounds what that command reaches, and on some machines
it reaches the network and the person's sign-in to a forge. So which
commits a machine lays is said for each repository, as `held`:

| `held`   | What is laid                    | For a source                        |
| -------- | ------------------------------- | ----------------------------------- |
| `trunk`  | a commit the source's own       | of any kind: what its trunk holds   |
|          | branch holds; said by saying    | was let in there                    |
|          | nothing                         |                                     |
| `branch` | a commit any branch of the      | whose every writer's work may run   |
|          | source holds, so pushed work    | here: whoever may push adds a       |
|          | runs before it merges           | branch, a person, a program a forge |
|          |                                 | lets write or a key that got out    |

Neither lays a commit no branch holds. A forge hands out by its id the
head of a change a stranger proposes, which it keeps under a name that
is no branch's, and the program refuses it before fetching it.

What a commit holds is the person's own code only where nobody else
pushes to its source, so a repository says that too, as `othersPush`:

| `othersPush` | What the declaration says | How a command runs at a commit      |
| ------------ | ------------------------- | ----------------------------------- |
| `true`, said | `"others_push": true`     | as a stranger's code: only through  |
| by saying    |                           | the words the machine's strict      |
| nothing      |                           | fence declares for a stranger's     |
|              |                           | run, and refused where it declares  |
|              |                           | none                                |
| `false`      | no such key               | as the person's own code does, in   |
|              |                           | the strict fence                    |

A node from before the word reads no row that says `others_push`, so
it lays no commit of such a repository as the person's own. Say
`othersPush = false` only of a source the person's own account and
sessions alone push to:

```nix
jitsusama.mycelium.repositories.own-work = {
  source = "https://example.org/me/own-work.git";
  held = "branch";
  othersPush = false;
  says = "my own work, built and tested at a commit";
};
```

To know what the source holds there, the program fetches the commits of
that branch or of every branch, and no file of any, into a folder beside
the one it lays, and removes it however it ends: a few seconds and tens
of megabytes for every branch of a repository of seventy thousand
commits.

The program is given no name, password or key and reads no git
configuration, so it fetches only a source that asks for none. It lays
the one commit and no history behind it; a tool that reads a
repository's past finds one commit there.
