# The acts a machine lets its node do as root, each under a name: one
# command with its words fixed, written here and nowhere else. A session
# on any machine of the realm asks for one by its name alone and passes
# nothing, the node runs the words this file hands the declaration
# (`declared`), and the machine does the act as root by its own road: a
# unit only the node's account may start on NixOS (nixos.nix beside
# this), and on a Mac one line of sudoers naming one program that takes
# no argument and drops what sudo kept of its caller. So root runs only
# what the machine's own configuration names, and a person no longer
# types a command as root to let a session go on.
#
#   jitsusama.mycelium = {
#     account = "someone";
#     acts.frees-the-builder = {
#       command = [ "${pkgs.some-tool}/bin/some-tool" "--once" ];
#       says = "starts the builder again";
#     };
#   };
#
# An act that needs no root says so (`as = "account"`): the node's own
# account runs its command, by one program the system links and no
# unit, rule or sudo, and what it writes goes back to whoever asked,
# which a unit's never does. A read is such an act: on NixOS root's
# road answers only how the act ended. One that only reads says that
# too (`reads = true`), and on NixOS its command then runs with every
# file system read-only and no network.
#
# An act may be asked twice, and by any session the node answers, so each
# is a command that is harmless run again and whenever it is asked. One
# that costs something each time it runs names how far apart its runs
# are held (`apart`), the seconds its node leaves after one ends before
# it begins the next. One meant for the sessions of some hyphae alone
# names them (`hyphae`), and its node then runs it for no other
# session: a filter by what each session's own node says of it, and
# no proof. One that does something before the person or in their
# name, as opening a page where they sit, names how lately they must
# have written to the session that asks (`typedWithin`): its node
# then runs it only for a session it saw them write to itself, and
# for none after it started again until they next write. Such an act
# names the most runs one of their lines lets its session too
# (`mostALine`), and its node then refuses that session's ask past
# them until they write to it again.
#
# An act the account does may take one word from whoever asks, an
# https address on a host the act names (`takes.https`): the node
# refuses any other before anything runs and hands the word to the
# command as its one last word, through no shell. Or its word is a
# file's path from the root under a folder the act names
# (`takes.path`), judged by its letters and handed on the same way.
# One may be fed
# its asker's input too, as its command's standard input, to the most
# bytes the act names (`takes.input`). One that acts on what is its
# asker's own, as that session's window, is told who asks (`asker`):
# the node hands the command the address it proved of the asking
# session as its one last word, and such an act takes no word of the
# asker's, so no session names another in its own place. And one that must
# reach the network names the hosts it reaches (`reaches`) and what
# of the account's home it sees (`sees`): on NixOS its command then
# runs with no network but a way out to those hosts alone (reach.py
# beside this) and with the rest of that home hidden. Such an act
# names the folders of that home it writes too (`writes`), which keep
# what it wrote and which no link stands at or before, and what it is
# told (`told`): each a command the
# account runs outside the fence before the act's own, taking nothing
# of whoever asked, whose words the act reads in a file.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.mycelium;
  onMac = pkgs.stdenv.hostPlatform.isDarwin;
  # As mycelium takes an act's name: small letters, digits and dashes,
  # one to sixty-four of them, opening with a letter or digit.
  named = name: builtins.match "[a-z0-9][a-z0-9-]{0,63}" name != null;
  # An account's name as it may stand in a line of sudoers: no space,
  # comma or sign that would name more accounts or another rule. A dot
  # is none of those, and a Mac's accounts are often named with one.
  plain = name: builtins.match "[a-z_][a-z0-9_.-]*" name != null;
  # A hypha's id as mycelium takes one: the word its tool says or the
  # older one, a date and six capital letters or digits.
  hypha = id: builtins.match "(HYPH|QEST)-[0-9]{8}-[0-9A-Z]{6}" id != null;
  # A host's name as mycelium takes one: small letters, digits, dots
  # and dashes, at most 253 of them, opening and ending with a letter
  # or digit, with no two dots together.
  host =
    name: builtins.match "[a-z0-9]([a-z0-9.-]{0,251}[a-z0-9])?" name != null && !lib.hasInfix ".." name;
  # A path under the account's home: folders and a last name with a
  # slash between, none of them `.` or `..`, opening with no slash.
  under =
    path:
    path != "" && lib.all (part: part != "" && part != "." && part != "..") (lib.splitString "/" path);
  # A folder a word may be under, as mycelium takes one: a path from
  # the root, in a word's letters (printable ASCII with no space,
  # quote or backslash, 2048 bytes at most), every part of it a name.
  rooted =
    path:
    lib.hasPrefix "/" path
    && builtins.stringLength path <= 2048
    && builtins.match "[!-~]+" path != null
    && !lib.any (mark: lib.hasInfix mark path) [
      "\""
      "'"
      "`"
      "\\"
    ]
    && under (lib.removePrefix "/" path);
  # Whether an act takes a word, of either kind.
  worded = act: act.takes.https != [ ] || act.takes.path != [ ];
  # Whether a path is a folder or something in it.
  within = folder: path: path == folder || lib.hasPrefix "${folder}/" path;
  # A name an act is told something under: a variable's, in capitals,
  # digits and underscores, and none the fence's own programs or the
  # node name anything in.
  variable =
    name:
    builtins.match "[A-Z][A-Z0-9_]*" name != null
    && name != "HTTPS_PROXY"
    && !lib.hasPrefix "MYCELIUM_" name;
  # Where an act reads what it was told, within its fence.
  laid = "/run/mycelium-act";
  # The home of the node's account, which an act that reaches the
  # network sees only what it names of.
  home = if cfg.account == null then "/var/empty" else config.users.users.${cfg.account}.home;
  unit = name: "mycelium-act-${name}.service";
  # Where the system links its programs, which root alone writes and a
  # switch moves at once. The words below name their program there and
  # not in the store: a new systemd or shell would otherwise move the
  # declared file and start the node again, though no act changed. The
  # rule and the sudoers line bound what root does, not this path.
  linked = "/run/current-system/sw/bin";
  # The acts root does, and those the node's own account does.
  byRoot = lib.filterAttrs (_: act: act.as == "root");
  byAccount = lib.filterAttrs (_: act: act.as == "account");
  # What the node's account runs, taking nothing from whoever asks: a
  # start of the act's unit that waits for its end and never asks for a
  # password, or on a Mac sudo, which never asks either, on the act's
  # one program; and for an act the account does itself, that program
  # alone, on either.
  road =
    name: act:
    if onMac || act.as == "account" then
      [ "${linked}/mycelium-acts-${name}" ]
    else
      [
        "${linked}/systemctl"
        "start"
        "--wait"
        "--no-ask-password"
        (unit name)
      ];
