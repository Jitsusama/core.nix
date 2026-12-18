# Sandbox

Which sandbox a session asked for, and what both sandboxes build on:
the shell text, the tree a fenced command stands in and where pi may
run git outside it, the programs that run outside it, the check pi's
own file tools are held to, and the brokers that hand the strict
sandbox its hour-long tokens.

## Files

- **`sandbox.ts`**: which sandbox a session asked for and the shell
  text that runs each command in it, under the strict profile's rules
  or the agent fence from `fence/fence.ts`.
- **`mac-sandbox.ts`**: whether pi already runs inside a sandbox on
  a Mac, which decides whether a fenced session's commands run there
  as they are or with the fence laid around each.
- **`fence-told.ts`**: what a hosted session's tools tell its host of
  the fence they hold it to, so the host's record says what really
  runs under it.
- **`strict-rules.ts`**: what the strict profile lets a command reach,
  as landrun's rules, and how far pi's own file tools reach under it;
  and whether a process is itself a strict command, as a pi started
  inside pi-fence's strict run is, which fences each command it runs
  once more without the machine's hidden rows, closed to it there.
  Of pi's state it reads the day's counts alone
  (`../counts-folder.ts`). A folder it writes that holds a path the
  machine's file keeps (`../fence/fence-machine-keeps.ts`) is written
  only beside the way to it, since Landlock only grants; one that is
  a kept path or lies in one is read and run, and not written.
- **`sandbox-folders.ts`**: makes the strict profile's own folders
  before a command, refusing one that is a link, not a folder or
  another account's, since its next command is granted write there;
  and empties a pid's temporary folder the first time, once checked.
- **`folders-pass.ts`**: takes those folders of sessions and processes
  gone, a bounded pass at a time: one nothing changed in for seven
  days, that no roster holds, no session on the mesh is named by and
  no process stands in. It removes through the folder held open, and
  a machine takes none until a pass of it has counted one that may
  go.

- **`strict-said.ts`**: what a strict session is told its sandbox
  holds: no credentials, or, where its machine grants more, that the
  grants can hold credentials, with the rules git uses them under,
  and that its commands reach no network but a loopback of their own
  where the grants close it.
