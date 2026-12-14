# The reader of the cat's walk (walk-read.nix) shown refusing what it's for as
# well as passing, for modules/theme/checks.nix's check that the walk is read
# only from its frozen lists; its own file, as it changes only with the code
# planted for the reader, where pose-refusals.nix changes with the drawings
# planted for the pose rules.
{
  lib,
  walkRead,
}:
let
  walkIn = file: (walkRead file).walk;
  # Code read as no walk is judged by the reader's own faults alone, and
  # code read as a walk by the walk it reads, so a fault in the pose rules
  # isn't blamed on it.
  refused =
    walk:
    if walk ? read then
      walk.strides == walk.read
    else
      walk.strides == [ ]
      && lib.elem walk.wanted walk.faults
      && (!(walk.first or false) || lib.head walk.faults == walk.wanted);
  drawnSaid = ''["walkingA", "walkingC", "walkingB", "walkingD"]'';
  walksSaid = walksOf drawnSaid;
  stridingSaid = "const STRIDING = Object.freeze({ goes: WALKS, climbs: WALKS });";
  # A walk unlike the drawn one, so reading a copy of that instead fails.
  skidded = walksOf ''["walkingA", "walkingB"]'';
  # Either declared as a constant of its own, frozen.
  walksOf = list: "const WALKS = Object.freeze(${list});";
  stridingOf = strides: "const STRIDING = Object.freeze({ ${strides} });";
  # Code read as no walk, and the rule it's refused by.
  walkedOf = wanted: ways: {
    strides = walkIn ways;
    reason = "code to be read as no walk";
    inherit wanted;
    inherit (walkRead ways) faults;
  };
  quoted = walkedOf "WALKS frozen as quoted words";
  byWalks = walkedOf "STRIDING frozen as strides by WALKS";
  elsewhere = walkedOf "WALKS named nowhere else";
  once = walkedOf "WALKS and STRIDING each declared once";
  # Said first of all, as the cause of the rest.
  found =
    ways:
    let
      wanted = "WALKS and STRIDING each found outside a comment";
    in
    walkedOf wanted ways // { first = true; };
  codeWalks = [
    # A copy commented out above is no walk of the cat's: the one
    # below it is read as its own, which the copy is not.
    {
      strides = walkIn belowCopy;
      inherit (walkRead belowCopy) faults;
      read = [
        "walkingA"
        "walkingB"
      ];
      reason = "the walk below a copy commented out, read as its own";
    }
    (quoted "")
    (found "")
    (found "/* ${walksSaid}\n${stridingSaid} */")
    (found "/* ${walksSaid} */\n${stridingSaid}")
    (found "${walksSaid}\nconst glob = \"src/*\";\n${stridingSaid}")
    (byWalks walksSaid)
    (quoted stridingSaid)
    (byWalks "${walksSaid}\n${stridingOf ''goes: WALKS, climbs: ["walkingA"]''}")
    (byWalks "${walksSaid}\n${stridingOf "goes: WALKS, climbs: WALKS.slice(1)"}")
    (byWalks "${walksSaid}\n${stridingOf "goes: WALKS, climbs: RUNS"}")
    (quoted "${walksOf ''["walkingA", ...RUNS]''}\n${stridingSaid}")
    (quoted "${walksOf ''["walkingA", "walkingC"].concat(RUNS)''}\n${stridingSaid}")
    (byWalks "${walksSaid}\nconst STRIDING = Object.freeze({ goes: WALKS }) || RUNS;")
    (quoted "${walksOf ''["walking A", "walkingC"]''}\n${stridingSaid}")
    (quoted "${walksOf ''["walkingA', "walkingC"]''}\n${stridingSaid}")
    # Left unfrozen, or frozen only in part, code could change it after.
    (quoted "const WALKS = ${drawnSaid};\n${stridingSaid}")
    (byWalks "${walksSaid}\nconst STRIDING = { goes: WALKS, climbs: WALKS };")
    (quoted "${walksOf ''["walkingA", "walkingC"]).slice(0''}\n${stridingSaid}")
    (quoted "${walksOf ''["walkingA"]).concat(["walkingC"]''}\n${stridingSaid}")
    (byWalks "${walksSaid}\nconst STRIDING = Object.freeze({ goes: WALKS }).climbs;")
    (byWalks "${walksSaid}\nconst STRIDING = Object.freeze({ goes: WALKS } || RUNS);")
    (elsewhere "${walksSaid}\n${stridingSaid}\nWALKS.reverse();")
    (elsewhere "${walksSaid}\n${stridingSaid}\nconst runs = [...WALKS];")
    # Declared again, in a block or as anything else, the name strides
    # by another walk there.
    (once "${walksSaid}\n${stridingSaid}\n{ const STRIDING = { goes: RUNS }; }")
    (once "${walksSaid}\n${stridingSaid}\n{ let WALKS = RUNS; }")
    (once "${walksSaid}\n${stridingSaid}\nfunction STRIDING() {}")
    (once "${walksSaid}\n${stridingSaid}\nclass STRIDING {}")
    (once "${walksSaid}\n${stridingSaid}\nfor (var STRIDING of RUNS) {}")
    (once "${walksSaid}\n${stridingOf "goes: WALKS"}\nconst\nSTRIDING = {};")
  ];
  # The same walk, spaced and quoted otherwise, still reads whole.
  long = "/* ${lib.concatStrings (lib.genList (_: "WALKS ") 20000)}*/";
  belowCopy = "// ${walksSaid}\n${skidded}\n${stridingSaid}";
  reread = rereadBy.walk;
  rereadSaid = faultsSaid rereadBy.faults;
  # A reader case says what was read and the reader's own faults, never
  # the pose rules' words, so a reader fault isn't blamed on them.
  wantedSaid =
    walk:
    "${walk.reason}: read ${builtins.toJSON walk.strides}, wanted none, for want of "
    + "${walk.wanted}${lib.optionalString (walk.first or false) " first"}, "
    + "though it wanted ${faultsSaid walk.faults}";
  faultsSaid = faults: if faults == [ ] then "nothing" else lib.concatStringsSep ", " faults;
  rereadBy = walkRead ''
    ${long}
    // WALKS is the cat's walk, which STRIDING strides by.
    /* STRIDING[kind] = WALKS reads alike, as a comment.
     * So does WALKS.reverse(); here,
       and STRIDING.goes = RUNS; on a line with no star. */
    const WALKSPEED = 3, OVERSTRIDING = 2, MYWALKS = 1;
    const early = kind => STRIDING[kind];
    const WALKS = Object
      .freeze( [
      'walkingA',
      'walkingC',
      'walkingB',
      'walkingD',
    ]);
    const  STRIDING=Object.freeze ({ goes: WALKS, climbs: WALKS });
    const strides = STRIDING[beat.kind];
    const joined = STRIDING[was.kind] === STRIDING[beat.kind];
    const pose = STRIDING[beat.kind][0]; // not WALKS.reverse()
    const kept = STRIDING[beat.kind] && (last[i] = pose);
    const before = STRIDING[beats[i - 1].kind] /* the last */ ?? none;
    const pace = Ledges.WALKS * Other.STRIDING;
    const gait = /* not WALKS.reverse() */ STRIDING[beat.kind];
    const length = pace
      * STRIDING[beat.kind].length;
    const all = [...STRIDING[beat.kind]];
    const deep = STRIDING[beats[order[i]].kind];
    const carried = STRIDING[beats[0]?.kind]?.includes(at.drawnIn) ? at.drawnInto : 0;
    const last = STRIDING[beat.kind].at(-1) === pose;
    const first = STRIDING[kind]?.[0] ?? STRIDING[kind].find(isOn);
    const right = (STRIDING[kind]) >= 3 ? STRIDING[kind].toSorted() : [];
  '';
in
{
  inherit reread rereadSaid;
  code = map (
    walk:
    if walk ? read then
      "${walk.reason}: read ${builtins.toJSON walk.strides}, wanted "
      + "${builtins.toJSON walk.read}, for want of ${faultsSaid walk.faults}"
    else
      wantedSaid walk
  ) (lib.filter (walk: !refused walk) codeWalks);
}
