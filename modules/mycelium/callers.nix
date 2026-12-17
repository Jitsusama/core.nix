# Calls to mycelium in core's tree that no other check asks of the locked
# program, for checks.nix's mycelium-takes-its-callers-words. Not yet every
# one: nix-offload's share and its start,
# pain-points' sessions and send, and system's machines and health have no
# row, so a lock that refuses their words passes. Each row gives the
# file it's in, its marks (its text, each as that file writes it, so a call
# that changes fails until its row does), the command it means, and its
# words as it hands them over, a stand-in for each value. A row may hold
# words a line tells a person to type, too, since the lock must take
# those as much as a call's. omni's routes,
# the node's own flags, the link key's and the changes reader's are held
# by their own checks, and quickshell's bare `cells` by omni's, though not
# the launcher's `-o json` after it.
{
  realm,
  says,
  owned,
  evented,
}:
let
  # The portal's join by host, whose words its formatter parts by lines.
  joinsByHost = "\"attach\",\n            \"--host\",";
  # How the portal's sprout and its places name the node they ask: its
  # socket, then its realm, each where the window was given one.
  portalNames = [
    "asks.socket.map(|socket| [\"--socket\", socket])"
    "asks.realm.map(|realm| [\"--realm\", realm])"
    "let named = socket.into_iter().chain(realm).flatten();"
  ];
  socket = [
    "--socket"
    "/run/somewhere"
  ];
  holds = file: marks: command: words: {
    inherit
      file
      marks
      command
      words
      ;
  };
  # A tell's one send: its line on standard input, from the name it was
  # given, to a group, as the intent it says.
  tells =
    file: intent:
    holds file [ ''send --from "$from" --intent ${intent} --text -'' ] "send" (
      realm
      ++ [
        "send"
        "--from"
        "someone"
        "--intent"
        intent
        "--text"
        "-"
        "group"
      ]
    );
