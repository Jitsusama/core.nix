# shellcheck shell=bash
# The cases of every-launcher-sentence-quotes-what-it-was-given.py, then the
# check over the shell's own QML and JavaScript, run with bash, a Python, the
# check, the shell's folder and its ledger as its arguments
# (modules/quickshell/checks/core.nix). So it can't pass by seeing nothing,
# each way a sentence says a handed text bare is shown to fail first: in a
# template's `${}`, joined by `+`, on a joined line below the opening, as
# one side of a choice, in a template within a template, quoted and then
# sliced, between quotes written by hand, listed or not, and under a name
# listed for another sentence of its file; then a ledger line no sentence
# says, one counting more than is said, one of no kind, of no count, of a
# count of none, of too few fields and one listed twice, and a folder
# holding no sentence. What may stand passes, each a line that a looser
# reading would fail.
set -eu
python=$1 script=$2 sources=$3 ledger=$4
# In a folder of its own, since each case clears the one it plants in.
own=$(mktemp -d)
cd "$own"

# Plant a file of the launcher's holding the lines given on its input, and
# the ledger as empty. The lines come as a document rather than as words, so
# that JavaScript's own `${}` stands in them as it is written.
plant() {
  rm -rf planted
  mkdir -p planted/launcher
  cat > planted/launcher/Said.js
  : > listed
}

# Put the lines given on the ledger.
lists() {
  printf '%s\n' "$@" > listed
}

# Fail unless the check fails saying the words given of what is planted.
says() {
  rc=0
  "$python" "$script" planted listed > said || rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "The check of what a sentence quotes passed where it must say: $1"
    cat planted/launcher/Said.js listed
    exit 1
  fi
  if ! grep -qF -- "$1" said; then
    echo "The check of what a sentence quotes didn't say: $1"
    cat said planted/launcher/Said.js listed
    exit 1
  fi
}

# Fail unless the check passes what is planted, saying nothing.
passes() {
  rc=0
  "$python" "$script" planted listed > said || rc=$?
  if [ "$rc" -ne 0 ] || [ -s said ]; then
    echo "The check of what a sentence quotes failed, or spoke, where it must pass:"
    cat said planted/launcher/Said.js listed
    exit 1
  fi
}

# What the check must say of a file, whose lines come on its input.
strays() {
  plant
  says "$1"
}

# A handed text said bare, each way a sentence can work one out.
strays 'launcher/Said.js:1: title' << 'SAID'
console.info(`launcher: opened ${title}`);
SAID
says 'quote what was handed with Presented.quoted'
strays 'launcher/Said.js:1: why' << 'SAID'
console.warn("launcher: refused: " + why);
SAID
# A part on a joined line is named by the line its sentence opens on.
strays 'launcher/Said.js:1: one.machine' << 'SAID'
console.info("launcher: new work held on "
    + `${one.machine} is up`);
SAID
strays 'launcher/Said.js:1: said' << 'SAID'
console.info(`launcher: left${said === "" ? "" : `: ${said}`}`);
SAID
strays 'launcher/Said.js:1: why' << 'SAID'
console.info(`launcher: held still: ${why || "no why"}`);
SAID
strays 'launcher/Said.js:1: Presented.quoted(app).slice(1, -1)' << 'SAID'
console.info(`launcher: closed for ${Presented.quoted(app).slice(1, -1)}`);
SAID
strays 'launcher/Said.js:1: String(title)' << 'SAID'
console.info(`launcher: opened ${String(title)}`);
SAID
strays 'launcher/Said.js:1: title.trim()' << 'SAID'
console.info(`launcher: opened ${title.trim()}`);
SAID
# A sentence made in one file and said in another is held where it's made.
strays 'launcher/Said.js:2: how.why' << 'SAID'
function journalled(how) {
    return `launcher: new work refused: ${how.why}`;
}
SAID

