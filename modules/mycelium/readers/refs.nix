# The heads of the branches this machine's cells may sense (home.nix's
# `readers.refs`): the `refs` source said in the node's table of senses,
# and the reader that reads it. A cell waiting for a repository's main
# to move once asked git for it each minute itself; with this, it senses
# `refs/WORD/main` and is told the new head when the reader finds one,
# so the asking is one machine's, once a round, however many cells wait.
#
# A unit is `refs/WORD/main`, WORD naming a repository the machine says
# here, since a table's word is lowercase letters, digits and `-` and so
# holds no host, owner or dot; which repository a word reads is the
# machine's to say, and a cell can sense no other. Its one field, `head`,
# is the branch's commit in lowercase hex.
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
  # A program a word, which refs-git reads that word's repository by.
  program =
    word: url:
    pkgs.writeShellScript "refs-git-${word}" ''
      exec ${lib.getExe refsGit} "$1" ${lib.escapeShellArg url}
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
        The repositories whose main branch this machine's cells may
        sense, each by the word its units go by, `refs/WORD/main`, with
        the URL git reads it from, as the account's own git signs in to
        it; a URL holding a password or token is refused, since the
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
      ];
      fields.head = "hex";
    };
  };

  # Whether a cell may sense a branch of a repository named here.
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

  assertions = [
    {
      assertion = lib.all isWord words;
      message = "jitsusama.mycelium.readers.refs.repositories names a word no table takes: ${
        lib.concatStringsSep ", " (lib.filter (word: !isWord word) words)
      }. A word is a lowercase letter, then up to 31 lowercase letters, digits and '-'.";
    }
    {
      assertion = signedIn == { };
      message = "jitsusama.mycelium.readers.refs.repositories gives a URL holding a password or token for ${lib.concatStringsSep ", " (lib.attrNames signedIn)}: the reader writes its URLs to its journal, so give the URL alone and sign in by git's own credential helper.";
    }
  ];
}
