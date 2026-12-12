# The start tags a browser makes of a page, one a line, for standalone.sh to
# judge what each names. The page is walked a letter at a time, as the HTML
# standard's tokenizer walks it, since a pattern that takes the longest
# match makes one tag of two.
#
# A line is the tag's name, then each attribute's name and its value, a tab
# before each: names in lower case, and only the first attribute of a name,
# as a browser keeps it. In a name or a value a backslash is written \\, a
# tab \t and a line's end \n, so a line holds no tab and no line's end but
# those that part it, and every letter reads back as it was. A carriage
# return is a line's end and a null the replacement character before the
# page is walked, as the standard has them, so neither reaches a line.
#
# Walked, by the standard's names: data, tag open, end tag open, tag name,
# before attribute name, attribute name, after attribute name, before
# attribute value, attribute value (double-quoted, single-quoted, unquoted),
# after attribute value (quoted), self-closing start tag, bogus comment,
# markup declaration open, the comment's, and the text a < opens no tag in:
# RCDATA (a title, a textarea), RAWTEXT (a style, an xmp, an iframe, a
# noembed, a noframes, a noscript), script data, escaped and double escaped,
# and PLAINTEXT. A close, a comment, a doctype and a tag the page ends
# inside make no line.
#
# Not walked: character references, so a value is as the page writes it; a
# doctype's own states, each of which ends at its first >; and the tree a
# browser builds of the tags, which alone says whether such text is text.
# It is tags inside an svg or a math, where only a cdata section is text;
# in a select, for the browsers that take no style there; after a
# frameset; and in a noscript, for a reader with scripts off. So each svg
# and math is counted to its close and a select to its own, and the count
# is given up, for the rest of the page, at what could leave one open
# unseen: a tag inside the part of an svg or a math that holds HTML, a
# frameset, a template, since a col in one has a browser drop the tags
# after it that open text, and a tag that moves the count from inside text
# that may be no tag, which moves it in one reading alone. Where text may
# be tags, and holds a <,
# it is read as tags, each given a line, and its end as text must fall
# between two of them, as a cdata section's must where it may be a bogus
# comment. A tag, a comment or a declaration that runs past that end, or a
# second such text inside the first, ends the walk in a line `?`, a tab and
# the name of the tag whose text reads two ways, which names no tag, since
# a tag's name opens with a letter.
# usage: LC_ALL=C awk -f tags.awk <page>, a letter being a byte

BEGIN {
  white = "\t\n\f "
  # The tags whose text a browser's tree may read no tag in, and those of an
  # svg or a math whose inside is read as HTML.
  split("title textarea style xmp iframe noembed noframes noscript script plaintext", listed, " ")
  for (item in listed) texted[listed[item]] = 1
  split("foreignobject desc title annotation-xml mi mo mn ms mtext", listed, " ")
  for (item in listed) holding[listed[item]] = 1
  page = ""
  # How many of each are open, the part holding HTML that is, whether a
  # select is, and whether the count is lost.
  open["svg"] = 0
  open["math"] = 0
  held = ""
  selecting = 0
  lost = 0
  # Where text read as tags ends as text, and the tag whose text it is.
  meet = 0
  whose = ""
}

{ page = page $0 "\n" }

END {
  gsub(/\r\n?/, "\n", page)
  null = sprintf("%c", 0)
  while ((at = index(page, null)) > 0)
    page = substr(page, 1, at - 1) "\357\277\275" substr(page, at + 1)
  lower = tolower(page)
  size = length(page)
  at = 1
  # Data: only a < opens anything.
  while ((at = find("<", at, page)) > 0) {
    if (meet && at >= meet) meet = 0
    opened = at
    second = substr(page, at + 1, 1)
    if (second ~ /[a-zA-Z]/) at = tag(at + 1, 0)
    else if (second == "/") at = closing(at + 2)
    else if (second == "!") at = declared(at + 2)
    else if (second == "?") at = past(">", at + 2)
    else at++
    if (meet && opened < meet && at > meet) untold(whose)
  }
}

