# The check of what an act that reaches hosts writes and is told, apart
# from checks.nix beside this so neither file runs long: that one
# gathers this with its own and hands it what both read, each said
# there. It reads a machine's evaluation and runs nothing, as those do.
{
  act,
  acts,
  bareNixos,
  holds,
  lib,
  lines,
  refused,
  said,
  self,
  tool,
  wrong,
}:
let
  # An act the account does that reaches a host, sees a file of the
  # account's home, writes two folders of it and is told two things,
  # one by a command with a word a shell would split.
  keeping = bareNixos [
    self.nixosModules.workstation
    {
      jitsusama.mycelium.account = "someone";
      jitsusama.mycelium.acts = {
        posts-a-note = act // {
          as = "account";
          reaches = [ "pages.example" ];
          sees = [ "a-key" ];
          writes = [
            ".local/state/a tool"
            "notes"
          ];
          told = {
            WHAT_WAS_BID = [
              tool
              "--bid"
              "two words; $HOME"
            ];
            A_2ND = [ tool ];
          };
        };
        wakes-a-disk = act;
      };
      home-manager.users.someone.jitsusama.mycelium.declares.reach = [ "internet" ];
    }
  ];
in
{
  # An act that reaches hosts and names folders of the account's home
  # it writes has its program end first, saying so in at most 240
  # bytes, where a link stands at one or on the way to it, make each
  # before the fence and bind it there to be written, after what the
  # act sees; one that is told
  # something has its program run each command first, in name order,
  # with no environment and nothing on its input, ended at the act's
  # seconds, hold what it wrote open, hand that through reach.py to
  # bubblewrap, which lays it read-only under `/run/mycelium-act`, and
  # name that path in the command's environment; a command that fails
  # ends the program there. The node is said none of it. Either word
  # with no reach, a folder outside the account's home, something
  # seen at or under a folder written, a name no variable has or one
  # the fence's own programs read, and a command outside the store
  # are each refused in this module's words.
  mycelium-lays-what-a-reaching-act-writes-and-is-told =
    let
      tools = "${keeping.pkgs.coreutils}/bin";
      out = "${keeping.pkgs.python3.interpreter} ${./reach.py}";
      home = keeping.config.users.users.someone.home;
      laid = "/run/mycelium-act";
      reaches = {
        reaches = [ "pages.example" ];
      };
      # What the program says of a folder it writes that a link
      # stands at or before, and the line that says it: the folder as
      # a shell reads it, whole and under the home's real path.
      linked =
        folder:
        "this act writes ${folder} under the account's home, and a link stands at that folder or on the way to it, so nothing was started: ask again once no link stands there";
      own =
        folder: whole: under:
        "[ \"$(${tools}/realpath -m -- ${whole})\" = \"$home\"/${under} ] || { echo ${lib.escapeShellArg (linked folder)} >&2; exit 1; }";
    in
    holds "mycelium-lays-what-a-reaching-act-writes-and-is-told"
      "A NixOS machine naming an act that reaches hosts and writes folders of the account's home or is told something runs it with a folder a link stands at or before made or bound, or unsaid in 240 bytes, a folder unmade or bound read-only, a command it is told by run with an environment, with input or unended, what that wrote laid elsewhere or unnamed to the act's command, or the act's command run where one failed; says some of it to the node; or either word with no reach, a folder outside the home, something seen at or under a folder written, a name no variable has or the fence reads itself, or a command outside the store is refused nothing or more than its own line."
      (
        lines (acts keeping).posts-a-note.asAccount == [
          "cd /"
          "home=$(${tools}/realpath -- ${home}) || exit"
          (own ".local/state/a tool" "'${home}/.local/state/a tool'" "'.local/state/a tool'")
          (own "notes" "${home}/notes" "notes")
          "told=$(${tools}/env -i ${tools}/timeout 900 ${tool} </dev/null) || exit"
          ''exec 3<<<"$told"''
          "told=$(${tools}/env -i ${tools}/timeout 900 ${tool} --bid 'two words; $HOME' </dev/null) || exit"
          ''exec 4<<<"$told"''
          "${tools}/mkdir -p -- '${home}/.local/state/a tool' || exit"
          "${tools}/mkdir -p -- ${home}/notes || exit"
          (
            "exec ${tools}/env -i A_2ND=${laid}/A_2ND WHAT_WAS_BID=${laid}/WHAT_WAS_BID "
            + "${tools}/timeout 900 ${out} --host pages.example --holding 3 --holding 4 -- "
            + "${keeping.pkgs.bubblewrap}/bin/bwrap --ro-bind / / --dev /dev --proc /proc "
            + "--tmpfs /tmp --tmpfs /run --tmpfs /var --tmpfs /nix/var --tmpfs ${home} "
            + "--ro-bind-try ${home}/a-key ${home}/a-key "
            + "--bind '${home}/.local/state/a tool' '${home}/.local/state/a tool' "
            + "--bind ${home}/notes ${home}/notes "
            + "--ro-bind-data 3 ${laid}/A_2ND --ro-bind-data 4 ${laid}/WHAT_WAS_BID "
            + "--unshare-all --die-with-parent --new-session ${out} --within -- "
            + "${tool} </dev/null"
          )
        ]
        && lib.hasInfix "echo 'this act writes notes under the account'\\''s home, and a link stands" (
          own "notes" "${home}/notes" "notes"
        )
        && builtins.stringLength (linked ".local/state/a tool") <= 240
        &&
          lib.attrNames (said keeping).posts-a-note == [
            "does"
            "runs"
          ]
        && wrong { writes = [ "notes" ]; } "names what it writes of the account's home names the hosts"
        && lib.all (wrongly: wrong (reaches // { writes = [ wrongly ]; }) "Each folder an act") [
          ""
          "/etc"
          ".."
          "a/../b"
          "a//b"
          "./a"
          "a/"
        ]
        &&
          lib.all
            (
              seen:
              wrong (
                reaches
                // {
                  sees = [ seen ];
                  writes = [ "notes" ];
                }
              ) "at or under a folder it writes"
            )
            [
              "notes"
              "notes/one"
            ]
        &&
          refused {
            jitsusama.mycelium.account = "someone";
            jitsusama.mycelium.acts.reads-a-page =
              act
              // reaches
              // {
                as = "account";
                sees = [
                  "notes-2"
                  "a"
                ];
                writes = [
                  "notes"
                  "a/b"
                ];
              };
          } == [ ]
        && wrong { told.A = [ tool ]; } "that is told something names the hosts"
        && lib.all (wrongly: wrong (reaches // { told.${wrongly} = [ tool ]; }) "Each name an act") [
          "a"
          "1A"
          "A-B"
          "A B"
          "HTTPS_PROXY"
          "MYCELIUM_ACT_REACH"
          "MYCELIUM_A"
        ]
        && wrong (reaches // { told.A = [ "a-tool" ]; }) "is told by opens with a program in the store"
      );
}
