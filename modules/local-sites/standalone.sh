# shellcheck shell=bash
# Lays a built live site out as one folder that stands alone (site.nix says
# why): its page at the root, the kit and the theme's web kit copied in
# beside it as kit/ and web/, everything the page loads within the folder,
# and the strip left out, since the home it leads to isn't in the folder,
# as is the way home a redrawn page draws on its mark's line in its place.
# A page that still links to the sites' home after that, under any name,
# fails the build too: what leads home leads out of the folder. The sites
# serve a site one folder deep and their home at the root, so a link leads
# home where its address comes to the root there or to its index.html,
# however it is written of dots, slashes, a query or a fragment: with or
# without its last slash, through ./ or another folder, by a climb past the
# root, where a browser stops, or from the root itself, a slash doubled, its
# dots as %2e, a backslash for a slash, or after http: or https: with no
# host, the page's own scheme where it is served by that one. A folder
# served alone at a host's root pays for that: there / is its own page, and
# it must be written ./ to build, as the refusal of a link from the root or
# past it says. A link to another of the sites stays, from the root too,
# and leads where the host serving the folder says.
#
# A page's tags are read as a browser reads them, a letter at a time by the
# HTML standard's tokenizer rather than by a pattern (tags.awk): a tag is
# one where a browser makes one, its attributes those a browser takes, the
# first of a name, and none is read in a comment, a declaration, a close,
# or the text of a script, a style, a title or a textarea. An address is
# made ready as a browser's URL parser makes it (addresses.awk): the spaces
# and control characters at its two ends left out, and each tab and line's
# end inside it. What a tag leads to is followed: the href of an <a> or an
# <area>, an <a>'s xlink:href, a form's action, a button's or an input's
# formaction, and where a meta refresh goes.
#
# The folder's pages, styles and modules, the kit's and web kit's whole
# copies among them, are read for the addresses written into them, and each
# is judged: a tag's src, href, xlink:href, poster, data and background,
# but those followed, a style's url() and @import, and a module's imports,
# static, bare and dynamic, and its fetches, in its own file or inline in a
# page, its comments left out. One that starts at a root, names another
# host, opens with a scheme, climbs out of the folder, is a data: address,
# which may load from anywhere, is built whole as a module runs, or names a
# file the folder lacks fails the build, each named with the file it's in,
# so a site that grows a new way out says so. An address a module builds
# from a start, by a template or by adding to a string, is judged only by
# whether that start climbs out; a tag's or a style's is taken as written.
# A srcset, an import map or an image-set(), which this doesn't follow,
# fails it too. So does an iframe's srcdoc, a page inside the page; text a
# browser reads as tags or not by what its tree holds there, where the two
# readings part (tags.awk says when); a file that opens with UTF-16's mark
# or holds an escape character, at which a browser may stop reading a byte
# as a letter, as everything here reads it; a page's prose that only reads
# like a style's or a module's load, since a page's styles and scripts are
# read from its letters, not its tags; and a tag's link to another site
# that isn't one a browser follows, which is worded otherwise rather than
# guessed at.
#
# What this doesn't read it can't judge: the .svg files the folder serves,
# a link's own ping, a link home written in character references, with a
# letter of index.html as a percent code, by an address that names a host,
# the sites' own among them, or under a <base>, a link in a page below the
# folder's root, where a site has none, a link a module draws, what a
# script of a type that is no script holds, as speculation rules do, an
# address handed to anything but import and fetch (a socket, an event
# source, a request, a worker, new URL, markup a module draws), and one
# handed to fetch by a name, as Code reads its rows. The tree a browser
# builds of the tags isn't built, so a tag it would drop, or keep from
# loading as it does one in a template, is judged as any other. A site
# that loads one so fails on another host as any lost read does; the feed's
# socket is one, asked of the root on purpose. A link a module draws to
# another of the sites, or a page's link to one, stays as it is: it's where
# the reader may go next, not a file the page loads, and only the sites'
# server holds the others.
# usage: standalone.sh <site> <kit> <web kit> <out>, with tags.awk and
#   addresses.awk beside it
set -euo pipefail
# A letter is a byte to every tool that reads a file here, whatever the
# file is written in, so none passes over a line as not text.
export LC_ALL=C

site=$1 kit=$2 web=$3 out=$4

