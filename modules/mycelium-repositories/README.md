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
|                         | the node for each repository: one program and    |
|                         | the source; mycelium's own home module takes it  |
|                         | in, so a machine imports nothing more            |
| `lays-a-commit.sh`      | that program: it fetches one commit of a source  |
|                         | and lays it in a folder that isn't there yet     |
| `lays-a-commit-test.sh` | the cases the program is held to, over a         |
|                         | repository made up in a folder                   |
| `checks.nix`            | what a machine declares, read from its           |
|                         | evaluation, and the program's cases              |

Whoever asks names a repository by the machine's name for it alone, so
where a commit is fetched from, and by what, is the machine's word. The
node runs no git of its own: it runs the declared words exactly, in the
root folder with an empty environment, and adds the commit's id and a new
folder after them.

Any session of the realm may ask for any commit the source holds, and the
command it names then runs on this machine with what that commit holds.
The strict fence bounds what that command reaches, so declare only a
source whose every commit may be run so here.

The program is given no name, password or key and reads no git
configuration, so it fetches only a source that asks for none. It fetches
the one commit and no history behind it; a tool that reads a
repository's past finds one commit there.
