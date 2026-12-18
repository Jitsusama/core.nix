# Fence

The agent fence: what every fenced command may see and write, the
copies it binds over files inside, its doors to GitHub, the clipboard
and the builders, the routes a refused command is told, its profile on
a Mac, the census of who runs fenced, the pre-flight checks that prove
it still lets the work through, which pis it takes, the line each
refusal leaves in the system's log, its one exemption, and the road a
lone sudo call takes out of it where a machine's image says so.

Many entries because each is one piece of the fence that every other
reads against: split into folders, a path's way from hidden to let
through to read-only would cross folders, and a reviewer reading one
would miss what another binds over it.

## Files

- **`fence.ts`**: the agent fence, as bubblewrap's and landrun's
  arguments: each command's own processes and devices, no desktop,
  and the settings, startup files and git's code read-only; what it
  never lets through, the one SSH agent it lets in (core's proxy),
  the private keys it empties, and where it keeps pi's own file tools
  from.
- **`fence-command.ts`**: the shell text that runs a command in the
  fence, with every variable exported but those naming the desktop
  and those holding the model gateway's key, bubblewrap itself
  started in a shell that has dropped that key, its doors to Nix,
  SSH's agent and GitHub, and the fence's own `wl-copy` and
  `wl-paste` ahead on the path.
- **`fence-gateway-key.ts`**: the variables the model gateway's key
  goes under, which no command in the agent fence is handed on Linux
  or a Mac: the harness's own two, those `keyVariables` in the
  config's `host` section tells of a launcher (told by the one
  reading of the machine's config that tells its hidden rows, and
  kept once told while the process runs), and those a budget laid
  whose name says a credential, read from `PI_BUDGET_KEYS` by the
  shell as the command starts; a budget's region or address stays.
  A run through `pi-fence --kind strict` on a Mac is handed what it
  was. A `pi` typed in a fenced shell finds no key, so where no
  model relay on loopback holds it, the subagent tool is how a fenced
  session has another pi answer. The sentence a fenced session is
  told of its environment is kept here too.
- **`fence-args-file.ts`**: bubblewrap's arguments in a file it
  reads through `--args`, and the git folders the after-check guards
  in another, among the fence's copies in the runtime folder, so a
  command's text stays under the 128 KiB Linux takes in one string
  however many trees its session holds; each named by what it holds,
  renewed each use, and removed after a day unused.
- **`fence-github.ts`**: the GitHub door (core's
  `modules/pi/github-door`) as the fence uses it: the session's own
  folder bound in read-only, gh and git sent through the door's relay
  with a placeholder token and the session's trust bundle, and the
  door's control socket kept out.
- **`compile-cache-place.ts`**: where every pi process keeps node's
  compile cache and the host's, a private folder of the login's
  runtime folder that the fence's root empties, or else a folder of
  pi's state the fence holds read-only, so no fenced command can plant
  code that node runs outside the fence.
- **`compile-cache-sweep.ts`**: keeps node's cache in the login's
  runtime folder bounded, since that folder is memory every session
  shares and nothing can write there once it is full: each install
  adds a set of entries, and on a machine that is itself the fence so
  does every node a session's command runs, for each file of each
  tree. The rule: an entry neither read nor written for a day goes;
  while the entries hold more than an eighth of that memory, or more
  than 2 GiB, the least lately read or written go first until they
  hold no more, but never one read or written within the hour; and a
  version's folder whose every entry went as unused, or that stood
  empty and unchanged for a day, goes whole. Only a plain file in the
  cache's folder or a version's is taken: no link is followed or
  removed, no folder below a version's entered, and a cache that is
  a link or another account's is left whole. A miss costs a compile,
  never a start. One pass runs on a machine at a time, by a hold in
  the folder (which a folder with no room for it is walked without),
  an hour after the last began, 500,000 entries or 4 GiB
  at the most, in a process of its own that a session starts as a
  run of its ends (`scripts/age-compiled-code.ts`), on a machine
  with a pi host or without: no start walks the cache.
- **`compiled-code.ts`**: the caches of compiled code this machine's
  pis share, the temporary folder's and the runtime folder's, each
  with its pass, so the session that starts the passes and the
  program that runs them look at the same folders.