# Ends the walk at text a browser could read two ways, the tag $1's.
function untold(name) {
  print "?\t" name
  exit
}

# Whether the tree may hold what makes tags of a text.
function unsure() {
  return lost || open["svg"] > 0 || open["math"] > 0 || selecting
}

# The place of `needle` at or after `from`, in the page as written or in
# lower case, and wholly before `before` where that is given, or 0. Read a
# stretch at a time, each twice the last, so one near by costs no more than
# the way to it.
function find(needle, from, text, before,    last, reach, found) {
  last = before ? before - 1 : size
  for (reach = 64; from <= last; reach *= 2) {
    if (from + reach > last) reach = last - from + 1
    found = index(substr(text, from, reach), needle)
    if (found) return found + from - 1
    if (from + reach > last) return 0
    from += reach - length(needle) + 1
  }
  return 0
}

# The place after the first `needle` at or after `from`, or after the page.
function past(needle, from,    found) {
  found = find(needle, from, page)
  return found ? found + length(needle) : size + 1
}

# The place of `opening` at or after `from` where a tag's name ends after
# it, in any case, or 0: `</style` closes a style only before white space, a
# slash or a >.
function named(opening, from,    found, after) {
  while ((found = find(opening, from, lower)) > 0) {
    after = found + length(opening)
    if (after <= size && index(white "/>", substr(page, after, 1))) return found
    from = found + 1
  }
  return 0
}

# The least of three places, leaving out those that are 0.
function least(one, two, three,    low) {
  low = one
  if (two && (!low || two < low)) low = two
  if (three && (!low || three < low)) low = three
  return low
}

# The place a script's text ends, from `from`: at its close, but for one in
# a comment that holds a script's opening, which is double escaped until
# its own close or the comment's end.
function script_ends(from,    escaped, comment, shut, opening, first) {
  escaped = 0
  while (1) {
    shut = named("</script", from)
    if (!escaped) {
      comment = find("<!--", from, page, shut)
      if (!comment) return shut
      # The comment's own two dashes may end it: <!--> is one whole.
      escaped = 1
      from = comment + 2
      continue
    }
    comment = find("-->", from, page)
    opening = escaped == 1 ? named("<script", from) : 0
    first = least(comment, shut, opening)
    if (!first) return 0
    if (first == comment) {
      escaped = 0
      from = comment + 3
    } else if (first == opening) {
      escaped = 2
      from = opening + 7
    } else if (escaped == 1) {
      return shut
    } else {
      escaped = 1
      from = shut + 8
    }
  }
}

# The place to walk on from after the open tag `name`, which ends before
# `after`: past its text where that is text for sure, or holds no < to be
# a tag's, and into it where it may be tags.
function text_of(name, after,    ends, first) {
  if (name == "plaintext") ends = 0
  else if (name == "script") ends = script_ends(after)
  else ends = named("</" name, after)
  if (!ends) ends = size + 1
  first = find("<", after, page)
  if (!first || first >= ends) return ends
  if (meet) untold(name)
  if (name != "noscript" && !unsure()) return ends
  meet = ends
  whose = name
  return after
}

# A name or a value as a line holds it.
function written(text,    out, place, letter) {
  if (text !~ /[\\\t\n]/) return text
  out = ""
  for (place = 1; place <= length(text); place++) {
    letter = substr(text, place, 1)
    if (letter == "\\") out = out "\\\\"
    else if (letter == "\t") out = out "\\t"
    else if (letter == "\n") out = out "\\n"
    else out = out letter
  }
  return out
}

# A comment, from after its <!--: the place after it.
function commented(from,    ends, banged) {
  if (substr(page, from, 1) == ">") return from + 1
  if (substr(page, from, 2) == "->") return from + 2
  ends = past("-->", from)
  banged = find("--!>", from, page, ends)
  return banged ? banged + 4 : ends
}

