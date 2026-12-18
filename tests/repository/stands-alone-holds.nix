# More names of what builds on core.nix than stands-alone refuses or
# stands-alone-waits counts by file: the repository of what builds on
# core as a path or a part of a longer name, its code host and the review
# site before it, its build, dev and review programs, and the shape its
# paths take. On 16 December 2026 they stood on 2,273 lines of 36 top
# folders, half of them the agent harness's tests, and a change that
# added one passed every check. Joel's word of 11 December was a shared
# core with only the work's own outside it, so they leave too, a folder at
# a time: stands-alone-holds-waiting/ keeps, for each folder two path
# parts deep, the most lines under it that may say one, and this check
# fails a folder that says more.
#
# A folder that says fewer passes with its row as it was, where
# stands-alone-waits fails a file until its entry is lowered: these names
# are in hundreds of files that many sessions change at once, and a row
# that had to match would fail each writer who took a line out. So a row
# can stand above what its folder says, and a line may come in under it
# until it's lowered. Every folder that said a name that day has its row,
# so a file under no row is held to none: a new folder starts clean, and
# no row is added for a new line. `merge-net ready` is the lists' keeper's
# to teach that these rows only fall, as it holds the other two lists.
#
# Each name is a pattern of PCRE2's, since several are a common word but
# for their case or the marks beside them: the code host's name is one
# only with its capital and where no path of a program's names lead to it,
# since another crate has a type of that name, and the build program's
# three letters only as a word of their own, which the end of a hyphened
# name isn't: a lock maker's name ends in them. A zone's top folder after two
# slashes isn't one where a file's address in a home folder puts them
# there. A line stands-alone-waits already counts, by one of
# its eight spellings, is that list's and isn't counted here, so no line is
# owed twice.
#
# The repository's bare name as a capitalised word is the commonest of
# them and a word of plain English too, so it is read apart, as the
# fourteenth: on a line none of the thirteen is on, since such a line is
# under a row of theirs already, and with rows of its own, in
# stands-alone-holds-bare-waiting/, set at what each folder said as the
# name came to be read, so no row of the thirteen rose for it. It isn't
# read in a Rust file. There the word is a type or a trait of the crates'
# tests, the stand-in a test hands a program for the machine around it,
# on about 310 lines: a type's name and not the repository's. Nor is it
# the second word of a program's first greeting, or of the web skill's
# heading for a site that is a world of its own.
#
# This file names the patterns, so the script reads past it, with the
# other stands-alone files; stands-alone-holds-test.sh shows the script
# refusing (stands-alone-holds.sh).
{ lib, pkgs }:
let
  names = [
    ''(?i:(?:~|\$HOME|/home/[a-z]+)/world\b|/world/|\bworld\.git\b)''
    ''(?i:\bworld[-_ ](?:tree|git|walk|build|zone|prefetch|checkout)s?\b)''
    ''(?<!::)\bDelta\b(?!::)|(?i:\bdelta[-_](?:token|provider|changes?|review|skill|host|api)\b)''
    ''\bdelta/config\b''
    ''(?i:\bmeteorite\b)''
    ''(?<![\w-])tec\b''
    ''\bdev (?:up|tree|cd)\b''
    ''\bdt (?:pr|get|undo|modify|submit|key)\b''
    ''\bTool Gateway\b|\btool_gateway_''
    ''(?i:\bbinks\b)''
    ''(?i:\bgrokt\b)''
    ''(?i:\bclouddo\b)''
    "(?<!file:/)//(?:areas|system|home)/"
  ];
  # The eight spellings stands-alone-waits counts, whose lines are its own.
  inherit (import ./stands-alone-waits.nix { inherit lib pkgs; }) leaving;
  counted = "(?i:${lib.concatMapStringsSep "|" (word: "\\Q${word}\\E") leaving})";
  # A name as it's looked for: on a line none of those spellings is on.
  patterns = map (name: "^(?!.*${counted}).*(?:${name})") names;
  # The fourteenth, as it's looked for: where none of those spellings and
  # none of the thirteen is on the line.
  # It is a word of its own wherever a letter, a digit or an underscore
  # isn't beside it, so a mark before or after it lets no line by, but
  # the two colons of a path to a type.
  bare = "(?<![A-Za-z0-9_])(?<!Hello )(?<!Hello, )World(?![A-Za-z0-9_]|::| of Its Own)";
  apart = "^(?!.*${counted})(?!.*(?:${lib.concatStringsSep "|" names})).*(?:${bare})";
  # A list's rows as the script reads them: a folder and its count a line.
  rowsOf =
    name: list:
    pkgs.writeText name (
      lib.concatStrings (
        lib.mapAttrsToList (folder: count: "${folder}:${toString count}\n") (
          (import ../rules/waiting.nix { inherit lib; }).counts list
        )
      )
    );
  tree = import ../rules/as-stored.nix ../..;
in
pkgs.runCommandLocal "stands-alone-holds" { nativeBuildInputs = [ pkgs.ripgrep ]; } ''
  ${lib.getExe pkgs.bash} ${./stands-alone-holds-test.sh} ${./stands-alone-holds.sh}
  ${lib.getExe pkgs.bash} ${./stands-alone-holds.sh} ${tree} \
    ${pkgs.writeText "stands-alone-holds-names" (lib.concatLines patterns)} \
    ${rowsOf "stands-alone-holds-rows" ./stands-alone-holds-waiting}
  ${lib.getExe pkgs.bash} ${./stands-alone-holds.sh} ${tree} \
    ${pkgs.writeText "stands-alone-holds-bare-name" (apart + "\n")} \
    ${rowsOf "stands-alone-holds-bare-rows" ./stands-alone-holds-bare-waiting} \
    tests/repository/stands-alone-holds-bare-waiting/ \
    'A line that means the ordinary word says it in lower case.' '*.rs'
  touch $out
''
