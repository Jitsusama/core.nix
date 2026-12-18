# The heads of the refs this machine's cells may sense (home.nix's
# `readers.refs`): the `refs` source said in the node's table of senses,
# and the reader that reads it. A cell waiting for a repository's main
# to move, or for a branch of its own to land or to go, once asked git
# for it each minute itself; with this, it senses the ref and is told
# the new head when the reader finds one, so the asking is one
# machine's, once a round, however many cells wait.
#
# A unit is `refs/WORD/main`, WORD naming a repository the machine says
# here, since a table's word is lowercase letters, digits and `-` and so
# holds no host, owner or dot; which repository a word reads is the
# machine's to say, and a cell can sense no other. Its one field, `head`,
# is the ref's commit in lowercase hex.
#
# A branch by its name is `refs/WORD/heads/NAME`, the name's `/` the
# unit's own, of one part to four: `refs/WORD/heads/someone/a-branch`.
# Each part is a level the table says as `name`, which a cell spells and
# no reader may: the node keeps a line of such a unit, and tells it,
# only for a sense of that very unit, so the one name a cell is told is
# one it said. A named branch the repository doesn't hold is said with
# a head of forty zeros (refs-git.sh). These shapes are said only where
# the mycelium the machine's nodes are built from reads `name` as a
# level, since a node takes a table whole or not at all, and one built
# before it would shut every unit over the word.
#
# A ref the repository keeps beside its branches, which a machine names
# under `others` by the two words after `refs/`, is
# `refs/WORD/FIRST/SECOND`: `judged/main` is `refs/judged/main`, sensed
# as `refs/WORD/judged/main`. Both its parts are words the table lists,
# so a sense above it, of `refs/WORD/judged` or of the word alone, is
# told it too: the reader is handed these refs beside the URL and reads
# each for a unit above it.
#
# The reader is the changes reader's own (sense-reader), run for `refs`,
# with each word a host whose program is refs-git (refs-git.sh) given
# that repository's URL. It asks the node each round what is wanted and
# runs refs-git only for a word some cell wants, so a machine where no
# cell waits asks no repository anything. Its rounds begin on a second of
# the minute set by the machine's own identity rather than on the
# minute's edge, so the machines that read one repository don't all ask
# it at once, and refs-git waits longer after each read that fails.
{
  config,
  lib,
  pkgs,
  # The units that make a reader's rounds (rounds.nix), given a source.
  rounds,
  # Each realm the machine has a node in.
  realms,
  # The mycelium the machine's nodes are built from, whose source says
  # whether they read a level said as `name`.
  mycelium,
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (cfg.readers) refs;
  words = lib.attrNames refs.repositories;
  refsGit = pkgs.writeShellApplication {
    name = "mycelium-refs-git";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.gawk
      pkgs.git
      pkgs.jq
    ];
    text = builtins.readFile ./refs-git.sh;
  };
  # A program a word, which refs-git reads that word's repository by,
  # told the refs beside its branches that a unit above them reads.
  program =
    word: url:
    pkgs.writeShellScript "refs-git-${word}" ''
      exec ${lib.getExe refsGit} "$1" ${lib.escapeShellArgs ([ url ] ++ refs.others)}
    '';
  told = pkgs.writeText "sense-reader-refs.json" (
    builtins.toJSON {
      hosts = lib.mapAttrs (word: url: {
        programs = [ (toString (program word url)) ];
        credential = null;
        # Half a round short of `every`, so a round that comes a
        # moment sooner than the one a minute before isn't passed by.
        every = refs.every - 30;
      }) refs.repositories;
    }
  );
  opened = lib.filter (lib.hasPrefix "refs/") (
    cfg.senses.open ++ cfg.senses.fenced ++ cfg.senses.unfenced
  );
  # Whether the nodes read a level said as `name`, and the file of
  # their source that says so (names.nix).
  names = import ./names.nix { inherit lib mycelium; };
  inherit (names) levels;
  readsNames = names.reads;
  # The most parts a branch's name is sensed by. With main and the most
  # refs a machine may name beside the branches, they are the eight
  # shapes of unit a table may say of one source.
  deepest = 4;
  mostOthers = 3;
  isOther = ref: builtins.match "[a-z][a-z0-9-]{0,31}/[a-z][a-z0-9-]{0,31}" ref != null;
  # A ref that reads as a branch, which `main` and `heads` already say.
  isBranch = ref: lib.hasPrefix "heads/" ref;
  # The longest a round can take, as the changes reader's is counted
  # (default.nix), with one program a word.
  longest = 30 + 75 * lib.length realms + 65 * lib.length words;
  isWord = word: builtins.match "[a-z][a-z0-9-]{0,31}" word != null;
  # A URL that holds a secret in it, which the reader would write to
  # its journal and the store would show every account: a password
  # beside any user, or over the web any user at all, which is how a
  # token is given. An ssh user, as git@, is a name and no secret.
  signedIn = lib.filterAttrs (
    _: url:
    builtins.match "[a-z][a-z0-9+.-]*://[^/@]*:[^/@]*@.*" url != null
    || builtins.match "https?://[^/@]+@.*" url != null
  ) refs.repositories;
