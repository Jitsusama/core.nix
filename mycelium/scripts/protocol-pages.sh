#!/usr/bin/env bash
# The protocol by subject. PROTOCOL.md was one page of some 30,700 lines,
# which nearly every change here touched, so main moved it under nearly
# every head. It is cut into a page for each of its `##` parts under
# protocol/, and The Socket, half the whole, into a page for its opening
# and one for each of its `###` parts under protocol/the-socket/. Coming
# Next is cut the same way, under protocol/coming-next/, so what is not
# built is listed under it and never among the pages of what stands.
# PROTOCOL.md keeps its title, its opening words and the list of the
# pages in the order they read. No word moved in the cut: the pages,
# joined in that order with their links written back, are the one page
# byte for byte, and the cases of protocol-pages-test.sh hold that at
# every head.
#
#   protocol-pages.sh cut PAGE FOLDER
#
# Cuts PAGE, the protocol as one page, into FOLDER/PROTOCOL.md and
# FOLDER/protocol/, refusing a FOLDER that holds either, a PAGE two of
# whose headings name one page, which one file can't hold apart, and one
# with a heading that names no page, holding no ASCII letter or digit: a
# cut so refused lays no file. The README.md of each folder under
# protocol/ is written by hand, and no page. Each page is named by its
# heading as its anchor is, so a page laid between two others renames
# neither. The blank line before each page's heading is the join's to
# lay, so no page ends on one. A link to an anchor on another page names
# that page, as `](a-link.md#a-link)`, or from under the-socket/
# `](../a-link.md#a-link)`; a link to a file beside PROTOCOL.md takes a
# `../` for each folder its page lies under. A link to an anchor no page
# holds is left as it is, for `links` to say.
#
#   protocol-pages.sh join FOLDER
#
# Says on stdout the one page that FOLDER's PROTOCOL.md and the pages
# its list names make: the opening, then each page in the list's order
# with its links written back as the one page had them. Cut again, it
# gives those pages and that PROTOCOL.md, byte for byte.
#
#   protocol-pages.sh links FOLDER
#
# Says each link of FOLDER's PROTOCOL.md, its pages and the README.md of
# each folder under protocol/ that names an anchor its page lacks, or a
# page, file or anchor that isn't there, or an anchor of a page that an
# earlier page holds first, which the one page would read as the
# earlier; each page under protocol/ the list doesn't name, a README.md
# being none; and each it names that isn't there. It ends 1 where it
# said one, and 0 where it found none.
set -euo pipefail

usage="protocol-pages.sh cut PAGE FOLDER | join FOLDER | links FOLDER"
# The line of PROTOCOL.md that opens the list of its pages, after which
# it holds nothing else.
lead="Its pages, one for each subject, read in this order:"
# The parts cut again by their `###` parts, a `|` between them, which
# no heading here holds.
split_parts="The Socket|Coming Next"

