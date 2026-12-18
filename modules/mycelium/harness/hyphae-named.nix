# The hyphae this account's configuration names by their ids
# (../home.nix's `hyphaeNamed`), and the list of them each realm's
# `mycelium rename` reads before it gives a hypha its newer id (the
# crate's src/share/renamed/named.rs). A rename reaches no source a
# configuration is built from, so a hypha the list names by its older id
# alone is not renamed: the source names both ids first. It changes only
# when what the list holds or where it lies does.
{
  config,
  lib,
  realms,
}:
let
  cfg = config.jitsusama.mycelium;
  named = cfg.hyphaeNamed;
  # A hypha's id whole, as the crate reads one (`is_quest`): the word an
  # id opens on, older or newer, its day and its tag.
  id = "(QEST|HYPH)-[0-9]{8}-[0-9A-Z]{6}";
  # The list as a rename reads it, a line an id: the id, a tab, and
  # where the source names it.
  lines = lib.mapAttrsToList (hypha: place: "${hypha}\t${place}") named;
in
{
  options.hyphaeNamed = lib.mkOption {
    # Where a source names an id is said on its line after a tab, so it
    # holds neither a tab nor the end of a line.
    type = lib.types.attrsOf (lib.types.strMatching "[^\t\n]+");
    default = { };
    example = {
      "QEST-20261112-HARBOR" = "the session the desk starts at login";
      "HYPH-20261112-HARBOR" = "the session the desk starts at login";
    };
    description = ''
      The hyphae this account's configuration names by their ids, each
      with where its source names it, in words a person finds the line
      by. Name here every id a source this configuration is built from
      holds, as the hypha a standing session extends. Each realm the
      account is in reads the list before it renames a hypha
      (`mycelium rename`), and refuses one named here by its older id
      alone, saying where: renamed under it, the hypha would be named
      by an id nothing goes by until the source was changed and built
      again. To rename such a hypha, name it by both ids, the `QEST` one
      and the `HYPH` one of the same day and tag, in the source and
      here, switch, and rename it; the older line is taken out whenever
      you like after that. An account that names none is written no
      list, and none of its hyphae is refused for one.
    '';
  };

  # The list, for each realm the account is in: a rename reads its own
  # realm's, and an id no hypha of that realm has refuses nothing there.
  files = lib.optionalAttrs (named != { }) (
    lib.listToAttrs (
      map (
        realm: lib.nameValuePair "mycelium/hyphae-named-${realm}" { text = lib.concatLines lines; }
      ) realms
    )
  );

  assertions = [
    {
      assertion = lib.all (hypha: builtins.match id hypha != null) (lib.attrNames named);
      message =
        "jitsusama.mycelium.hyphaeNamed names "
        + lib.concatStringsSep ", " (
          lib.filter (hypha: builtins.match id hypha == null) (lib.attrNames named)
        )
        + ", which is no hypha's id: one is QEST or HYPH, a day of eight digits and a tag of six capitals and digits, as QEST-20261112-HARBOR is.";
    }
  ];
}