- **`compile-cache-aging.ts`**: removes what node's cache in pi's
  state holds that nothing read or wrote for a week, and a version's
  folder left empty and unchanged that long, at most once a day, or
  an hour after a pass that was cut short or stopped at the most a
  pass takes (20,000 entries or 256 MiB). A session's start runs it
  and waits for none of it, since that folder is disk and has held
  four hundred thousand entries; starts that come together in one
  process share one pass, and it never rejects.
- **`temp-code-aging.ts`**: keeps the compiled code pis share in the
  temporary folder's `jiti` bounded, which jiti only ever adds to and
  every tree and install of the harness adds a few thousand files to.
  The rule: a file neither read nor written for a week goes, and
  while the files hold more than 2 GiB on the disk the least lately
  read or written go first until they hold no more, but never one
  read or written within the hour, so a miss costs a compile and
  never a file a pi is writing. Only a plain file named as jiti
  names one is taken: no link is followed or removed, no folder
  entered, and a cache that is a link or another account's is left
  whole. One pass runs on a machine at a time, by a hold in the
  folder, an hour after the last began, 20,000 files or 256 MiB at
  the most, in a process of its own that a session starts as a run
  of its ends (`scripts/age-compiled-code.ts`), by the pass both
  caches share (`files/least-used.ts`). node's folder there is
  left: it held 8.6 MB where jiti's held gigabytes.
- **`fence-dev.ts`**: the session's own writable copies of dev's
  settings and git's global settings, one set for each pi process,
  made outside and bound over the person's, so a fenced `dev up` can
  write them and the person's stay read-only.
- **`fence-disk.ts`**: the disk as the fence reads it, what a path
  is, what a folder holds and what the machine's mount table says,
  which a test hands in a disk of its own for.
- **`fence-cgroup.ts`**: the shell text that lays a fenced command's
  own cgroup alone under `/sys/fs/cgroup`, read-only, read as it
  starts, so it sees no other session's scope, count or memory.
- **`fence-docker.ts`**: whether Docker's settings hold a login
  or name the keychain's helper, and are then emptied inside.
