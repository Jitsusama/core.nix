# The shape of what the home realm's node lends the worker machines it made
# (home.nix's `lend`), in the names of the file mycelium reads. It changes
# only when what mycelium's lender reads, or what it may be trusted with,
# does, apart from how the node is run.
{ lib }:
let
  # A lend's upstream socket, relative to the node's runtime folder: no
  # part of it starts with a dot, so `..` can't climb out of it.
  socket = lib.types.strMatching "([A-Za-z0-9_-][A-Za-z0-9._-]*/)*[A-Za-z0-9_-][A-Za-z0-9._-]*";
  # Dollars a million tokens. Mycelium refuses a price below nothing, as
  # it would reserve less than a request may cost; and one of nothing is
  # refused here, as a model priced so would spend past any daily cap.
  dollars = lib.types.numbers.positive;
  # What one model costs, as mycelium's lender reads it.
  price = lib.types.submodule {
    options = {
      input = lib.mkOption {
        type = dollars;
        description = "Dollars a million tokens asked.";
      };
      output = lib.mkOption {
        type = dollars;
        description = "Dollars a million tokens answered.";
      };
      cache_write = lib.mkOption {
        type = lib.types.nullOr dollars;
        default = null;
        description = ''
          Dollars a million tokens written to the model's cache, or null for
          a quarter more than `input`.
        '';
      };
      cache_read = lib.mkOption {
        type = lib.types.nullOr dollars;
        default = null;
        description = ''
          Dollars a million tokens read from the model's cache, or null for
          `input`.
        '';
      };
      most_output = lib.mkOption {
        type = lib.types.ints.positive;
        description = ''
          The most tokens a request may ask it to answer with, in its
          `max_tokens`, past which the request is refused.
        '';
      };
    };
  };
