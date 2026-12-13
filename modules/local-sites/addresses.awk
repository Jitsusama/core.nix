# What the tags of a page name, from the lines tags.awk makes of it, one a
# line for standalone.sh to judge: `followed` and the address a tag leads
# to, `tag` and one it loads from, and a word alone for what a folder
# standing alone can't follow.
#
# Followed, as a browser follows them: the href of an <a> or an <area>, an
# <a>'s xlink:href, which is how a link drawn in an svg may name where it
# leads, a form's action, a button's or an input's formaction, and where a
# meta refresh goes, read from its content by the HTML standard's steps.
# Loaded: every other src, href, xlink:href, poster, data and background. A
# srcset, an imagesrcset or an import map says `unfollowed`, an iframe's
# srcdoc `srcdoc`, and the line tags.awk ends on at text it can't tell from
# tags `untold` and the tag's name.
#
# An address is made ready as a browser's URL parser makes any: the spaces
# and control characters at its two ends left out, then every tab and
# line's end inside it. What stays inside, a space or another control
# character among it, is the address, so no line here holds a tab or a
# line's end but the one that ends it.
# usage: LC_ALL=C awk -f addresses.awk, tags.awk's lines read from stdin

BEGIN {
  FS = "\t"
  split("src href xlink:href poster data background", listed, " ")
  for (item in listed) loading[listed[item]] = 1
}

$1 == "?" {
  print "untold " $2
  next
}

{
  tag = read($1)
  split("", values)
  for (field = 2; field < NF; field += 2) {
    name = read($field)
    values[name] = read($(field + 1))
    if (follows(tag, name)) print "followed " ready(values[name])
    else if (name in loading) print "tag " ready(values[name])
    if (name == "srcset" || name == "imagesrcset") print "unfollowed"
  }
  if (tag == "iframe" && ("srcdoc" in values)) print "srcdoc"
  if (tag == "script" && ("type" in values) && tolower(bare(values["type"])) == "importmap")
    print "unfollowed"
  if (tag == "meta" && ("http-equiv" in values) && ("content" in values) &&
      tolower(values["http-equiv"]) == "refresh")
    print "followed " ready(refreshed(values["content"]))
}

# A name or a value read back from a line: \\ a backslash, \t a tab and \n
# a line's end.
function read(written,    out, place, escape) {
  out = ""
  while ((place = index(written, "\\")) > 0) {
    escape = substr(written, place + 1, 1)
    out = out substr(written, 1, place - 1) (escape == "t" ? "\t" : escape == "n" ? "\n" : "\\")
    written = substr(written, place + 2)
  }
  return out written
}

# Whether a browser follows the attribute `attribute` of the tag `element`,
# rather than loading from it.
function follows(element, attribute) {
  if (element == "a") return attribute == "href" || attribute == "xlink:href"
  if (element == "area") return attribute == "href"
  if (element == "form") return attribute == "action"
  if (element == "button" || element == "input") return attribute == "formaction"
  return 0
}

# A value without the white space round it.
function bare(value) {
  gsub(/^[ \t\n\f\r]+|[ \t\n\f\r]+$/, "", value)
  return value
}

# An address as a browser's URL parser takes it up.
function ready(address) {
  sub(/^[\001-\040]+/, "", address)
  sub(/[\001-\040]+$/, "", address)
  gsub(/[\t\n\r]/, "", address)
  return address
}

# The address a meta refresh's content leads to, by the standard's steps:
# a time, of digits and dots; then nothing more, or white space, a
# semicolon or a comma; then the address, after `url=` or without it, in
# quotes or not. Nothing where the content says no address, or is no
# refresh at all.
function refreshed(content,    quote, ends) {
  sub(/^[ \t\n\f\r]+/, "", content)
  if (content !~ /^[0-9.]/) return ""
  sub(/^[0-9.]+/, "", content)
  if (content !~ /^[;, \t\n\f\r]/) return ""
  sub(/^[ \t\n\f\r]+/, "", content)
  sub(/^[;,]/, "", content)
  sub(/^[ \t\n\f\r]+/, "", content)
  if (content ~ /^[Uu]/) {
    # Anything but `url`, white space and an = is the address itself.
    if (content !~ /^[Uu][Rr][Ll][ \t\n\f\r]*=/) return content
    sub(/^[Uu][Rr][Ll][ \t\n\f\r]*=[ \t\n\f\r]*/, "", content)
  }
  quote = substr(content, 1, 1)
  if (quote == "\"" || quote == "'") {
    content = substr(content, 2)
    ends = index(content, quote)
    if (ends) content = substr(content, 1, ends - 1)
  }
  return content
}
