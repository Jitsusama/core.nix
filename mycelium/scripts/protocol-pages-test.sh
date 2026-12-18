#!/usr/bin/env bash
# The cases of protocol-pages.sh: the crate's PROTOCOL.md and its pages
# join to one page that cuts again to them byte for byte, so no word was
# moved or lost between pages, and every link of theirs reaches what it
# names; and on a page made here, the cut names each page by its
# heading, writes each link to reach what it reached, keeps a heading
# in a fence of code where it lies, and joins back byte for byte; a
# link to an anchor no page holds, a page the list doesn't name and a
# page it names that isn't there are each said; and a cut into a folder
# that holds pages, of a page whose heading has no blank line before
# it, or of two headings or two parts that name one page, is refused,
# the last before a file is laid; two headings named alike under two
# parts cut again are each a page; neither a heading in a fence of
# code that bears a part's name nor two named alike under a part that
# isn't cut again names a page twice; and the refusal says a control
# byte of a heading as «?». A cut into a folder whose name holds what a
# shell reads runs none of it; a heading with no letter or digit a
# page's name keeps is refused; and a link to a later page's heading an
# earlier page holds too is said. And the run AGENTS.md tells a head under
# which main moved pages alone names each reader of a page that the
# crate's tests, its scripts and its checks show, these cases among
# them, and no test program that reads none; and a check of
# nix/checks.nix runs each test program that reads one, which the
# writers' gate's leave runs none of.
#
#   protocol-pages-test.sh SCRIPT CRATE
set -euo pipefail

usage="protocol-pages-test.sh SCRIPT CRATE"
pages=$(realpath "${1:?Name the script: ${usage}}")
crate=$(realpath "${2:?Name the crate: ${usage}}")
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
failed=0

fail() {
  echo "FAIL $*" >&2
  failed=1
}

# The crate's own: joined, cut again, and its links followed.
bash "${pages}" join "${crate}" > "${work}/one.md"
if ! said=$(bash "${pages}" cut "${work}/one.md" "${work}/again" 2>&1); then
  fail "the crate's pages, joined to one page, aren't cut again: ${said}"
fi
if said=$(diff -r -x README.md "${crate}/protocol" "${work}/again/protocol" 2>&1) &&
  cmp -s "${crate}/PROTOCOL.md" "${work}/again/PROTOCOL.md"; then
  echo "PASS the crate's pages join to one page that cuts again to them, byte for byte"
else
  fail "the crate's pages, joined and cut again, aren't what they were; a word was laid by" \
    "hand where the cut wouldn't lay it, or the list's order isn't the pages': ${said}"
fi
if said=$(bash "${pages}" links "${crate}" 2>&1); then
  echo "PASS every link of the crate's PROTOCOL.md and its pages reaches what it names"
else
  fail "a link of the crate's PROTOCOL.md or its pages reaches nothing: ${said}"
fi

# The run AGENTS.md tells a head under which main moved pages alone
# is held to the readers of a page this tree shows, so one that comes
# is named there or fails here. A test program reads a page where its
# own Rust, the file of its name under tests/ or one under its folder
# there, holds a string that is a page's path, whatever folders lead
# to it, on a line that is no comment alone. A script here reads one
# where a line of it that is no comment names one: the run names it,
# and holds whole each line of nix/checks.nix that opens by running
# it, so what a writer runs is what the check does. What walks the
# crate's folder and names no page, as the counts and the tree's
# rules do, neither reading sees.
told=""
if [[ -r ${crate}/AGENTS.md ]]; then
  told=$(tr '\n' ' ' < "${crate}/AGENTS.md" | tr -s ' ')