in
{
  options.readers.refs = {
    repositories = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = {
        library = "https://git.example/someone/library.git";
      };
      description = ''
        The repositories whose refs this machine's cells may sense, each
        by the word its units go by, with the URL git reads it from, as
        the account's own git signs in to it: its main branch as
        `refs/WORD/main`, a branch by its name as `refs/WORD/heads/NAME`
        where the machine's nodes read a name, and each ref `others`
        names. A cell that may sense `refs/WORD` may so ask after any
        branch of that repository by its name, and is told its head or
        that the repository holds none; opening `refs/WORD/main` in
        `senses` is the narrower row, of the main branch alone. A URL
        holding a password or token is refused, since the
        reader writes its URLs to its journal and the store shows them to
        every account, and git asks nobody for a sign-in it lacks, nor is
        ssh handed the account's agent, so an ssh URL is read by a key
        that asks for no passphrase, PIN or touch. Naming
        one says the `refs` source to the node and reads it
        for cells; which cells may sense it is `senses`' to say, so a
        unit of it is opened there too. None by default, and with none
        nothing is said or read.
      '';
    };
    others = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "judged/main" ];
      description = ''
        The refs beside its branches that this machine's cells may sense
        in each repository named, each by the two words after `refs/`:
        `judged/main` is the ref `refs/judged/main`, sensed as
        `refs/WORD/judged/main` and read by the same one ask of the
        repository as its branches. Each word is a lowercase letter, then
        up to 31 lowercase letters, digits and `-`; at most three are
        named, none twice and none under `heads`, which names a branch.
        One a repository doesn't hold is left unsaid. None by default.
      '';
    };
    every = lib.mkOption {
      type = lib.types.ints.between 60 86400;
      default = 60;
      description = ''
        How many seconds pass between two reads of one repository, to
        the nearest minute. The rounds come each minute, at a second of
        it set by the machine's identity, and a repository is read only
        in a round where a cell wants it and at least half a minute less
        than this has passed since its last read.
      '';
    };
  };

  # The table's source, said wherever a repository is named.
  source = lib.mkIf (words != [ ]) {
    refs = {
      units = [
        [
          words
          [ "main" ]
        ]
      ]
      ++ map (ref: [ words ] ++ map lib.singleton (lib.splitString "/" ref)) refs.others
      ++ lib.optionals readsNames (
        lib.genList (
          at:
          [
            words
            [ "heads" ]
          ]
          ++ lib.genList (_: "name") (at + 1)
        ) deepest
      );
      fields.head = "hex";
      about = "The head of a ref of a repository the machine names by WORD: refs/WORD/main is its main, refs/WORD/heads/NAME a branch by its name, the name's slashes the unit's own, and refs/WORD/FIRST/SECOND a ref it keeps beside its branches.";
      means.head = "The ref's commit in lowercase hex, forty zeros for a named branch the repository doesn't hold.";
    };
  };

  # Whether the machine's nodes read a level said as `name`, for a
  # module that says a source with one (said.nix).
  inherit readsNames;

  # Whether a cell may sense a ref of a repository named here.
  sensed = words != [ ] && opened != [ ];

  units = rounds {
    source = "refs";
    reads = "the branch heads";
    inherit told longest;
    # The rounds come each minute, whatever each repository's `every`.
    every = 60;
    # Each minute at a second of it the machine's identity sets
    # (systemd.timer(5)'s RandomizedOffsetSec, derived as
    # FixedRandomDelay's is), the same second on each round and on
    # each start, so many machines reading one repository spread
    # their asking over the minute.
    schedule = {
      OnCalendar = "*:*:00";
      RandomizedOffsetSec = "59s";
      AccuracySec = "1s";
    };
  };

  # Said at the switch where the nodes read no name, since a cell there
  # is refused a branch by a line that speaks of the table, and nothing
  # else says the nodes are older than this file.
  warnings = lib.optional (words != [ ] && !readsNames) (
    "jitsusama.mycelium.readers.refs.repositories names ${lib.concatStringsSep ", " words}, "
    + "but the mycelium this machine's nodes are built from reads no level said as `name` "
    + "(no such line in its ${levels}), so a branch is sensed by its name nowhere here: "
    + "`refs/WORD/heads/NAME` is refused at the want until `nodeFrom`, or the mycelium "
    + "the machine is built from, is one that reads it. Its main is sensed as before."
  );

  assertions = [
    {
      assertion = lib.all isWord words;
      message = "jitsusama.mycelium.readers.refs.repositories names a word no table takes: ${
        lib.concatStringsSep ", " (lib.filter (word: !isWord word) words)
      }. A word is a lowercase letter, then up to 31 lowercase letters, digits and '-'.";
    }
    {
      assertion =
        lib.all (ref: isOther ref && !isBranch ref) refs.others
        && lib.length refs.others <= mostOthers
        && lib.unique refs.others == refs.others;
      message = "jitsusama.mycelium.readers.refs.others names what no table takes as a ref beside the branches: ${lib.concatStringsSep ", " refs.others}. Each is the two words after 'refs/', as 'judged/main', a word a lowercase letter then up to 31 lowercase letters, digits and '-'; at most ${toString mostOthers} are named, none twice and none under 'heads', which a branch's name is sensed by.";
    }
    {
      assertion = signedIn == { };
      message = "jitsusama.mycelium.readers.refs.repositories gives a URL holding a password or token for ${lib.concatStringsSep ", " (lib.attrNames signedIn)}: the reader writes its URLs to its journal, so give the URL alone and sign in by git's own credential helper.";
    }
  ];
}