# What each program below shares: a heading's words and its anchor, as
# GitHub makes one; a path's folder; the way from one folder to a file
# and a way followed from a folder; whether a line opens or closes a
# fence of code; and a link's target as `cut` writes it on a page
# (`out`) and as `join` writes it back (`back`). `anchor[PAGE, NAME]`
# says PAGE holds an anchor NAME, and `owner[NAME]` the first page
# that does.
common='
function words(line) {
  sub(/^#+[ \t]+/, "", line)
  sub(/[ \t]+#*[ \t]*$/, "", line)
  return line
}
function slug(text) {
  text = tolower(text)
  gsub(/[^a-z0-9 _-]/, "", text)
  gsub(/ /, "-", text)
  return text
}
function folder_of(path) {
  if (path !~ /\//) return ""
  sub(/\/[^\/]*$/, "", path)
  return path
}
function way(from, to,    f, t, nf, nt, i, j, out) {
  nf = (from == "") ? 0 : split(from, f, "/")
  nt = split(to, t, "/")
  i = 1
  while (i <= nf && i < nt && f[i] == t[i]) i++
  out = ""
  for (j = i; j <= nf; j++) out = out "../"
  for (j = i; j < nt; j++) out = out t[j] "/"
  return out t[nt]
}
function followed(from, path,    parts, held, n, k, i, out) {
  k = 0
  if (from != "") {
    n = split(from, parts, "/")
    for (i = 1; i <= n; i++) held[++k] = parts[i]
  }
  n = split(path, parts, "/")
  for (i = 1; i <= n; i++) {
    if (parts[i] == "..") {
      if (k == 0) return ""
      k--
    } else if (parts[i] != "." && parts[i] != "") {
      held[++k] = parts[i]
    }
  }
  out = ""
  for (i = 1; i <= k; i++) out = out (i > 1 ? "/" : "") held[i]
  return out
}
function fence(line) {
  return line ~ /^ ? ? ?(```|~~~)/
}
function heads(line) {
  return line ~ /^#+[ \t]/
}
function ups(page,    copy, n, out) {
  copy = page
  n = gsub(/\//, "", copy)
  out = ""
  while (n-- > 0) out = out "../"
  return out
}
function elsewhere(target) {
  return target ~ /^#/ || target ~ /^[A-Za-z][A-Za-z0-9+.-]*:/ || target ~ /^\//
}
function relinked(target, page, mode,    name, at, before, up) {
  if (mode == "out") {
    if (target ~ /^#/) {
      name = substr(target, 2)
      if ((page, name) in anchor || !(name in owner)) return target
      return way(folder_of(page), owner[name]) "#" name
    }
    if (elsewhere(target)) return target
    return ups(page) target
  }
  at = index(target, "#")
  if (at > 1) {
    name = substr(target, at + 1)
    before = substr(target, 1, at - 1)
    if ((name in owner) && !((page, name) in anchor) &&
        way(folder_of(page), owner[name]) == before) return "#" name
  }
  if (elsewhere(target)) return target
  up = ups(page)
  if (substr(target, 1, length(up)) == up) return substr(target, length(up) + 1)
  return target
}
function relink(line, page, mode,    out, rest, target) {
  out = ""
  rest = line
  while (match(rest, /\]\([^)]*\)/)) {
    target = substr(rest, RSTART + 2, RLENGTH - 3)
    out = out substr(rest, 1, RSTART + 1) relinked(target, page, mode) ")"
    rest = substr(rest, RSTART + RLENGTH)
  }
  return out rest
}
function anchors_of(page, line,    name) {
  if (fence(line)) shut[page] = !shut[page]
  if (shut[page] || !heads(line)) return
  name = slug(words(line))
  anchor[page, name] = 1
  if (!(name in owner)) owner[name] = page
}
'

# The pages PROTOCOL.md's list names, one a line, in its order.
listed() {
  awk -v lead="${lead}" '
    $0 == lead { open = 1; next }
    open && match($0, /\]\([^)]*\)$/) { print substr($0, RSTART + 2, RLENGTH - 3) }
  ' "$1/PROTOCOL.md"
}

cut() {
  local page=$1 folder=$2
  if [[ -e ${folder}/PROTOCOL.md || -e ${folder}/protocol ]]; then
    echo "protocol-pages.sh: ${folder} already holds PROTOCOL.md or protocol/;" \
      "cut into a folder of neither" >&2
    exit 2
  fi
  mkdir -p "${folder}/protocol"
  CUT_FOLDER="${folder}" awk -v folder="${folder}" -v lead="${lead}" \
    -v split_parts="${split_parts}" "${common}"'
    BEGIN {
      count = split(split_parts, names, "|")
      for (n = 1; n <= count; n++) split_again[names[n]] = 1
    }
    # Notes the line that first opens `page`, and the last line to open
    # a page an earlier line opened: a page is named by its heading as
    # `slug` writes it, so two headings that differ in what it drops
    # name one.
    function opens(page) {
      if (page ~ /\/\.md$/ && !unnamed) unnamed = NR
      if (page in opened) twice = NR
      else opened[page] = NR
    }
    # A line as a refusal says it: a control byte in it as «?», or a
    # page would choose bytes for the terminal of whoever cuts it.
    function plain(said) {
      gsub(/[[:cntrl:]]/, "?", said)
      return said
    }
    {
      line[NR] = $0
      if (fence($0)) shut_now = !shut_now
      if (!shut_now && $0 ~ /^## /) {
        part = slug(words($0))
        page = "protocol/" part ".md"
        cutting = (words($0) in split_again)
        opens(page)
        order[++pages] = page
        title[page] = words($0)
        under[page] = 0
      } else if (!shut_now && cutting && $0 ~ /^### /) {
        page = "protocol/" part "/" slug(words($0)) ".md"
        opens(page)
        order[++pages] = page
        title[page] = words($0)
        under[page] = 1
      }
      page_at[NR] = page
      if (page != "") anchors_of(page, $0)
    }
    END {
      if (unnamed) {
        print "protocol-pages.sh: line " unnamed ", \"" plain(line[unnamed]) "\", names no" \
          " page, as its heading holds no letter or digit of ASCII, which alone a page\047s" \
          " name keeps: name it otherwise" > "/dev/stderr"
        exit 2
      }
      if (twice) {
        page = page_at[twice]
        print "protocol-pages.sh: line " twice ", \"" plain(line[twice]) "\", opens " page \
          ", which line " opened[page] ", \"" plain(line[opened[page]]) "\", opened: one file" \
          " cannot hold both, so name one otherwise" > "/dev/stderr"
        exit 2
      }
      list = folder "/PROTOCOL.md"
      written = ""
      for (n = 1; n <= NR; n++) {
        page = page_at[n]
        if (page == "") {
          print line[n] > list
          continue
        }
        if (n < NR && page_at[n + 1] != page) {
          if (line[n] != "") {
            print "protocol-pages.sh: line " n + 1 " opens a page with no blank line" \
              " before it, which a page of its own would lose" > "/dev/stderr"
            exit 2
          }
          continue
        }
        if (page != written) {
          if (written != "") close(folder "/" written)
          # The folder is read by the shell from its environment, so
          # no word of its name is run; the folder of a page is a slug.
          if (page ~ /\/.*\//) system("mkdir -p -- \"$CUT_FOLDER\"/" folder_of(page))
          written = page
        }
        print relink(line[n], page, "out") > (folder "/" page)
      }
      if (written != "") close(folder "/" written)
      print lead > list
      print "" > list
      for (n = 1; n <= pages; n++) {
        print (under[order[n]] ? "  " : "") "- [" title[order[n]] "](" order[n] ")" > list
      }
    }
  ' "${page}" || {
    local refused=$?
    # A cut refused before it laid a page takes back the protocol/ it
    # made, or the same cut asked again would be refused for holding it.
    rmdir "${folder}/protocol" 2> /dev/null || true
    exit "${refused}"
  }
}

join_pages() {
  local folder=$1 pages
  pages=$(listed "${folder}")
  local -a page_files
  mapfile -t page_files <<< "${pages}"
  [[ -n ${pages} ]] || {
    echo "protocol-pages.sh: ${folder}/PROTOCOL.md names no page after «${lead}»" >&2
    exit 1
  }
  (
    cd "${folder}"
    awk -v lead="${lead}" "${common}"'
      FILENAME == "PROTOCOL.md" {
        if ($0 == lead) opened = 1
        if (!opened) print
        next
      }
      FNR == 1 { order[++pages] = FILENAME }
      { anchors_of(FILENAME, $0) }
      END {
        for (n = 1; n <= pages; n++) {
          if (n > 1) print ""
          while ((getline text < order[n]) > 0) print relink(text, order[n], "back")
          close(order[n])
        }
      }
    ' PROTOCOL.md "${page_files[@]}"
  )
}

links() {
  local folder=$1 pages laid found
  pages=$(listed "${folder}")
  (
    cd "${folder}"
    said=0
    laid=$(find protocol -name '*.md' ! -name README.md 2> /dev/null | LC_ALL=C sort)
    local -a page_files=() notes=()
    found=$(find protocol -name README.md 2> /dev/null | LC_ALL=C sort)
    [[ -z ${pages} ]] || mapfile -t page_files <<< "${pages}"
    [[ -z ${found} ]] || mapfile -t notes <<< "${found}"
    while IFS= read -r page; do
      [[ -z ${page} || $'\n'${pages}$'\n' == *$'\n'"${page}"$'\n'* ]] && continue
      echo "${page}: a page under protocol/ that PROTOCOL.md's list doesn't name"
      said=1
    done <<< "${laid}"
    while IFS= read -r page; do
      [[ -z ${page} || -f ${page} ]] && continue
      echo "PROTOCOL.md: names ${page}, which isn't there"
      said=1
    done <<< "${pages}"
    awk "${common}"'
      { line[FILENAME, FNR] = $0; lines[FILENAME] = FNR; anchors_of(FILENAME, $0) }
      FNR == 1 { order[++files] = FILENAME; is_page[FILENAME] = 1 }
      END {
        for (f = 1; f <= files; f++) {
          page = order[f]
          for (n = 1; n <= lines[page]; n++) {
            rest = line[page, n]
            while (match(rest, /\]\([^)]*\)/)) {
              target = substr(rest, RSTART + 2, RLENGTH - 3)
              rest = substr(rest, RSTART + RLENGTH)
              wrong = ""
              if (target ~ /^#/) {
                if (!((page, substr(target, 2)) in anchor)) wrong = "an anchor its page lacks"
              } else if (!elsewhere(target)) {
                at = index(target, "#")
                path = (at > 0) ? substr(target, 1, at - 1) : target
                name = (at > 0) ? substr(target, at + 1) : ""
                reached = followed(folder_of(page), path)
                if (reached == "") {
                  wrong = "a path above the crate"
                } else if (reached in is_page) {
                  if (name != "" && !((reached, name) in anchor))
                    wrong = "an anchor " reached " lacks"
                  else if (name != "" && owner[name] != reached)
                    wrong = "an anchor " owner[name] " holds first, which the one page" \
                      " would read it as"
                } else if ((getline probe < reached) < 0) {
                  wrong = "a file that isn'"'"'t there"
                } else {
                  close(reached)
                }
              }
              if (wrong != "") {
                print page ":" n ": `" target "` names " wrong
                said = 1
              }
            }
          }
        }
        exit said
      }
    ' PROTOCOL.md "${page_files[@]}" "${notes[@]}" || said=1
    exit "${said}"
  )
}

case ${1:-} in
  cut) cut "${2:?${usage}}" "${3:?${usage}}" ;;
  join) join_pages "${2:?${usage}}" ;;
  links) links "${2:?${usage}}" ;;
  *)
    echo "${usage}" >&2
    exit 2
    ;;
esac