- **`machine-grants.ts`**: what a machine's owner adds to the strict
  profile, from `/etc/pi-sandbox/strict-grants.json`, honoured only
  where nothing but root could have written it: how a cloud
  machine lets its lanes reach its disk, tokens, signing key and KVM.
  A session's launcher may name another of the machine's files in
  `PI_STRICT_GRANTS`, by a name and never a path, as `stranger`
  names `/etc/pi-sandbox/strict-stranger-grants.json` for a session
  that runs a stranger's code; a name of another shape, or a named
  file that isn't there or can't be taken, grants nothing, never
  the machine's own file, and closes the network, which the file
  its launcher meant may have closed. A file that says `"network": false` closes the network to
  every strict command under it: the command runs in a network
  namespace of its own, bubblewrap's, which holds a loopback and
  nothing else, so it serves and dials itself, as a build's tests do,
  and reaches nothing outside; with no bubblewrap no command runs,
  since a datagram leaves under Landlock alone. Landlock lets TCP
  through inside the namespace, and no such command is let through to
  name lookups' socket, which leads out of it. pi-fence's strict run
  under such a file isn't let through to the node's worker socket
  either, which leads to the mesh and every machine on it; a strict
  session's own command never is, whatever the file says.
  It is read for the session's own place (its home and its runtime
  folder, in the plain form `fenceRuntimeDir` gives, so a slashed or
  relative `XDG_RUNTIME_DIR` can't slip a grant past the guard),
  through a reader a test may stand in for, and a served sandbox
  takes no grant, though a network the file closes is closed to it
  too. The agent fence reads the same file and binds back
  only what its own mounts hide (`../fence/fence-grants.ts`): an entry
  below the runtime folder, and a device below `/dev`. Of `/dev`
  only a single device file is laid (`grantArgs`), never a folder, a
  link, `ptmx` or anything in `dri`, `pts` or `shm`, which the fence
  lays itself; the rest are dropped without a word. One
  entry the fence can't honour refuses the whole file: a comma, a
  link, a folder any account may write along the way, a home, a
  folder the fence needs whole, `/proc`, `/sys`, `/tmp`, `/var/tmp`,
  `/dev/shm`, a door the fence lets through, the worker socket's
  folder (`/run/mycelium`, refused whether or not the session is let
  through, so no grant reaches the node's door without the asker
  proof), a folder the fence covers after the grants, a device
  granted to read, a write in a runtime folder (`/run/user/*`, and
  the session's own wherever it sits) or over a named repository home, or any entry
  lying within a write. A file whose folder can't be searched grants
  nothing and says so. Inside the fence's root, "root's" means shown
  as the overflow uid, which the fenced account never is.
- **`gcloud-broker.ts`**: the hour-long cloud tokens the machine's
  gcloud-broker mints for its agents' account, asked for in the
  background every few minutes for the strict sandbox.
- **`github-broker.ts`**: the hour-long GitHub tokens the machine's
  github-broker gives the strict sandbox, asked for every few minutes.
- **`host-token.ts`**: the change host's token for the agent fence,
  asked for outside it once a quarter hour, for the tools of a place
  of work. The host is the one the home folder's own config names
  (`workplace.changeHost`), and the program asked, its words and the
  two variables a command is handed are the ones it tells
  (`workplace.changeHostToken`), each read at each ask and kept with
  its token; a machine that names no host, or whose config is reached
  through a link out of the home's settings, asks for nothing.
- **`host-token-told-before.ts`**: how that token was asked for and
  handed on before a config could say, read only where the config
  says nothing of it; it goes once every machine tells the key.
- **`sandbox-shell.ts`**: the shell text both sandboxes build on: a
  word quoted for the shell, and the variable a command travels in.
- **`sandbox-trees.ts`**: which tree a fenced command stands in, and
  the git folder a call outside the fence is held to there.
- **`quest-folders.ts`**: the folders a session's hypha keeps on this
  machine, as the sandbox binds them: its scratch, its shared folder,
  its temporary folder where those lie apart from the scratches, and
  those a fenced command's direnv trusts an `.envrc` in; and the
  scratch of a run a caller outside pi hands a folder, which is the
  one that folder lies in where its `TMPDIR` names none.
- **`scratches-root.ts`**: where the hyphae's scratches lie as a
  sandbox reads it, resting on no variable a caller may leave out:
  the store `PI_QUEST_WORKSPACES` names, else a cloud room's own in
  its node's cache, by the machine's layout, else the cache folder's;
  and the stores it keeps whole since it reads another as its root,
  a room's own under a caller that named another and the cache's
  under one that named none there.
- **`sandbox-files.ts`**: the check `sandbox-file-interceptor` holds
  pi's own file tools to, under either sandbox.
- **`session-file-fence.ts`**: that check asked for a session, with
  the environment and session it is judged under, so a guard copying a
  file for pi's own process copies none the file tools would refuse.
- **`leads-to.ts`**: where a path leads past its links, made yet or
  not, as a write to it would land; the one walk `sandbox-files.ts`,
  `tree-git.ts` and `unfenced-folder.ts` judge paths by.
- **`unfenced-folder.ts`**: the folders a sandbox won't let a command
  take as its own to write, since what's written there is read later
  outside every sandbox; the fence's own list, which strict and pi's
  file tools ask first.
- **`tree-git.ts`**: where pi may run git outside the sandbox, and
  with which git folder: a tree only as its own files agree, and in a
  sandboxed session only in repositories the fence guards.
- **`cut-asked.ts`**: that question asked of a tree before it is
  cut, from the checkout it would be cut from and the folder it
  would lie in, so nothing is checked out that pi's git would then
  be refused in; its refusal says the machine, the cause and the
  way that works there.
- **`refusal-kind.ts`**: a refusal of that git in fixed words of its
  kind that name no path, for a listing or a log: the refusal's own
  words name folders a command in the tree could choose.
- **`own-settings.ts`**: what that git is told in a cloud room's
  repository, whose own settings a sandboxed command can write, so
  none of them names a program git starts: the machine's or git's own
  in its place, or no git there at all. A git that waits its turn is
  held to that reading until it starts, and a push isn't run there,
  since the repository's pre-push hook wouldn't be.
- **`nested-gits.ts`**: keeps that git out of a repository a command
  made inside the one it runs in, which git enters once the index
  names its folder: only a submodule whose git folder the fence keeps
  is entered.
- **`staged-back.ts`**: takes out of an index each gitlink an add or
  a commit of pi's put there, told from the index alone: what it
  names once that git has ended and didn't before. That git is
  answered as refused (`stagedBack` in `tree-git.ts`).
- **`index-gitlinks.ts`**: reads the gitlinks an index names for
  that guard, with git itself, and keeps them while the index file
  stands unchanged; an index naming a path outside the tree is one it
  can't read. For a git given an index file in place of its
  repository's own, it reads that file (`listedThere`). Its git is
  told to fetch nothing, since it runs with the repository's own
  settings and a sparse index those settings open would fetch a
  closed folder's tree by the transport they name; a git older than
  2.45 doesn't know the word. An index it couldn't list whole for
  that, its git saying `error:` or `fatal:` though it ended well, is
  one it can't read: the git that runs next fetches that tree and
  would enter a repository the listing left out. So pi's git is
  refused in a tree whose settings open a sparse index over trees
  its objects lack, until a plain git has read that index whole.
  The shell its listing runs in is the system's own, found where
  root alone keeps one and never by PATH, so a runner whose PATH
  holds no `sh`, as a cloud machine's sweep, still reads an index.
- **`halted-git.ts`**: judges what a halted rebase keeps in a git
  folder a sandboxed command writes, so pi's git carries on only from
  steps that run nothing.
- **`planted-links.ts`**: looks for a link or a named pipe in the
  parts of a git folder sandboxed commands write, where git writes to
  whatever a link leads to and waits at a pipe, so pi's git runs only
  where neither stands.
- **`system-program.ts`**: finding a program that runs outside the
  sandbox (bwrap, landrun, nix-offload, env, pi-spawner) only in the
  system's own profile, through steps root alone can change.
- **`unattended-exec.ts`**: running git and gh with nobody at the
  keyboard.