# Laid over an earlier folder, the copy would keep files the site no longer
# has, so the folder is made here, in one step, and two builds can't share
# one.
if [[ -e ${out} ]] || ! mkdir -- "${out}"; then
  echo "${out} is already there; a site is laid out into a fresh folder" >&2
  exit 1
fi
# A refused folder is half rewritten, so it goes with the refusal, and
# the lists the reading keeps go however it ends.
listing='' addresses='' links=''
tidy() {
  local status=$?
  rm -f "${listing}" "${addresses}" "${links}"
  if ((status != 0)); then
    rm -rf "${out}"
  fi
}
trap tidy EXIT

# Copied with every link followed, since a host that serves a folder may
# follow none, and writable, since the addresses are rewritten in place.
cp -rL "${site}/." "${out}"
chmod -R u+w "${out}"
cp -rL "${kit}" "${out}/kit"
cp -rL "${web}" "${out}/web"
chmod -R u+w "${out}/kit" "${out}/web"

quote="[\"'\`]"
# A string, closed by the quote that opened it.
quoted="(\"[^\"]*\"|'[^']*'|\`[^\`]*\`)"
# What the tags of the page $1 name, a line each: `followed` and an address
# a tag leads to, `tag` and one it loads from, or a word for what can't be
# followed. The page is walked as a browser walks it and each address made
# ready as a browser's URL parser makes it (tags.awk and addresses.awk,
# kept beside this script, say how). A walk that fails fails the build.
here=$(dirname -- "${BASH_SOURCE[0]}")
tagged() {
  awk -f "${here}/tags.awk" "$1" | awk -f "${here}/addresses.awk"
}
# The addresses the tags of the page $1 lead to, one a line.
followed() {
  tagged "$1" | sed -n 's/^followed //p'
}
# How an address opens with a scheme.
scheme='^[a-zA-Z][a-zA-Z0-9+.-]*:'
# Where the address $1 comes to on the sites' server, as a page of a site
# served there in the folder $2, one folder deep unless it is given,
# writes it: / is the sites' home. A query and a fragment name nothing of
# where it leads, a browser reads %2e as a dot and a backslash as a slash,
# and stops a climb at the root. http: and https: with no host after are
# the page's own scheme where it is served by that one, so what follows
# either is weighed as any address is. Nothing for the page itself, for an
# address that names a host, or for one that opens with another scheme as
# it is written, which a colon further in is not, nor one after a dot
# written %2e.
comes_to() {
  local address=${1%%[?#]*} served=${2:-/site}
  if [[ ${address} =~ ^[hH][tT][tT][pP][sS]?:(.*)$ ]]; then
    address=${BASH_REMATCH[1]}
  elif [[ ${address} =~ ${scheme} ]]; then
    return 0
  fi
  address=${address//%2[eE]/.}
  address=${address//\\//}
  case ${address} in
  '' | //*) ;;
  /*) realpath -ms "${address}" ;;
  *) realpath -ms "${served}/${address}" ;;
  esac
}

# The markers site.sh writes round the strip, each on its own line. Deleting
# from an opening that never closes on a later line would take the rest of
# the page, so each must, before the next opens.
strip_opens='<!-- sites strip: localSite writes this -->'
strip_closes='<!-- /sites strip -->'
# The way home a redrawn page draws for itself, as site.sh reads it to write
# no strip over it: the link whole, from its opening to its close.
way_home='<a class="way-home" href="\.\./">[^<]*</a>'
strips=()
unpaired="the strip's ends don't pair, each on its own line and closing before the next opens"
for file in "${out}"/*.html; do
  [[ -f ${file} ]] || continue
  paired=$(awk -v opens="${strip_opens}" -v closes="${strip_closes}" '
    index($0, opens) && index($0, closes) { bad = 1 }
    index($0, opens) { if (open) bad = 1; open = 1; next }
    index($0, closes) { if (!open) bad = 1; open = 0 }
    END { print (bad || open) ? "no" : "yes" }' "${file}")
  [[ ${paired} == yes ]] ||
    strips+=("${file#"${out}/"}: ${unpaired}")
done

# A page names the shared copy one folder up, and a compiled module two
# (site.nix says why); both land on the folder's own copy now.
# Only a page has a strip, and only its markers were paired.
if ((${#strips[@]} == 0)); then
  for file in "${out}"/*.html "${out}"/*.css "${out}"/*.js; do
    [[ -f ${file} ]] || continue
    sed -i -e 's|\(\.\./\)\{1,2\}local-sites/kit/|./kit/|g' \
      -e 's|\(\.\./\)\{1,2\}local-sites/web/|./web/|g' "${file}"
    if [[ ${file} == *.html ]]; then
      sed -i -e "\\|${strip_opens}|,\\|${strip_closes}|d" -e "s|${way_home}||g" "${file}"
    fi
  done
  links=$(mktemp)
  still="the strip is still here, so its markers no longer read as site.sh writes them"
  home_still="the way home is still here, so it no longer reads as a redrawn page writes it"
  home_left="a link to the sites' home is still here, which leads out of the folder"
  own_page="at the host's root, where the sites have their home; the folder's own page is ./"
  for file in "${out}"/*.html; do
    [[ -f ${file} ]] || continue
    if grep -qF 'sites-strip' "${file}"; then
      strips+=("${file#"${out}/"}: ${still}")
    fi
    if grep -qF 'way-home' "${file}"; then
      strips+=("${file#"${out}/"}: ${home_still}")
      continue
    fi
    # Each link home left, named as the page writes it, so it can be found.
    # One that comes to the root from a site served two folders deep too is
    # written from the root or climbs past it, so it is the folder's own
    # page on a host that serves the folder at its root, and is told how
    # that page is written.
    followed "${file}" >"${links}"
    while IFS= read -r address; do
      to=$(comes_to "${address}")
      case ${to} in
      / | /index.html)
        left="${file#"${out}/"}: ${home_left}: ${address}"
        case $(comes_to "${address}" /sites/site) in
        / | /index.html) left+=", ${own_page}" ;;
        *) ;;
        esac
        strips+=("${left}")
        ;;
      *) ;;
      esac
    done <"${links}"
  done
fi
if ((${#strips[@]} > 0)); then
  printf '%s\n' "these pages' ways home can't be taken out whole:" "${strips[@]}" >&2
  exit 1
fi

# The addresses a style loads, in the text $1, each after `style`. A
# module's new URL() in a page reads the same in any case, and isn't a
# style's.
styled() {
  grep -oiE "(new[[:space:]]+)?url\\([^)]*\\)" <<<"$1" | grep -viE '^new' |
    sed -E "s/^[uU][rR][lL]\\([[:space:]]*${quote}?/style /; s/${quote}?[[:space:]]*\\)\$//" ||
    true
  grep -oiE "@import[[:space:]]*${quoted}" <<<"$1" |
    sed -E "s/^@[a-zA-Z]+[[:space:]]*./style /; s/.\$//" || true
}
# The addresses a module loads, in the text $1, each after `module`, or
# after `joined` where a string is added to: a static import starts a
# statement or follows what it names, and takes only plain quotes, where a
# dynamic one, or a fetch that isn't some other object's method, takes any.
scripted() {
  grep -oE "(^|[[:space:];}>])(from|import)[[:space:]]*[\"'][^\"']*[\"']" <<<"$1" |
    sed -E "s/^[[:space:];}>]?(from|import)[[:space:]]*./module /; s/.\$//" || true
  local called="(^|[^.[:alnum:]_\$])((window|globalThis|self)\\.)?(import|fetch)[[:space:]]*\\("
  local joined="/\\+\$/{s/^(.*)[^[:space:]][[:space:]]*\\+\$/joined \\1/;b}"
  grep -oE "${called}[[:space:]]*${quoted}([[:space:]]*\\+)?" <<<"$1" |
    sed -E "s/^.*(import|fetch)[[:space:]]*\\([[:space:]]*.//; ${joined}; s/^(.*).\$/module \\1/" ||
    true
}
# The addresses a file loads, one a line, each after how it loads it.
loads() {
  local file=$1 text
  case ${file} in
  *.html)
    # What its tags load from, and what of them can't be followed; what a
    # tag leads to is followed, not loaded. Its inline styles and scripts
    # are read from the page's letters, whole, since one may run over
    # lines, a null as a space, which is no letter of a name either.
    tagged "${file}" | sed '/^followed /d'
    text=$(tr '\n\0' '  ' <"${file}")
    styled "${text}"
    scripted "${text}"
    ;;
  *.css)
    text=$(tr '\n\0' '  ' <"${file}")
    styled "${text}"
    ;;
  *.js)
    # A comment's words may read like an import, so every comment is left
    # out: a line's after the line is read, a block's once the module is
    # read whole, since an address may wrap onto the next line. A module
    # holding a null is read as text all the same.
    text=$(grep -avE '^[[:space:]]*//' "${file}" | tr '\n\0' '  ' |
      sed -E 's|/\*[^*]*\*+([^/*][^*]*\*+)*/| |g' || true)
    scripted "${text}"
    ;;
  *) ;;
  esac
}

problems=()
unfollowed="a srcset, an import map or an image-set(), which a folder standing alone doesn't follow"
inside="an iframe's srcdoc, a page inside the page, which a folder standing alone doesn't read"
untold="which a browser may read as text or as tags, and which reads differently each way"
other_letters="UTF-16's mark or an escape character, by which a browser reads its bytes otherwise"
whole="built whole as it runs, so it can't be judged"
listing=$(mktemp)
addresses=$(mktemp)
find "${out}" -type f \( -name '*.html' -o -name '*.css' -o -name '*.js' \) | sort >"${listing}"
while IFS= read -r file; do
  named=${file#"${out}/"}
  loads "${file}" >"${addresses}"
  # A file is read here a byte a letter, as a browser reads it unless it
  # opens with UTF-16's mark, or holds an escape character and is taken
  # for ISO-2022-JP, where an escape changes what the bytes after it say.
  mark=$(head -c 2 "${file}" | tr -d '\0')
  if [[ ${mark} == $'\xff\xfe' || ${mark} == $'\xfe\xff' ]] || grep -q $'\x1b' "${file}"; then
    problems+=("${named}: ${other_letters}, so it can't be judged")
  fi
  # By its letters, a line at a time, in any file, and by its tags in a
  # page, where a name and its value may stand a line apart.
  if grep -qiE "srcset[[:space:]]*=|type[[:space:]]*=[[:space:]]*${quote}?importmap|image-set\\(" \
    "${file}" || grep -qx 'unfollowed' "${addresses}"; then
    problems+=("${named}: ${unfollowed}")
  fi
  if grep -qx 'srcdoc' "${addresses}"; then
    problems+=("${named}: ${inside}")
  fi
  while IFS=' ' read -r how address; do
    case ${how} in
    unfollowed | srcdoc) continue ;;
    untold)
      problems+=("${named}: the text of a <${address}>, ${untold}")
      continue
      ;;
    *) ;;
    esac
    if [[ ${how} == joined && -z ${address} ]]; then
      problems+=("${named}: a string added to, ${whole}")
      continue
    fi
    case ${address} in
    '' | '#'*) continue ;;
    [dD][aA][tT][aA]:*)
      problems+=("${named}: a data: address, which may load from anywhere")
      continue
      ;;
    /* | *://*)
      problems+=("${named}: ${address}, outside the folder")
      continue
      ;;
    *) ;;
    esac
    # One that opens with a scheme names no file of the folder, whatever
    # follows it: its own scheme's, with no host after, is the folder's
    # only on a host that serves it by that scheme.
    if [[ ${address} =~ ${scheme} ]]; then
      problems+=("${named}: ${address}, outside the folder")
      continue
    fi
    # A module's address built as it runs, in its file or inline in a page,
    # is judged only by whether where it starts climbs out, and one built
    # whole can't be judged at all.
    built=no
    [[ ${how} != joined ]] || built=yes
    if [[ ${how} == module && ${address} == *"\${"* ]]; then
      if [[ ${address} == "\${"* ]]; then
        problems+=("${named}: ${address}, ${whole}")
        continue
      fi
      built=yes
    fi
    target=${address%%[?#]*}
    case $(realpath -m --relative-to="${out}" "${file%/*}/${target}") in
    .. | ../*)
      problems+=("${named}: ${address}, outside the folder")
      continue
      ;;
    *) ;;
    esac
    [[ ${built} == no ]] || continue
    [[ -z ${target} || ${target} == */ ]] && target="${target}index.html"
    [[ -e ${file%/*}/${target} ]] || problems+=("${named}: ${address}, which the folder lacks")
  done <"${addresses}"
done <"${listing}"

if ((${#problems[@]} > 0)); then
  printf '%s\n' "these still load what the folder doesn't hold:" "${problems[@]}" >&2
  exit 1
fi
if [[ ! -f ${out}/index.html ]]; then
  echo "the site has no index.html to stand at the folder's root" >&2
  exit 1
fi