- **`fence-hidden.ts`**: what the fence keeps from every command,
  read from `data/fence-hidden.json`, which core's secret asks read
  too, and after it the places this machine hides of its own
  (`machineHidden`), read each time a fence is laid or a file tool's
  call is judged, from the home folder's own config alone
  (`~/.config/pi/agentic-harness.pi/config.json`), the one file the
  fence keeps from every command, whatever config home pi was
  started with. Nothing fenced runs where that config tried to name
  such places and can't be read (a pipe or a folder at its place is
  opened without waiting on it and said to be no plain file), where
  it is reached through a link
  that leads nowhere, or, where a config is there, out of the home's
  `.config`, on through a second link or back out of a folder its
  target names, the config left unopened, where a row names a folder as a
  file or a file as a folder, which would hide nothing, where a
  row's place is a link, which a command may have laid, or is spelt
  otherwise than the disk spells it, as a Mac's volume lets it be
  (`fence-hidden-rows.ts` holds a row against the disk), where a row
  is, or lies above, a place the fence lays itself (an entry it keeps
  read-only, its commands' own folder, the hyphae's scratch and shared
  folders or the work broker's trees), which the fence would empty
  after laying it (`fence-hidden-broad.ts`: by the names alone, past
  no link but the home's own), or where the
  config home pi was started with names rows nothing reads: a
  command's wrap, `pi-fence`'s run, a file tool's call and the
  census each refuse in the reader's words, naming the file or the
  link, how it failed, what mends a link or a row, and that a
  session outside the fence mends it. A slip
  anywhere in that file, in any section, so stops every fenced
  command on the machine until it is mended. Sessions with no
  sandbox run as they did, and a copy pi's own process makes for
  one is judged meanwhile by the package's list and whatever rows
  the refusal still read, a row the disk contradicts or another
  config home's leaving the home's own read whole, since it is who
  mends the file. A link's refusal carries no rows, though it is made
  once the config was read: what was read past a link refused then is
  what a command made or moved meanwhile, and its rows are that
  command's own. The preflight's check of the hidden files says
  how many of the machine's rows it read and from which file, and
  `hypha config` says the same without a fence laid; each names by
  its number a row whose place holds nothing, since a row naming the
  wrong place is read and laid as any other and probed by nothing,
  and apart from those a row whose place couldn't be looked in
  (`rowsFound` in `fence-hidden-rows.ts`). `hypha config` says which
  hold something to a session outside the fence alone, since the
  fence keeps that from a fenced one. A
  folder row's place not there yet is made before the fence where a
  command may write there, below a hidden entry of the home
  (`rowsMadeFirst` in `fence-home.ts`), and each folder above it
  stands, none of them a link (`plainAbove` in
  `fence-hidden-rows.ts`), so no command lays a file or a link at
  its name.
- **`grantArgs` in `fence.ts`**: what the machine grants the strict
  profile (`../sandbox/machine-grants.ts`), bound into the strict
  fence's root after its own `/dev` and emptied runtime folder, which
  would hide a granted device or token; read-only for a read,
  writable for a write, a device for a path under `/dev`. Every read
  comes before every write, so no read hides a write within it. The
  strict root binds the node's worker socket folder too, as Landlock
  is told of it.
- **`fence-let-through.ts`**: what the fence lays itself: in the
  runtime folder, its doors and pi's folder, and outside it, the
  folders it covers after the grants (`COVERED_AFTER_GRANTS`: the
  system bus's and X's sockets'). The fence, a machine's grants and
  the names it lets through (`fence-machine-through.ts`) all read it:
  the grants may bind over none of them, and no name may be one.
- **`fence-nix-door.ts`**: which door a fenced or strict command
  reaches Nix through: nix-offload's door for agents' builds where
  the machine lends builders, so they build on a lent builder; a
  cloud room's own door for its worker, where every folder above it
  is root's alone to write, for a session's fence and for a strict
  run whose starter asked for it (`pi-fence --kind strict
  --nix-door`), never for a strict session; else the Nix daemon's
  door for sandboxes in the runtime folder. A strict run's nest
  hides the folder of a room's door from the programs it starts
  unless the run took that door, so one of them is answered "No
  such file or directory" there. A starter that asked for the
  door and wasn't given it is told so on stderr, with which check
  kept it, and the run goes on without.
- **`fence-gpu.ts`**: the GPU's render nodes, bound into every
  fence's /dev, and never a card node.
- **`fence-git-root.ts`**: a worktree's shared git folder, read-only
  inside, and watched from pi's process as a second guard that removes
  any name planted that sends git outside elsewhere, and stops the
  session that could have planted it.
- **`fence-git-route.ts`**: the route a fenced git command is told
  when the read-only shared git folder fails it (a branch or tag
  delete, `git pack-refs`, pruning a packed ref), a tree it doesn't
  hold, signing or a change host's credential, each one counted.
- **`fence-route.ts`**: the route a fenced command is told when the
  fence refused it something not git's: a pass kept, or a write
  outside what the session holds, each one counted.
- **`fence-direnv.ts`**: direnv inside the fence, which trusts the
  work trees and hyphae's scratch folders through settings of its own,
  never the person's allow list, and the route a refused `.envrc`
  is told.
- **`fence-broker-trees.ts`**: the work tool's trees read-only
  inside but the session's own, their `.git` files aside, since git
  outside runs in every one.
- **`fence-worktrees.ts`**: which worktrees a fenced session writes,
  the one it stands in and each other it holds, so git and pi's file
  tools work in a held tree from a command started elsewhere.
- **`fence-clipboard.ts`**: the fence's own `wl-copy` and
  `wl-paste`, first on a fenced command's path, which ask core's
  clipboard door outside rather than a display.
- **`fence-lifted.ts`**: the fence lifted from every session but a
  fleet's subagents until it relands, since the default from 13
  November stayed in each running pi's own environment. A declared
  fence is lifted too from a session its starter listed as begun
  with none.
- **`fence-begun.ts`**: how a session an agent started on the
  person's own machine was begun, listed under pi's state by its
  hypha until it stands and by its session after: in the fence by
  default, with who started it, or with none and its starter's why.
  It holds what a fenced session there is refused, as each tool that
  starts one says it, and what a refusal ends on in a session begun
  fenced by default: its starter's address, how that cell begins
  it again with none, and what brings back what its node refuses a
  session it saw fenced (the node lowering the fence it kept, asked
  by `lib/mesh/fence-lowering.ts`). A hypha's listing speaks only for the start it
  was written for, within minutes of it, and the next start there
  that says no none takes it off, so a none said once lifts no fence
  declared later. The session's own start moves its listing under
  its id, by the hypha it was handed to load
  (`extensions/quest-workflow/lifecycle.ts`), which a host's
  conversation has as a hint and never in its environment; a refusal
  reads its way back by the session's id as it is said.
- **`fence-begun-again.ts`**: what a start that begins an ended
  session again with none does about the fence its node kept for it:
  the listings read first and put back where the node refuses to
  lower it, so nothing is lifted over a no, and what the start's
  answer says of a lowering made, of a node older than the ask, of
  none asked, and of a session a host or a holder still has.
- **`installed-only.ts`**: whether a fenced session's children and
  reviewers may start, which they do only while this package runs
  from pi's installed packages, since each loads its files outside
  the fence.
- **`package-root.ts`**: this package's own folder as the process
  loaded it, apart from `installed-only.ts`, which reads pi's settings
  through pi's own package, so the fence's code that scripts and
  reviewers' launchers reach under plain node loads without pi.
- **`fence-runtime-dir.ts`**: the runtime folder the fence lays, in
  the plain form every reader judges it by: `XDG_RUNTIME_DIR` without
  a doubled, dotted or trailing slash, and none when it is relative,
  as the XDG spec says. The fence, the file tools' refusals and a
  machine's grants all read it here, so none compares the raw value.
- **`fence-run.ts`**: one command in the fence for a caller outside
  pi, such as the mycelium node's `runs` prefix: the agent fence, or
  the strict profile inside the fence's bubblewrap root, refusing a
  folder whose writes would reach what runs outside
  (`scripts/pi-fence.ts`). Its strict run tells what it starts that
  it is strict, so a pi inside fences each command once more. On a Mac it runs the command under
  sandbox-exec instead.
- **`fence-child.ts`**: pi-fence's run of that command, in a group
  of its own that ends with pi-fence however pi-fence ends, a caller's
  signal or a kill outright, since a Mac's sandbox doesn't die with
  its parent as bubblewrap does. It contains accidents, not a hostile
  command, which can leave its group.
- **`fence-seatbelt.ts`**: the fence on a Mac: the same mounts as
  a sandbox-exec profile, rule for rule, mach services allowed only
  by name, its own processes, the sockets and ports it is given, and
  the Mac's own secrets hidden.
- **`fence-node-folders.ts`**: the folders a Mac's node serves its
  sockets in, the node's own in the account's cache folder and in its
  temporary one, named as the system names them for the Mac's fence,
  which makes them first and keeps them from a command's writes, and
  for the work sweep's rule, which lets a node's word free a tree only
  asked at a socket there. A run whose fence can't keep them is
  refused: getconf named no folder, an account folder's own name is a
  link, or a node folder's name holds no folder or one spelled
  otherwise on the disk.
- **`fence-builders.ts`**: the builders' runtime folders inside the
  fence, read-only and without the cloud token nix-offload's lenders
  hold, since Nix finds its builders elsewhere and `nix-offload there`
  runs outside.
- **`fence-census.ts`**: every live session on the machine, judged
  by what its commands' processes show rather than what its presence
  claims: proven fenced (NoNewPrivs, mounts of its own, and nothing
  the fence hides in sight), claimed by its environment while it runs
  nothing and seen fenced in the last day, or unfenced
  (`pi-fence census`). Where sudo's road out stands on the machine
  (`fence-sudo.ts`), a session that asks the fence by name and runs
  only sudo calls, each under the relay the fence starts for one, is
  counted on that road instead, and holds; sudo reached any other
  way is a command unfenced. Each says whether the fence's first stage
  takes it, and why not, so `pi-fence census --stage` judges and
  exits on those alone and counts the rest unjudged by why: the
  stage takes no terminal's pi or the attended host's, nor a subagent
  or background conversation before its step joins, so the whole
  census can't judge it. One that is none of these fails it, named by
  pid and command, since the stage should have taken it. It judges
  this machine's sessions alone: a presence that names an owner on
  another machine is left out and counted, whatever fence it names,
  unless that owner is shown to run on this boot, which is then
  judged as a session here. A pi of its own is read by its
  environment; a host's conversation never is (`fence-census-hosted.ts`).
- **`fence-census-hosted.ts`**: a host's conversation that runs no
  command, judged by its own fence: claimed where its host's record
  (`lib/core/session/registry.ts`) names the fence its shell and file
  guard told, unfenced where the record says its commands run as they
  are, names no fence for it or can't be read. A host lays the fence
  round each command inside a process that asks none for itself, so
  its environment says nothing of any one conversation. The stage is
  read by the conversation's own id and the host its presence names,
  so one begun with no fence is left out with its why.
- **`fence-census-text.ts`**: the census as a person reads it, its
  counts first and then a line for each session not proven and each
  kind of presence left out.
- **`fence-census-here.ts`**: the census run on this machine, over
  every realm's presences and what earlier censuses saw, loaded by
  `pi-fence` only when the census is asked for, so its run path needs
  no package.
- **`fence-census-proc.ts`**: what the census reads from the machine,
  unjudged: each process under /proc as its folder shows it, who
  started whom, and what stands at a path under a command's root; a
  read that fails says nothing, so the census says what it couldn't
  read.
- **`fence-preflight.ts`**: how the fence's pre-flight runs a check,
  fenced as a session's command or outside, and turns verdicts into a
  report and an exit status (`scripts/fence-preflight.ts`).
- **`fence-preflight-checks.ts`**: the checks themselves: what the
  person and agents must still be able to do with the fence on, and
  what must stay refused.
- **`fence-preflight-desktop.ts`**: the checks of the person's
  desktop: a fenced copy and paste with his selection kept, and a
  fenced window opening behind, each leaving his focus where it was.
- **`fence-preflight-git.ts`**: the checks of git in a fenced
  worktree: its everyday work still goes, and git outside never sees a
  name planted in the shared git folder.
- **`fence-preflight-kept.ts`**: the checks that what makes git run
  code stays read-only: a main checkout's hooks and settings, and the
  hooks of each store and each folder kept whole that the machine's
  file names, a new file tried in each, and one that isn't there said
  apart as bound nothing over.
- **`fence-hidden-broad.ts`**: a machine's rows held against what the
  fence lays under the home folder itself, so a row that would empty
  one of those places is refused in words as the rows are read. A row
  lying in one of the fence's own folders isn't held against it,
  the folders a session works in are read from this process's
  settings, and no link but the home's own is followed, so a place
  the fence lays where a link leads is held by its name alone.
- **`fence-read-only.ts`**: the home folder's entries the fence keeps
  read-only, and the folder it keeps its commands' own state in, in a
  file that reads no other of the fence's, so the machine's own
  hidden rows can be held against them as they are read.
- **`fence-home.ts`**: what in the home folder runs code as the
  person later, which the fence keeps read-only: settings, startup
  files and programs' entries whose settings name a command, with
  the caches within them bound back and the programs given a home of
  their own in the sandbox's cache.
- **`fence-home-names.ts`**: the home folder by every name the
  machine's mount table gives it, as on a disk mounted whole at one
  place with the home, a folder of it, mounted at another. Each mount
  the fence lays in the home is laid again by each other name, after
  all of its own, so a command meets the same holds and hides by it
  and writes there what the home's name lets it write; pi's file
  tools read a path by such a name as the home's own. The names are
  read from the table as each fence is laid and taken only where
  they are the home itself. Each folder bound is then a mount of its
  own by that name too, so nothing links into the home by it from
  outside. Not held: an entry the table names apart from the home,
  the folders above another name, and a Mac's volumes.
- **`fence-config-home.ts`**: the config home where it lies outside
  that: the folder `XDG_CONFIG_HOME` names, where the home's
  `.config` leads when it is a link out of the home folder, or where
  a link in the home's `.config` leads. pi reads the commands a push
  runs from its folder there, git outside the fence its settings
  from its own, nix its plugins from its own and the fence's default
  the machine's declaration from the node's (`mycelium`), so those
  four are made before the fence, kept read-only at their real paths as the
  home's `.config` is, and the folders above them pinned, which a
  command inside can then neither move nor remove ("Device or
  resource busy"): ask for that outside the fence. The rest of such
  a config home stays writable, so what else runs from it (units, a
  shell's startup) is not kept. One the fence can't bind (no folder,
  or a link leading over what the fence laid) is said once and only
  refused to pi's file tools. On Linux only; a link that leads to
  one of them can still be swapped; a session run strict by landrun
  alone keeps none of it; a home reached through a link has no pins
  above one inside it; and it is this pi's config home that is
  kept, not one another pi was started with.
- **`fence-home-clones.ts`**: the clones programs keep in the home
  folder's state and data (`~/.local/state`, `~/.local/share`), found
  by a walk three levels down each time a fence is laid, and Nix's
  store of fetched sources by its name in the cache, whose
  settings, hooks and `info` the fence keeps read-only to commands and
  to pi's file tools, the tree and what a commit writes left writable:
  a unit of the person's runs git there later, outside every fence. A
  process keeps what it read of a folder until the folder's change
  time moves. Its head says what the walk doesn't close: a clone
  deeper or made later, a name not yet in a clone, and a `commondir`
  written into its git folder.
- **`fence-repository-homes.ts`**: the folders outside the home folder
  the person's settings name in `sections.fence.repositoryHomes`, read
  from the settings file in the home folder whenever it changes, which
  the fence keeps read-only as it keeps `~/src`; on Linux only, and
  never the disk, the home folder, the harness's install, pi's own
  cache or state folder, or a link. The git guard trusts a home only
  while it is the folder pi's record, written by the first pi to read
  it, says it first was. On a worker machine, where no person is
  there to remove a record, a process that refuses a home only
  because its own install holds or lies in it writes no record of
  it, and a read that keeps a home records it again as it stands. A
  process the test runner started writes a record only in the run's
  temp folder, and says where it wrote none.
- **`fence-seed.ts`**: those own homes seeded from what the person's
  programs already downloaded (cargo's crates, index and git clones),
  copied one way by reflink, again at most every ten minutes.
- **`fence-copy.ts`**: where the fence keeps the copies it binds over
  files inside, pi's folder in the runtime folder, written when they
  change.
- **`fence-gcloud-door.ts`**: a room's gcloud door, the root-owned
  socket that runs gcloud for its caller: the ordinary fence reaches its
  folder, a language server's, the strict fence and the nest never do,
  and where it is laid a fenced command is told nothing of a token.
- **`fence-doors.ts`**: a machine's doors as the fence lays them: a
  folder under `/run`, where root's unit keeps a relay's socket, bound
  read-only at a name in the emptied runtime folder, before the
  fence's own doors, and told to Landlock whole; only the ordinary
  fence takes one, never a language server's, the strict fence or the
  nest. What a relay behind one answers is the machine's to say. It
  lays the names of the runtime folder a machine lets through too,
  each read-only over itself, first of all, so a machine's door and
  then the fence's own win.
- **`fence-machine-doors.ts`**: those doors read from
  `/etc/pi-sandbox/fence-doors.json` under the grants' own check of
  who wrote it, and weighed: a name of one path part that meets no
  door the fence lays or keeps out, and a folder under `/run` that is
  root's alone, in no runtime folder or home; one wrong entry refuses
  the file, and a folder that isn't there is skipped unsaid.
- **`fence-machine-through.ts`**: the names of a session's own runtime
  folder a machine's owner lets through the agent fence, for a daemon
  of the person's account the harness knows no name of, read from
  `/etc/pi-sandbox/fence-through.json` under the same check, a file of
  its own so a harness older than it reads none of it and no machine
  waits to name one:

  ```json
  { "through": ["daemons/tideline.sock", "tideline"] }
  ```

  Each is a name within that folder, of a socket or a folder, its
  parts joined by single slashes, each begun by a letter or a digit
  and of at most 64 letters, digits, dots, underscores and hyphens:
  never one that is, holds or lies in a door the fence lays or keeps
  out, the GitHub door's sessions or anything of pi's or its node's
  own there (`PI_OWN`: the node's full socket, the verbs' and the
  to-do desk's, the queue), never a link or past one, and never a
  plain file. The emptying kept pi's own names out until this file, so
  a name pi comes to keep in the runtime folder joins `PI_OWN` with
  it. One the fence can't take
  refuses the file whole, naming it, as does a key that isn't
  `through`. One that isn't there as a fence is laid is passed over
  and said once a process, and the next command's fence reads the
  file again. The fence binds each read-only over itself and tells
  Landlock of it, so a command connects to a socket and reads a
  folder, and writes neither. A socket named alone is the one that
  stood as the command began: where its daemon makes it anew, name
  the folder it lies in, if that holds nothing else. A name is given
  here or as a machine's door, not both: the door wins while its
  folder stands, and the name itself shows where it doesn't. pi's own
  read, grep and find are refused the runtime folder whole as before,
  so a command reads a folder let through and they don't. Only a
  session's own commands in the ordinary fence are laid one: never a
  language server's fence, a strict session or a strict run, for
  which the file isn't read. The fence lets a name through whole, and what its
  daemon answers a fenced command is the daemon's to judge: text that
  steers a fenced session reaches all that daemon lets a caller do,
  which is what the machine's owner chooses by naming it. On Linux
  only.
- **`fence-machine-keeps.ts`**: what a machine keeps read-only to
  every fenced command though it lies where commands write, read from
  `/etc/pi-sandbox/fence-keeps.json` under the same check: git folders
  whose settings, hooks and `info` are kept while their objects, refs
  and logs stay as they were, single files, and folders kept whole;
  an entry the fence can't keep is left out and said while the rest
  stand, a store's missing code is made empty before a command could
  make it, and a place that hands no keeps is read the machine's,
  with each store of hyphae's scratches the sandbox reads as no root
  of its own kept whole beside them (`../sandbox/scratches-root.ts`),
  so a command writes no scratch on a cloud room whose store its
  caller left unnamed or named otherwise. A
  folder kept whole is for one whose names are themselves trusted,
  as a folder of links to the programs an account runs, where a link
  can't be named as a file and a file not there yet binds nothing:

  ```json
  { "folders": ["/srv/tideline/views"] }
  ```

  The agent fence binds it read-only last of what it binds, so no
  writable bind inside it opens it again, and pins the folders above
  it; strict writes nothing in it, and pi's file tools are refused
  all it holds, there yet or not. One that isn't there is made empty
  first where the folder that holds it stands, since a command
  would else make it filled as it likes and every later fence would
  keep that; the folder above it is the machine's to make, so until
  that stands such a folder binds nothing. A folder that holds the
  folder a session works in keeps that too, and its commands then
  write nothing there, at strict reading and running it still. No
  entry may lie in `/run`, where the fence covers folders after its
  grants and a keep would bring them back. Not held: a session with
  no fence laid; the same folder by another name the machine's mount
  table gives its disk; and a kept folder the machine swaps whole for
  another, which loses its bind in every fence laid before, so the
  machine changes one in place. A key the harness doesn't know is
  passed over and said once, and what the keys it knows name is kept.
  A harness from before 18 December 2026 reads a file that names such
  a key as of another shape and keeps nothing, saying so: name
  `folders`, or a key newer still, only once every pi on the machine
  is from that day or later. A
  Mac's profile is read from the same mounts, which no test here
  runs with a keep.
- **`fence-kept-git.ts`**: what the agent fence lays in each of those
  git folders besides, so no command makes a `commondir` there that
  sends git outside to settings of its own: the top bound read-only,
  what a commit and a fetch write and its `worktrees` bound back, and
  each worktree's `commondir`, `gitdir` and `config.worktree`
  read-only with its folder pinned. A writer of a session on such a
  machine reads there what that costs a fenced git: in a kept store's
  own top `HEAD`, `index`, `packed-refs`, `FETCH_HEAD` and `shallow`
  are refused, so a commit in its main checkout and a fetch run in the
  store itself fail (run them from a worktree); deleting any branch
  or tag, packed or not, and packing refs fail (the work tool does
  them); no fenced git tidies such a store, `git gc` dying on
  `gc.pid.lock` while the fetch that set it off still ends 0;
  removing a worktree that was already there takes its files and
  fails on its git folder, and moving one moves the tree and fails to
  write where it went, until a `git worktree repair` outside (give a
  tree back through the work tool). Where a node starts a whole pi
  inside one fence, the work tool's git is inside it and refused the
  same. A store with more than 500 worktrees has `worktrees`
  read-only whole.
- **`fence-git-code.ts`**: a git folder's entries by what they are to
  the fence: those that make git run code, kept read-only, those a
  commit writes, bound back writable in a repository kept whole, and
  those of a worktree's own git folder that send git elsewhere.
- **`fence-gcloud-ssh.ts`**: the session's copies of what gcloud's ssh
  writes in `~/.ssh`: its known hosts, bound writable and brought up to
  date before each command, and a stand-in for its private key, so
  gcloud signs through pi's agent proxy rather than making a key.
- **`fence-folders.ts`**: the folders those copies and dev's are kept
  in, made for this account alone where several pis may race to, and
  never a link or a folder another account left taken for pi's own.
- **`fence-npmrc.ts`**: the copy of `~/.npmrc` the fence binds over it,
  every line but its registry tokens'.
- **`fence-quest-locks.ts`**: the hypha lock folder bound back writable
  into the emptied runtime folder, only where it is a folder of the
  person's alone, so a fenced writer and one outside take one lock; an
  empty file in its place otherwise, so a fenced writer writes no hypha.
- **`fence-quest-temp.ts`**: the session's own hypha's `TMPDIR` link,
  made alone in the emptied runtime folder, and a path through it read
  as the scratch it leads to when pi's file tools write, or as the
  hypha's temporary folder where those lie apart from the scratches.
- **`fence-ssh.ts`**: the copy of the system's SSH settings the fence
  binds over them, each included file written in, since ssh inside
  refuses root's files as nobody's.
- **`fence-stage.ts`**: which pis the fence takes by default in its
  first stage (subagents, fresh `hypha inoculate` sessions and those listed
  by hand, under pi's state, `scripts/fence-stage.ts`, and once its
  `everyone-joins` file is written, every background host conversation
  too), and how
  `PI_SANDBOX` reads: `off` runs a session as it is, and an empty or
  unknown value reads as the fence, saying so once.
- **`fence-declaration.ts`**: the fence a spawned session tells
  mycelium's node it runs in: the spawn's own word, `fence` or
  `strict`, then its hypha's, with a word that names neither refused
  rather than read as a fence. The two tests a fence passes are said
  word for word. One nobody declared tells the node, from `default`,
  what it truly runs: strict under a strict parent, which its child
  keeps, the fence where the first stage takes it, and none otherwise.
  A fresh session starts with `PI_SANDBOX` set to a declared fence,
  or to strict under a strict parent; any other sets none, so the
  stage decides as before. One start is declared for: a fresh pi a
  spawn starts on the person's own machine declares the fence,
  unless its starter says none and why, which is refused from inside
  a sandbox and over a fence its hypha declares. A machine that says
  pi fences itself is left as it was.
- **`fence-machine-says.ts`**: what this machine says of itself that
  the default reads, from the declaration laid under the account's
  config folder: whether pi fences itself there, where a node refuses
  a pi started in the fence by name.
- **`fence-log.ts`**: the line each sandbox refusal in pi's own
  process leaves in the system's log under `pi-fence`, naming the
  tool, sandbox and session but never what was asked for.
- **`folder-code.ts`**: which entries of a folder's own `.pi` hold
  code pi would run outside the fence, as against words it reads:
  the one list a host pins by and a plain pi asks of a tree an
  agent cut before it trusts it.
- **`fence-sudo.ts`**: sudo's road out of the fence, on a machine
  whose image lays `/etc/pi-fence/sudo-allowed`: a regular file root
  owns, laid as a file and never a link, in folders only root can
  change. Inside the fence sudo can't become root, since bubblewrap
  sets no-new-privileges, so a fenced session's lone sudo call,
  `sudo` and its plain or quoted words, runs outside as the system's
  own setuid sudo with the words quoted again, in an environment of
  its own with the system's `PATH`, since sudo looks its command up
  there and the session's holds folders a fenced command can write.
  A call that begins with sudo and holds more is refused, saying how
  to say it as one, since whatever else it held would run outside
  the fence too, as the session's own account. It runs under a relay
  in a session of its own, which has root kill the call when the
  shell above it dies, since a stop acts as the session's account
  and can't signal root's program; what that program moved to a
  session of its own outlives the stop. Only a session's own bash
  takes the road: never a strict session, a language server's fence,
  a command fenced for a caller outside pi or a fence drawn from a
  `PI_SANDBOX` that names no sandbox. Where the file isn't, or the
  system lacks one of the road's programs, nothing changes. What
  goes out reaches root, so text that steers a fenced session there
  reaches root in one call: that is what the image's author chooses
  by laying the file. The census counts the sessions it sees there.
- **`offload-exemption.ts`**: the fence's one exemption, a
  `nix-offload there` call let out to run as the person: what may go
  out, and the environment and git it is given there, through
  `nix-offload outside` where it has one.