in
lib.types.submodule {
  options = {
    vms = lib.mkOption {
      type = lib.types.nonEmptyListOf (
        lib.types.submodule {
          options = {
            prefix = lib.mkOption {
              type = lib.types.strMatching "[a-z0-9-]+";
              description = ''
                The start of the names of the machines this lend is for. A
                machine whose name starts as none does is refused. No
                prefix here may start another.
              '';
            };
            budget = lib.mkOption {
              type = lib.types.str;
              description = ''
                The budget, in `budgets`, their requests are carried through
                where they name none.
              '';
            };
            also = lib.mkOption {
              type = lib.types.listOf lib.types.str;
              default = [ ];
              description = ''
                The other budgets, in `budgets`, they may name, as a forge
                beside their models.
              '';
            };
            requests_a_day = lib.mkOption {
              type = lib.types.ints.positive;
              description = ''
                How many requests each machine may make a day, through all
                its budgets, past which each is refused.
              '';
            };
            usd_a_day = lib.mkOption {
              type = lib.types.nullOr lib.types.numbers.positive;
              default = null;
              example = 25;
              description = ''
                How many dollars of model calls each machine may spend a day,
                by UTC, past which each is refused; or null to lend them no
                model at all. Each request reserves the most its tokens can
                cost at its model's prices before it is sent, and is settled
                to the tokens its answer says it used, so requests asked at
                once can't pass it by tokens. What a model charges other than
                by these prices, such as a server tool's use or a longer-lived
                cache write, isn't counted here. The cap is each machine's,
                not the prefix's: the budget's spend_watch allowance is what
                holds them all, once spend-watch's feeds say what was spent,
                which may be some minutes after it was.
              '';
            };
            hands = lib.mkOption {
              type = lib.types.nullOr lib.types.str;
              default = null;
              example = "models";
              description = ''
                The budget, in `budgets`, each machine is handed to lend its
                own sessions from, its key with it, so their calls go
                straight up from it rather than through this machine; or
                null to carry every call through this machine. Its
                `upstream` is read on the machine handed it, relative to
                that machine's runtime folder, and a machine's own lend asks
                by a budget's name, so the budget handed is the one it asks
                by. A hand lapses 25 minutes after it was last sent, and
                `mycelium lend cut` stops the machine lending from it at
                once; the machine still knows the key, so only rotating it
                recalls it. A machine handed one needs a `usd_a_day`.
              '';
            };
          };
        }
      );
      description = "The machines lent to, each by the start of its name.";
    };
    budgets = lib.mkOption {
      type = lib.types.attrsOf (
        lib.types.submodule {
          options = {
            upstream = lib.mkOption {
              # Whatever answers at the upstream reads every lent
              # machine's requests, its sessions' prompts, is handed
              # the key, and is taken as the model; and mycelium
              # doesn't ask who owns the socket. So it is only ever
              # within the node's runtime folder, XDG_RUNTIME_DIR, the
              # account's own at 0700, where fenced agents have one of
              # their own; never a whole path, which could lie in a
              # folder another account binds first, as /tmp. mycelium's
              # lender joins a relative upstream onto the folder
              # place::login_runtime finds, and refuses the request when
              # there is none.
              type = socket;
              example = "model-relay/agents.sock";
              description = ''
                The socket each request goes on to, relative to the node's
                runtime folder, and nowhere else.
              '';
            };
            host = lib.mkOption {
              type = lib.types.strMatching "[A-Za-z0-9.-]+(:[0-9]{1,5})?";
              description = "The host the requests are for, with no scheme.";
            };
            kind = lib.mkOption {
              type = lib.types.enum [
                "models"
                "forge"
              ];
              default = "models";
              description = ''
                What answers at the upstream: a model relay, told nothing of
                who asked, or a forge, told which machine asked, since it
                signs and pushes for each by name.
              '';
            };
            paths = lib.mkOption {
              # mycelium matches each exactly, or everything below it
              # when it ends `/*`, and only over plain bytes, refusing
              # a `.` or `..` part. So each names at least one plain
              # part: never `/` or `/*` alone, which would lend every
              # path the host has, nor a path no request could match.
              type = lib.types.nonEmptyListOf (
                lib.types.addCheck (lib.types.strMatching "(/[A-Za-z0-9_.-]+)+(/[*])?") (
                  path: !lib.any (part: part == "." || part == "..") (lib.splitString "/" path)
                )
              );
              description = ''
                The paths a request may ask for, each exactly, or with all
                below it where it ends `/*`; any other is refused.
              '';
            };
            auth_header = lib.mkOption {
              type = lib.types.strMatching "[A-Za-z0-9-]+";
              description = ''
                The header the key goes in. The machine's own of that name
                is dropped.
              '';
            };
            key = lib.mkOption {
              # Its program in the Nix store, with no `.` or `..` part
              # that could climb out of it, and carrying the context of
              # a store path, so the lend file keeps it from the garbage
              # collector and a bare string is refused. That shows the
              # word was spliced from a store path, not which package's,
              # nor that the program can't be a link to a file the
              # account writes, or that the words after it don't name
              # one: the account, trusted as home.nix's lendArgs says,
              # may do either.
              type = lib.types.nullOr (
                lib.types.addCheck (lib.types.nonEmptyListOf lib.types.str) (
                  words:
                  let
                    program = lib.head words;
                  in
                  lib.hasPrefix "${builtins.storeDir}/" program
                  && builtins.hasContext program
                  && !lib.any (part: part == "." || part == "..") (lib.splitString "/" program)
                )
              );
              default = null;
              description = ''
                The command, its program by its path in the Nix store, that prints
                the header's whole value on one line, which the node never
                logs; or null where the upstream adds its own.
              '';
            };
            prices = lib.mkOption {
              type = lib.types.nullOr (lib.types.attrsOf price);
              default = null;
              example = lib.literalExpression ''
                {
                  claude-sonnet-4-5 = {
                    input = 3;
                    output = 15;
                    cache_write = 3.75;
                    cache_read = 0.3;
                    most_output = 64000;
                  };
                }
              '';
              description = ''
                What each model a models budget may be asked costs, by the
                name a request gives in its `model`; a model not named, or
                every model where this is null, is refused.
              '';
            };
            spend_watch = lib.mkOption {
              type = lib.types.nullOr (lib.types.strMatching "[A-Za-z0-9_.-]+");
              default = null;
              example = "proxy";
              description = ''
                The budget in spend-watch whose money a models budget's
                requests spend. Each is refused while spend-watch is silent of
                it, or says it is past an allowance; and every one is refused
                where this is null.
              '';
            };
          };
        }
      );
      description = "The budgets a machine may be lent through, by name.";
    };
    feeds = lib.mkOption {
      type = lib.types.attrsOf (
        lib.types.submodule {
          options = {
            command = lib.mkOption {
              # Each a word that holds no line break, so the file the node
              # reads says the command as it is said here.
              type = lib.types.nonEmptyListOf (lib.types.strMatching "[^\n]+");
              example = [
                "/run/current-system/sw/bin/mint"
                "token"
              ];
              description = ''
                The command that mints the token here, its program first and
                by its absolute path, as the node runs it whole.
              '';
            };
            every_s = lib.mkOption {
              type = lib.types.nullOr lib.types.ints.positive;
              default = null;
              description = ''
                How many seconds a token minted stands for, for a command
                whose token says no expiry of its own; null for one whose
                token says its own.
              '';
            };
          };
        }
      );
      default = { };
      example = lib.literalExpression ''
        {
          forge.command = [ "/run/current-system/sw/bin/mint" "token" ];
        }
      '';
      description = ''
        The tokens the node feeds the machines it lends to, beside their
        lend, each by the name a worker writes it as, with the command
        that mints it here. The node is told them in a store file of their
        own, as it is told the lend; none, as by default, feeds none.
      '';
    };
  };
}