# Markup declaration open, from after its <!: a comment, a cdata section,
# or a doctype or bogus comment, which its first > ends. A cdata section is
# one only in an svg or a math, and ends at its ]]>; elsewhere it is a bogus
# comment, so where the two end apart, what follows is read as tags and
# must not run past the section's end.
function declared(from,    ends, section) {
  if (substr(page, from, 2) == "--") return commented(from + 2)
  ends = past(">", from)
  if (substr(page, from, 7) == "[CDATA[" && unsure()) {
    section = past("]]>", from + 7)
    if (section != ends) {
      if (meet) untold("![CDATA[...]]")
      meet = section
      whose = "![CDATA[...]]"
    }
  }
  return ends
}

# End tag open, from after its </: a close, nothing for </>, or a bogus
# comment.
function closing(from,    letter) {
  letter = substr(page, from, 1)
  if (letter ~ /[a-zA-Z]/) return tag(from, 1)
  if (letter == ">") return from + 1
  return past(">", from)
}

# The count as it stands, to tell whether a tag moved it.
function standing() {
  return open["svg"] " " open["math"] " " held " " selecting
}

# Counts a tag, and gives the count up where the tag stands in text that
# may be no tag and moved it: read as text it moved nothing, so the two
# readings no longer agree on what is open.
function counted(name, ending, slashed,    was) {
  was = standing()
  tallied(name, ending, slashed)
  if (meet && was != standing()) lost = 1
}

# What a tag leaves open or closes in the tree, as far as its names say.
function tallied(name, ending, slashed) {
  if (ending) {
    if ((name == "svg" || name == "math") && open[name] > 0) open[name]--
    if (name == "select") selecting = 0
    if (name == held) held = ""
    return
  }
  if (held != "" || name == "frameset" || name == "template") lost = 1
  if (name == "select") selecting = 1
  if (slashed) return
  if (name == "svg" || name == "math") open[name]++
  else if ((open["svg"] > 0 || open["math"] > 0) && (name in holding)) held = name
}

# A tag, from the first letter of its name, a close where `ending` is set:
# the place to walk on from, after the page where it ends inside the tag.
# A start tag is given its line.
function tag(from, ending,    place, letter, name, start, attribute, value, kept, slashed, line) {
  # Tag name: to white space, a slash or a >.
  place = from
  while (place <= size && !index(white "/>", substr(page, place, 1))) place++
  name = substr(lower, from, place - from)
  line = written(name)
  slashed = 0
  while (1) {
    # Before attribute name, and after one or its value.
    while (place <= size && index(white, substr(page, place, 1))) place++
    if (place > size) return size + 1
    letter = substr(page, place, 1)
    if (letter == ">") break
    if (letter == "/") {
      # Self-closing start tag: only a > next ends the tag.
      place++
      if (substr(page, place, 1) != ">") continue
      slashed = 1
      break
    }
    # Attribute name: to white space, a slash, a > or an =, which may open it.
    start = place++
    while (place <= size && !index(white "/>=", substr(page, place, 1))) place++
    attribute = substr(lower, start, place - start)
    # After attribute name.
    while (place <= size && index(white, substr(page, place, 1))) place++
    value = ""
    if (substr(page, place, 1) == "=") {
      # Before attribute value.
      place++
      while (place <= size && index(white, substr(page, place, 1))) place++
      if (place > size) return size + 1
      letter = substr(page, place, 1)
      if (letter == "\"" || letter == "'") {
        # Quoted: to the quote that opened it.
        start = place + 1
        place = find(letter, start, page)
        if (!place) return size + 1
        value = substr(page, start, place - start)
        place++
      } else if (letter != ">") {
        # Unquoted: to white space or a >, through any quote.
        start = place
        while (place <= size && !index(white ">", substr(page, place, 1))) place++
        value = substr(page, start, place - start)
      }
    }
    if (!(attribute in kept)) {
      kept[attribute] = 1
      line = line "\t" written(attribute) "\t" written(value)
    }
  }
  place++
  counted(name, ending, slashed)
  if (ending) return place
  print line
  return (name in texted) ? text_of(name, place) : place
}
