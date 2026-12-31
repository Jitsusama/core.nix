# The checks of slices, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves. Long because each
# check reads the same few machines it's given, the bare and graphical ones,
# which a split would have to pass from file to file.
{
  account,
  bareNixos,
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
{
  # A machine turns a disk's writeback throttle off, or sets its goal, by a
  # unit per disk that a switch starts and the disk's arrival wants, and
  # stopping it gives the kernel's goal back; one that names none has no
  # such unit, and a name that isn't a disk's plain one, or a disk io.cost
  # shares, is refused.
  a-disks-writeback-throttle-is-the-machines =
    let
      sharing =
        throttle: disks:
        (bareNixos [
          self.nixosModules.nix-daemon
          self.nixosModules.slices
          {
            jitsusama.slices = {
              writebackThrottle = throttle;
              inherit disks;
            };
          }
        ]).config;
      machine = throttle: sharing throttle { };
      measured.nvme0n1.model = lib.genAttrs [
        "rbps"
        "rseqiops"
        "rrandiops"
        "wbps"
        "wseqiops"
        "wrandiops"
      ] (_: 1000);
      two =
        (machine {
          nvme0n1 = 0;
          vda = 75000;
        }).systemd.services;
      held =
        disk: goal:
        let
          unit = two."disk-writeback-${disk}" or { };
          service = unit.serviceConfig or { };
        in
        lib.hasSuffix "/writeback-goal ${disk} ${goal}" (service.ExecStart or "")
        && lib.hasSuffix "/writeback-goal ${disk} kernel" (service.ExecStop or "")
        && service.RemainAfterExit or false
        # A condition would skip a name that reaches no throttle unseen, and
        # the disk's leaving has to stop the unit so its return starts it.
        && !(unit.unitConfig or { } ? ConditionPathExists)
        && unit.unitConfig.StopPropagatedFrom or null == "dev-${disk}.device"
        && lib.elem "dev-${disk}.device" (unit.wantedBy or [ ])
        && lib.elem "multi-user.target" (unit.wantedBy or [ ]);
      refusing = config: lib.any (a: !a.assertion) config.assertions;
      refuses = throttle: refusing (machine throttle);
      unnamed =
        lib.filterAttrs (name: _: lib.hasPrefix "disk-writeback-" name)
          (machine { }).systemd.services;
    in
    holds "a-disks-writeback-throttle-is-the-machines"
      "A disk's writeback throttle isn't set as the machine names it, or is set unasked."
      (
        held "nvme0n1" "0"
        && held "vda" "75000"
        && unnamed == { }
        && !(refuses { nvme0n1 = 0; })
        && refuses { "nvme*" = 0; }
        && refuses { "nvme0n1\", RUN+=\"x" = 0; }
        && !(refusing (sharing { vda = 0; } measured))
        && refusing (sharing { nvme0n1 = 0; } measured)
      );

  # The kernel protects session.slice's, app.slice's and agents.slice's memory only as far as
  # every slice above them is protected, so a floor one of them lacks is a
  # floor nobody has, and nothing says so. session.slice's and app.slice's
  # are hard: the kernel takes a soft one back under pressure, and the
  # compositor reads keys late. agents.slice's is soft, so idle sessions
  # swap before work is ended, but for the hard part the sessions' kitty
  # keeps, which the next check holds; every slice above claims both kinds.
  # Whether the parents' floors cover them is the VM test's to say, since
  # one is a share of memory and another a size. What session.slice,
  # app.slice and agents.slice swap out stays compressed in memory, never
  # on the disk, so what Joel comes back to faults back without waiting
  # on it, and the sessions don't fill the disk's queue with their swap.
  # agents.slice's share of that pool keeps no ceiling, of its own, from a
  # unit above it or on one below it, since the kernel checks every ceiling
  # from a folio's cgroup up to the root and one short of infinity costs a
  # statistics flush on every folio it stores (nixos.nix). Only a ceiling
  # of infinity is the same as none: one of 0 flushes nothing but turns
  # every page away, which with writeback off leaves the sessions nothing
  # to swap to. A ceiling is looked for in what the graphical role's
  # machine declares, not in each machine built on core, whose own checks
  # hold them: the text of every unit it writes, each file it puts where
  # a manager reads units, in /etc or an account's home, and the units an
  # account declares. A unit's files are those systemd reads for it: its
  # own, its template's, each prefix's up to a dash, and its type's. A
  # unit counts when it's agents.slice or a slice inside it, any of its
  # files names one as its slice, or it runs processes and has a drop-in
  # that can't be read or names no slice while it's a scope or nothing
  # the check reads writes it or its template whole (its slice is then
  # given as it starts, or comes from a package NixOS's units only add
  # to, since NixOS writes none of its own whole where a package ships
  # one), or it's user.slice, a user's slice or manager; a drop-in for
  # every unit of a type counts too. Lines are read as systemd reads them,
  # comments dropped before continuations. A drop-in or a whole folder of
  # units only a build could read is refused by name; a whole unit only a
  # build could read is one a package ships, read as naming no slice, but
  # where its name counts it. What no evaluation reads stays outside: a
  # unit a package ships, a file written outside Nix or at run time, and a
  # property set as a unit runs, as the job sorter sets writeback, never a
  # ceiling. The message names each clause that failed, and each ceiling
  # with its value and the place it's written, once.
  session-memory-is-protected =
    let
      # What a refusal says of a file only a build could read.
      blind = "which can't be read: give it as text";
      folderBlind = "which can't be read: give each unit in it as text";
      unreadable = "which can't be read";
      # A unit file's settings as systemd reads them: the first mark of byte
      # order opening a line that isn't a comment is skipped; a line ends
      # at a newline, a carriage return or one of each in either order; a
      # comment line, marked # or ;, is dropped before anything else, even
      # inside a continued line; a line ending in a backslash no other
      # backslash escapes goes on to the next; then a key and a value
      # either side of the first =, each trimmed, with the section it sits
      # under.
      settingsIn =
        text:
        let
          parse =
            read: line:
            let
              trimmed = lib.trim line;
              parts = lib.splitString "=" trimmed;
              header = lib.hasPrefix "[" trimmed && lib.hasSuffix "]" trimmed;
              setting = {
                inherit (read) section;
                key = lib.trim (lib.head parts);
                value = lib.trim (lib.concatStringsSep "=" (lib.tail parts));
              };
            in
            if header then
              read // { section = lib.removeSuffix "]" (lib.removePrefix "[" trimmed); }
            else if lib.length parts > 1 then
              read // { settings = read.settings ++ [ setting ]; }
            else
              read;
          ending = line: lib.stringLength (lib.last (builtins.match "(.*[^\\\\])?(\\\\*)" line));
          step =
            was: raw:
            let
              lead = lib.trim raw;
              comment = lib.elem (lib.substring 0 1 lead) [
                "#"
                ";"
              ];
              opening = !(was.marked or false) && lib.hasPrefix mark raw;
              read = if opening then was // { marked = true; } else was;
              opened = if opening then lib.removePrefix mark raw else raw;
              line = "${read.pending or ""}${opened}";
              cut = lib.substring 0 (lib.stringLength line - 1) line;
            in
            if comment then
              was
            else if lib.mod (ending line) 2 == 1 then
              read // { pending = "${cut} "; }
            else
              removeAttrs (parse read line) [ "pending" ];
          read = lib.foldl' step {
            section = "";
            settings = [ ];
          } (lib.splitString "\n" (lib.replaceStrings ends [ "\n" "\n" "\n" ] text));
          ends = [
            "\r\n"
            "\n\r"
            "\r"
          ];
        in
        (if read ? pending then parse read read.pending else read).settings;
      # Each compressed pool ceiling a machine declares on agents.slice, a
      # unit above it or one in it, said once for each place it's written,
      # and each file there that can't be read; with what was read, for
      # the reader to be held to what the machine is known to write.
      readOf =
        machine:
        let
          inherit (machine) systemd;
          # The settings home-manager writes from an account's sections,
          # rendered as the text it writes, a blank line between sections,
          # and read as systemd reads it, so a key or value with space
          # around it, a line inside it or a backslash ending it is read as
          # the file it becomes.
          settingsOf =
            sections:
            settingsIn (
              lib.concatStringsSep "\n" (
                lib.mapAttrsToList (
                  section: settings:
                  "[${section}]\n"
                  + lib.concatStrings (
                    lib.mapAttrsToList (
                      key: value:
                      lib.concatMapStrings (one: "${key}=${toString one}\n") (
                        lib.filter (one: one != null) (lib.toList value)
                      )
                    ) (if lib.isAttrs settings then settings else { })
                  )
                ) sections
              )
            );
          # A file's source where that's a file in the flake, given as a
          # path or as a string naming one, since the source is what's
          # linked; else its text, from which a build makes the source;
          # null where only a build could say it. Text beside a built source
          # is trusted: NixOS refuses text beside a source it didn't make,
          # and only the build's name tells home-manager's apart.
          inFlake =
            source:
            builtins.isString source
            && builtins.hasContext source
            && lib.all (held: held == { path = true; }) (contextOf source);
          contextOf = source: lib.attrValues (builtins.getContext source);
          contentOf =
            file:
            let
              source = file.source or null;
              local = builtins.isPath source || inFlake source;
              readable = local && builtins.readFileType source == "regular";
            in
            if readable then
              builtins.readFile source
            else if local then
              null
            else
              file.text or null;
          # A target as its folder is matched, spelled the one way: with no
          # slash or ./ leading it and none doubled, however many times.
          spelled =
            target:
            let
              led = lib.removePrefix "/" (lib.removePrefix "./" target);
              next = lib.replaceStrings doubled [ "/" "/" ] led;
            in
            if next == target then target else spelled next;
          doubled = [
            "//"
            "/./"
          ];
          # The unit a file in a unit folder is for, and whether it's the
          # whole unit or a drop-in, in a .d folder or as one linked whole.
          unitOf =
            rest:
            let
              parts = lib.splitString "/" rest;
              folder = lib.head parts;
              dropIn = lib.hasSuffix ".d" folder;
            in
            if lib.length parts == 1 then
              {
                unit = lib.removeSuffix ".d" folder;
                whole = !dropIn;
              }
            else if lib.length parts == 2 && dropIn then
              {
                unit = lib.removeSuffix ".d" folder;
                whole = false;
              }
            else
              null;
          # Each unit's settings, with whom they're from (null for the
          # machine, or an account), where they're written, and whether
          # that place could be read. NixOS writes a unit as a drop-in when
          # a package ships one of its name, which only a build can say, so
          # none it writes is taken as whole, and one with no text is read
          # as a whole unit only a build could read.
          fromUnits =
            from: units:
            lib.mapAttrsToList (
              unit: file:
              let
                text = file.text or null;
              in
              {
                inherit unit from;
                by = null;
                whole = false;
                settings = settingsIn (if text == null then "" else text);
                unread = false;
                shut = text == null;
              }
            ) (lib.filterAttrs (_: file: file.enable or true) units);
          # Each file in a unit folder, matched where it's written. A whole
          # unit only a build could read is one a package ships, as
          # home-manager links systemd's own: it's read as naming no
          # slice and writing nothing, so its unit's drop-ins are still
          # judged, unless its name alone counts it, when it's refused but
          # beside the same account's sections for it, which home-manager
          # writes it from. A drop-in only a build could read is refused, and
          # so is a folder given whole at a unit folder or above it, but the
          # one a manager writes from the units the check reads.
          fromFiles =
            by: where: folders: kept: files:
            lib.concatLists (
              lib.mapAttrsToList (
                name: file:
                let
                  target = spelled (file.target or name);
                  folder = lib.findFirst (folder: lib.hasPrefix folder target) null folders;
                  place = unitOf (lib.removePrefix folder target);
                  content = contentOf file;
                  given = lib.removeSuffix "/" target;
                  over = lib.any (lib.hasPrefix "${given}/") folders && !lib.elem given kept;
                  written = file.enable or true;
                in
                lib.optional (written && folder != null && place != null) {
                  inherit (place) unit;
                  inherit by;
                  from = "${where}${target}";
                  whole = place.whole && content != null;
                  settings = if content == null then [ ] else settingsIn content;
                  unread = content == null && !place.whole;
                  shut = content == null && place.whole;
                }
                ++ lib.optional (written && over) {
                  unit = "units";
                  inherit by;
                  from = "${where}${target}";
                  whole = false;
                  settings = [ ];
                  unread = true;
                  shut = false;
                }
              ) files
            );
          # An account's own units, of every type home-manager declares.
          kinds = {
            automounts = "automount";
            mounts = "mount";
            paths = "path";
            services = "service";
            slices = "slice";
            sockets = "socket";
            targets = "target";
            timers = "timer";
          };
          fromSections =
            by: declared:
            lib.concatLists (
              lib.mapAttrsToList (
                set: type:
                lib.mapAttrsToList (name: sections: {
                  unit = "${name}.${type}";
                  inherit by;
                  from = "home-manager's systemd.user.${set}";
                  whole = true;
                  settings = settingsOf sections;
                  unread = false;
                  shut = false;
                }) (declared.${set} or { })
              ) kinds
            );
          etc = machine.environment.etc or { };
          userUnits =
            let
              folders = [
                "systemd/user/"
                "xdg/systemd/user/"
              ];
            in
            fromUnits "systemd.user.units" systemd.user.units
            ++ fromFiles null "/etc/" folders [ "systemd/user" ] etc;
          systemUnits =
            let
              folders = [
                "systemd/system/"
                "systemd/system.control/"
              ];
              files = fromFiles null "/etc/" folders [ "systemd/system" ] etc;
            in
            fromUnits "systemd.units" systemd.units ++ files;
          # An account's units join the machine's, as its manager reads
          # both, so a slice one names reaches a ceiling the other sets.
          accountUnits =
            user: home:
            let
              own = fromSections user (home.systemd.user or { });
              base = lib.removePrefix "${home.home.homeDirectory or ""}/";
              config = base (home.xdg.configHome or ".config");
              folders = [
                "${config}/systemd/user/"
                "${config}/systemd/user.control/"
                "${base (home.xdg.dataHome or ".local/share")}/systemd/user/"
              ];
            in
            userUnits ++ own ++ fromFiles user "~/" folders [ ] (home.home.file or { });
          # The units whose files systemd reads for a unit, as its
          # unit_file_expand_dropin_names builds them: its own, its
          # template's for an instance, and its prefix's up to the last
          # dash, keeping the instance, each in turn the same way; then its
          # type's, which reach every unit of it. Only a template is
          # declared, and its instances also reach the prefix with an empty
          # instance, so a template reaches it too.
          expand =
            unit:
            let
              type = lib.last (lib.splitString "." unit);
              halves = lib.splitString "@" unit;
              split = lib.length halves > 1;
              stem = if split then lib.head halves else lib.removeSuffix ".${type}" unit;
              given = lib.removeSuffix ".${type}" (lib.concatStringsSep "@" (lib.tail halves));
              instance = split && given != "";
              chopped = if lib.hasSuffix "-" stem then lib.removeSuffix "-" stem else stem;
              before = builtins.match "(.*)-[^-]*" chopped;
              dash = if before == null then 0 else lib.stringLength (lib.head before);
              base = lib.substring 0 (dash + 1) chopped;
              kept = lib.optionalString instance "@${given}";
              prefixes = [ "${base}${kept}" ] ++ lib.optional (split && !instance) "${base}@";
              upward = lib.concatMap (prefix: expand "${prefix}.${type}") prefixes;
              template = lib.optionals instance (expand "${stem}@.${type}");
            in
            [ unit ] ++ template ++ lib.optionals (dash > 0) upward;
          reach =
            unit:
            if lib.hasInfix "." unit then
              lib.unique (expand unit ++ [ (lib.last (lib.splitString "." unit)) ])
            else
              [ unit ];
          inner = unit: lib.hasPrefix "agents-" unit && lib.hasSuffix ".slice" unit;
          agentsNamed = unit: unit == "agents.slice" || inner unit;
          # A unit is in agents.slice when it is it or one inside it, or
          # any of its files names one as its slice, where systemd reads a
          # slice, which errs toward refusing when another file names
          # another. One whose files name no slice counts too when it's a
          # scope, or nothing the check read writes it or its template
          # whole (a prefix's whole file is never its own), since its slice
          # is then given as it starts; and so does one with a file that
          # can't be read, which might name agents.slice. systemd reads a
          # Slice= only in its type's own section and ignores one it can't
          # load as a slice, so one elsewhere, an empty one or one that
          # isn't a slice's valid name names none; one with a specifier might name agents.slice
          # once filled in, so it counts. Only the types that run processes
          # take a slice; a slice's place is its name.
          inAgents =
            unit: reached:
            let
              settings = lib.concatMap (entry: entry.settings) reached;
              sectionOf = {
                service = "Service";
                scope = "Scope";
                socket = "Socket";
                mount = "Mount";
                swap = "Swap";
              };
              type = lib.last (lib.splitString "." unit);
              own = sectionOf.${type} or null;
              taking = setting: setting.key == "Slice" && setting.section == own;
              values = map (setting: setting.value) (lib.filter taking settings);
              valid = value: builtins.match "[-A-Za-z0-9:_.\\\\]+[.]slice" value != null;
              named = lib.filter valid values;
              filled = lib.any (lib.hasInfix "%") values;
              halves = lib.splitString "@" unit;
              template = "${lib.head halves}@.${lib.last (lib.splitString "." unit)}";
              owns = [ unit ] ++ lib.optional (lib.length halves > 1) template;
              # A prefix's drop-ins reach every unit under it, which its own
              # whole file never writes.
              prefix = lib.hasSuffix "-" (lib.removeSuffix ".${type}" (lib.head halves));
              written = !prefix && lib.any (entry: entry.whole && lib.elem entry.unit owns) reached;
              placed = lib.any (type: lib.hasSuffix ".${type}" unit) [
                "service"
                "socket"
                "mount"
                "swap"
              ];
            in
            agentsNamed unit
            || lib.any agentsNamed named
            || filled
            || (placed || lib.hasSuffix ".scope" unit) && lib.any (entry: entry.unread) reached
            || named == [ ] && (lib.hasSuffix ".scope" unit || placed && !written);
          above =
            unit: _:
            unit == "user.slice"
            || lib.hasPrefix "user-" unit && lib.hasSuffix ".slice" unit
            || lib.hasPrefix "user@" unit && lib.hasSuffix ".service" unit;
          # A drop-in for every unit of a type reaches these too; the
          # system's scopes sit above none of them.
          everyUser = {
            units = "every unit";
            slice = "every slice";
            service = "every service";
            scope = "every scope";
            socket = "every socket";
            mount = "every mount";
            swap = "every swap";
          };
          everySystem = removeAttrs everyUser [
            "scope"
            "socket"
            "mount"
            "swap"
          ];
          # Every assignment is judged, not only the last systemd keeps: a
          # wrong guess at its order would pass a ceiling, where refusing
          # one put back to infinity after errs safe.
          judged =
            counts: byName: every: entries:
            let
              groups = lib.groupBy (entry: entry.unit) entries;
              said =
                entry:
                let
                  who = lib.optionalString (entry.by != null) "${entry.by}'s ";
                  name = "${who}${every.${entry.unit} or entry.unit}";
                  beside = groups.${entry.unit};
                  own = one: one.whole && one.by == entry.by && lib.hasPrefix sections one.from;
                  shut = entry.shut && byName entry.unit && !lib.any own beside;
                  unread = if entry.unit == "units" then folderBlind else blind;
                  ceiling =
                    setting:
                    let
                      startup = setting.key == "StartupMemoryZSwapMax";
                      starting = lib.optionalString startup " as it starts";
                    in
                    lib.optional (
                      lib.elem setting.key [
                        "MemoryZSwapMax"
                        "StartupMemoryZSwapMax"
                      ]
                      && !(lib.elem setting.value [
                        ""
                        "infinity"
                      ])
                    ) "${name} at ${setting.value}${starting}, in ${entry.from}";
                in
                lib.optional (entry.unread || shut) "${name} in ${entry.from}, ${unread}"
                ++ lib.concatMap ceiling entry.settings;
              one =
                unit:
                let
                  reached = lib.concatMap (name: groups.${name} or [ ]) (reach unit);
                in
                lib.optionals (every ? ${unit} || counts unit reached) (lib.concatMap said reached);
              # Only a template is declared, so each is judged too as every
              # instance a file is written for, which reaches the files of
              # its prefixes' instances that its template never does.
              names = lib.attrNames groups;
              instanceOf =
                name:
                let
                  halves = lib.splitString "@" name;
                  type = lib.last (lib.splitString "." name);
                in
                lib.optional (lib.length halves > 1) {
                  stem = lib.head halves;
                  inherit type;
                  given = lib.removeSuffix ".${type}" (lib.concatStringsSep "@" (lib.tail halves));
                };
              found = lib.concatMap instanceOf names;
              given = lib.unique (map (one: one.given) (lib.filter (one: one.given != "") found));
              templates = lib.filter (one: one.given == "") found;
              made = lib.concatMap (
                template: map (instance: "${template.stem}@${instance}.${template.type}") given
              ) templates;
            in
            lib.concatMap one (lib.unique (names ++ made));
          accounts = lib.mapAttrs accountUnits (machine.home-manager.users or { });
        in
        {
          said = lib.unique (
            judged inAgents agentsNamed everyUser userUnits
            ++ judged above (unit: above unit [ ]) everySystem systemUnits
            ++ lib.concatMap (judged inAgents agentsNamed everyUser) (lib.attrValues accounts)
          );
          inherit userUnits systemUnits accounts;
        };
      ceilingsOf = machine: (readOf machine).said;
      # What fails in a machine's settings, each clause said.
      failing =
        machine:
        let
          inherit (machine) systemd;
          above = kind: [
            systemd.slices.user.sliceConfig.${kind} or null
            systemd.slices."user-".sliceConfig.${kind} or null
            systemd.services."user@".serviceConfig.${kind} or null
          ];
          same = floors: lib.all (floor: floor != null && floor == lib.head floors) floors;
          inherit (systemd.user.slices) session app;
          agents = systemd.user.slices.agents.sliceConfig;
          keeps = slice: (slice.MemoryZSwapWriteback or true) == false;
          seen = lib.partition (lib.hasInfix ", ${unreadable}") (ceilingsOf machine);
          ceilings = seen.wrong;
          clauses = [
            {
              held = same (above "MemoryMin");
              said = "the slices above lack one hard floor, the same at each";
            }
            {
              held = same (above "MemoryLow");
              said = "the slices above lack one soft floor, the same at each";
            }
            {
              held = session.sliceConfig ? MemoryMin;
              said = "session.slice has no hard floor";
            }
            {
              held = app.sliceConfig ? MemoryMin;
              said = "app.slice has no hard floor";
            }
            {
              held = agents ? MemoryLow;
              said = "agents.slice has no soft floor";
            }
            {
              held = keeps session.sliceConfig;
              said = "session.slice writes its swap to the disk";
            }
            {
              held = keeps app.sliceConfig;
              said = "app.slice writes its swap to the disk";
            }
            {
              held = keeps agents;
              said = "agents.slice writes its swap to the disk";
            }
            {
              held = ceilings == [ ];
              said = ceilingClause + lib.concatStringsSep ", " ceilings;
            }
            {
              held = seen.right == [ ];
              said = readClause + lib.concatStringsSep ", " seen.right;
            }
          ];
        in
        map (clause: clause.said) (lib.filter (clause: !clause.held) clauses);
      ceilingClause = "the compressed pool has a ceiling on agents.slice, above or in it: ";
      readClause = "a file where a manager reads units, on or near agents.slice, is unread: ";
      machine = {
        inherit (graphical.config) systemd home-manager environment;
      };
      # Ceilings put in, in each shape they can take, so each way the
      # check reads is seen finding one, each way it passes a unit over
      # seen passing one, and the clause seen refusing one. They're put in
      # a bare machine with the graphical one's slices and account folders,
      # not in the graphical machine itself, whose every unit each case
      # would read again, about a minute of evaluation for all of them.
      # Only the ceilings are judged, so a real failure elsewhere is said
      # as itself. A unit's text is put in whole, since what the machine
      # wrote from its settings is already its text; that the reader still
      # finds what the machine is known to write is held below, on the
      # graphical machine, so a reshaped option fails rather than reads as
      # none.
      owner = machine.home-manager.users.someone;
      bare = {
        systemd = {
          units = { };
          user = {
            units = { };
            inherit (machine.systemd.user) slices;
          };
        };
        environment.etc = { };
        home-manager.users.someone = {
          home.homeDirectory = owner.home.homeDirectory;
          xdg = { inherit (owner.xdg) configHome dataHome; };
        };
      };
      planted = lib.foldl' lib.recursiveUpdate bare;
      given = puts: ceilingsOf (planted puts);
      userUnit = name: text: lib.setAttrByPath [ "systemd" "user" "units" name "text" ] text;
      # A unit written whole, as only a file in a unit folder is: NixOS
      # writes its own over a package's of the same name.
      wholeUnit = name: etcFile "systemd/user/${name}";
      wrote = "/etc/systemd/user";
      systemUnit = name: text: lib.setAttrByPath [ "systemd" "units" name "text" ] text;
      etcFile = name: text: lib.setAttrByPath [ "environment" "etc" name "text" ] text;
      account = lib.splitString "." "home-manager.users.someone";
      someone = at: lib.setAttrByPath (account ++ at);
      homeFile = name: text: someone [ "home" "file" name "text" ] text;
      section = units: name: someone (lib.splitString "/" "systemd/user/${units}/${name}");
      ceiling = value: "MemoryZSwapMax=${value}\n";
      mark = builtins.fromJSON ''"\ufeff"'';
      built = from: lib.setAttrByPath [ "environment" "etc" from ] { source = "/nix/store/built"; };
      # A file a build makes, which an evaluation can name but not read.
      lost = "the machine no longer writes, or the reader no longer finds,";
      builtDrv = builtins.derivation {
        name = "pool-ceiling";
        builder = "/bin/sh";
        system = "x86_64-linux";
      };
      slice = value: "[Slice]\n${ceiling value}";
      service = value: "[Service]\n${ceiling value}";
      placed = "[Service]\nSlice=agents.slice\n";
      nested = "[Service]\nSlice = agents-x.slice\n";
      elsewhere = "[Service]\nSlice=app.slice\n";
      manager = "user@1000.service.d/ceiling.conf";
      conversations = "pi-conversation-@b.service.d/pool.conf";
      talks = "pi-conversation-.service.d/pool.conf";
      hosted = "pi-host-home.service.d/pool.conf";
      config = ".config/systemd/user";
      units = "systemd.user.units";
      sections = "home-manager's systemd.user";
      # Each case is the ceilings put in and how the one found is said.
      unseen = lib.filter (case: !(lib.elem case.said (given case.puts))) [
        {
          puts = [ (userUnit "agents.slice" (slice "1G")) ];
          said = "agents.slice at 1G, in ${units}";
        }
        {
          puts = [ (userUnit "agents-x.slice" "[Slice]\nMemoryZSwapMax = 2G\n") ];
          said = "agents-x.slice at 2G, in ${units}";
        }
        {
          puts = [ (userUnit "agents.slice" "[Slice]\nStartupMemoryZSwapMax=3G\n") ];
          said = "agents.slice at 3G as it starts, in ${units}";
        }
        {
          puts = [ (userUnit "probe.service" "${placed}${ceiling "4G"}") ];
          said = "probe.service at 4G, in ${units}";
        }
        {
          puts = [ (userUnit "probe.service" "${nested}${ceiling "5G"}") ];
          said = "probe.service at 5G, in ${units}";
        }
        {
          puts = [ (userUnit "mycelium-pi-.scope" "[Scope]\n${ceiling "6G"}") ];
          said = "mycelium-pi-.scope at 6G, in ${units}";
        }
        {
          puts = [ (systemUnit "user.slice" (slice "7G")) ];
          said = "user.slice at 7G, in systemd.units";
        }
        {
          puts = [ (systemUnit "user-1000.slice" (slice "8G")) ];
          said = "user-1000.slice at 8G, in systemd.units";
        }
        {
          puts = [ (systemUnit "user@.service" (service "0")) ];
          said = "user@.service at 0, in systemd.units";
        }
        {
          puts = [ (etcFile "systemd/user/agents.slice.d/ceiling.conf" (slice "9G")) ];
          said = "agents.slice at 9G, in /etc/systemd/user/agents.slice.d/ceiling.conf";
        }
        {
          puts = [ (etcFile "systemd/system/${manager}" (service "10G")) ];
          said = "user@1000.service at 10G, in /etc/systemd/system/${manager}";
        }
        {
          puts = [ (etcFile "systemd/user/slice.d/ceiling.conf" (slice "11G")) ];
          said = "every slice at 11G, in /etc/systemd/user/slice.d/ceiling.conf";
        }
        {
          puts = [ (etcFile "xdg/systemd/user/service.d/ceiling.conf" (service "12G")) ];
          said = "every service at 12G, in /etc/xdg/systemd/user/service.d/ceiling.conf";
        }
        {
          puts = [ (etcFile "systemd/user/scope.d/ceiling.conf" "[Scope]\n${ceiling "13G"}") ];
          said = "every scope at 13G, in /etc/systemd/user/scope.d/ceiling.conf";
        }
        {
          puts = [ (etcFile "systemd/system/service.d/ceiling.conf" (service "14G")) ];
          said = "every service at 14G, in /etc/systemd/system/service.d/ceiling.conf";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "ceiling" ] {
              target = "systemd/user/agents.slice.d/moved.conf";
              text = slice "15G";
            })
          ];
          said = "agents.slice at 15G, in /etc/systemd/user/agents.slice.d/moved.conf";
        }
        {
          puts = [ (section "slices" "agents" { Slice.MemoryZSwapMax = "16G"; }) ];
          said = "someone's agents.slice at 16G, in ${sections}.slices";
        }
        {
          puts = [
            (section "services" "probe" {
              Service = {
                Slice = "agents.slice";
                MemoryZSwapMax = 0;
                ExecStart = [
                  "a"
                  "b"
                ];
              };
            })
          ];
          said = "someone's probe.service at 0, in ${sections}.services";
        }
        {
          puts = [
            (section "sockets" "probe" {
              Socket = {
                Slice = "agents.slice";
                MemoryZSwapMax = "17G";
              };
            })
          ];
          said = "someone's probe.socket at 17G, in ${sections}.sockets";
        }
        {
          puts = [ (homeFile "${config}/agents-y.slice.d/ceiling.conf" (slice "18G")) ];
          said = "someone's agents-y.slice at 18G, in ~/${config}/agents-y.slice.d/ceiling.conf";
        }
        {
          puts = [ (homeFile ".local/share/systemd/user/agents-z.slice" (slice "19G")) ];
          said = "someone's agents-z.slice at 19G, in ~/.local/share/systemd/user/agents-z.slice";
        }
        {
          puts = [
            (userUnit "probe.service" placed)
            (homeFile "${config}/probe.service.d/ceiling.conf" "${elsewhere}${ceiling "20G"}")
          ];
          said = "someone's probe.service at 20G, in ~/${config}/probe.service.d/ceiling.conf";
        }
        {
          puts = [
            (userUnit "work@.service" placed)
            (wholeUnit "work@big.service" (service "21G"))
          ];
          said = "work@big.service at 21G, in ${wrote}/work@big.service";
        }
        {
          puts = [
            (wholeUnit "job@.service" (service "22G"))
            (homeFile "${config}/job@one.service.d/slice.conf" placed)
          ];
          said = "job@.service at 22G, in ${wrote}/job@.service";
        }
        {
          puts = [
            (userUnit "pi-host-home.service" placed)
            (homeFile "${config}/pi-host-.service.d/pool.conf" "${elsewhere}${ceiling "23G"}")
          ];
          said = "someone's pi-host-.service at 23G, in ~/${config}/pi-host-.service.d/pool.conf";
        }
        {
          puts = [
            (userUnit "pi-host-home.service" placed)
            (etcFile "systemd/user/pi-host-.service.d/pool.conf" "${elsewhere}${ceiling "26G"}")
          ];
          said = "pi-host-.service at 26G, in /etc/systemd/user/pi-host-.service.d/pool.conf";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/agents.slice.d" ] {
              source = "/nix/store/agents.slice.d";
            })
          ];
          said = "agents.slice in /etc/systemd/user/agents.slice.d, ${blind}";
        }
        {
          puts = [ (homeFile "${config}/run-.service.d/pool.conf" (service "24G")) ];
          said = "someone's run-.service at 24G, in ~/${config}/run-.service.d/pool.conf";
        }
        {
          puts = [
            (userUnit "probe.service" "[Service]\nSlice=\\\nagents.slice\nMemoryZSwapMax\\\n=25G\n")
          ];
          said = "probe.service at 25G, in ${units}";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/agents.slice.d/built.conf" ] {
              source = "/nix/store/built.conf";
            })
          ];
          said = "agents.slice in /etc/systemd/user/agents.slice.d/built.conf, ${blind}";
        }
        {
          puts = [
            (someone [ "home" "file" "${config}/blind.service" ] { source = "/b"; })
            (homeFile "${config}/blind.service.d/pool.conf" (service "35G"))
          ];
          said = "someone's blind.service at 35G, in ~/${config}/blind.service.d/pool.conf";
        }
        {
          puts = [
            (wholeUnit "probe.service" "[Service]\nExecStart=probe\n")
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/probe.service.d/built.conf" ] {
              source = "/nix/store/built.conf";
            })
          ];
          said = "probe.service in /etc/systemd/user/probe.service.d/built.conf, ${blind}";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/agents.slice.d/flake.conf" ] {
              source = ./pool-ceiling-test.conf;
            })
          ];
          said = "agents.slice at 30G, in /etc/systemd/user/agents.slice.d/flake.conf";
        }
        {
          puts = [ (userUnit "agents.slice" "[Slice]\n# a note \\\n${ceiling "27G"}") ];
          said = "agents.slice at 27G, in ${units}";
        }
        {
          puts = [ (userUnit "agents.slice" "[Slice]\nDescription=a\\\\\n${ceiling "28G"}") ];
          said = "agents.slice at 28G, in ${units}";
        }
        {
          puts = [ (userUnit "agents.slice" "[Slice]\nMemoryZSwapMax=34G\\") ];
          said = "agents.slice at 34G, in ${units}";
        }
        {
          puts = [ (userUnit "agents.slice" "[Slice]\r\n; a note \\\r${ceiling "36G"}") ];
          said = "agents.slice at 36G, in ${units}";
        }
        {
          puts = [ (userUnit "pkg.service" (service "37G")) ];
          said = "pkg.service at 37G, in ${units}";
        }
        {
          puts = [
            (etcFile "systemd/user/pi-host-.service" "[Service]\nExecStart=pi\n")
            (etcFile "systemd/user/${hosted}" (service "38G"))
          ];
          said = "pi-host-home.service at 38G, in /etc/systemd/user/${hosted}";
        }
        {
          puts = [
            (etcFile "systemd/user/run-y.service.d/pool.conf" "[Service]\nSlice=\n${ceiling "39G"}")
          ];
          said = "run-y.service at 39G, in /etc/systemd/user/run-y.service.d/pool.conf";
        }
        {
          puts = [
            (userUnit "pi-host-home-x.service" placed)
            (etcFile "systemd/user/pi-host-.service.d/pool.conf" "${elsewhere}${ceiling "40G"}")
          ];
          said = "pi-host-.service at 40G, in ${pool}";
        }
        {
          puts = [
            (userUnit "pi-conversation-a@b.service" placed)
            (etcFile "systemd/user/${talks}" "${elsewhere}${ceiling "41G"}")
          ];
          said = "pi-conversation-.service at 41G, in /etc/systemd/user/${talks}";
        }
        {
          puts = [ (userUnit "probe.mount" "[Mount]\n${ceiling "42G"}") ];
          said = "probe.mount at 42G, in ${units}";
        }
        {
          puts = [ (userUnit "probe.swap" "[Swap]\n${ceiling "43G"}") ];
          said = "probe.swap at 43G, in ${units}";
        }
        {
          puts = [ (userUnit "probe.socket" "[Socket]\n${ceiling "55G"}") ];
          said = "probe.socket at 55G, in ${units}";
        }
        {
          puts = [ (etcFile "systemd/user/socket.d/c.conf" "[Socket]\n${ceiling "56G"}") ];
          said = "every socket at 56G, in ${wrote}/socket.d/c.conf";
        }
        {
          puts = [ (etcFile "systemd/user/mount.d/c.conf" "[Mount]\n${ceiling "62G"}") ];
          said = "every mount at 62G, in ${wrote}/mount.d/c.conf";
        }
        {
          puts = [ (etcFile "systemd/user/swap.d/c.conf" "[Swap]\n${ceiling "63G"}") ];
          said = "every swap at 63G, in ${wrote}/swap.d/c.conf";
        }
        {
          puts = [ (built "systemd/system.control") ];
          said = "every unit in /etc/systemd/system.control, ${folderBlind}";
        }
        {
          puts = [
            (wholeUnit "foo-bar@.service" placed)
            (etcFile "systemd/user/foo-@one.service.d/c.conf" "${elsewhere}${ceiling "64G"}")
          ];
          said = "foo-@one.service at 64G, in ${wrote}/foo-@one.service.d/c.conf";
        }
        {
          puts = [ (userUnit "probe.service" "[Socket]\nSlice=app.slice\n${service "65G"}") ];
          said = "probe.service at 65G, in ${units}";
        }
        {
          puts = [ (userUnit "probe.service" "[Service]\nSlice=a b.slice\n${ceiling "66G"}") ];
          said = "probe.service at 66G, in ${units}";
        }
        {
          puts = [
            (section "services" "probe" {
              Install.WantedBy = [ "default.target \\" ];
              Service.Slice = "agents.slice";
              Service.MemoryZSwapMax = "67G";
            })
          ];
          said = "someone's probe.service at 67G, in home-manager's systemd.user.services";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/agents.slice.d/both.conf" ] {
              text = "[Slice]\nMemoryLow=1G\n";
              source = ./pool-ceiling-test.conf;
            })
          ];
          said = "agents.slice at 30G, in ${wrote}/agents.slice.d/both.conf";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/agents.slice.d/dir.conf" ] {
              text = "[Slice]\nMemoryLow=1G\n";
              source = ./.;
            })
          ];
          said = "agents.slice in ${wrote}/agents.slice.d/dir.conf, ${blind}";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/agents.slice.d/text.conf" ] {
              text = slice "68G";
              source = builtDrv;
            })
          ];
          said = "agents.slice at 68G, in ${wrote}/agents.slice.d/text.conf";
        }
        {
          puts = [
            (wholeUnit "foo-.service" "[Service]\nExecStart=foo\n")
            (etcFile "systemd/user/foo-.service.d/c.conf" (service "69G"))
          ];
          said = "foo-.service at 69G, in ${wrote}/foo-.service.d/c.conf";
        }
        {
          puts = [ (etcFile "/systemd/user//./agents.slice.d///c.conf" (slice "57G")) ];
          said = "agents.slice at 57G, in ${wrote}/agents.slice.d/c.conf";
        }
        {
          puts = [ (etcFile "systemd/system.control/user.slice.d/c.conf" (slice "58G")) ];
          said = "user.slice at 58G, in /etc/systemd/system.control/user.slice.d/c.conf";
        }
        {
          puts = [ (homeFile "${config}.control/agents.slice.d/c.conf" (slice "59G")) ];
          said = "someone's agents.slice at 59G, in ~/${config}.control/agents.slice.d/c.conf";
        }
        {
          puts = [ (wholeUnit "probe.mount" "[Mount]\nSlice=agents.slice\n${ceiling "60G"}") ];
          said = "probe.mount at 60G, in ${wrote}/probe.mount";
        }
        {
          puts = [ (wholeUnit "probe.swap" "[Swap]\nSlice=agents.slice\n${ceiling "61G"}") ];
          said = "probe.swap at 61G, in ${wrote}/probe.swap";
        }
        {
          puts = [
            (wholeUnit "agents-w.slice" (slice "infinity"))
            (someone [ "home" "file" "${config}/agents-w.slice" ] { source = "/nix/store/w"; })
          ];
          said = "someone's agents-w.slice in ~/${config}/agents-w.slice, ${blind}";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/agents.slice.d/out.conf" ] {
              source = "${builtDrv}";
            })
          ];
          said = "agents.slice in ${wrote}/agents.slice.d/out.conf, ${blind}";
        }
        {
          puts = [ (userUnit "agents-n.slice" null) ];
          said = "agents-n.slice in ${units}, ${blind}";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "xdg/systemd" ] { source = "/nix/store/u"; })
          ];
          said = "every unit in /etc/xdg/systemd, ${folderBlind}";
        }
        {
          puts = [ (someone [ "home" "file" "${config}" ] { source = "/nix/store/units"; }) ];
          said = "someone's every unit in ~/${config}, ${folderBlind}";
        }
        {
          puts = [
            (lib.setAttrByPath [ "systemd" "user" "units" "niri-probe.service" ] {
              overrideStrategy = "asDropin";
              text = service "31G";
            })
          ];
          said = "niri-probe.service at 31G, in ${units}";
        }
        {
          puts = [
            (userUnit "pi-conversation-a@b.service" placed)
            (homeFile "${config}/${conversations}" "${elsewhere}${ceiling "32G"}")
          ];
          said = "someone's pi-conversation-@b.service at 32G, in ~/${config}/${conversations}";
        }
        {
          puts = [
            (etcFile "systemd/user/service.d/slice.conf" placed)
            (wholeUnit "probe.service" (service "33G"))
          ];
          said = "probe.service at 33G, in ${wrote}/probe.service";
        }
        {
          puts = [
            (someone [ "home" "file" "${config}/agents-x.slice" ] { source = "/nix/store/x"; })
          ];
          said = "someone's agents-x.slice in ~/${config}/agents-x.slice, ${blind}";
        }
        {
          puts = [
            (systemUnit "user-9.slice" null)
          ];
          said = "user-9.slice in systemd.units, ${blind}";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/agents.slice.d/named.conf" ] {
              source = "${./pool-ceiling-test.conf}";
            })
          ];
          said = "agents.slice at 30G, in /etc/systemd/user/agents.slice.d/named.conf";
        }
        {
          puts = [ (userUnit "agents.slice" "[Slice]\n${ceiling "44G"}${ceiling "infinity"}") ];
          said = "agents.slice at 44G, in ${units}";
        }
        {
          puts = [
            (userUnit "agents-r.slice" (slice "45G"))
            (etcFile "systemd/user/agents-r.slice.d/reset.conf" (slice "infinity"))
          ];
          said = "agents-r.slice at 45G, in ${units}";
        }
        {
          puts = [
            (wholeUnit "pi-host-home.service" (service "46G"))
            (etcFile "systemd/user/pi-.service.d/slice.conf" placed)
          ];
          said = "pi-host-home.service at 46G, in ${wrote}/pi-host-home.service";
        }
        {
          puts = [
            (userUnit "job-x@.service" placed)
            (etcFile "systemd/user/job-@.service.d/pool.conf" "${elsewhere}${ceiling "47G"}")
          ];
          said = "job-@.service at 47G, in /etc/systemd/user/job-@.service.d/pool.conf";
        }
        {
          puts = [
            (wholeUnit "spec@agents.service" "[Service]\nSlice=%i.slice\n${ceiling "48G"}")
          ];
          said = "spec@agents.service at 48G, in ${wrote}/spec@agents.service";
        }
        {
          puts = [
            (etcFile "systemd/user/p-.scope.d/x.conf" "[Scope]\nSlice=a.service\n${ceiling "49G"}")
          ];
          said = "p-.scope at 49G, in /etc/systemd/user/p-.scope.d/x.conf";
        }
        {
          puts = [ (etcFile "./systemd/user/agents.slice.d//odd.conf" (slice "50G")) ];
          said = "agents.slice at 50G, in /etc/systemd/user/agents.slice.d/odd.conf";
        }
        {
          puts = [
            (section "services" "probe" {
              Service = {
                Slice = "agents.slice ";
                "MemoryZSwapMax " = "51G";
              };
            })
          ];
          said = "someone's probe.service at 51G, in ${sections}.services";
        }
        {
          puts = [
            (section "services" "probe" {
              Unit.Description = "x\n[Service]\nSlice=agents.slice\n${ceiling "52G"}";
            })
          ];
          said = "someone's probe.service at 52G, in ${sections}.services";
        }
        {
          puts = [ (wholeUnit "probe.service" "# a note\n${mark}${placed}${ceiling "53G"}") ];
          said = "probe.service at 53G, in ${wrote}/probe.service";
        }
        {
          puts = [
            (wholeUnit "probe.service" "[Service]\nSlice=\\\n\ragents.slice\n${ceiling "54G"}")
          ];
          said = "probe.service at 54G, in ${wrote}/probe.service";
        }
      ];
      # Each case is ceilings the check must pass over, and what they are:
      # it finds none of them.
      taken = lib.filter (case: given case.puts != [ ]) [
        {
          puts = [ (userUnit "other.slice" (slice "1G")) ];
          said = "a slice outside agents.slice";
        }
        {
          puts = [ (wholeUnit "agents-watch.service" (service "1G")) ];
          said = "a service named for agents but written whole with no slice";
        }
        {
          puts = [ (userUnit "probe.service" "[Service]\nSlice=app.slice\n${ceiling "1G"}") ];
          said = "a service in app.slice";
        }
        {
          puts = [ (userUnit "probe-.scope" "[Scope]\nSlice=app.slice\n${ceiling "1G"}") ];
          said = "a scope in app.slice";
        }
        {
          puts = [ (systemUnit "other.slice" (slice "1G")) ];
          said = "a system slice outside user.slice";
        }
        {
          puts = [
            (wholeUnit "probe.service" (service "1G"))
            (etcFile "systemd/user/probe.service.d/slice.conf" "[Slice]\nSlice=agents.slice\n")
          ];
          said = "a slice named where systemd reads none";
        }
        {
          puts = [ (userUnit "probe.timer" "[Timer]\n${ceiling "1G"}") ];
          said = "a timer, a type that takes no slice";
        }
        {
          puts = [ (wholeUnit "probe.service" "[Socket]\nSlice=agents.slice\n${service "1G"}") ];
          said = "a Slice= under another type's section, which systemd ignores";
        }
        {
          puts = [ (built "systemd/user/probe.timer.d/built.conf") ];
          said = "a drop-in that can't be read, for a type that takes no slice";
        }
        {
          puts = [
            (built "systemd/user")
            (built "systemd/system")
          ];
          said = "the folders NixOS writes from the units the check reads";
        }
        {
          puts = [
            (lib.setAttrByPath [ "systemd" "user" "units" "agents-off.slice" ] {
              enable = false;
              text = slice "1G";
            })
          ];
          said = "a unit that isn't written";
        }
        {
          puts = [ (etcFile "systemd/system/scope.d/ceiling.conf" "[Scope]\n${ceiling "1G"}") ];
          said = "a ceiling on every system scope";
        }
        {
          puts = [ (userUnit "agents.slice" (slice "infinity")) ];
          said = "a ceiling of infinity on agents.slice";
        }
        {
          puts = [ (userUnit "agents.slice" (slice "")) ];
          said = "a ceiling on agents.slice put back to its default";
        }
        {
          puts = [ (userUnit "agents.slice" "[Slice]\n# ${ceiling "1G"}") ];
          said = "a ceiling on agents.slice commented out";
        }
        {
          puts = [
            (userUnit "agents.slice" "[Slice]\nDescription=a \\\n# a note\n${ceiling "1G"}")
          ];
          said = "a ceiling systemd reads as the end of the line before, past a comment";
        }
        {
          puts = [
            (lib.setAttrByPath [ "environment" "etc" "systemd/user/agents.slice.d/off.conf" ] {
              enable = false;
              text = slice "1G";
            })
          ];
          said = "a file that isn't written";
        }
        {
          puts = [
            (section "services" "own" { Service.Slice = "agents.slice"; })
            (someone [ "home" "file" "${config}/own.service" ] { source = "/nix/store/own"; })
          ];
          said = "home-manager's own file for a unit it declares";
        }
        {
          puts = [
            (section "slices" "agents-h" { Slice.Description = "h"; })
            (someone [ "home" "file" "${config}/agents-h.slice" ] { source = "/nix/store/h"; })
          ];
          said = "home-manager's own file for an agents slice it declares";
        }
        {
          puts = [
            (someone [ "home" "file" "${config}/shipped.service" ] {
              source = "/nix/store/systemd/example/systemd/user/shipped.service";
            })
          ];
          said = "a unit a package ships, linked whole";
        }
        {
          puts = [
            (etcFile "systemd/user/work@.service" "[Service]\nExecStart=work\n")
            (etcFile "systemd/user/work@big.service.d/pool.conf" (service "1G"))
          ];
          said = "an instance its template writes whole, naming no slice";
        }
      ];
      # A prefix's drop-in reached from two units is said once.
      pool = "/etc/systemd/user/pi-host-.service.d/pool.conf";
      once = given [
        (userUnit "pi-host-a.service" placed)
        (userUnit "pi-host-b.service" placed)
        (etcFile "systemd/user/pi-host-.service.d/pool.conf" "${elsewhere}${ceiling "1G"}")
      ];
      # A ceiling and a file that can't be read are each refused, under
      # their own clause and not the other's.
      apart =
        clause: other: saying: failed:
        lib.any (said: lib.hasPrefix clause said && lib.hasInfix saying said) failed
        && !lib.any (lib.hasPrefix other) failed;
      refusing = apart ceilingClause readClause "agents.slice at 1G" (
        failing (planted [ (userUnit "agents.slice" (slice "1G")) ])
      );
      blinded = built "systemd/user/agents.slice.d/built.conf";
      reading = apart readClause ceilingClause "built.conf" (failing (planted [ blinded ]));
      # What the machine is known to write, found through the reader in
      # each way it reads: its own units, its system's, an account's
      # sections and the files home-manager writes from them.
      read = readOf machine;
      accounts = read.accounts.someone or [ ];
      written =
        entries: from: unit: key:
        lib.any (
          entry:
          entry.unit == unit
          && lib.hasPrefix from entry.from
          && lib.any (setting: setting.key == key) entry.settings
        ) entries;
      known = [
        {
          held = written read.userUnits units "agents.slice" "MemoryZSwapWriteback";
          said = "agents.slice's writeback in ${units}";
        }
        {
          held = written read.systemUnits "systemd.units" "user.slice" "MemoryMin";
          said = "user.slice's hard floor in systemd.units";
        }
        {
          held = written accounts sections "quickshell.service" "CPUWeight";
          said = "the shell's weight in ${sections}.services";
        }
        {
          held = lib.any (
            entry: entry.unit == "quickshell.service" && lib.hasPrefix "~/${config}/" entry.from
          ) accounts;
          said = "the shell's unit file in ~/${config}";
        }
        {
          held = written accounts "~/${config}/niri.service.d/" "niri.service" "Environment";
          said = "niri's drop-in in ~/${config}";
        }
      ];
      failed =
        failing machine
        ++ map (case: "a ceiling put in to test the check went unseen: ${case.said}") unseen
        ++ map (case: "a ceiling the check should pass over was taken: ${case.said}") taken
        ++ lib.optional (
          lib.count (said: said == "pi-host-.service at 1G, in ${pool}") once != 1
        ) "a ceiling two units reach was said other than once"
        ++ lib.optional (!refusing) "a ceiling the check found was not refused"
        ++ lib.optional (!reading) "a file the check couldn't read was not refused as unread"
        ++ map (anchor: "${lost} ${anchor.said}") (lib.filter (anchor: !anchor.held) known);
    in
    holds "session-memory-is-protected"
      "Session, app and agents memory isn't protected as declared: ${lib.concatStringsSep "; " failed}."
      (failed == [ ]);

  # The compositor and the shell are how Joel drives the machine, so inside
  # session.slice they come first and keep hard floors of their own. A floor
  # inside one that doesn't cover them protects only part of each, and the
  # portals and the bus take what's left of it, so session.slice's must hold
  # both with a gibibyte to spare for the rest.
  the-desktop-comes-first-in-its-session =
    let
      inherit (graphical.config) systemd home-manager;
      mib =
        size:
        if lib.hasSuffix "G" size then
          lib.toInt (lib.removeSuffix "G" size) * 1024
        else
          lib.toInt (lib.removeSuffix "M" size);
      niri = systemd.user.services.niri.serviceConfig;
      shell = home-manager.users.someone.systemd.user.services.quickshell.Service;
      first = unit: (unit.CPUWeight or 100) == 1000;
    in
    holds "the-desktop-comes-first-in-its-session"
      "niri or the shell isn't first in session.slice, or its floor doesn't cover theirs."
      (
        first niri
        && first shell
        &&
          mib systemd.user.slices.session.sliceConfig.MemoryMin
          >= mib niri.MemoryMin + mib shell.MemoryMin + 1024
      );

  # Agents' sessions sit beside Joel's programs, not among them, where each
  # of their wakeups preempted his, and at a tenth of their weight, where
  # his programs waited on the processor less than a third as long. On the
  # disk too, which io.cost on a named disk shares by weight. The sorter
  # watches both, so a session's busy work still goes to jobs.
  sessions-sit-beside-the-programs =
    let
      inherit (graphical.config.systemd.user) slices services;
      weight = slice: slice.sliceConfig.CPUWeight or 100;
      disk = slice: slice.sliceConfig.IOWeight or 100;
      # A slice is watched when it's named alone or with where its terminals'
      # busy work goes, after an `=` the shell quotes.
      watches =
        slice:
        let
          given = "${services.jobs-sorter.serviceConfig.ExecStart} ";
        in
        lib.hasInfix " --under ${slice} " given || lib.hasInfix " --under '${slice}=" given;
      # Each claim by what it means, so a failure names the one that broke.
      claims = {
        "the apps don't outweigh it ten times on the processor" =
          weight slices.app >= 10 * weight slices.agents;
        "the apps don't outweigh it ten times on the disk" = disk slices.app >= 10 * disk slices.agents;
        "the sorter doesn't watch app.slice" = watches "app.slice";
        "the sorter doesn't watch agents.slice" = watches "agents.slice";
      };
      broken = lib.attrNames (lib.filterAttrs (_: held: !held) claims);
    in
    holds "sessions-sit-beside-the-programs"
      "Agents' sessions don't sit beside the apps: ${lib.concatStringsSep "; " broken}."
      (broken == [ ]);

  # session.slice's floor was sized on a 62 GiB laptop, where 4.5 GiB is 7%
  # of memory. On a laptop with 8 GiB it was most of it, and the agents'
  # queue, which takes each floor's unused part off what it counts free, saw
  # none for a day with 19 builds waiting. A machine names its own, the
  # default is the 4.5 GiB it was, a figure that isn't a size is refused,
  # and the account's floor, which covers it, follows it down.
  a-small-machine-sets-its-sessions-memory-floor =
    let
      machine =
        floor:
        (bareNixos [
          self.nixosModules.nix-daemon
          self.nixosModules.slices
          { jitsusama.slices.sessionFloor = floor; }
        ]).config;
      bare =
        (bareNixos [
          self.nixosModules.nix-daemon
          self.nixosModules.slices
        ]).config;
      floorOf = config: config.systemd.user.slices.session.sliceConfig;
      percentOf = share: lib.toInt (lib.removeSuffix "%" share);
      claims = {
        "the default is 4.5 GiB, hard and soft" =
          (floorOf bare).MemoryMin == "4608M" && (floorOf bare).MemoryLow == "4608M";
        "a machine's own floor is kept, hard and soft" =
          (floorOf (machine "2304M")).MemoryMin == "2304M"
          && (floorOf (machine "2304M")).MemoryLow == "2304M";
        "a size said in G is kept" = (floorOf (machine "2G")).MemoryMin == "2G";
        "a smaller floor lowers the account's, which covers it" =
          percentOf (machine "2304M").systemd.slices.user.sliceConfig.MemoryMin
          < percentOf bare.systemd.slices.user.sliceConfig.MemoryMin;
        "a figure that isn't a size is refused" =
          !(builtins.tryEval (machine "plenty").systemd.user.slices.session.sliceConfig.MemoryMin).success;
      };
      broken = lib.attrNames (lib.filterAttrs (_: held: !held) claims);
    in
    holds "a-small-machine-sets-its-sessions-memory-floor"
      "session.slice's floor isn't the machine's to set, or the account's doesn't follow it: ${lib.concatStringsSep "; " broken}."
      (broken == [ ]);

  # A call's brake is the machine's to set: a share it gives a slice
  # reaches the sorter as --brake, and a slice no call brakes is refused
  # as the machine is evaluated, where the sorter would refuse it at each
  # start and sort nothing. As it stops the unit lets go of every slice
  # brake.rs brakes, on that slice's own manager, so a sorter stopped
  # mid-call leaves none held: a quota left on agents.slice holds the
  # sessions back with no call on, and nothing would say so. It lets go
  # of the slice battery.rs holds too, so a sorter stopped on battery
  # leaves agents' work no quota the next one would take for a hand's.
  the-call-brake-is-the-machines =
    let
      machine =
        brake:
        (bareNixos [
          self.nixosModules.nix-daemon
          self.nixosModules.slices
          { jitsusama.slices.callBrake = brake; }
        ]).config;
      sorter = brake: (machine brake).systemd.user.services.jobs-sorter.serviceConfig;
      refuses = brake: lib.any (a: !a.assertion) (machine brake).assertions;
      # brake.rs's `BRAKED`, a manager and its slice on a line each.
      braked = lib.concatMap (
        line:
        let
          found = builtins.match ''[ ]*\("(--user|--system)", "([a-z]+\.slice)"\),'' line;
        in
        if found == null then [ ] else [ found ]
      ) (lib.splitString "\n" (builtins.readFile ./jobs-sorter/src/brake.rs));
      # battery.rs's `HELD`, a manager and its slice, read a line at a
      # time since a dot doesn't cross a line's end on every platform.
      heldOnBattery = lib.findFirst (found: found != null) null (
        map (builtins.match ''pub const HELD: \(&str, &str\) = \("(--user|--system)", "([a-z-]+\.slice)"\);'') (
          lib.splitString "\n" (builtins.readFile ./jobs-sorter/src/battery.rs)
        )
      );
      given = "${
        (sorter {
          "agents.slice" = 12;
          "jobs.slice" = 50;
        }).ExecStart
      } ";
      stops = (sorter { }).ExecStopPost;
      letGo =
        found:
        lib.any (
          stop:
          lib.hasInfix " ${lib.head found} " stop
          && lib.hasInfix " ${lib.last found} " stop
          && lib.hasInfix "CPUQuota=" stop
        ) stops;
      # Each claim by what it means, so a failure names the one that broke.
      claims = {
        "brake.rs names three slices on a line each" = lib.length braked == 3;
        "the unit's stop lets go of each slice a call brakes" = lib.all letGo braked;
        "battery.rs holds jobs-work.slice on the account's manager" =
          heldOnBattery == [
            "--user"
            "jobs-work.slice"
          ];
        "the unit's stop lets go of the slice the battery holds" =
          heldOnBattery != null && letGo heldOnBattery;
        "a slice a call brakes is taken" = lib.all (found: !(refuses { ${lib.last found} = 50; })) braked;
        "a slice no call brakes is refused" = refuses { "agent.slice" = 25; };
        "a share given reaches the sorter" =
          lib.hasInfix " --brake 'agents.slice=12' " given && lib.hasInfix " --brake 'jobs.slice=50' " given;
        "no share given is no --brake" = !(lib.hasInfix " --brake " "${(sorter { }).ExecStart} ");
      };
      broken = lib.attrNames (lib.filterAttrs (_: held: !held) claims);
    in
    holds "the-call-brake-is-the-machines"
      "A call's brake isn't the machine's to set, or isn't let go: ${lib.concatStringsSep "; " broken}."
      (broken == [ ]);

  # The door knows Nix's programs and no other's, so a place's own
  # evaluator is the machine's to name: each reaches the sorter as
  # --evaluator with its verbs, and one the sorter couldn't know a
  # command by is refused as the machine is evaluated, where the sorter
  # would refuse it at each start and sort nothing.
  a-places-evaluators-are-the-machines =
    let
      machine =
        evaluators:
        (bareNixos [
          self.nixosModules.nix-daemon
          self.nixosModules.slices
          { jitsusama.slices.evaluators = evaluators; }
        ]).config;
      sorter = evaluators: (machine evaluators).systemd.user.services.jobs-sorter.serviceConfig;
      given = evaluators: "${(sorter evaluators).ExecStart} ";
      refuses = evaluators: lib.any (a: !a.assertion) (machine evaluators).assertions;
      two = {
        dex = [
          "eval"
          "build"
        ];
        wharf = [ "make" ];
      };
      # Each claim by what it means, so a failure names the one that broke.
      claims = {
        "each program named reaches the sorter with its verbs" =
          lib.hasInfix " --evaluator 'dex=eval,build' " (given two)
          && lib.hasInfix " --evaluator 'wharf=make' " (given two);
        "what a machine names is taken" = !(refuses two);
        "a machine that names none gives none" = !(lib.hasInfix " --evaluator " (given { }));
        "a path is refused" = refuses { "/bin/dex" = [ "eval" ]; };
        "a verb that opens with a dash is refused" = refuses { dex = [ "--eval" ]; };
        "a verb of two words is refused" = refuses { dex = [ "eval build" ]; };
        "a verb holding a comma is refused" = refuses { dex = [ "eval,build" ]; };
        "an empty verb is refused" = refuses { dex = [ "" ]; };
      };
      broken = lib.attrNames (lib.filterAttrs (_: held: !held) claims);
    in
    holds "a-places-evaluators-are-the-machines"
      "A place's evaluators aren't the machine's to name: ${lib.concatStringsSep "; " broken}."
      (broken == [ ]);

  # The hourly test call brakes builds, jobs and agents as a call does only while
  # the file it writes is the one the sorter reads. A name that differs
  # would brake nothing, and nothing would say so: the test call would
  # still run, measuring a machine none of Joel's calls sees.
  the-test-call-brakes-as-a-call =
    let
      given = "${graphical.config.systemd.user.services.jobs-sorter.serviceConfig.ExecStart} ";
      # Read a line at a time, since a regular expression's dot doesn't
      # match a newline on every platform Nix runs on.
      written = lib.concatMap (
        line:
        let
          name = builtins.match ''pub const HELD_AS_A_CALL: &str = "([^"]+)";'' line;
        in
        if name == null then [ ] else name
      ) (lib.splitString "\n" (builtins.readFile ../call-under-load/src/call.rs));
    in
    holds "the-test-call-brakes-as-a-call"
      "The sorter doesn't read the file the test call writes: ${toString written} against ${given}"
      (lib.length written == 1 && lib.hasInfix " --test-call %t/${lib.head written} " given);

  # Under every core's load, the processor's one power budget holds each
  # near the same clock, so one of Joel's threads ran no faster on a
  # performance core than on an efficient one. A machine that names its
  # efficient cores keeps agents' work and the builds to them, which leaves
  # the performance cores and their budget to what he uses, while his own
  # terminal work, timed work and the daemons he asks stay free. The
  # account's manager is handed the cpuset controller, without which its
  # units can't be held to any cores. A machine naming none holds nothing,
  # and the laptop's hardware names its cores but holds nothing without
  # the slices.
  agents-work-keeps-off-the-performance-cores =
    let
      machine = modules: (bareNixos modules).config;
      slices =
        named:
        machine [
          self.nixosModules.graphical
          { jitsusama.slices.efficientCores = named; }
        ];
      held = slices "4-15";
      free = slices null;
      laptop = machine [ self.nixosModules.dell-xps-14-da14260 ];
      cores = config: [
        config.systemd.user.services.jobs.serviceConfig.AllowedCPUs or null
        config.systemd.user.slices.jobs-work.sliceConfig.AllowedCPUs or null
        config.systemd.slices.build.sliceConfig.AllowedCPUs or null
      ];
      # jobs.slice itself among them, since a pin there would hold every
      # slice under it.
      joels = config: [
        config.systemd.user.slices.jobs.sliceConfig.AllowedCPUs or null
        config.systemd.user.slices.jobs-awaited.sliceConfig.AllowedCPUs or null
        config.systemd.user.slices.jobs-timed.sliceConfig.AllowedCPUs or null
        config.systemd.user.slices.background.sliceConfig.AllowedCPUs or null
      ];
      delegate = config: config.systemd.services."user@".serviceConfig.Delegate or "";
      delegated =
        config: lib.isString (delegate config) && lib.elem "cpuset" (lib.splitString " " (delegate config));
      none = [
        null
        null
        null
      ];
      nothing = none ++ [ null ];
    in
    holds "agents-work-keeps-off-the-performance-cores"
      "Naming the efficient cores didn't hold agents' work and builds to them alone, naming none held them anyway, or the laptop's hardware held them without the slices."
      (
        cores held == [
          "4-15"
          "4-15"
          "4-15"
        ]
        && joels held == nothing
        && delegated held
        && cores free == none
        && !delegated free
        && laptop.jitsusama.slices.efficientCores == "4-15"
        && cores laptop == none
        && !delegated laptop
      );

  # A unit the account's manager starts opens as many files as a login
  # shell does. Left to systemd's soft 1024, a git fetch in a transient unit
  # ran out in a repository of 265 packs and then called a sound object
  # corrupt, though the same command worked in a shell. systemd reads a
  # bare number as both limits and "soft:hard" as each, either of them a
  # count or infinity. The hard limit has to stay at or above the 524288
  # the manager itself holds, or every unit would lose what it may raise
  # itself to, and the soft one has to match it. A count is written as
  # plain decimal of at most 18 digits: a leading zero may read as octal
  # or be refused, and a longer count would overflow Nix's integers and
  # stop evaluation rather than fail the check. The check holds the rule
  # itself to the settings it must take and refuse, so a looser rule
  # fails here too.
  a-unit-opens-as-many-files-as-a-shell =
    let
      fits =
        said:
        let
          limit = "([1-9][0-9]{0,17}|infinity)";
          parts = builtins.match "${limit}(:${limit})?" said;
          soft = lib.elemAt parts 0;
          hard = lib.elemAt parts 2;
          ceiling = if hard == null then soft else hard;
        in
        parts != null && soft == ceiling && (ceiling == "infinity" || lib.toInt ceiling >= 524288);
      takes = [
        "524288:524288"
        "524288"
        "1048576:1048576"
        "infinity"
        "infinity:infinity"
      ];
      refuses = [
        "65536"
        "65536:65536"
        "524287:524287"
        "1024:524288"
        "65536:524288"
        "524288:infinity"
        "infinity:524288"
        "0524288:0524288"
        "1000000000000000000000:1000000000000000000000"
        ""
        "abc"
        "0"
      ];
      said = toString (graphical.config.systemd.user.settings.Manager.DefaultLimitNOFILE or "");
    in
    holds "a-unit-opens-as-many-files-as-a-shell"
      "The account's units start with a soft open-files limit below their hard one, or a hard one below the manager's 524288, or the rule no longer takes and refuses what it should."
      (fits said && lib.all fits takes && !(lib.any fits refuses));

  # A probe waits beside Joel's programs at their weight, so a watcher
  # reading its slice's pressure reads what the rest of the machine makes
  # one wait, and not his programs making each other wait.
  a-probe-waits-beside-the-programs =
    let
      inherit (graphical.config.systemd.user) slices services;
      probe = services.probe.serviceConfig;
    in
    holds "a-probe-waits-beside-the-programs"
      "No probe sits in a slice of its own at the programs' weight, or it isn't the sorter's probe."
      (
        probe.Slice == "probe.slice"
        && slices.probe.sliceConfig.CPUWeight == slices.app.sliceConfig.CPUWeight
        && lib.hasSuffix "/bin/jobs-sorter probe" probe.ExecStart
        && builtins.elem "default.target" services.probe.wantedBy
      );

  # The one kitty every session's window is drawn by comes before the
  # sessions it holds, on the processor and in memory, inside their slice:
  # starved and swapped out beside them, it stopped drawing and lost Joel's
  # keys whenever a session opened (2026-11-09). Its hard floor holds only
  # as far as agents.slice keeps one as large beside the mycelium node's and
  # the 1.5 GiB jobs-sorter holds hard for three windows Joel is at, 512M on
  # the pi or conversation of each (src/holds.rs), and the rest of that
  # slice's stays soft. A further unit's hard floor in agents.slice fails
  # this until it's named here too, so no floor joins the slice unseen.
  the-sessions-kitty-comes-before-its-sessions =
    let
      inherit (graphical.config) home-manager systemd;
      services = home-manager.users.someone.systemd.user.services;
      kitty = services.sessions-kitty.Service;
      # A machine in no realm runs no node, and so keeps no floor for one.
      node = (services.mycelium or { }).Service or { };
      agents = systemd.user.slices.agents.sliceConfig;
      mib =
        size:
        if lib.hasSuffix "G" size then
          lib.toInt (lib.removeSuffix "G" size) * 1024
        else
          lib.toInt (lib.removeSuffix "M" size);
    in
    holds "the-sessions-kitty-comes-before-its-sessions"
      "The sessions' kitty isn't in agents.slice ahead of its sessions' scopes, or its hard floor isn't one agents.slice keeps."
      (
        kitty.Slice == "agents.slice"
        && (kitty.CPUWeight or 100) > 100
        && kitty ? MemoryMin
        && agents ? MemoryMin
        &&
          mib agents.MemoryMin
          == mib kitty.MemoryMin + (if node ? MemoryMin then mib node.MemoryMin else 0) + 3 * 512
      );

  # The account's hard floor covers the hard floors inside it, app.slice's
  # share and session.slice's and agents.slice's sizes, on the 62 GiB
  # machine they were measured on, and by under a point more: the kernel
  # keeps a floor only as far as each slice above claims one, and a floor
  # nobody below claims is shared among the sessions by use, where hard
  # floors kept for idle sessions ended work from 4 to 6 November. A floor
  # added beside a unit in agents.slice raises that slice's, and so the
  # share this holds the account's to.
  the-account-covers-its-hard-floors =
    let
      inherit (graphical.config) systemd;
      measuredOnMib = 62 * 1024;
      mib =
        size:
        if lib.hasSuffix "%" size then
          lib.toInt (lib.removeSuffix "%" size) * measuredOnMib / 100
        else if lib.hasSuffix "G" size then
          lib.toInt (lib.removeSuffix "G" size) * 1024
        else
          lib.toInt (lib.removeSuffix "M" size);
      held = slice: mib systemd.user.slices.${slice}.sliceConfig.MemoryMin;
      inside = held "app" + held "session" + held "agents";
      account = mib systemd.services."user@".serviceConfig.MemoryMin;
    in
    holds "the-account-covers-its-hard-floors"
      "The account's hard floor doesn't cover the hard floors of app.slice, session.slice and agents.slice on a 62 GiB machine, or passes them by a point or more."
      (account >= inside && account < inside + measuredOnMib / 100);

  # Work other sessions wait on ranks with them on the disk, where nothing
  # inside the account holds a target, while on the processor it stays below
  # what Joel uses and above idle jobs, and past its ceiling swaps its own
  # memory. A target on one slice there holds back every slice beside it.
  shared-work-ranks-with-the-sessions =
    let
      inherit (graphical.config) systemd environment;
      inherit (systemd.user) slices;
      shared = slices.shared.sliceConfig;
      target = slice: slice.sliceConfig.IODeviceLatencyTargetSec or null;
    in
    holds "shared-work-ranks-with-the-sessions"
      "A slice inside the account holds a disk target, or work other sessions wait on outranks Joel's programs on the processor, has no ceiling, or can't be found."
      (
        lib.all (slice: target slice == null) [
          slices.shared
          slices.agents
          slices.app
          slices.session
        ]
        && shared.CPUWeight < (slices.app.sliceConfig.CPUWeight or 100)
        && shared ? MemoryHigh
        && environment.sessionVariables.SHARED_SLICE == "shared.slice"
      );

  # Work in jobs swaps its own memory past 19% of it, and agents' sessions
  # theirs past 53%, rather than pushing out what an app reaches for next,
  # and both are only ever slowed there: a hard limit would end an
  # evaluation or a session that a slow one lets finish.
  work-swaps-its-own-memory =
    let
      inherit (graphical.config.systemd.user) slices;
      jobs = slices.jobs.sliceConfig;
      agents = slices.agents.sliceConfig;
    in
    holds "work-swaps-its-own-memory"
      "jobs has no ceiling at 19% of memory or agents' sessions none at 53%, so their work pushes apps' memory out to swap, or one has a hard limit that ends work."
      (
        (jobs.MemoryHigh or null) == "19%"
        && !(jobs ? MemoryMax)
        && (agents.MemoryHigh or null) == "53%"
        && !(agents ? MemoryMax)
      );

  # The ceilings the account's work slows past, summed with Joel's hard
  # floors, come to no more than memory: on 12 November, with the sessions
  # at 51%, they came to more, and with each slice under its own ceiling
  # the machine ran out, kswapd gave up, and Joel's shell froze reclaiming.
  # session.slice's floor is a size, so it's counted as the share it is of
  # the 62 GiB machine the floors were measured on, rounded up.
  the-ceilings-leave-joels-floors-whole =
    let
      inherit (graphical.config.systemd.user) slices;
      percent =
        value:
        if lib.hasSuffix "%" value then
          lib.toInt (lib.removeSuffix "%" value)
        else
          throw "a ceiling the sum reads is said as a share, not as ${value}";
      sizeShare =
        value:
        let
          measuredOnMib = 62 * 1024;
          mib =
            if lib.hasSuffix "M" value then
              lib.toInt (lib.removeSuffix "M" value)
            else if lib.hasSuffix "G" value then
              lib.toInt (lib.removeSuffix "G" value) * 1024
            else
              throw "session.slice's floor is said in M or G, not as ${value}";
        in
        (mib * 100 + measuredOnMib - 1) / measuredOnMib;
      ceilings = map (slice: percent slices.${slice}.sliceConfig.MemoryHigh) [
        "agents"
        "jobs"
        "shared"
      ];
      floors = [
        (percent slices.app.sliceConfig.MemoryMin)
        (sizeShare slices.session.sliceConfig.MemoryMin)
      ];
    in
    holds "the-ceilings-leave-joels-floors-whole"
      "agents', jobs' and shared's ceilings with app.slice's and session.slice's hard floors come to more than memory, so every slice can sit under its own ceiling while the machine runs out and Joel's shell reclaims."
      (lib.foldl' builtins.add 0 (ceilings ++ floors) <= 100);

  # The account's daemons share eight processors' time at most, declared,
  # since a quota set only at runtime is lost at the next boot, as one was
  # on 20 November, and nothing says so.
  background-work-keeps-to-eight-processors =
    holds "background-work-keeps-to-eight-processors"
      "background.slice declares no quota of eight processors' time, so the account's daemons can take every idle core after a boot."
      ((graphical.config.systemd.user.slices.background.sliceConfig.CPUQuota or null) == "800%");

  # A woken drawing thread of Joel's Chrome or Slack runs sooner under load
  # when it asks for a short slice, so the sorter has them ask, in his programs'
  # slice only: an agent's asking would run sooner beside his.
  joels-programs-ask-short-slices =
    let
      sorter = graphical.config.systemd.user.services.jobs-sorter.serviceConfig;
      # The word after each of a flag's appearances, as the unit quotes it.
      after =
        flag:
        map (part: lib.head (lib.splitString " " part)) (
          lib.drop 1 (lib.splitString " ${flag} " sorter.ExecStart)
        );
    in
    holds "joels-programs-ask-short-slices"
      "Joel's Chrome or Slack don't ask for a short slice, so their drawing threads wait longer under load, or another slice's programs ask too."
      (
        after "--quick" == [ (lib.escapeShellArg "app.slice") ]
        &&
          lib.sort lib.lessThan (after "--quick-name") == [
            "chrome"
            "slack"
          ]
      );

  # Work yields to what the user works in only while jobs is idle beside
  # app.slice, the sorter runs outside both, pi is told where jobs is, jobs
  # comes back after systemd-oomd ends it, and a window's own scope, where
  # the shell and pi live, isn't idle as well. A dash in the slice's name
  # would nest it under a parent at the default weight, and nothing says so.
  work-yields-to-what-the-person-works-in =
    let
      inherit (graphical.config) systemd environment;
      jobs = systemd.user.services.jobs.serviceConfig;
      sorter = systemd.user.services.jobs-sorter.serviceConfig;
      scope = systemd.user.units."kitty-.scope".text or "";
    in
    holds "work-yields-to-what-the-person-works-in"
      "jobs isn't idle beside app.slice, its sorter runs inside what it sorts, pi can't find it, it stays gone once stopped, or a window's own scope is idle."
      (
        systemd.user.slices.jobs.sliceConfig.CPUWeight == "idle"
        && jobs.Slice == "jobs.slice"
        && jobs.Delegate
        && (jobs.Restart or "no") == "always"
        && sorter.Slice == "session.slice"
        && environment.sessionVariables.JOBS_CGROUP == "jobs.slice/jobs.service"
        && !(lib.hasInfix "idle" scope)
      );

  # Timed work goes ahead of other work only from inside jobs, so it still
  # yields to the apps, at a weight above jobs' own holder, held by a unit
  # that comes back and takes what's written into it, where pi is told.
  # Named any other way, the slice would sit beside the apps instead.
  timed-work-goes-ahead-of-other-work =
    let
      inherit (graphical.config) systemd environment;
      timed = systemd.user.services.timed.serviceConfig;
    in
    holds "timed-work-goes-ahead-of-other-work"
      "Timed work isn't inside jobs above its holder's weight, its holder doesn't take what's written into it or stays gone, or pi can't find it."
      (
        lib.hasPrefix "jobs-" timed.Slice
        && systemd.user.slices.jobs-timed.sliceConfig.CPUWeight > 100
        && timed.Delegate
        && (timed.Restart or "no") == "always"
        && environment.sessionVariables.TIMED_CGROUP == "jobs.slice/${timed.Slice}/timed.service"
      );

  # A terminal's busy work, Joel's own, goes ahead of the work pi starts in
  # jobs.service, only from inside jobs, so it still yields to the apps,
  # and behind timed work. The sorter moves it to a holder that comes back
  # and takes what's written into it. An agent's terminal's goes in with
  # pi's own, and a session's holder stays, since polkit asks Joel for what
  # runs in his slot.
  joels-work-goes-before-agents =
    let
      inherit (graphical.config) systemd;
      awaited = systemd.user.services.awaited.serviceConfig;
      sorter = systemd.user.services.jobs-sorter;
      weight = systemd.user.slices.jobs-awaited.sliceConfig.CPUWeight or 100;
      given =
        flag: value:
        lib.hasInfix " ${flag} ${lib.escapeShellArg value} " "${sorter.serviceConfig.ExecStart} ";
    in
    holds "joels-work-goes-before-agents"
      "A terminal's work isn't moved inside jobs above pi's work and below timed work, or its holder doesn't take what's written into it or stays gone, or an agent's terminal's work or a session's holder goes where Joel's does."
      (
        awaited.Slice == "jobs-awaited.slice"
        && weight > 100
        && weight < systemd.user.slices.jobs-timed.sliceConfig.CPUWeight
        && awaited.Delegate
        && (awaited.Restart or "no") == "always"
        && lib.hasInfix " --jobs jobs.slice/jobs-awaited.slice/awaited.service " sorter.serviceConfig.ExecStart
        && given "--under" "app.slice"
        && given "--under" "agents.slice=jobs.slice/jobs.service"
        && !given "--under" "agents.slice"
        && given "--keep" "mycelium"
        && lib.elem "awaited.service" sorter.requires
      );

  # systemd-oomd ends the whole of the leaf cgroup holding the most swap, so
  # every holder's work is split into a scope for each piece, and a full
  # swap ends the piece that filled it rather than every session's. pi's
  # pieces share one slice at their holder's weight, below a terminal's.
  work-fills-swap-alone =
    let
      inherit (graphical.config.systemd.user) slices;
      sorter = graphical.config.systemd.user.services.jobs-sorter;
      # As the unit quotes it: a value with "=" in it is quoted.
      splits =
        cgroup: lib.hasInfix " --split ${lib.escapeShellArg cgroup} " "${sorter.serviceConfig.ExecStart} ";
    in
    holds "work-fills-swap-alone"
      "A holder's cgroup keeps every command written into it together, so a full swap ends them all at once, or pi's commands each weigh as a terminal's work does."
      (
        splits "jobs.slice/jobs.service=jobs-work.slice"
        && slices.jobs-work.sliceConfig.CPUWeight < slices.jobs-awaited.sliceConfig.CPUWeight
        && slices.jobs-work.sliceConfig.IOWeight < slices.jobs-awaited.sliceConfig.IOWeight
        && splits "jobs.slice/jobs-awaited.slice/awaited.service"
        && splits "jobs.slice/jobs-timed.slice/timed.service"
        && lib.elem graphical.config.systemd.package sorter.path
      );

  # A portal typed at a prompt is one process group in its window, which
  # the sorter would move into jobs once it was busy, as it does a build.
  # It is the person's own program, so the unit names it to be kept, by
  # every name its package says it runs by, the links to it among them:
  # the kernel names a program by the name it was started by, and keeps
  # fifteen bytes of it, so a longer name would match nothing. The unit
  # spells the names itself and this holds them to the package's, so a
  # link added or renamed there fails here until the unit follows. It
  # reads the unit's words alone: that the sorter leaves a group led by a
  # kept name is its own tests' to prove (jobs-sorter-sorts-by-behaviour).
  a-typed-portal-stays-in-its-window =
    let
      sorter = graphical.config.systemd.user.services.jobs-sorter;
      inherit (pkgs.callPackage ../portal/package.nix { }) names;
      kept =
        name:
        lib.stringLength name <= 15
        && lib.hasInfix " --keep ${lib.escapeShellArg name} " "${sorter.serviceConfig.ExecStart} ";
    in
    holds "a-typed-portal-stays-in-its-window"
      "The sorter isn't told to keep a portal in the window it was typed in, by each name it runs by, or one of those names is longer than the kernel keeps."
      (names != [ ] && lib.all kept names);

  # A pi window running a turn nobody typed took the processor from the
  # apps beside builds, so the sorter weighs it low while the harness marks
  # every pi in it as one nobody is at, and pi sessions started outside a
  # terminal are weighed the same way.
  idle-pi-windows-yield =
    let
      sorter = graphical.config.systemd.user.services.jobs-sorter;
      given =
        flag: value:
        lib.hasInfix " ${flag} ${lib.escapeShellArg value} " "${sorter.serviceConfig.ExecStart} ";
    in
    holds "idle-pi-windows-yield"
      "A pi window nobody is at keeps its full weight beside the apps, or one outside a terminal isn't weighed."
      (given "--background" "%t/pi/background" && given "--weigh" "mycelium-pi-");

  # When the kernel's reclaim thread gives up, the sorter asks each group
  # under the group that holds the cgroup --revive names for the idle cache
  # it holds above its floors, taking that group to be the cgroup's parent
  # (jobs-sorter/src/revive.rs), and asks the cgroup itself for what comes
  # off programs. So the unit names jobs.slice, and that alone: a slice
  # right under the user's service, user@<uid>.service, which holds the
  # apps', the agents', the background's and the session's slices beside
  # it. Named a level down, the ask for idle cache would reach the groups
  # inside jobs alone, and nothing would say so: on 11 December nine
  # give-ups in twelve minutes took jobs' idle cache from 3,176 MiB to 81,
  # then its programs, beside 13,443 MiB idle in the three slices next to
  # it. Named another slice, that one's programs would be asked.
  #
  # Each group is asked by itself, not the service in one ask, because an
  # ask made of a group doesn't see that group's own floors, its count of
  # idle cache takes in what the floors inside it keep, a soft floor right
  # under it is taken with the ask answered as met, and no line could say
  # which group gave. And the two slices that hold what Joel touches are
  # never asked: the unit names app.slice and session.slice so, which must
  # be slices this module declares with floors, or a slice renamed here
  # would be asked for its cache with nothing to say so. The check holds
  # both halves, asked wide and two never asked, under the name it had
  # when the first was all of it: its failure says which half to look at.
  idle-cache-is-given-back-by-the-whole-account =
    let
      inherit (graphical.config.systemd.user) slices;
      sorter = graphical.config.systemd.user.services.jobs-sorter.serviceConfig;
      # The word after each `flag`, as the unit quotes it.
      after =
        flag:
        map (part: lib.head (lib.splitString " " part)) (
          lib.drop 1 (lib.splitString " ${flag} " "${sorter.ExecStart} ")
        );
      touched = [
        "app"
        "session"
      ];
      floored = slice: (slices.${slice}.sliceConfig or { }) ? MemoryMin;
    in
    holds "idle-cache-is-given-back-by-the-whole-account"
      "Idle cache isn't asked for as it should be. Asked wide: the sorter isn't told to revive kswapd from jobs.slice alone, right under the user's service, so the slices beside jobs aren't asked, or programs outside jobs are. Two never asked: it isn't told never to ask app.slice and session.slice, which hold what Joel touches."
      (
        after "--revive" == [ (lib.escapeShellArg "jobs.slice") ]
        && after "--revive-never" == map (slice: lib.escapeShellArg "${slice}.slice") touched
        && lib.all floored touched
      );

  # The sorter says each give-up of the kernel's reclaim into the count the
  # agents' harness keeps of a machine's own pains, by the harness's script
  # in the account's own install, named from the account's home. Where no
  # file is at the path it is told, the sorter says nothing and nothing is
  # wrong (jobs-sorter/src/pain.rs), so a unit that named the harness where
  # it isn't would count no give-up, with nothing to say so. So the unit is
  # held to the install the account says once (modules/pi-packages/home.nix),
  # as it stands and again with the account told another source, and to
  # the node the unit starts in a scope of its own in background.slice,
  # off the desktop's own slice, known here by its name alone.
  a-give-up-is-counted-by-the-accounts-own-harness =
    let
      # The word after each `--pain`, as the unit gives it, unquoted.
      told =
        machine:
        map (part: lib.head (lib.splitString " " part)) (
          lib.drop 1 (
            lib.splitString " --pain " (
              lib.replaceStrings [ "'" ] [ "" ]
                "${machine.config.systemd.user.services.jobs-sorter.serviceConfig.ExecStart} "
            )
          )
        );
      elsewhere = graphical.extendModules {
        modules = [
          {
            home-manager.users.someone.jitsusama.pi-packages.harness.source =
              "git:example.org/someone/elsewhere";
          }
        ];
      };
      # The script in the install `machine`'s account says, from its home.
      script =
        machine:
        let
          home = account machine;
          inherit (home.jitsusama.pi-packages.harness) install;
        in
        "%h/${lib.removePrefix "${home.home.homeDirectory}/" install}/current/scripts/own-pain.ts";
      # Whether `machine`'s sorter is told that script alone, with a node
      # of the name the unit gives the one it starts in that scope.
      follows =
        machine:
        let
          words = told machine;
          halves = lib.splitString "=" (lib.head words);
        in
        lib.length words == 1
        && lib.head halves == script machine
        && lib.hasSuffix "-own-pain-in-the-background" (lib.last halves);
    in
    holds "a-give-up-is-counted-by-the-accounts-own-harness"
      "The sorter isn't told to say a give-up of the kernel's reclaim by the harness's own-pain script in the account's own install, named from its home, so it would say none and nothing would show it; or an account told another source for the harness isn't followed there; or the node isn't the one the unit starts in a scope in background.slice."
      (
        follows graphical
        && follows elsewhere
        && lib.hasInfix "/pi-packages/example.org/someone/elsewhere/current/" (script elsewhere)
      );

  # A real-time thread runs ahead of every cgroup's weight, and what agents
  # start inherits the account's real-time limit, so the sorter takes real
  # time from everything in agents' and timers' cgroups. Joel's own terminal
  # work keeps it.
  agents-work-runs-without-real-time =
    let
      sorter = graphical.config.systemd.user.services.jobs-sorter;
      # The word after each --no-real-time, as the unit quotes it.
      taken = map (part: lib.head (lib.splitString " " part)) (
        lib.drop 1 (lib.splitString " --no-real-time " sorter.serviceConfig.ExecStart)
      );
      takes = cgroup: lib.elem (lib.escapeShellArg cgroup) taken;
    in
    holds "agents-work-runs-without-real-time"
      "What agents or timers start may run in real time, ahead of everything Joel uses, or Joel's own terminal work loses it."
      (
        takes "jobs.slice/jobs.service"
        && takes "jobs.slice/jobs-work.slice"
        && takes "jobs.slice/jobs-timed.slice"
        # None holds Joel's, jobs.slice itself included.
        && !lib.any (
          cgroup: cgroup == "jobs.slice" || lib.hasPrefix "jobs.slice/jobs-awaited.slice" cgroup
        ) taken
      );

  # A machine runs behind what the user works in only while libvirt's system
  # machines in machine.slice are weighed as a build is, and inside the
  # account, where a weight buys nothing, rootless containers in its
  # user.slice and session machines in its machine.slice, where their daemon
  # runs, are idle. A machine anywhere else takes an app's weight, and
  # nothing says so.
  machines-yield-to-what-the-person-works-in =
    let
      inherit
        ((bareNixos [
          self.nixosModules.nix-daemon
          self.nixosModules.slices
          self.nixosModules.libvirt
        ]).config
        )
        systemd
        ;
      daemon = systemd.user.services.virtqemud.serviceConfig;
      build = systemd.slices.build.sliceConfig.CPUWeight or 100;
    in
    holds "machines-yield-to-what-the-person-works-in"
      "A machine or container runs at an app's weight: machine.slice isn't weighed as a build is, the account's user.slice or machine.slice isn't idle, or session machines run outside it."
      (
        build < 100
        && (systemd.slices.machine.sliceConfig.CPUWeight or 100) == build
        && (systemd.user.slices.user.sliceConfig.CPUWeight or 100) == "idle"
        && (systemd.user.slices.machine.sliceConfig.CPUWeight or 100) == "idle"
        && (daemon.Slice or "") == "machine.slice"
      );

  # A VPN's service, which Joel's own traffic passes through, keeps its memory
  # out of swap and under a hard floor, and, where the disk shares by weight,
  # comes ahead of the other system services for it, so agents' load can't
  # leave it waiting on its own pages. The kernel keeps a floor only as far as
  # every slice above claims one, so system.slice claims each VPN's floor, and
  # none with no VPN named. A service whose command comes from its package's
  # own unit, as tailscaled's does, is taken. A name no service has is
  # refused, since it would make an empty unit rather than protect one, and so
  # is a service the slices module defines itself, whose settings the VPN's
  # would replace.
  a-vpn-service-keeps-its-memory =
    let
      machine =
        vpnServices: extra:
        (bareNixos [
          self.nixosModules.nix-daemon
          self.nixosModules.slices
          { jitsusama.slices.vpnServices = vpnServices; }
          extra
        ]).config;
      inherit (machine [ "vpn" ] { systemd.services.vpn.serviceConfig.ExecStart = "/bin/true"; })
        systemd
        ;
      vpn = systemd.services.vpn.serviceConfig;
      # What the module says of the names it's given, apart from every
      # other assertion a bare machine makes.
      refusals =
        vpnServices: extra:
        map (claim: claim.message) (
          lib.filter (
            claim: !claim.assertion && lib.hasInfix "vpnServices" claim.message
          ) (machine vpnServices extra).assertions
        );
      # Its command in its package's unit, as nixpkgs' tailscaled has it,
      # started by a target that wants it or one that requires it; and one
      # whose command is a script; and ones its socket or its timer starts.
      packaged = {
        systemd.services.packaged.wantedBy = [ "multi-user.target" ];
        systemd.services.required.requiredBy = [ "multi-user.target" ];
        systemd.services.scripted.script = "true";
        systemd.sockets.socketed.listenStreams = [ "/run/socketed.sock" ];
        systemd.timers.timed.timerConfig.OnCalendar = "hourly";
      };
      ownRefusal = unit: "jitsusama.slices.vpnServices names ${unit}, one the slices module sets.";
      twice = (machine [ "vpn" "vpn" ] both).systemd.slices.system.sliceConfig;
      both = {
        imports = [
          packaged
          { systemd.services.vpn.serviceConfig.ExecStart = "/bin/true"; }
        ];
      };
      two = machine [ "vpn" "packaged" ] both;
      none = (machine [ ] { }).systemd.slices.system.sliceConfig;
      # Each claim by what it means, so a failure names the one that broke.
      claims = {
        "it can swap" = (vpn.MemorySwapMax or null) == 0;
        "it has no hard floor" = (vpn.MemoryMin or null) == "256M";
        "it isn't ahead for the disk" = (vpn.IOWeight or null) == 1000;
        "system.slice doesn't claim its floor" =
          (systemd.slices.system.sliceConfig.MemoryMin or null) == "256M";
        "system.slice doesn't claim each of two" =
          (two.systemd.slices.system.sliceConfig.MemoryMin or null) == "512M";
        "system.slice claims a floor with no VPN named" = !(none ? MemoryMin);
        "a running or packaged service was refused" =
          refusals [ "vpn" "packaged" "required" "scripted" "socketed" "timed" ] both == [ ];
        "one named twice is claimed twice" = (twice.MemoryMin or null) == "256M";
        "a name given with .service wasn't told so" =
          refusals [ "vpn.service" ] both == [
            "jitsusama.slices.vpnServices names vpn.service; name it without .service."
          ];
        "a unit the module defines in its own folder was taken" =
          lib.all (unit: lib.elem (ownRefusal unit) (refusals [ unit ] { }))
            [
              "user@"
              "memory-swap-in@"
              "efficient-cores-held@"
            ];
        "a name no service has was taken" =
          refusals [ "none-such" ] { } == [
            "jitsusama.slices.vpnServices names none-such, which no system service runs."
          ];
        # journald's command is in systemd's own unit, so it's refused as
        # unrun too; this asks only that it's refused as the module's own.
        "the slices module's own service was taken" = lib.elem (ownRefusal "systemd-journald") (
          refusals [ "systemd-journald" ] { }
        );
      };
      broken = lib.attrNames (lib.filterAttrs (_: held: !held) claims);
    in
    holds "a-vpn-service-keeps-its-memory"
      "A VPN's service doesn't keep its memory: ${lib.concatStringsSep "; " broken}."
      (broken == [ ]);

  # efficient-cores, on a stand-in sysfs, holds only the efficient cores'
  # ceiling, within each one's own range, frees it to each one's full clock,
  # waits behind another's lock, refuses words it doesn't take, and holds
  # nothing where there are none. util-linux gives the test flock, to hold
  # the lock itself.
  efficient-cores-hold-only-theirs =
    pkgs.runCommandLocal "efficient-cores-hold-only-theirs" { nativeBuildInputs = [ pkgs.util-linux ]; }
      ''
        mkdir work && cd work
        ${pkgs.bash}/bin/bash ${./efficient-cores-test.sh} ${
          lib.getExe (pkgs.callPackage ./efficient-cores.nix { })
        }
        touch $out
      '';

  # writeback-goal and disk-order, on a stand-in sysfs, take each exit they
  # say they take, give back what a disk's throttle had before its first
  # goal, keep or drop that record as each refusal needs, and stand the
  # throttle down beside io.cost and up after it.
  disk-throttles-come-back-as-they-were =
    pkgs.runCommandLocal "disk-throttles-come-back-as-they-were" { }
      ''
        mkdir work && cd work
        ${pkgs.bash}/bin/bash ${./disk-throttle-test.sh} \
          ${lib.getExe (pkgs.callPackage ./writeback-goal.nix { })} \
          ${lib.getExe (pkgs.callPackage ./disk-order.nix { })}
        touch $out
      '';

  # A workstation's polkit rules, as polkitd assembles them, run in duktape,
  # polkit's own engine, after polkit's init.js: what would ask Joel is
  # refused for a process where agents' work runs, or one gone, but an
  # agent's run0 or pkexec, which asks him once for its command, and a root
  # step Joel named in jitsusama.slices.agentsMayRepeat, which is granted;
  # it's left to ask from his terminal and apps, and a grant stays a grant
  # (agents-ask-test.rules). The cases run on a machine naming no root
  # step, as every machine is by default, and on one naming one. A name
  # that isn't one unit's whole name, or is one run0 makes, is refused.
  an-agent-raises-no-polkit-prompt =
    let
      # fwupd's rules ask an administrator, so a machine with them shows
      # that asking turned into a refusal.
      machineNaming =
        named:
        (bareNixos [
          self.nixosModules.graphical
          self.nixosModules.fwupd
          { jitsusama.slices.agentsMayRepeat = named; }
        ]).config;
      rulesOf = named: (machineNaming named).environment.etc."polkit-1/rules.d/10-nixos.rules".text;
      refuses =
        unit: lib.any (claim: !claim.assertion) (machineNaming { ${unit} = [ "restart" ]; }).assertions;
      namesHeld =
        lib.all refuses [
          "run-u42.service"
          "nix-daemon"
          "*.service"
        ]
        && !refuses "nix-daemon.service";
      run = catalogued: named: ''
        ${lib.getExe' pkgs.duktape "duk"} ${./agents-ask-polkit.rules} \
          ${pkgs.polkit.src}/src/polkitbackend/init.js \
          ${pkgs.writeText "10-nixos.rules" (rulesOf named)} \
          ${pkgs.writeText "catalogued.js" "var catalogued = ${lib.boolToString catalogued};"} \
          ${./agents-ask-test.rules}
      '';
    in
    assert lib.assertMsg namesHeld "agentsMayRepeat took a name that isn't one system unit's";
    pkgs.runCommandLocal "an-agent-raises-no-polkit-prompt" { } ''
      ${run false { }}
      ${run true { "nix-daemon.service" = [ "restart" ]; }}
      touch $out
    '';
}
# What follows needs Linux to build or to run, so a Mac leaves it out.
// onLinux {
  # systemd-run, in front of a stand-in that says what it was given, adds
  # --slice-inherit for an agent's --user call alone: not Joel's terminal
  # or launcher, nor a call naming a slice, nor one to the system manager.
  # One from agents' places, jobs.service and the spawners' scopes in
  # jobs.slice and pi's host and conversation units in agents.slice, is
  # given jobs-work.slice instead. Only systemd-run's own options are read,
  # never the command's, bundled and shortened as its parser takes them, by
  # a table the wrapper is built only once it holds to the options of the
  # systemd it wraps, nixpkgs' here, and isn't built without: given another
  # systemd, as a machine's own patched one, it holds the table to that one,
  # and a hold over a systemd-run that can't list its options fails its
  # build, saying so. Cross-built for aarch64 it holds the table to the
  # builder's own systemd, built as the machine's is; with the machine's
  # systemd patched, from another source, built with a flag or an override
  # argument of its own, or of no version, it's built unheld and says so
  # for the machine's warnings, never throwing, and such a machine warns of
  # it. Every unheld one is evaluated whole, not only read beside.
  # Cross-built from a Mac, whose nixpkgs has no systemd, it's unheld too.
  # Those are read as evaluated, here on Linux, since nixpkgs for a Mac
  # alone has no systemd to wrap.
  an-agents-run-stays-in-its-slice =
    let
      # An aarch64 machine built here, with its systemd patched, whose
      # nixpkgs every cross-built case shares. A whole machine cross-built
      # from a Mac stops in nixpkgs, on tools its initrd asks for, before
      # any warning is read, so this is the machine that warns.
      crossMachine = bareNixos [
        self.nixosModules.nix-daemon
        self.nixosModules.slices
        (
          { pkgs, ... }:
          {
            nixpkgs.buildPlatform = "x86_64-linux";
            nixpkgs.hostPlatform = "aarch64-linux";
            systemd.package = pkgs.systemd.overrideAttrs (old: {
              patches = (old.patches or [ ]) ++ [ ./systemd-run-options.txt ];
            });
          }
        )
      ];
      cross = crossMachine.pkgs;
      crossWith =
        systemd:
        cross.callPackage ./systemd-run.nix {
          inherit systemd;
          real = "/x";
          cgroup = "cgroup";
        };
      crossRun = crossWith cross.systemd;
      builders = builtins.unsafeDiscardStringContext (
        lib.getExe' cross.buildPackages.systemd "systemd-run"
      );
      # The hold the wrapper's own build asks for, not the one it offers.
      askedOf = crossRun.drvAttrs.holds.drvAttrs.buildCommand or "";
      heldToBuilders = crossRun.held && !(crossRun ? unheld) && lib.hasInfix builders askedOf;
      patchedCross = crossWith crossMachine.config.systemd.package;
      # Each built as the builder's is but for the one thing it names.
      another = pkgs.runCommandLocal "another-source" { } "mkdir $out";
      sourced = crossWith (cross.systemd.overrideAttrs { src = another; });
      flagged = crossWith (
        cross.systemd.overrideAttrs (old: {
          mesonFlags = old.mesonFlags ++ [ (lib.mesonOption "mode" "developer") ];
        })
      );
      argued = crossWith (cross.systemd.override { withTimedated = false; });
      # Four flags of its own, so the warning names three and counts the last.
      crowded = crossWith (
        cross.systemd.overrideAttrs (old: {
          mesonFlags =
            old.mesonFlags
            ++ map (name: lib.mesonOption name "x") [
              "a1"
              "a2"
              "a3"
              "a4"
            ];
        })
      );
      # The builder's own flags in another order: none differs, yet they do.
      reordered = crossWith (
        cross.systemd.overrideAttrs (old: {
          mesonFlags = lib.reverseList old.mesonFlags;
        })
      );
      versionless = crossWith (pkgs.runCommandLocal "a-systemd" { } "mkdir $out");
      # nixpkgs as a Mac cross-builds an aarch64 machine with, only evaluated.
      fromAMac = import pkgs.path {
        localSystem = "aarch64-darwin";
        crossSystem = "aarch64-linux";
      };
      macRun = fromAMac.callPackage ./systemd-run.nix {
        real = "/x";
        cgroup = "cgroup";
      };
      patchedWarnings = crossMachine.config.warnings;
      # Unheld and saying so, and evaluated whole: its derivation is forced,
      # so one that throws past its warning fails here.
      unheld = run: builtins.seq run.drvPath (!run.held && noHold run && saysSo run);
      saysSo = run: lib.hasInfix "isn't held" run.unheld;
      # The warning's advice is the one that holds it: a Mac is told only to
      # build on the machine's platform, and one built otherwise what to match,
      # the override argument named only when its flags differ.
      advises = run: words: lib.all (word: lib.hasInfix word run.unheld) words;
      macAdvice =
        advises macRun [
          "aarch64-darwin, which builds it, can't run aarch64-linux's systemd"
          "can't build systemd at all; build it on aarch64-linux to hold it"
        ]
        && !advises macRun [ "match" ];
      sourceAdvice =
        advises sourced [
          "differs in its source;"
          "match the builder's systemd in its source, to hold it"
        ]
        && !advises sourced [ "withTimedated" ];
      patchAdvice =
        advises patchedCross [
          "x86_64-linux, which builds it, can't run aarch64-linux's systemd"
          "differs in its patches;"
          "match the builder's systemd in its patches, to hold it"
        ]
        && !advises patchedCross [ "withTimedated" ];
      flagAdvice = advises flagged [
        "in its flags (-Dmode=developer);"
        "match the builder's systemd in its flags, an override argument"
      ];
      argAdvice = advises argued [
        "in its flags (-Dtimedated=false, no -Dtimedated=true);"
        "withTimedated"
      ];
      crowdedAdvice = advises crowded [ "(-Da1=x, -Da2=x, -Da3=x, and 1 more)" ];
      reorderAdvice = advises reordered [ "(the same flags in another order or count)" ];
      # Neither asked for by the wrapper's build nor offered beside it.
      noHold = run: !(run.drvAttrs ? holds) && !(run ? holds);
      # A systemd-run that can't list its options, for the hold to refuse.
      mute = pkgs.runCommandLocal "a-mute-systemd" { inherit (pkgs.systemd) version; } ''
        mkdir -p $out/bin
        printf '#!%s\nexit 1\n' ${pkgs.runtimeShell} >$out/bin/systemd-run
        chmod +x $out/bin/systemd-run
      '';
      refused =
        pkgs.testers.testBuildFailure
          (pkgs.callPackage ./systemd-run.nix {
            systemd = mute;
            real = "/x";
            cgroup = "cgroup";
          }).holds;
      run = pkgs.callPackage ./systemd-run.nix {
        real = "${pkgs.writeShellScript "said" ''echo "$*"''}";
        cgroup = "cgroup";
      };
      patched = pkgs.runCommandLocal "a-patched-systemd" {
        inherit (pkgs.systemd) version;
      } "mkdir $out";
      # A regex may not name a store path, so the stand-in's is matched as text.
      patchedRun = builtins.unsafeDiscardStringContext "${patched}/bin/systemd-run";
      heldToPatched = lib.hasInfix patchedRun (
        (pkgs.callPackage ./systemd-run.nix {
          systemd = patched;
          real = "/x";
          cgroup = "cgroup";
        }).drvAttrs.holds.drvAttrs.buildCommand or ""
      );
    in
    assert lib.assertMsg (run.drvAttrs ? holds) "systemd-run is built without its options' hold";
    assert lib.assertMsg heldToPatched "systemd-run's hold isn't to the systemd it wraps";
    assert lib.assertMsg heldToBuilders "a cross-built systemd-run isn't held to the builder's";
    assert lib.assertMsg (unheld patchedCross) "a cross-built, patched systemd-run is held";
    assert lib.assertMsg (unheld sourced) "a systemd-run cross-built from another source is held";
    assert lib.assertMsg (unheld flagged) "a systemd-run cross-built with its own flag is held";
    assert lib.assertMsg (unheld argued) "a systemd-run cross-built with timedated off is held";
    assert lib.assertMsg (
      unheld versionless && lib.hasInfix "unknown version" versionless.unheld
    ) "a cross-built systemd-run of no version isn't said unheld";
    assert lib.assertMsg (unheld macRun) "a systemd-run cross-built from a Mac is held";
    assert lib.assertMsg macAdvice
      "a Mac's unheld systemd-run isn't told both why and to build on the machine's platform";
    assert lib.assertMsg sourceAdvice "a systemd-run of another source isn't told so";
    assert lib.assertMsg flagAdvice "a systemd-run with its own flag isn't told which to match";
    assert lib.assertMsg argAdvice "a systemd-run with timedated off isn't told which flag differs";
    assert lib.assertMsg patchAdvice "a patched systemd-run isn't told its patches differ";
    assert lib.assertMsg (
      unheld crowded && crowdedAdvice
    ) "a systemd-run with four flags of its own doesn't name three and count the last";
    assert lib.assertMsg (
      unheld reordered && reorderAdvice
    ) "a systemd-run with its flags reordered isn't told so";
    assert lib.assertMsg (lib.any (lib.hasInfix "differs in its patches") patchedWarnings)
      "a machine whose systemd is patched isn't warned that its patches differ";
    assert lib.assertMsg (lib.any (lib.hasInfix "isn't held") patchedWarnings)
      "a machine whose systemd-run isn't held doesn't warn of it";
    pkgs.runCommandLocal "an-agents-run-stays-in-its-slice" { nativeBuildInputs = [ pkgs.jq ]; } ''
      ${pkgs.bash}/bin/bash ${./systemd-run-test.sh} ${lib.getExe run} \
        ${./systemd-run-options.txt} ${./systemd-run-options-hold.sh} \
        ${pkgs.systemd}/bin/systemd-run ${refused}/testBuildFailure.log
      touch $out
    '';

  # The sorter's tests run as it builds: a busy process group moves after two
  # busy seconds and not one, the shell's group and pi's never move, a busy
  # process inside them moves alone, and a process first seen counts nothing.
  jobs-sorter-sorts-by-behaviour = pkgs.callPackage ./jobs-sorter/package.nix { };

  # clippy finds nothing in the jobs sorter, its tests included.
  jobs-sorter-passes-clippy = passesClippy "jobs-sorter-passes-clippy" (
    pkgs.callPackage ./jobs-sorter/package.nix { }
  );
}