in
{
  options.jitsusama.mycelium = {
    acts = lib.mkOption {
      type = lib.types.attrsOf (
        lib.types.submodule (
          { name, config, ... }:
          {
            options = {
              command = lib.mkOption {
                type = lib.types.nonEmptyListOf lib.types.str;
                example = lib.literalExpression ''[ "''${pkgs.some-tool}/bin/some-tool" "--once" ]'';
                description = ''
                  What root runs: a program in the store, then each word it
                  is given, as they are. No shell reads them and whoever
                  asks for the act adds none.
                '';
              };
              as = lib.mkOption {
                type = lib.types.enum [
                  "root"
                  "account"
                ];
                default = "root";
                example = "account";
                description = ''
                  Who runs the command. As `root`, the machine does it
                  by its road to root, and on NixOS whoever asked hears
                  how it ended and nothing it wrote, which the journal
                  keeps. As `account`, the node's own account runs it,
                  through no unit, rule or sudo, and what it writes
                  goes back to whoever asked: the road for a read, and
                  for anything that needs no root. It then reads and
                  changes whatever that account may, fenced by nothing,
                  for any session the node answers.
                '';
              };
              reads = lib.mkOption {
                type = lib.types.bool;
                default = false;
                example = true;
                description = ''
                  Whether the act only reads, for one the account does
                  itself on NixOS: its command then runs with every
                  file system read-only but an empty `/tmp` of its own,
                  and with no network, so it changes nothing and sends
                  nothing whatever its words are. A socket in a folder
                  still answers it, as the account's systemd and bus
                  do. A Mac has no such fence yet and refuses the word.
                '';
              };
              lasts = lib.mkOption {
                type = lib.types.ints.positive;
                default = 900;
                example = 60;
                description = ''
                  How many seconds the act may run before the machine
                  ends it: root's on NixOS, and the account's own on
                  either system. The account may start root's act and
                  never stop one, and each later ask joins one still
                  running, so an act that never ended would hold its
                  name until root came; fifteen minutes outlasts a
                  build's restart or a disk's check. Root's act on a
                  Mac runs until it ends.
                '';
              };
              apart = lib.mkOption {
                type = lib.types.nullOr (lib.types.ints.between 1 4294967295);
                default = null;
                example = 300;
                description = ''
                  How many seconds the node leaves between two runs of
                  the act, counted from the end of the last it began, or
                  from its own start where it has run none: one asked
                  sooner is refused, in words that say the second to ask
                  it again at. Left unset, the act runs whenever it is
                  asked and its declaration says no such seconds. The
                  node keeps them, not the machine: a node from before
                  them reads past the word, and anything else of the
                  account starts the act by its road as before.
                '';
              };
              hyphae = lib.mkOption {
                type = lib.types.listOf lib.types.str;
                default = [ ];
                example = [ "QEST-20261216-AAAAAA" ];
                description = ''
                  The hyphae whose sessions may ask the act, each by
                  its id: the node refuses a session of any other, and
                  one it holds no hypha of, in words that name the
                  first of these. Left empty, the act runs for any
                  session the node answers and its declaration says no
                  such word. The hypha judged is what the asking
                  session's own node says of it, so this keeps an act
                  from sessions it wasn't meant for and proves nothing
                  against a node that says otherwise. A node from
                  before the word leaves the whole act out, and runs
                  it for no one.
                '';
              };
              takes.https = lib.mkOption {
                type = lib.types.listOf lib.types.str;
                default = [ ];
                example = [ "pages.example" ];
                description = ''
                  The hosts an asker's one word may be on, for an act
                  the account does itself: the act then takes one
                  word, an https address on one of these hosts with no
                  account and no port in it, and its node refuses an
                  ask with none or with any other before anything
                  runs. The command is handed the word as its one
                  last word, through no shell. Left empty, the act
                  takes no word and its node refuses one. A node from
                  before the word leaves the whole act out, and runs
                  it for no one.
                '';
              };
              takes.path = lib.mkOption {
                type = lib.types.listOf lib.types.str;
                default = [ ];
                example = [ "/home/someone/notes" ];
                description = ''
                  The folders an asker's one word may be under, for an
                  act the account does itself: the act then takes one
                  word, a path from the root under one of these
                  folders, every part of it a name and none `.` or
                  `..`, and its node refuses an ask with none or with
                  any other before anything runs. The command is
                  handed the word as its one last word, through no
                  shell. The node reads the word's letters and follows
                  no link, so a link under a listed folder is opened
                  wherever it leads: name only folders whose every
                  writer may point the command anywhere. A file whose
                  name holds a space, a quote, a backslash or a letter
                  outside ASCII can't be named. An act names these or
                  `takes.https`, never both. A node from before a
                  word could be a path runs the act for no one.
                '';
              };
              takes.input = lib.mkOption {
                type = lib.types.nullOr (lib.types.ints.between 1 16777216);
                default = null;
                example = 262144;
                description = ''
                  The most bytes of its asker's input the act is fed,
                  for an act the account does itself: what whoever
                  asks it with `mycelium act NAME --on MACHINE --input`
                  hands that command as its standard input reaches
                  the act's command as its own, and its node refuses
                  an ask that says more bytes follow before anything
                  runs. Left null, the act is fed nothing, its
                  command reads an empty input and its node refuses
                  an ask that says input follows. A node from before
                  the word runs the act for no one.
                '';
              };
              asker = lib.mkOption {
                type = lib.types.bool;
                default = false;
                description = ''
                  Whether the act is told who asks it, for an act the
                  account does itself: its node then hands the command
                  the address of the session that asks, letters and
                  digits alone, as its one last word, through no
                  shell. The address is a node's word and never the
                  asker's: the one the node holds of the session it
                  proved of the asking process, or, where another
                  machine's link carried the ask, the one that
                  machine's node said. It says whose thing the
                  command acts on, not whether the act is let. Such an
                  act takes no word (`takes.https`, `takes.path`),
                  and its node
                  refuses the person, who is no session, and any ask
                  no session's address was proved for. A node from
                  before the word leaves the whole act out, and runs
                  it for no one.
                '';
              };
              reaches = lib.mkOption {
                type = lib.types.listOf lib.types.str;
                default = [ ];
                example = [ "pages.example" ];
                description = ''
                  The hosts the act reaches over the network, for one
                  the account does itself on NixOS: its command then
                  runs in a network of its own with one way out, a
                  proxy at `http://127.0.0.1:3128` it is told of as
                  `HTTPS_PROXY` and `https_proxy`, which joins it to
                  port 443 of these hosts and to nothing else. Every
                  file system is read-only, the account's home, `/tmp`,
                  `/run`, `/var` and `/nix/var` are empty and go with
                  it, and it sees no other program of the machine.
                  Never beside `reads`, which is the fence with no
                  way out.
                '';
              };
              sees = lib.mkOption {
                type = lib.types.listOf lib.types.str;
                default = [ ];
                example = [ ".config/some-tool" ];
                description = ''
                  What an act that reaches the network sees of the
                  account's home, each a path under it: a file or a
                  folder with all it holds, read-only, where it is
                  there when the act runs. Everything else of that
                  home is hidden from the act.
                '';
              };
              writes = lib.mkOption {
                type = lib.types.listOf lib.types.str;
                default = [ ];
                example = [ ".local/state/some-tool" ];
                description = ''
                  What an act that reaches the network writes of the
                  account's home, each a folder under it: made where
                  it is not there, and the act reads and changes all
                  it holds, which stays as the act left it. Nothing
                  the act sees is at or under one, and where a link
                  stands at one or on the way to it the act says so
                  and never runs. Whatever else the act writes is
                  gone once it ends.
                '';
              };
              told = lib.mkOption {
                type = lib.types.attrsOf (lib.types.nonEmptyListOf lib.types.str);
                default = { };
                example = lib.literalExpression ''{ WHAT_IS_OPEN = [ "''${pkgs.some-tool}/bin/some-tool" "--list" ]; }'';
                description = ''
                  What an act that reaches the network is told before
                  it runs, each under a variable's name by a command:
                  a program in the store, then each word it is given.
                  The account runs it outside the fence, with no
                  environment, nothing on its input and no word of
                  whoever asked, ended once it outlasts `lasts`. What
                  it wrote is laid within the fence as a file the act
                  can't change, `/run/mycelium-act/NAME`, ending in
                  one line break, and the act's command finds that
                  path in its environment as NAME. Where a command
                  fails, the act ends as it did and its own command
                  never runs. It is for what the act must know of a
                  socket or a folder its fence hides.
                '';
              };
              typedWithin = lib.mkOption {
                type = lib.types.nullOr (lib.types.ints.between 1 4294967295);
                default = null;
                example = 1800;
                description = ''
                  How many seconds old the person's own line to the
                  asking session may be, for an act that does something
                  before them or in their name: the node runs it only
                  for a session it saw them write to no longer ago, and
                  refuses any other, and every strictly fenced asker,
                  in words that say what the session does instead. The
                  person asking at the machine itself is held to no
                  line. What counts is a line this machine's own node
                  saw: one sent from the launcher or the portal, as it
                  proves, or one a
                  session's own pi said typed here where its commands
                  are fenced from it. A key typed in a window joined
                  to a session counts only where the program that
                  hands it on says so to the node and the machine
                  names that program (`provesKeys`). The
                  node holds what it saw in memory alone, so after it
                  starts again the act is refused until they next write
                  to that session. The seconds end early as the person
                  goes away: while the machine's away mark
                  (`jitsusama.mycelium.hereMark`) says away, the node
                  refuses a session whose line is no newer than the
                  mark, the line that sent them away among them, and
                  keeps nothing to run at their return; a line they
                  write after it lets its session ask. A machine that
                  names no mark, or whose file holds no word, holds the
                  act by these seconds alone, so name no more than the
                  desktop takes to call the person idle. A line lets
                  its session ask every act held so for these seconds,
                  so name few. Left
                  unset, the act runs whoever they last wrote to. A
                  node from before the word leaves the whole act out,
                  and runs it for no one.
                '';
              };
              mostALine = lib.mkOption {
                type = lib.types.nullOr (lib.types.ints.between 1 4294967295);
                default = null;
                example = 1;
                description = ''
                  How many runs one line of the person's lets the
                  session they wrote it to, for an act held to their
                  line (`typedWithin`): the node counts the runs it
                  began for the newest line it saw them write to the
                  asking session, and refuses that session's ask past
                  this many, in words that say what the session does
                  instead, until they write to it again. Each session
                  is counted against its own line, so one that spent
                  its line keeps no other from the act, which `apart`
                  would. A run is counted as it begins, the person
                  asking at the machine itself is counted against no
                  line, and the node holds the count in memory alone,
                  with the line. Left unset, the act runs as often as
                  it is asked within the line's seconds. A node from
                  before the word leaves the whole act out, and runs
                  it for no one.
                '';
              };
              says = lib.mkOption {
                type = lib.types.singleLineStr;
                example = "starts the builder again";
                description = "What the act does, in one line, as a session choosing it reads it.";
              };
              program = lib.mkOption {
                type = lib.types.package;
                internal = true;
                readOnly = true;
                description = "The command and its words as one program of the store that takes no argument.";
              };
              asRoot = lib.mkOption {
                type = lib.types.package;
                internal = true;
                readOnly = true;
                description = "What a Mac's node runs for the act, which its system links: sudo, never asking, on that one program.";
              };
              asAccount = lib.mkOption {
                type = lib.types.package;
                internal = true;
                readOnly = true;
                description = "What a node runs for an act its own account does, which the system links: the command, ended once it outlasts its seconds.";
              };
            };
            config = {
              # A unit hands its program nothing of whoever started it.
              # A Mac's sudo keeps some of its caller's environment, its
              # folder and what it reads, so there the program drops all
              # three before the command runs.
              program =
                let
                  command = lib.escapeShellArgs config.command;
                in
                pkgs.writeShellScript "mycelium-act-${name}" (
                  if onMac then "cd /\nexec /usr/bin/env -i ${command} </dev/null" else "exec ${command}"
                );
              asRoot = pkgs.writeShellScriptBin "mycelium-acts-${name}" "exec /usr/bin/sudo -n ${config.program}";
              # The node hands an act no environment, no folder but the
              # root and nothing to read; the program takes none of its
              # own either, so it does the same started by anything
              # else of the account.
              asAccount =
                let
                  tool = name: "${pkgs.coreutils}/bin/${name}";
                  ended = "${tool "timeout"} ${toString config.lasts}";
                  # An act that only reads sees every file system as it
                  # is and may write to none, has a `/tmp` that goes
                  # with it and the few devices any program opens, as
                  # `/dev/null`, which a folder bound read-only would
                  # refuse it, reaches no network, and ends with what
                  # started it.
                  fence = "--ro-bind / / --dev /dev --tmpfs /tmp --unshare-net --die-with-parent --new-session";
                  bwrap = "${pkgs.bubblewrap}/bin/bwrap";
                  # One that reaches the network sees the machine as
                  # that one does, less every folder a socket or a
                  # secret of the account's might be in: its home, but
                  # for what the act names of it, and `/run`, `/var`
                  # and `/nix/var`, each empty and gone with it. It
                  # sees no program but its own, so none's files or
                  # memory by way of `/proc`. Its network holds only
                  # the way out reach.py opens in it.
                  hidden = lib.concatMapStrings (folder: " --tmpfs ${lib.escapeShellArg folder}") [
                    "/tmp"
                    "/run"
                    "/var"
                    "/nix/var"
                    home
                  ];
                  seen = lib.concatMapStrings (
                    path:
                    let
                      whole = lib.escapeShellArg "${home}/${path}";
                    in
                    " --ro-bind-try ${whole} ${whole}"
                  ) config.sees;
                  # What the act writes of that home, made before the
                  # fence, which binds only what is there, and bound
                  # after what it sees, so a folder written within one
                  # seen is written.
                  written = map (path: lib.escapeShellArg "${home}/${path}") config.writes;
                  made = lib.concatMapStrings (whole: "${tool "mkdir"} -p -- ${whole} || exit\n") written;
                  # A link at such a folder, or on the way to it, would
                  # have the act write wherever it leads. So before
                  # anything is made or run the program reads the
                  # home's real path and each folder's, made or not,
                  # and ends, saying so, where a folder's is not the
                  # home's with the folder's name after it.
                  linked =
                    path:
                    "this act writes ${path} under the account's home, and a link stands at that folder or on the way to it, so nothing was started: ask again once no link stands there";
                  own = lib.optionalString (config.writes != [ ]) (
                    "home=$(${tool "realpath"} -- ${lib.escapeShellArg home}) || exit\n"
                    + lib.concatMapStrings (
                      path:
                      "[ \"$(${tool "realpath"} -m -- ${lib.escapeShellArg "${home}/${path}"})\" = \"$home\"/${lib.escapeShellArg path} ] "
                      + "|| { echo ${lib.escapeShellArg (linked path)} >&2; exit 1; }\n"
                    ) config.writes
                  );
                  kept = lib.concatMapStrings (whole: " --bind ${whole} ${whole}") written;
                  # What the act is told, in name order: each command
                  # run as the act's own is but for the fence, what it
                  # wrote held open from the third descriptor on, and
                  # bubblewrap handed each to lay where the act reads
                  # it, by way of reach.py, which hands on only those
                  # it is named.
                  tellers = lib.imap0 (at: name: {
                    inherit name;
                    held = toString (at + 3);
                    command = lib.escapeShellArgs config.told.${name};
                  }) (lib.attrNames config.told);
                  heard = lib.concatMapStrings (
                    teller:
                    "told=$(${tool "env"} -i ${ended} ${teller.command} </dev/null) || exit\n"
                    + "exec ${teller.held}<<<\"$told\"\n"
                  ) tellers;
                  named = lib.concatMapStrings (teller: "${teller.name}=${laid}/${teller.name} ") tellers;
                  holding = lib.concatMapStrings (teller: " --holding ${teller.held}") tellers;
                  handed = lib.concatMapStrings (
                    teller: " --ro-bind-data ${teller.held} ${laid}/${teller.name}"
                  ) tellers;
                  out = "${pkgs.python3.interpreter} ${./reach.py}";
                  reaching =
                    "${out}${
                      lib.concatMapStrings (name: " --host ${lib.escapeShellArg name}") config.reaches
                    }${holding} -- "
                    + "${bwrap} --ro-bind / / --dev /dev --proc /proc${hidden}${seen}${kept}${handed} "
                    + "--unshare-all --die-with-parent --new-session ${out} --within -- ";
                  fenced =
                    if config.reaches != [ ] then reaching else lib.optionalString config.reads "${bwrap} ${fence} ";
                  command = lib.escapeShellArgs config.command;
                  # The one word an act takes or is told, as the node
                  # hands it: the program's own first, passed on whole.
                  word = lib.optionalString (worded config || config.asker) " \"$1\"";
                  # An act that is fed reads what the node feeds it;
                  # any other reads nothing.
                  input = lib.optionalString (config.takes.input == null) " </dev/null";
                in
                pkgs.writeShellScriptBin "mycelium-acts-${name}" "cd /\n${own}${heard}${made}exec ${tool "env"} -i ${named}${ended} ${fenced}${command}${word}${input}";
            };
          }
        )
      );
      default = { };
      description = ''
        What this machine's node may do as root, or as its own account
        where an act says so, by name: each a fixed command a session
        asks for by its name and passes nothing to. An act may be asked
        twice and by any session the node answers, so name only what is
        harmless run again. That node is the one of the account's home
        realm: the node of a further realm the machine joins is told no
        act, and answers an act's name as one the machine doesn't
        declare.
      '';
    };

    actsDeclared = lib.mkOption {
      type = lib.types.attrsOf (lib.types.attrsOf lib.types.anything);
      internal = true;
      readOnly = true;
      description = "Each act as the machine's declaration says it to the node: the words to run, what it does, and, where it names them, how far apart its runs are held, the hyphae it runs for, how lately the person wrote to its asker and the most runs one such line lets.";
    };
  };

  config = {
    assertions = [
      {
        assertion = cfg.acts == { } || cfg.account != null;
        message = "jitsusama.mycelium.acts needs the account whose node does them, in jitsusama.mycelium.account.";
      }
      {
        assertion = cfg.acts == { } || cfg.account == null || plain cfg.account;
        message = "jitsusama.mycelium.acts needs an account of a-z, 0-9, _, - and ., opening with a letter or _, as sudoers takes one.";
      }
      {
        assertion = lib.all (act: !act.reads || act.as == "account") (lib.attrValues cfg.acts);
        message = "Each act in jitsusama.mycelium.acts that says it only reads is one the account does itself: as = \"account\".";
      }
      {
        assertion = !onMac || lib.all (act: !act.reads) (lib.attrValues cfg.acts);
        message = "No act in jitsusama.mycelium.acts says it only reads on a Mac, which has no fence to hold it to that yet.";
      }
      {
        assertion = lib.all (act: !worded act || act.as == "account") (lib.attrValues cfg.acts);
        message = "Each act in jitsusama.mycelium.acts that takes a word is one the account does itself: as = \"account\".";
      }
      {
        assertion = lib.all (act: !act.asker || act.as == "account") (lib.attrValues cfg.acts);
        message = "Each act in jitsusama.mycelium.acts that is told its asker is one the account does itself: as = \"account\".";
      }
      {
        assertion = lib.all (act: !act.asker || !worded act) (lib.attrValues cfg.acts);
        message = "No act in jitsusama.mycelium.acts is told its asker and takes a word too: its command is handed one word.";
      }
      {
        assertion = lib.all (act: lib.all rooted act.takes.path) (lib.attrValues cfg.acts);
        message = "Each folder a word may be under in jitsusama.mycelium.acts is a path from the root, at most 2048 bytes of printable ASCII with no space, quote or backslash, and no part of it is empty, `.` or `..`.";
      }
      {
        assertion = lib.all (act: act.takes.https == [ ] || act.takes.path == [ ]) (
          lib.attrValues cfg.acts
        );
        message = "No act in jitsusama.mycelium.acts takes an https address and a path both: its command is handed one word of one kind.";
      }
      {
        assertion = lib.all (act: act.takes.input == null || act.as == "account") (lib.attrValues cfg.acts);
        message = "Each act in jitsusama.mycelium.acts that is fed input is one the account does itself: as = \"account\".";
      }
      {
        assertion = lib.all (act: lib.all host (act.takes.https ++ act.reaches)) (lib.attrValues cfg.acts);
        message = "Each host in jitsusama.mycelium.acts is named in a-z, 0-9, . and -, at most 253 of them, opening and ending with a letter or digit.";
      }
      {
        assertion = lib.all (act: act.reaches == [ ] || (act.as == "account" && !act.reads && !onMac)) (
          lib.attrValues cfg.acts
        );
        message = "Each act in jitsusama.mycelium.acts that reaches hosts is one the account does itself on NixOS, as = \"account\", and says no reads = true, which is the fence with no way out.";
      }
      {
        assertion = lib.all (act: act.sees == [ ] || act.reaches != [ ]) (lib.attrValues cfg.acts);
        message = "Each act in jitsusama.mycelium.acts that names what it sees of the account's home names the hosts it reaches too: only that fence hides the rest.";
      }
      {
        assertion = lib.all (act: lib.all under act.sees) (lib.attrValues cfg.acts);
        message = "Each path an act in jitsusama.mycelium.acts sees is one under the account's home, opening with no slash and with no . or .. in it.";
      }
      {
        assertion = lib.all (act: act.writes == [ ] || act.reaches != [ ]) (lib.attrValues cfg.acts);
        message = "Each act in jitsusama.mycelium.acts that names what it writes of the account's home names the hosts it reaches too: only that fence keeps it from the rest.";
      }
      {
        assertion = lib.all (act: lib.all under act.writes) (lib.attrValues cfg.acts);
        message = "Each folder an act in jitsusama.mycelium.acts writes is one under the account's home, opening with no slash and with no part that is . or ..";
      }
      {
        assertion = lib.all (
          act: lib.all (seen: !lib.any (folder: within folder seen) act.writes) act.sees
        ) (lib.attrValues cfg.acts);
        message = "No act in jitsusama.mycelium.acts sees a path at or under a folder it writes, which it sees whole as it is.";
      }
      {
        assertion = lib.all (act: act.told == { } || act.reaches != [ ]) (lib.attrValues cfg.acts);
        message = "Each act in jitsusama.mycelium.acts that is told something names the hosts it reaches too: one with no such fence reads it for itself.";
      }
      {
        assertion = lib.all (act: lib.all variable (lib.attrNames act.told)) (lib.attrValues cfg.acts);
        message = "Each name an act in jitsusama.mycelium.acts is told something under is a variable's, in A-Z, 0-9 and _, opening with a letter, and neither HTTPS_PROXY nor one opening MYCELIUM_.";
      }
      {
        assertion = lib.all (
          act:
          lib.all (command: lib.hasPrefix "${builtins.storeDir}/" (lib.head command)) (
            lib.attrValues act.told
          )
        ) (lib.attrValues cfg.acts);
        message = "Each command an act in jitsusama.mycelium.acts is told by opens with a program in the store, by its whole path.";
      }
      {
        assertion = lib.all named (lib.attrNames cfg.acts);
        message = "Each name in jitsusama.mycelium.acts is 1 to 64 of a-z, 0-9 and -, opening with a letter or digit.";
      }
      {
        assertion = lib.all (act: lib.all hypha act.hyphae) (lib.attrValues cfg.acts);
        message = "Each hypha in jitsusama.mycelium.acts is named by its id: HYPH- or QEST-, its date of eight digits, a dash and its six capital letters or digits.";
      }
      {
        assertion = lib.all (act: act.mostALine == null || act.typedWithin != null) (
          lib.attrValues cfg.acts
        );
        message = "Each act in jitsusama.mycelium.acts that names the most runs a line lets (mostALine) names how lately that line was written too (typedWithin): its node counts runs against that line alone.";
      }
      {
        assertion = lib.all (act: lib.hasPrefix "${builtins.storeDir}/" (lib.head act.command)) (
          lib.attrValues cfg.acts
        );
        message = "Each command in jitsusama.mycelium.acts opens with a program in the store, by its whole path.";
      }
    ];

    # The seconds between runs go to the node only where an act names
    # them: the node reads the key left out as none, and the key in any
    # other shape than whole seconds as no act at all. The hyphae an
    # act runs for go the same way: left out, the node runs it for any
    # session, and an empty list would run it for none. The hosts a
    # word may be on go so too: left out, the node takes no word for
    # the act, and an empty list would run it for no ask. The folders
    # a word may be under go as the hosts do. And the most input it
    # is fed: left out, the node feeds the act nothing. And
    # whether it is told its asker: left out, the node tells it
    # nothing, and a node from before the word reads the row still. The
    # seconds since the person's line go as the seconds between runs
    # do: left out, the node holds the act to no line. The most runs
    # such a line lets go so too: left out, the node counts none.
    jitsusama.mycelium.actsDeclared = lib.mapAttrs (
      name: act:
      {
        runs = road name act;
        does = act.says;
      }
      // lib.optionalAttrs (act.apart != null) { apart_s = act.apart; }
      // lib.optionalAttrs (act.hyphae != [ ]) { inherit (act) hyphae; }
      // lib.optionalAttrs (worded act || act.takes.input != null) {
        takes =
          lib.optionalAttrs (act.takes.https != [ ]) { inherit (act.takes) https; }
          // lib.optionalAttrs (act.takes.path != [ ]) { inherit (act.takes) path; }
          // lib.optionalAttrs (act.takes.input != null) { inherit (act.takes) input; };
      }
      // lib.optionalAttrs act.asker { asker = true; }
      // lib.optionalAttrs (act.typedWithin != null) { typed_within_s = act.typedWithin; }
      // lib.optionalAttrs (act.mostALine != null) { most_a_line = act.mostALine; }
    ) cfg.acts;

    # A system links what its node runs for each act its account does
    # itself, and a Mac for each of root's too.
    environment.systemPackages =
      lib.mapAttrsToList (_: act: act.asAccount) (byAccount cfg.acts)
      ++ lib.optionals onMac (lib.mapAttrsToList (_: act: act.asRoot) (byRoot cfg.acts));

    # One line for each of root's acts, naming its one program with no
    # argument (`""`), so the account runs that as root and nothing
    # beside it.
    security.sudo.extraConfig = lib.mkIf (onMac && byRoot cfg.acts != { }) (
      lib.concatStrings (
        lib.mapAttrsToList (_: act: "${cfg.account} ALL=(root) NOPASSWD: ${act.program} \"\"\n") (
          byRoot cfg.acts
        )
      )
    );
  };
}