fi
opens="Where the only files of the head main moved are \`PROTOCOL.md\`, \`RETRIES.md\`, a "
opens+="page under \`protocol/\` or \`retries/\`, that run is "
closes="on the newest merge's tree"
names_a_page='"([^" ]*/)?(PROTOCOL\.md|RETRIES\.md|protocol(/[^" ]+)?|retries/[^" ]*)"'
# red-first-test.sh lays a PROTOCOL.md of its own in the repositories
# it makes, and reads none of the crate's; so do the cases of the
# writers' gate's leave, and those of the merge gate's lists lay a
# page under protocol/ for a head to add to. The leave runs no test
# program for a head that moves a page, so each program read here as
# a reader is held below to a check of nix/checks.nix that runs it: a
# line there, no comment, that opens `run = ` and names it.
lays_its_own="red-first-test.sh writers-gate-left-test.sh merge-gate-grows-test.sh"
checked=""
if [[ -r ${crate}/nix/checks.nix ]]; then
  checked=$(grep -E '^[[:space:]]*run = ' "${crate}/nix/checks.nix" || true)
fi
if [[ ${told} != *"${opens}"*"${closes}"* ]]; then
  fail "AGENTS.md tells no run of pages alone where its case reads one, from «${opens}»" \
    "as far as «${closes}»"