in
[
  # The hourly paid tell and the balance unit.
  (holds ./tells/paid.sh [ "balance --hours 1)" ] "balance" (
    realm
    ++ [
      "balance"
      "--hours"
      "1"
    ]
  ))
  (tells ./tells/paid.sh "fyi")
  (holds ./tells/needed.sh [ ''balance --hours "$hours" -o json)'' ] "balance" (
    realm
    ++ [
      "balance"
      "--hours"
      "2"
      "-o"
      "json"
    ]
  ))
  (tells ./tells/unneeded.sh "fyi")
  # The hourly tell of the hour's moves.
  (holds ./tells/moved.sh [ "timings --moves --hours 1)" ] "timings" (
    realm
    ++ [
      "timings"
      "--moves"
      "--hours"
      "1"
    ]
  ))
  (tells ./tells/moved.sh "fyi")
  # The hourly ask of the providers, and the finding it tells.
  (holds ./tells/unlisted.sh [ ''balance "''${asks[@]}" -o json)'' ] "balance" (
    realm
    ++ [
      "balance"
      "--provider"
      "/run/somewhere"
      "-o"
      "json"
    ]
  ))
  (tells ./tells/unlisted.sh "finding")
  (holds ./home.nix [ "\"balance\"\n    \"--follow\"" ] "balance" (
    realm
    ++ [
      "balance"
      "--follow"
    ]
  ))
  # The vita unit, which counts the realm's health each minute.
  (holds ./home.nix [ "\"vita\"\n    \"--follow\"" ] "vita" (
    realm
    ++ [
      "vita"
      "--follow"
    ]
  ))
  # The program that empties a machine: the two lists it reads, in the
  # part that judges and the part that reads a carry back, the quest it
  # gives the landing machine, in the part that asks, the carry and, in
  # the part that cordons, the act it asks of the machine left.
  (holds ./empties/judges.sh [ "listed machines" "\"$1\" -o json </dev/null" ] "machines" (
    realm
    ++ [
      "machines"
      "-o"
      "json"
    ]
  ))
  (holds ./empties/judges.sh [ "listed sessions" "\"$1\" -o json </dev/null" ] "sessions" (
    realm
    ++ [
      "sessions"
      "-o"
      "json"
    ]
  ))
  (holds ./empties/carries.sh [ "sessions -o json </dev/null" ] "sessions" (
    realm
    ++ [
      "sessions"
      "-o"
      "json"
    ]
  ))
  (holds ./empties/a-machine.sh
    [ "share \"$quest\" --to \"$to\" --for-a-session --wait --within 120" ]
    "share"
    (
      realm
      ++ [
        "share"
        "QEST-20260101-ABCDEF"
        "--to"
        "osprey"
        "--for-a-session"
        "--wait"
        "--within"
        "120"
      ]
    )
  )
  (holds ./empties/carries.sh
    [ "carry \"$1\" --to \"$to\" --why \"$why\" --stands \"$order_stands\"" "order_stands=1200" ]
    "carry"
    (
      realm
      ++ [
        "carry"
        "QEST-20260101-ABCDEF"
        "--to"
        "osprey"
        "--why"
        "emptying a machine"
        "--stands"
        "1200"
      ]
    )
  )
  # The same carry as it is asked of a mycelium that takes no `--stands`.
  (holds ./empties/carries.sh [ "carry \"$1\" --to \"$to\" --why \"$why\" 2>&1 </dev/null" ] "carry" (
    realm
    ++ [
      "carry"
      "QEST-20260101-ABCDEF"
      "--to"
      "osprey"
      "--why"
      "emptying a machine"
    ]
  ))
  # The order such a carry left standing, taken back as a run ends or
  # is called off, and the list read for the quests it is taken back of.
  (holds ./empties/cordons.sh [ "carry \"$1\" --to \"$2\" --withdrawn" ] "carry" (
    realm
    ++ [
      "carry"
      "QEST-20260101-ABCDEF"
      "--to"
      "osprey"
      "--withdrawn"
    ]
  ))
  (holds ./empties/cordons.sh [ "sessions -o json </dev/null" ] "sessions" (
    realm
    ++ [
      "sessions"
      "-o"
      "json"
    ]
  ))
  (holds ./empties/cordons.sh [ "act \"$1\" --on \"$from\" </dev/null" "acts cordon" ] "act" (
    realm
    ++ [
      "act"
      "cordon"
      "--on"
      "kestrel"
    ]
  ))
  # How each receptor stands, and the words slack, repos and
  # call-transcripts add.
  (holds ../receptor-say/src/lib.rs [
    "\"receptors\".to_owned()"
    "\"say\".to_owned()"
    "\"--state\".to_owned()"
    "\"--hour\".to_owned()"
    "\"--today\".to_owned()"
    "\"--addressed\".to_owned()"
    "\"--every\".to_owned()"
    "\"--pid\".to_owned()"
    "[\"--owner\", owner]"
    "[\"--item\", item.as_str()]"
  ] "receptors say" (says "slack" "reading" ++ owned))
  (holds ../dictation/src/bin/call-transcripts/receptor.rs [
    "OsString::from(\"--event\")"
  ] "receptors say" (says "calls" "quiet" ++ evented))
  # The jobs sorter's reading of a call elsewhere.
  (holds ../slices/jobs-sorter/src/elsewhere.rs [ ".arg(\"machines\")" ".arg(\"--socket\")" ]
    "machines"
    (
      realm
      ++ [
        "machines"
        "--socket"
        "/run/mycelium.sock"
      ]
    )
  )
  # A Mac's sessions coming back after a reboot.
  (holds ../sessions-come-back/src/main.rs [ "&[\"holds\".into()]" ] "holds" (realm ++ [ "holds" ]))
  (holds ../sessions-come-back/src/main.rs [ "&[\"sessions\".into()]" ] "sessions" (
    realm ++ [ "sessions" ]
  ))
  (holds ../sessions-come-back/src/main.rs [ "\"start\",\n        \"--need\"," "\"--folder\"," ]
    "start"
    (
      realm
      ++ [
        "start"
        "--need"
        "machine=somewhere"
        "--folder"
        "/home/someone"
      ]
    )
  )
  # pineapple's pause, which names the realm after the command.
  (holds ../pineapple/src/pause/reach.rs [ "&[\"starts\", \"list\"]" ] "starts" (
    [
      "starts"
      "list"
    ]
    ++ realm
  ))
  (holds ../pineapple/src/pause/reach.rs [ "&[\"starts\", \"stop\"]" ] "starts" (
    [
      "starts"
      "stop"
    ]
    ++ realm
  ))
  (holds ../pineapple/src/pause/reach.rs [ "&[\"starts\", \"resume\"]" ] "starts" (
    [
      "starts"
      "resume"
    ]
    ++ realm
  ))
  (holds ../pineapple/src/pause/reach.rs [ "&[\"sessions\"]" ] "sessions" ([ "sessions" ] ++ realm))
  (holds ../pineapple/src/pause/reach.rs [ "&[\"run\"]" "\"--need\".to_owned()" ] "run" (
    [ "run" ]
    ++ realm
    ++ [
      "--need"
      "machine=somewhere"
    ]
  ))
  # pineapple's stop script, run on a machine as its own, which asks the
  # same three of that machine's node, the realm after the command as its
  # `set --` lays it. Each mark runs to what ends the call's words, so a
  # word added after them fails it, and the two lists are marked apart.
  (holds ../pineapple/src/pause/stop.sh
    [
      ''set -- --realm "$realm"''
      ''o=$("$m" starts "$@" 2>&3''
      "ask stop \"$@\"\n"
    ]
    "starts"
    (
      [
        "starts"
        "stop"
      ]
      ++ realm
    )
  )
  (holds ../pineapple/src/pause/stop.sh [ "ask resume \"$@\"\n" ] "starts" (
    [
      "starts"
      "resume"
    ]
    ++ realm
  ))
  (holds ../pineapple/src/pause/stop.sh
    [
      ''l=$("$m" starts list "$@" 2>/dev/null)''
      ''n=$("$m" starts list "$@" 2>/dev/null)''
    ]
    "starts"
    (
      [
        "starts"
        "list"
      ]
      ++ realm
    )
  )
  # pineapple's keep of a stop on a machine's own node, which is how it
  # ends one there too. The machine and the copy follow a `--`, which
  # help doesn't read.
  (holds ../pineapple/src/pause/carry/node.rs
    [
      "const ACT: &str = \"stops\";"
      "&[ACT, \"keep\"]"
      "args.push(\"--\".to_owned());"
    ]
    "stops keep"
    (
      [
        "stops"
        "keep"
      ]
      ++ realm
    )
  )
  # pineapple makes no drop of its own, and tells one as the hand way out
  # where a stop's record here is gone: words a person types, so the lock
  # must take them as much as a call's, the realm first as they are told.
  (holds ../pineapple/src/pause/undoing.rs [ "mycelium [--realm REALM] stops drop" ] "stops drop" (
    realm
    ++ [
      "stops"
      "drop"
    ]
  ))
  # A machine left out of a stop is told the same drop, for the copy it
  # may still hold: bare where its line can't tell the names whole, else
  # the realm first, then the machine and the stop after a `--`, which
  # help doesn't read. Each mark is the command alone, up to the comma
  # that ends it, so the prose after it may be reworded or wrapped anew.
  (holds ../pineapple/src/pause/carry/left.rs [ "{stands} mycelium stops drop," ] "stops drop" [
    "stops"
    "drop"
  ])
  (holds ../pineapple/src/pause/carry/left.rs
    [
      "{stands} mycelium{realm} stops drop -- {} {},"
      "format!(\" --realm {}\", near(realm))"
    ]
    "stops drop"
    (
      realm
      ++ [
        "stops"
        "drop"
      ]
    )
  )
  # The resume pineapple tells a person to type for starts another stop
  # refused. A resume's line tells it with `--realm` and no place for
  # it, asked here realm first, as the drop is told; pineapple's own
  # call above asks it after. Where a stop's record is gone the line
  # writes no flag, so it is asked bare, and its mark takes the word
  # after the command so a longer command's name fails it.
  (holds ../pineapple/src/pause/typed.rs [ "mycelium starts resume, with --realm" ] "starts" (
    realm
    ++ [
      "starts"
      "resume"
    ]
  ))
  (holds ../pineapple/src/pause/undoing.rs [ "mycelium starts resume does" ] "starts" [
    "starts"
    "resume"
  ])
  # The portal's joining of a session.
  (holds ../portal/src/cells.rs [ "&[\"attach\", held]" ] "attach" (
    realm
    ++ [
      "attach"
      "h1"
    ]
  ))
  (holds ../portal/src/cells.rs [ joinsByHost "\"--session\"," ] "attach" (
    realm
    ++ [
      "attach"
      "--host"
      "somewhere"
      "--session"
      "c1"
    ]
  ))
  # The portal's new work on a cloud machine, in a place where one is
  # given, the same asked once more with no such need where the node
  # said no cloud machine takes it, the same saying its words were typed
  # where it was asked, and its listing of the places work may start in,
  # each after the socket and the realm it was given. The work's own
  # words follow the place and a `--`, which help doesn't read.
  (holds ../portal/src/sprout.rs
    (
      portalNames
      ++ [
        "let needs = (how.cloud == Cloud::Needed).then_some(NEEDS);"
        "let asked = named.chain([\"sprout\", \"-o\", \"json\"]).chain(needs);"
        "format!(\"--in={place}\")"
        "let work = [\"--\".to_owned(), sprout.words.clone()];"
        "asked.chain(place).chain(work).collect()"
      ]
    )
    "sprout"
    (
      socket
      ++ realm
      ++ [
        "sprout"
        "-o"
        "json"
        "--in=somewhere"
      ]
    )
  )
  (holds ../portal/src/sprout.rs
    (
      portalNames
      ++ [
        "const NEEDS: &str = \"--need=cloud\";"
        "let asked = named.chain([\"sprout\", \"-o\", \"json\"]).chain(needs);"
        "format!(\"--in={place}\")"
        "let work = [\"--\".to_owned(), sprout.words.clone()];"
        "asked.chain(place).chain(work).collect()"
      ]
    )
    "sprout"
    (
      socket
      ++ realm
      ++ [
        "sprout"
        "-o"
        "json"
        "--need=cloud"
        "--in=somewhere"
      ]
    )
  )
  (holds ../portal/src/sprout.rs
    (
      portalNames
      ++ [
        "const NEEDS: &str = \"--need=cloud\";"
        "const TYPED: &str = \"--typed-here\";"
        "let typed = how.typed.then_some(TYPED);"
        "let asked = named.chain([\"sprout\", \"-o\", \"json\"]).chain(needs);"
        "let asked = asked.chain(typed).map(str::to_owned);"
        "format!(\"--in={place}\")"
        "let work = [\"--\".to_owned(), sprout.words.clone()];"
        "asked.chain(place).chain(work).collect()"
      ]
    )
    "sprout"
    (
      socket
      ++ realm
      ++ [
        "sprout"
        "-o"
        "json"
        "--need=cloud"
        "--typed-here"
        "--in=somewhere"
      ]
    )
  )
  (holds ../portal/src/places.rs (portalNames ++ [ ".chain([\"places\", \"-o\", \"json\"])" ])
    "places"
    (
      socket
      ++ realm
      ++ [
        "places"
        "-o"
        "json"
      ]
    )
  )
  # The portal's carrying of a pasted picture to its cell's machine: a
  # run of `sh` there, in a folder every machine has, after the socket
  # and the realm the window was given. The script and what it is handed
  # follow a `--`, which help doesn't read.
  (holds ../portal/src/crossing.rs
    [
      "socket.map(|socket| [\"--socket\", socket])"
      "realm.map(|realm| [\"--realm\", realm])"
      "let node = socket.into_iter().chain(realm).flatten();"
      "const FOLDER: &str = \"/tmp\";"
      "let need = format!(\"machine={}\", self.machine);"
      "let run = [\"run\", \"--need\", &need, \"--folder\", FOLDER, \"--\"];"
      "let words = node.chain(run).chain(shell).chain(values.iter().copied());"
    ]
    "run"
    (
      socket
      ++ realm
      ++ [
        "run"
        "--need"
        "machine=somewhere"
        "--folder"
        "/tmp"
      ]
    )
  )
  # The record of open work, asking each realm's node which cells are
  # there. The fields it reads of each line are held by no check: where
  # the nodes list sessions and name no quest on any, it writes nothing.
  (holds ../open-quests/record_list.py
    [ "[node, \"--realm\", realm, \"cells\", \"--all\", \"--output\", \"json\"]" ]
    "cells"
    (
      realm
      ++ [
        "cells"
        "--all"
        "--output"
        "json"
      ]
    )
  )
  # How it takes a cell to stand that holds its quest: the five words it
  # reads as up to take a turn, held to the words the node takes as
  # standings to list by. That is the flag's list, not the word a cell's
  # line says, which the node keeps beside it by hand; and `unreachable`,
  # `parked` and `unreachable_since`, which the record reads too, are no
  # value of the flag, so nothing here holds them.
  (holds ../open-quests/record_list.py
    [ "UP = {\"moving\", \"quiet\", \"needs-you\", \"stuck\", \"paused\"}" ]
    "cells"
    (
      realm
      ++ [
        "cells"
        "--standing"
        "moving,quiet,needs-you,stuck,paused"
        "--output"
        "json"
      ]
    )
  )
  # The gatherer of made machines' necromass: the machines and the
  # sessions the node lists, and a run of `sh` on a machine it made, in
  # a folder every machine has, saying what it tolerates where that
  # machine takes only work tolerating it. It names its realm by MYCELIUM_REALM, so
  # no word of these does, and its script follows a `--`, which help
  # doesn't read.
  (holds ../necromass/gather.py
    [ "[ask.mycelium, *asked, \"-o\", \"json\"]" "ran(ask, \"machines\")" ]
    "machines"
    [
      "machines"
      "-o"
      "json"
    ]
  )
  (holds ../necromass/gather.py
    [ "[ask.mycelium, *asked, \"-o\", \"json\"]" "ran(ask, \"sessions\")" ]
    "sessions"
    [
      "sessions"
      "-o"
      "json"
    ]
  )
  (holds ../necromass/gather.py
    [
      "BEGINS_IN = \"/tmp\""
      "for word in (\"--tolerate\", key)]"
      "[ask.mycelium, \"run\", *minds, \"--need\", f\"machine={machine}\"]"
      "[\"--folder\", BEGINS_IN, \"--\", \"sh\", \"-c\", ask.script, \"far\", *asked]"
    ]
    "run"
    [
      "run"
      "--tolerate"
      "stepping"
      "--need"
      "machine=somewhere"
      "--folder"
      "/tmp"
    ]
  )
  # The shell's sessions: a hold, a join, a placing and a start.
  (holds ../quickshell/Sessions.qml [ "\"holds\", \"add\", \"--\"" ] "holds" (
    realm
    ++ [
      "holds"
      "add"
    ]
  ))
  (holds ../quickshell/Sessions.qml [ "\"attach\", \"--host\"," "\"--session\", id]" ] "attach" (
    realm
    ++ [
      "attach"
      "--host"
      "somewhere"
      "--session"
      "s1"
    ]
  ))
  (holds ../quickshell/Sessions.qml [ "root.realm, \"place\"]" ] "place" (realm ++ [ "place" ]))
  # The start's words are made in SessionStarts.js (elsewhere), which Sessions.qml's
  # startOn runs: with a folder for one of his own machines, with none for a room, and
  # with a folder and no machine wherever the node places it, which it does as a bare
  # place does, beginning at that machine's home where the folder isn't.
  (holds ../quickshell/SessionStarts.js
    [
      "realm, \"start\"]"
      "[\"--need\", `machine="
      "[\"--folder\", folder]"
    ]
    "start"
    (
      realm
      ++ [
        "start"
        "--need"
        "machine=somewhere"
        "--folder"
        "/home/someone"
      ]
    )
  )
  (holds ../quickshell/SessionStarts.js [ "folder === \"\" ? []" ] "start" (
    realm
    ++ [
      "start"
      "--need"
      "machine=somewhere"
    ]
  ))
  (holds ../quickshell/SessionStarts.js [ "on === \"\" ? []" ] "start" (
    realm
    ++ [
      "start"
      "--folder"
      "/home/someone"
    ]
  ))
  (holds ../quickshell/Sessions.qml [
    "SessionStarts.elsewhere({ realm: among || realm, on },"
  ] "start" (realm ++ [ "start" ]))
  # A Reopen's read of the holds here, its start through the node and the
  # window that joins what the node began, which Sessions.qml's begunAgain
  # and joinedHere run. What follows the start's `--` isn't asked.
  (holds ../quickshell/SessionStarts.js [ "realm, \"holds\"];" ] "holds" (realm ++ [ "holds" ]))
  (holds ../quickshell/SessionStarts.js
    [
      "realm, \"start\", \"--need\", `machine=\${machine}`,"
      "\"--folder\", folder, \"--\"].concat(words);"
    ]
    "start"
    (
      realm
      ++ [
        "start"
        "--need"
        "machine=somewhere"
        "--folder"
        "/home/someone"
      ]
    )
  )
  (holds ../quickshell/SessionStarts.js [ "exec mycelium --realm \"$0\" attach \"$1\"" ] "attach" (
    realm
    ++ [
      "attach"
      "h1"
    ]
  ))
  # cadence's reading of the machines, sessions and holds.
  (holds ../cadence/src/hour.rs [ "&[\"--realm\", realm, \"machines\"]" ] "machines" (
    realm ++ [ "machines" ]
  ))
  (holds ../cadence/src/hour.rs [ "&[\"--realm\", realm, \"sessions\"]" ] "sessions" (
    realm ++ [ "sessions" ]
  ))
  (holds ../cadence/src/start.rs [ "vec![\"--realm\", realm, \"holds\"]" ] "holds" (
    realm ++ [ "holds" ]
  ))
  (holds ../cadence/src/watch/down.rs [ "&[\"--realm\", realm, \"machines\"]" ] "machines" (
    realm ++ [ "machines" ]
  ))
  # The Slack sense, asking what cells want and handing what it found.
  (holds ../slack/src/sense.rs [ "self.mycelium(\"wants\"" "\"receptors\", act, SOURCE" ]
    "receptors wants"
    (
      realm
      ++ [
        "receptors"
        "wants"
        "slack"
      ]
    )
  )
  (holds ../slack/src/sense.rs [ "self.mycelium(\"found\"" "\"receptors\", act, SOURCE" ]
    "receptors found"
    (
      realm
      ++ [
        "receptors"
        "found"
        "slack"
      ]
    )
  )
]