# Quotes written by hand escape nothing, so they fail listed or not.
strays 'launcher/Said.js:1: title' << 'SAID'
console.info(`launcher: opened "${title}"`);
SAID
strays 'launcher/Said.js:1' << 'SAID'
console.info(`launcher: opened "${Presented.quoted(title)}"`);
SAID
says 'between quotes written by hand'
plant << 'SAID'
console.info(`launcher: opened "${title}"`);
SAID
lists 'launcher/Said.js key 1 title'
says 'between quotes written by hand'
plant << 'SAID'
console.info("launcher: opened \"" + title + "\"");
SAID
lists 'launcher/Said.js key 1 title'
says 'launcher/Said.js:1'

# A new sentence saying a text bare under a name an older one is listed
# by, in one sentence twice or in another, is said more than is counted.
plant << 'SAID'
console.info(`launcher: refused: ${why}`);
console.info(`launcher: held still: ${why}`);
SAID
lists 'launcher/Said.js words 1 why'
says 'launcher/Said.js words 1 why: said 2 times'
says 'quote what was handed with Presented.quoted, and count again only'
plant << 'SAID'
console.info(`launcher: refused: ${why}, held still: ${why}`);
SAID
lists 'launcher/Said.js words 1 why'
says 'launcher/Said.js words 1 why: said 2 times'

# A ledger that holds more than is said bare, or a line it can't read.
plant << 'SAID'
console.info(`launcher: opened ${Presented.quoted(title)}`);
SAID
lists 'launcher/Said.js key 1 place'
says 'launcher/Said.js key 1 place: said 0 times'
says 'take its line off at none'
plant << 'SAID'
console.info(`launcher: opened ${place}`);
SAID
lists 'launcher/Said.js key 2 place'
says 'launcher/Said.js key 2 place: said 1 times'
lists 'launcher/Gone.js key 1 place'
says 'launcher/Said.js:1: place'
says 'launcher/Gone.js key 1 place: said 0 times'
lists 'launcher/Said.js handed 1 place'
says 'listed:1: launcher/Said.js handed 1 place'
# No part is owed its quotes any longer, so that is no kind to list by.
lists 'launcher/Said.js owed 1 place'
says 'listed:1: launcher/Said.js owed 1 place'
lists 'launcher/Said.js key place'
says 'listed:1: launcher/Said.js key place'
lists 'launcher/Said.js key once place'
says 'listed:1: launcher/Said.js key once place'
lists 'launcher/Said.js key 0 place'
says 'listed:1: launcher/Said.js key 0 place'
lists 'launcher/Said.js key 1 place' 'launcher/Said.js words 1 place'
says 'listed:2: launcher/Said.js words 1 place'

# A folder holding no sentence, and one whose only sentence is a test's,
# are nothing read.
plant << 'SAID'
console.info(`portal: opened ${title}`);
SAID
says "holds no sentence opening \`launcher: \`"
rm -rf planted
mkdir -p planted/tests
cat > planted/tests/said.qml << 'SAID'
console.info(`launcher: opened ${title}`);
SAID
says 'Nothing was read.'

# What may stand: a handed text quoted whole, a number by its shape,
# words written out, a choice between them, and what the ledger lists
# by a kind as many times as it is said, under comments and blank
# lines; a sentence in a comment and one that opens otherwise aren't
# read.
plant << 'SAID'
console.info(`launcher: opened ${Presented.quoted(title)} on ${JSON.stringify(name)}`);
console.info("launcher: refused: " + quoted(String(why ?? "")));
console.info(`launcher: drew ${rows.length} rows in ${Date.now() - began} ms, `
    + `${Math.round(late)} ms late, ${(took / 1000).toFixed(1)} s in all`);
console.info(`launcher: left${held ? " held" : ""} by ${by === "" ? "no one" : "a key"}`);
console.info(`launcher: ${place} said ${Presented.quoted(said)} to ${session.address}`);
console.info(`launcher: ${place} opened, a part ${part.of + " " + part.count} long`);
// console.info(`launcher: opened ${title}`);
console.info(`the launcher: opened ${title}`);
const opened = "launcher: opened";
SAID
lists '# The kinds this file says bare.' '' 'launcher/Said.js key 2 place' \
  'launcher/Said.js address 1 session.address' 'launcher/Said.js key 1 part.of' \
  'launcher/Said.js number 1 part.count'
passes

"$python" "$script" "$sources" "$ledger"