else
  run=${told#*"${opens}"}
  run=${run%%"${closes}"*}
  left=""
  programs=" "
  found=$(cd "${crate}" && grep -rnE --include='*.rs' -- "${names_a_page}" tests |
    grep -vE '^[^:]+:[0-9]+:[[:space:]]*//' | cut -d: -f1 | LC_ALL=C sort -u || true)
  while IFS= read -r file; do
    [[ -n ${file} ]] || continue
    name=${file#tests/}
    if [[ ${name} != */* ]]; then
      name="--test ${name%.rs}"
    elif [[ -e ${crate}/tests/${name%%/*}/main.rs ]]; then
      name="--test ${name%%/*}"
    else
      # A file more than one program may take in: no run names it.
      name=${file}
    fi
    [[ ${programs} == *" ${name} "* ]] || programs+="${name} "
    [[ ${run} == *"${name}"[!a-z0-9_]* ]] || left+=" ${name}, by ${file};"
    if [[ ${name} == "--test "* && ${checked} != *"${name}"[!a-z0-9_]* ]]; then
      fail "no check of nix/checks.nix runs ${name}, and ${file} reads a page: the writers'" \
        "gate's leave runs no test program for a head that moves one, so a line there that" \
        "opens \`run = \` names each"
    fi
  done <<< "${found}"
  scripts=""
  for script in "${crate}"/scripts/*.sh; do
    name=${script##*/}
    [[ " ${lays_its_own} " != *" ${name} "* ]] || continue
    opened=$(grep -E 'PROTOCOL\.md|RETRIES\.md|protocol/|retries/' "${script}" |
      grep -vE '^[[:space:]]*#' || true)
    if [[ -n ${opened} ]]; then
      scripts+="${name} "
      [[ ${run} == *"scripts/${name}"* ]] || left+=" scripts/${name};"
      ran=$(sed -n "s|^[[:space:]]*\(bash scripts/${name} .*\)$|\1|p" \
        "${crate}/nix/checks.nix" | LC_ALL=C sort -u)
      while IFS= read -r asked; do
        [[ -z ${asked} || ${run} == *"${asked}"* ]] ||
          left+=" «${asked}», as nix/checks.nix runs it;"
      done <<< "${ran}"
    fi
  done
  if grep -qE '^[[:space:]]*rumdl check ' "${crate}/nix/checks.nix" && [[ ${run} != *rumdl* ]]; then
    left+=" rumdl, which nix/checks.nix runs over every page;"
  fi
  unread=""
  named=$(grep -oE -- '--test [a-z0-9_]+' <<< "${run}" || true)
  while IFS= read -r name; do
    [[ -z ${name} || ${programs} == *" ${name} "* ]] || unread+=" ${name}"
  done <<< "${named}"
  if [[ ${programs} == " " || -z ${scripts} ]]; then
    fail "no test program or no script was read as a reader of a page, which would pass any" \
      "run: programs${programs}and scripts ${scripts}"
  elif [[ -z ${left} && -z ${unread} ]]; then
    echo "PASS the run AGENTS.md tells of pages alone names each reader of a page, and no" \
      "test program that reads none"
  fi
  [[ -z ${left} ]] ||
    fail "the run AGENTS.md tells of pages alone leaves out a reader of a page:${left%;}"
  [[ -z ${unread} ]] ||
    fail "the run AGENTS.md tells of pages alone names a test program that opens no" \
      "page:${unread}"
fi

# A page made here: an opening, a part with a link into The Socket's
# cut and one to a file beside PROTOCOL.md, The Socket with an opening
# and two parts of its own, one holding a fence with a heading in it,
# a last part with a part of its own, and Coming Next with an opening
# and a part of its own, which a part of The Socket links to.
made=${work}/made
mkdir "${made}"
cat > "${made}/one.md" << 'EOF'
# Protocol

The opening, which stays.

## First Part

See [the far part](#far-part), [this one](#first-part) and
[the retries](RETRIES.md).

## The Socket

The socket's opening, of [the first part](#first-part).

### Near Part

Of [the far part](#far-part) and [a part's own](#a-deeper-heading).

#### A Deeper Heading

```text
## Not a Part
```

### Far Part

Back to [the opening](#the-socket), [what is next](#next-part) and [the retries](RETRIES.md).

## Last's Part

Of [nothing](#no-such-heading).

### A Part of Its Own

Which lies on its part's page.

## Coming Next

What comes, after [the last part](#lasts-part).

### Next Part

Back to [what comes](#coming-next).
EOF
bash "${pages}" cut "${made}/one.md" "${made}/cut"
laid=$(cd "${made}/cut" && find . -type f | LC_ALL=C sort | tr '\n' ' ')
want="./PROTOCOL.md ./protocol/coming-next.md ./protocol/coming-next/next-part.md "
want+="./protocol/first-part.md ./protocol/lasts-part.md ./protocol/the-socket.md "
want+="./protocol/the-socket/far-part.md ./protocol/the-socket/near-part.md "
if [[ ${laid} == "${want}" ]]; then
  echo "PASS a made page is cut into a page for each part, named by its heading"
else
  fail "a made page is cut into ${laid}, not ${want}"
fi
holds() {
  local file=$1 words=$2 what=$3
  if grep -qF -- "${words}" "${made}/cut/${file}"; then
    echo "PASS ${what}"
  else
    fail "${what}: ${file} lacks «${words}»"
  fi
}
holds protocol/first-part.md "[the far part](the-socket/far-part.md#far-part)" \
  "a link to an anchor on a page under a folder names the folder and the page"
holds protocol/first-part.md "[this one](#first-part)" \
  "a link to an anchor on its own page stays as it was"
holds protocol/first-part.md "[the retries](../RETRIES.md)" \
  "a link to a file beside PROTOCOL.md climbs out of protocol/"
holds protocol/the-socket.md "[the first part](first-part.md#first-part)" \
  "a link between two pages of one folder names the page alone"
holds protocol/the-socket/near-part.md "[the far part](far-part.md#far-part)" \
  "a link between two pages under the-socket/ names the page alone"
holds protocol/the-socket/near-part.md "[a part's own](#a-deeper-heading)" \
  "a deeper heading is an anchor of the page it lies on"
holds protocol/the-socket/near-part.md "## Not a Part" \
  "a heading in a fence of code cuts nothing"
holds protocol/the-socket/far-part.md "[the opening](../the-socket.md#the-socket)" \
  "a link from under the-socket/ to a page above it climbs one folder"
holds protocol/the-socket/far-part.md "[the retries](../../RETRIES.md)" \
  "a link from under the-socket/ to a file beside PROTOCOL.md climbs two folders"
holds protocol/lasts-part.md "[nothing](#no-such-heading)" \
  "a link to an anchor no page holds is left as it was"
holds protocol/coming-next/next-part.md "[what comes](../coming-next.md#coming-next)" \
  "a part of Coming Next is a page under coming-next/, linked as one under the-socket/ is"
holds protocol/the-socket/far-part.md "[what is next](../coming-next/next-part.md#next-part)" \
  "a link from under the-socket/ to a page under coming-next/ climbs one folder into the other"
holds PROTOCOL.md "  - [Next Part](protocol/coming-next/next-part.md)" \
  "PROTOCOL.md lists a page of Coming Next's under Coming Next's own"
holds protocol/lasts-part.md "### A Part of Its Own" \
  "a part of a part that isn't cut again stays on its part's page"
holds PROTOCOL.md "  - [Far Part](protocol/the-socket/far-part.md)" \
  "PROTOCOL.md lists a page of The Socket's under The Socket's own"
bash "${pages}" join "${made}/cut" > "${made}/joined.md"
if cmp -s "${made}/joined.md" "${made}/one.md"; then
  echo "PASS a made page's pages join back to it byte for byte"
else
  fail "a made page's pages join to: $(< "${made}/joined.md")"
fi

# Each wrong `links` says.
touch "${made}/cut/RETRIES.md"
said=$(bash "${pages}" links "${made}/cut" 2>&1) && fail "a link to no anchor passes: ${said}"
want="protocol/lasts-part.md:3: \`#no-such-heading\` names an anchor its page lacks"
if [[ ${said} == "${want}" ]]; then
  echo "PASS a link to an anchor its page lacks is said, with its page and line"
else
  fail "a link to an anchor its page lacks is said as: ${said}"
fi
sed -i.was 's/(#no-such-heading)/(#lasts-part)/' "${made}/cut/protocol/lasts-part.md"
rm "${made}/cut/protocol/lasts-part.md.was"
said=$(bash "${pages}" links "${made}/cut" 2>&1) || fail "a made page's mended links fail: ${said}"
sed -i.was 's/#far-part)/#far-away)/' "${made}/cut/protocol/first-part.md"
rm "${made}/cut/protocol/first-part.md.was"
said=$(bash "${pages}" links "${made}/cut" 2>&1) && fail "a link to another page's lack passes: ${said}"
want="protocol/first-part.md:3: \`the-socket/far-part.md#far-away\` names an anchor "
want+="protocol/the-socket/far-part.md lacks"
if [[ ${said} == "${want}" ]]; then
  echo "PASS a link to an anchor another page lacks is said, naming that page"
else
  fail "a link to an anchor another page lacks is said as: ${said}"
fi
sed -i.was 's/#far-away)/#far-part)/' "${made}/cut/protocol/first-part.md"
rm "${made}/cut/protocol/first-part.md.was" "${made}/cut/RETRIES.md"
said=$(bash "${pages}" links "${made}/cut" 2>&1) && fail "a link to a file that isn't there passes"
if [[ ${said} == *"\`../RETRIES.md\` names a file that isn't there"* ]]; then
  echo "PASS a link to a file that isn't there is said"
else
  fail "a link to a file that isn't there is said as: ${said}"
fi
touch "${made}/cut/RETRIES.md" "${made}/cut/protocol/stray.md"
said=$(bash "${pages}" links "${made}/cut" 2>&1) && fail "a page the list doesn't name passes"
want="protocol/stray.md: a page under protocol/ that PROTOCOL.md's list doesn't name"
if [[ ${said} == "${want}" ]]; then
  echo "PASS a page the list doesn't name is said"
else
  fail "a page the list doesn't name is said as: ${said}"
fi
rm "${made}/cut/protocol/stray.md" "${made}/cut/protocol/the-socket/near-part.md"
said=$(bash "${pages}" links "${made}/cut" 2>&1) && fail "a page named that isn't there passes"
if [[ ${said} == *"PROTOCOL.md: names protocol/the-socket/near-part.md, which isn't there"* ]]; then
  echo "PASS a page the list names that isn't there is said"
else
  fail "a page the list names that isn't there is said as: ${said}"
fi

# A cut into a folder that holds pages.
if said=$(bash "${pages}" cut "${made}/one.md" "${made}/cut" 2>&1); then
  fail "a cut into a folder that holds pages went ahead"
elif [[ ${said} == *"already holds PROTOCOL.md or protocol/"* ]]; then
  echo "PASS a cut into a folder that holds pages is refused, saying why"
else
  fail "a cut into a folder that holds pages is refused as: ${said}"
fi

# A page whose heading has no blank line before it.
awk '/^## Last.s Part$/ { blank = 0 } blank { print ""; blank = 0 } /^$/ { blank = 1; next } 1' \
  "${made}/one.md" > "${made}/tight.md"
want="protocol-pages.sh: line 27 opens a page with no blank line before it, "
want+="which a page of its own would lose"
if said=$(bash "${pages}" cut "${made}/tight.md" "${made}/tight" 2>&1); then
  fail "a page opened with no blank line before it was cut"
elif [[ ${said} == "${want}" ]]; then
  echo "PASS a page opened with no blank line before it is refused, naming its line alone"
else
  fail "a page opened with no blank line before it is refused as: ${said}"
fi

# What a refusal of a page named twice says around the two lines it
# names: each case below wants the whole of what its cut said, so a
# refusal that said more, or left its advice out, fails it.
ahead="protocol-pages.sh: "
after=": one file cannot hold both, so name one otherwise"

# Two headings that name one page, a part between them: refused before
# a file is laid, so the page mended is cut into the same folder, and
# what the folder held before is left as it lay.
mkdir "${made}/twice"
echo "Kept." > "${made}/twice/RETRIES.md"
{
  cat "${made}/one.md"
  printf '\n### Other Part\n\nBetween the two.\n'
  printf '\n### Next Part?\n\nNamed as the first is.\n'
} > "${made}/twice.md"
want='line 48, "### Next Part?", opens protocol/coming-next/next-part.md, '
want+='which line 40, "### Next Part", opened'
if said=$(bash "${pages}" cut "${made}/twice.md" "${made}/twice" 2>&1); then
  fail "two headings that name one page were cut, the later over the earlier"
elif [[ ${said} == "${ahead}${want}${after}" ]]; then
  echo "PASS two headings that name one page are refused, naming both lines and headings"
else
  fail "two headings that name one page are refused as: ${said}"
fi
held="no folder"
if [[ -d ${made}/twice ]]; then
  held=$(cd "${made}/twice" && find . -mindepth 1 | sort | tr '\n' ' ')
fi
if [[ ${held} == "./RETRIES.md " ]]; then
  echo "PASS a cut refused for a page named twice lays no file and takes none away"
else
  fail "a cut refused for a page named twice left its folder holding: ${held}"
fi
if said=$(bash "${pages}" cut "${made}/one.md" "${made}/twice" 2>&1); then
  echo "PASS the page mended is cut into the folder its refused cut was asked into"
else
  fail "the page mended, cut into the folder its refused cut was asked into: ${said}"
fi

# Two parts that name one page.
{
  cat "${made}/one.md"
  printf '\n## First part!\n\nNamed as the first is.\n'
} > "${made}/again.md"
want='line 44, "## First part!", opens protocol/first-part.md, '
want+='which line 5, "## First Part", opened'
if said=$(bash "${pages}" cut "${made}/again.md" "${made}/again" 2>&1); then
  fail "two parts that name one page were cut, the later over the earlier"
elif [[ ${said} == "${ahead}${want}${after}" ]]; then
  echo "PASS two parts that name one page are refused, naming both lines and headings"
else
  fail "two parts that name one page are refused as: ${said}"
fi
# The folder that cut was asked into wasn't there before it: the cut
# made it, and takes back no more than the protocol/ it made in it.
held="no folder"
if [[ -d ${made}/again ]]; then
  held=$(cd "${made}/again" && find . -mindepth 1 | sort | tr '\n' ' ')
fi
if [[ ${held} == "" ]]; then
  echo "PASS a cut refused into a folder it made leaves that folder, holding nothing"
else
  fail "a cut refused into a folder it made left of it: ${held}"
fi

# Three parts that name one page, a part after them: the last of them
# is said with the first, and the page they name, not the last page.
{
  sed '/^## Coming Next$/,$d' "${made}/one.md"
  printf '## First part!\n\nNamed as the first is.\n\n'
  printf '## First part?\n\nNamed so too.\n\n'
  sed -n '/^## Coming Next$/,$p' "${made}/one.md"
} > "${made}/thrice.md"
want='line 40, "## First part?", opens protocol/first-part.md, '
want+='which line 5, "## First Part", opened'
if said=$(bash "${pages}" cut "${made}/thrice.md" "${made}/thrice" 2>&1); then
  fail "three parts that name one page were cut, the later over the earlier"
elif [[ ${said} == "${ahead}${want}${after}" ]]; then
  echo "PASS three parts that name one page are refused, naming the last and the first alone"
else
  fail "three parts that name one page are refused as: ${said}"
fi

# Two headings named alike under two parts cut again name two pages.
{
  cat "${made}/one.md"
  printf '\n### Near Part\n\nOf what is not built.\n'
} > "${made}/alike.md"
if ! said=$(bash "${pages}" cut "${made}/alike.md" "${made}/alike" 2>&1); then
  fail "two headings named alike under two parts are refused as: ${said}"
elif grep -qF "Of what is not built." "${made}/alike/protocol/coming-next/near-part.md" \
  && grep -qF "Of [the far part]" "${made}/alike/protocol/the-socket/near-part.md"; then
  echo "PASS two headings named alike under two parts cut again are each a page"
else
  fail "two headings named alike under two parts cut again are not each a page"
fi

# A heading in a fence of code opens no page, so one that bears the
# name of a part, or of a part's part, names no page twice.
awk '{ print ($0 == "## Not a Part" ? "## First Part\n### Far Part" : $0) }' \
  "${made}/one.md" > "${made}/fenced.md"
if ! said=$(bash "${pages}" cut "${made}/fenced.md" "${made}/fenced" 2>&1); then
  fail "a heading in a fence that bears a part's name is refused as: ${said}"
elif grep -qxF "## First Part" "${made}/fenced/protocol/the-socket/near-part.md" \
  && grep -qxF "### Far Part" "${made}/fenced/protocol/the-socket/near-part.md"; then
  echo "PASS a heading in a fence of code that bears a part's name names no page twice"
else
  fail "a heading in a fence that bears a part's name isn't where it lay"
fi

# Two headings named alike under a part that isn't cut again are one
# page's anchors and open no page.
{
  sed '/^## Coming Next$/,$d' "${made}/one.md"
  printf '### A part of its own?\n\nNamed as the one above is.\n\n'
  sed -n '/^## Coming Next$/,$p' "${made}/one.md"
} > "${made}/uncut.md"
if ! said=$(bash "${pages}" cut "${made}/uncut.md" "${made}/uncut" 2>&1); then
  fail "two headings named alike under a part not cut again are refused as: ${said}"
elif grep -qxF "### A Part of Its Own" "${made}/uncut/protocol/lasts-part.md" \
  && grep -qxF "### A part of its own?" "${made}/uncut/protocol/lasts-part.md"; then
  echo "PASS two headings named alike under a part not cut again stay on its page"
else
  fail "two headings named alike under a part not cut again aren't both on its page"
fi

# A refusal says each control byte of both its headings as «?», so no
# page's words drive the terminal of whoever cuts it. The earlier
# heading holds every such byte a line can: each below a space but
# the line's own end and the byte no text holds, and the one after
# the last letter. The later one holds a letter past ASCII and a
# mark the page's name drops, which a refusal says as they stand.
bytes=$(printf '\001\002\003\004\005\006\007\010\011\013\014\015\016\017\020')
bytes+=$(printf '\021\022\023\024\025\026\027\030\031\032\033\034\035\036\037\177')
{
  cat "${made}/one.md"
  printf '\n### Odd%s Part\n\nWith every byte that drives a terminal.\n' "${bytes}"
  printf "\n### Odd Part\007é'\n\nNamed as the one above is.\n"
} > "${made}/bytes.md"
want="line 48, \"### Odd Part?é'\", opens protocol/coming-next/odd-part.md, "
want+="which line 44, \"### Odd${bytes//?/?} Part\", opened"
if said=$(bash "${pages}" cut "${made}/bytes.md" "${made}/bytes" 2>&1); then
  fail "two headings that name one page, one with control bytes, were cut"
elif [[ ${said} == "${ahead}${want}${after}" ]]; then
  echo "PASS a refusal says a heading's control bytes as «?» and its other bytes as they are"
else
  fail "a refusal says a heading's control bytes as: $(printf '%q' "${said}")"
fi

# A folder whose name holds what a shell reads is cut into as it is
# named, and nothing of its name is run.
odd="${made}/odd \"\$(touch ${made}/ran)\" \`touch ${made}/ran\` \$HOME"
if ! said=$(bash "${pages}" cut "${made}/one.md" "${odd}" 2>&1); then
  fail "a cut into a folder named with what a shell reads is refused as: ${said}"
elif [[ -f ${odd}/protocol/the-socket/near-part.md && ! -e ${made}/ran ]]; then
  echo "PASS a cut into a folder named with what a shell reads lays its pages there, running none"
else
  fail "a cut into a folder named with what a shell reads ran it, or laid its pages elsewhere"
fi

# A heading that holds no letter or digit a page's name keeps names no
# page, and is refused before a file is laid.
{
  cat "${made}/one.md"
  printf '\n### ÉÉ!\n\nNamed by nothing a name keeps.\n'
} > "${made}/unnamed.md"
want="protocol-pages.sh: line 44, \"### ÉÉ!\", names no page, as its heading holds no letter"
want+=" or digit of ASCII, which alone a page's name keeps: name it otherwise"
if said=$(bash "${pages}" cut "${made}/unnamed.md" "${made}/unnamed" 2>&1); then
  fail "a heading that names no page was cut"
elif [[ ${said} == "${want}" ]]; then
  echo "PASS a heading that names no page is refused, naming its line and heading"
else
  fail "a heading that names no page is refused as: ${said}"
fi
held="no folder"
if [[ -d ${made}/unnamed ]]; then
  held=$(cd "${made}/unnamed" && find . -mindepth 1 | sort | tr '\n' ' ')
fi
if [[ ${held} == "" ]]; then
  echo "PASS a cut refused for a heading that names no page lays no file"
else
  fail "a cut refused for a heading that names no page left of its folder: ${held}"
fi

# A link to a later page's heading that an earlier page holds too: the
# one page anchors only the first of a name so, so the join could write
# the link back as no link of the one page, and `links` says so, naming
# the heading the one page would read.
{
  cat "${made}/one.md"
  printf '\n#### Far Part\n\nA later one.\n'
} > "${made}/repeat.md"
bash "${pages}" cut "${made}/repeat.md" "${made}/repeat"
touch "${made}/repeat/RETRIES.md"
sed -i.was 's|(#no-such-heading)|(coming-next/next-part.md#far-part)|' \
  "${made}/repeat/protocol/lasts-part.md"
rm "${made}/repeat/protocol/lasts-part.md.was"
want="protocol/lasts-part.md:3: \`coming-next/next-part.md#far-part\` names an anchor"
want+=" protocol/the-socket/far-part.md holds first, which the one page would read it as"
if said=$(bash "${pages}" links "${made}/repeat" 2>&1); then
  fail "a link to a heading an earlier page holds too passes"
elif [[ ${said} == "${want}" ]]; then
  echo "PASS a link to a heading an earlier page holds too is said, naming the earlier page"
else
  fail "a link to a heading an earlier page holds too is said as: ${said}"
fi

exit "${failed}"
