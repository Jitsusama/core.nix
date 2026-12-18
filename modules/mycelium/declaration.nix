# What a machine declares of itself, in mycelium's words, as the JSON the
# node and the machine's commands read (home.nix writes it twice: in the
# store for the node, and in the account's config folder for the rest).
{
  lib,
  callIsOn,
  acts,
  # The sources of the mycelium the machine's nodes start as and of the
  # one its link keys run, each as a flake's input is.
  builds,
}:
cfg:
let
  # Only the fences a machine says run here, in mycelium's shape. An
  # agent's `mycelium run` in a fenced or strict one starts through the
  # fence's launcher, Landlock's on Linux and sandbox-exec's on a Mac; one
  # unfenced takes none, as no agent asks as unfenced. A held start an agent
  # asks for as fenced or strict goes through it too, except, on Linux and
  # on a Mac declaring `piFencesItself`, the realm's agent program, as
  # `agents` names it or else pi, which the node starts told the fence to
  # keep instead, so only what that program fences itself is fenced.
  # Doors accepted for other machines are said only once some machine is
  # named, as an empty allowance means what none does.
  fenced = lib.mapAttrs (
    kind: doors:
    removeAttrs doors [ "accepts" ]
    // lib.optionalAttrs (doors.accepts != { }) { inherit (doors) accepts; }
    // runsIn kind
  ) (lib.filterAttrs (_: doors: doors != null) cfg.declares.fence);
  # Each need as mycelium reads it, from the words `--need` takes: cloud
  # and trees alone, and every other as its kind keyed to its value.
  need =
    said:
    let
      kind = lib.head (lib.splitString "=" said);
    in
    if
      lib.elem said [
        "cloud"
        "trees"
      ]
    then
      said
    else
      { ${kind} = lib.removePrefix "${kind}=" said; };
  needsIn = map (rule: rule // { needs = map need rule.needs; }) cfg.declares.needsIn;
  # Each preference as a need is, its folder and words left out where none
  # is said, as mycelium writes them.
  prefersIn = map (
    rule:
    {
      prefers = map need rule.prefers;
    }
    // lib.optionalAttrs (rule.folders != [ ]) { inherit (rule) folders; }
    // lib.optionalAttrs (rule.words != [ ]) { inherit (rule) words; }
    // lib.optionalAttrs (rule.beginsIn != null) { begins_in = rule.beginsIn; }
    // lib.optionalAttrs (rule.told != null) { inherit (rule) told; }
  ) cfg.declares.prefersIn;
  lively = cfg.declares.keptLively;
  # Whether a source's `mycelium ssh` lets a link key's `bulk` ask through
  # to the end that lands a bulk stream (mycelium/src/ssh.rs), as a pattern
  # a whole line of it matches, so a comment naming the ask doesn't. The
  # source is read rather than its date, since a branch cut before the ask
  # may be dated after it; it shows the code names the ask, of the source
  # the module was given, assuming its package is built from that. A source
  # with no file to read serves none.
  bulkAsk =
    ''[[:space:]]*[[]program, "bulk", "--realm", asked[]] '' + "if is_mycelium[(]program[)] => [{]";
  servesBulk =
    mycelium:
    let
      file = "${mycelium}/src/ssh.rs";
    in
    mycelium ? outPath
    && builtins.pathExists file
    && lib.any (line: builtins.match bulkAsk line != null) (
      lib.splitString "\n" (builtins.readFile file)
    );
  runsIn =
    kind:
    lib.optionalAttrs (cfg.fenceRuns != null && kind != "none") {
      runs = cfg.fenceRuns;
    };
in
builtins.toJSON (
  {
    inherit (cfg.declares) reach outlives taints;
    # Beside the networks it names, the node of every machine that declares
    # itself says whether a call is on there, as `reached.call`: a-call-is-on only asks the sound
    # server whether a program records (Core Audio's process list on a
    # Mac), opens no device and needs no microphone grant, and the node
    # publishes its yes or no alone. Another of the person's machines
    # brakes its builds by it (modules/slices, jobs-sorter's elsewhere.rs),
    # and its a-call-is-on counts it a call there too, so the probe asks
    # about this machine alone (`--here`): asking its peers as well, two
    # machines would each hold up the other's call for ever.
    probes =
      lib.mapAttrs (
        _: probe: if builtins.isList probe then { run = probe; } else { connect = probe; }
      ) cfg.declares.probes
      // {
        call.run = [
          callIsOn
          "--here"
        ];
      };
    costs_money = cfg.declares.costsMoney;
  }
  // lib.optionalAttrs (cfg.agents != { }) { inherit (cfg) agents; }
  # What the machine's system lets its node do as root, by name
  # (acts/system.nix), said only where it names one, so a machine
  # that names none declares what it did.
  // lib.optionalAttrs (acts != { }) { inherit acts; }
  # The repositories it lays commits of, by name, each with the words
  # that lay one (../mycelium-repositories/home.nix), said only where it
  # names one.
  // lib.optionalAttrs (cfg.repositoriesDeclared != { }) {
    repositories = cfg.repositoriesDeclared;
  }
  // lib.optionalAttrs (cfg.declares.within != null) { inherit (cfg.declares) within; }
  // lib.optionalAttrs (cfg.declares.hosts != [ ]) { inherit (cfg.declares) hosts; }
  // lib.optionalAttrs (needsIn != [ ]) { needs_in = needsIn; }
  // lib.optionalAttrs (prefersIn != [ ]) { prefers_in = prefersIn; }
  // lib.optionalAttrs (fenced != { }) { fence = fenced; }
  // lib.optionalAttrs cfg.declares.piFencesItself { pi_fences_itself = true; }
  // lib.optionalAttrs (cfg.declares.leavesBy != null) { leaves_by = cfg.declares.leavesBy; }
  # That its node takes a bulk stream, said only where both builds serve
  # the ask: a machine that named an older one for either says nothing,
  # and a session carried there packs no scratch in parts for a road that
  # would end in a refusal.
  // lib.optionalAttrs (lib.all servesBulk builds) { takes_bulk = true; }
  # Both words as given, since the node resolves where the program leads
  # itself, at each proof; left out whole where the machine names none.
  // lib.optionalAttrs (cfg.provesSurfaces != null) {
    proves_surfaces = { inherit (cfg.provesSurfaces) unit program; };
  }
  # The program whose word of where the person's keys go its node takes,
  # as given, for the same reason; left out where the machine names none.
  // lib.optionalAttrs (cfg.provesKeys != null) {
    proves_keys = { inherit (cfg.provesKeys) program; };
  }
  // lib.optionalAttrs (lively != null) {
    kept_lively = {
      inherit (lively) cpu;
    }
    // lib.optionalAttrs (lively.memoryAvailable != null) {
      memory_available = lively.memoryAvailable;
    }
    // lib.optionalAttrs (lively.memoryFull != null) {
      memory_full = lively.memoryFull;
    }
    // lib.optionalAttrs (lively.ioFull != null) {
      io_full = lively.ioFull;
    }
    // lib.optionalAttrs (lively.ioFullFrom != [ ]) {
      io_full_from = lively.ioFullFrom;
    };
  }
)
