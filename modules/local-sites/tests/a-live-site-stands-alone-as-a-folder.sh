# shellcheck shell=bash
# A live site laid out as a folder that stands alone has its page at the
# root, whole, reading the theme and the kit from its own web/ and kit/,
# with no strip, and a redrawn page, laid out as it ships, with no way home
# on its mark's line, which leads out of the folder as the strip does:
# neither page holds a link to the sites' home, under any name. A site with
# a link whose address comes to the sites' home, the folder above where a
# site is served, or to its index.html, is refused however that address is
# written of dots, slashes, a query or a fragment: with or without its last
# slash, through ./ or another folder, one named with a colon among them, by
# a climb past the root or from the root itself, a slash doubled, its dots
# as %2e, one before a colon among them, a backslash for a slash, after
# http: or https: with no host, quoted either way or not at all, in any
# case, on an <a> or an <area>, by an <a>'s xlink:href, a form's action, a
# button's or an input's formaction or a meta refresh however its content
# writes the address, its value on the line after its name, broken over two,
# a carriage return at the break or none, or spaced, a tab or a line's end
# inside it, a control character at either end, or a space, a form feed or
# the other quote where they would make a scheme or a host of it; its href
# hard against the attribute before it or after a slash, the first of two,
# beside an empty value, a name that opens with an =, an = after a value or
# a name holding a null, or after a tag whose value holds a stray quote, or
# whose value, quoted or not, or name holds an = and a quote; and every
# spelling in the table is tried, counted. The refusal names the address as
# written, and says how the folder's own page is written where the address
# is from the root or climbs past it. A site that still loads something from
# outside the folder fails its build, saying which file and which address,
# and leaves no folder behind: a page's link, image, object, poster,
# background or xlink:href, in any case, quoted or not, past a quoted > or
# after a link's open quote, hard against the attribute before it or after a
# slash, on a link's own tag, or opening with a scheme; a style's url() or
# @import in any case, inline or in a stylesheet; a module's import, bare or
# dynamic, or its fetch, the global one's too, spaced from its parenthesis,
# holding the other quote, in its file, the kit's or inline, after, between
# or closing comments, after a line holding a null, wrapped over lines,
# built from the root or added to from a climb; an address at a root, on
# another host, of data: or built whole as it runs; a file the folder lacks,
# a tag's ${ taken as written; a srcset, an imagesrcset or an import map,
# its value on the next line or spaced, or an image-set(); an iframe's
# srcdoc; and a file that opens with UTF-16's mark or holds an escape
# character. A tag a browser makes is read where markup could hide it, each
# in a table counted as the links are: after a value holding an = and a
# quote, after a quote in the text of a script, a style, a title, a
# textarea, an xmp, an iframe, a noembed or a noframes, in a script's
# comment, a comment however it closes, a declaration, an instruction, a
# close of no name or a cdata section, and in text a browser may read as
# tags: in an svg, a math or a select, after a frameset, in a noscript, and
# after what leaves an svg or a select open unseen. A site whose such text
# reads differently as text and as tags fails its build too, named by the
# text's tag. So does a strip whose ends don't pair, share a line or no
# longer read, a way home that no longer reads as a redrawn page writes it
# or is drawn under another name, a site with no index.html, and a folder
# laid over one already there, which stays. A link to another of the sites
# is followed rather than loaded, so it stays, from the root or by a climb
# past it too, by xlink:href, on an area, by a form or by a refresh, as do a
# link naming a host or a program, however far its path climbs, one whose
# title only reads like a link home, a data-src, an address with a query or
# naming a folder, one a module builds from a start as it runs in its file
# or inline, by a template or by adding to it, a page's new URL(), another
# object's fetch method and words that only read like an import. So does
# what a browser takes no address from, the second of two attributes of a
# name among it, and a link home or a load written where a browser reads no
# tag: in a comment, in the text of a script, before the page's first svg
# and after its last, or of a style and the like, in a close, a declaration,
# an instruction, a cdata section in an svg, and after a plaintext.
# usage: a-live-site-stands-alone-as-a-folder.sh <folder> <standalone.sh> <site>
#   <kit> <web kit> <redrawn folder>
set -euo pipefail

folder=$1 standalone=$2 site=$3 kit=$4 web=$5 redrawn=$6

fail() {
  echo "a-live-site-stands-alone-as-a-folder: $*" >&2
  exit 1
}

[[ -f ${folder}/index.html ]] || fail "the folder has no index.html at its root"
grep -qF 'href="./web/theme.css"' "${folder}/index.html" ||
  fail "the page doesn't read the theme from the folder's own web/"
grep -qE 'href="\./kit/(quiet-)?head\.css"' "${folder}/index.html" ||
  fail "the page doesn't read its head, and its list of keys, from the folder's own kit/"
[[ -f ${folder}/web/fonts/fraunces.woff2 ]] || fail "the folder lacks the web kit's fonts"
grep -qF '</html>' "${folder}/index.html" || fail "the page lost its end with the strip"
grep -qF '<main' "${folder}/index.html" || fail "the page lost its main part with the strip"
if grep -qF 'sites-strip' "${folder}/index.html"; then
  fail "the page still opens with the strip, whose home isn't in the folder"
fi
# What leads home leads out of the folder, whatever it is drawn as.
home='href="../"'
if grep -qF "${home}" "${folder}/index.html"; then
  fail "the page still links to the sites' home, which isn't in the folder"
fi

# The machines' page as it ships, redrawn: it wears no strip and draws its
# own way home, which is taken out as the strip is, the rest of its mark's
# line staying.
[[ -f ${redrawn}/index.html ]] || fail "the redrawn page's folder has no index.html at its root"
grep -qF 'href="./kit/quiet-head.css"' "${redrawn}/index.html" ||
  fail "the redrawn page doesn't read its head from the folder's own kit/"
if grep -qF 'way-home' "${redrawn}/index.html"; then
  fail "the redrawn page still draws its way home, which leads out of the folder"
fi
if grep -qF "${home}" "${redrawn}/index.html"; then
  fail "the redrawn page still links to the sites' home, which isn't in the folder"
fi
if grep -qF 'sites-strip' "${redrawn}/index.html"; then
  fail "the redrawn page opens with a strip it never wore"
fi
grep -qF 'class="way-keys"' "${redrawn}/index.html" ||
  fail "the redrawn page lost its list of keys with its way home"
grep -qF '</html>' "${redrawn}/index.html" || fail "the redrawn page lost its end with its way home"
grep -qF '<main' "${redrawn}/index.html" ||
  fail "the redrawn page lost its main part with its way home"

work=$(mktemp -d)

# A copy of the site with one file changed by a sed script, laid out.
changed() {
  local name=$1 file=$2 script=$3
  cp -r "${site}" "${work}/${name}"
  chmod -R u+w "${work}/${name}"
  sed -i "${script}" "${work}/${name}/${file}"
}

# Fails unless the site, with one file changed, fails to lay out and says
# what it was told to.
refuses() {
  local name=$1 file=$2 script=$3 says=$4
  changed "${name}" "${file}" "${script}"
  if bash "${standalone}" "${work}/${name}" "${kit}" "${web}" "${work}/${name}-out" \
    2>"${work}/${name}-said"; then
    fail "${name}: the site built anyway"
  fi
  local said
  said=$(<"${work}/${name}-said")
  [[ ${said} == *"${says}"* ]] || fail "${name}: the build didn't say \"${says}\", but: ${said}"
  [[ ! -e ${work}/${name}-out ]] || fail "${name}: the refused folder was left behind"
}

refuses climbing index.html \
  's|</head>|<link rel="stylesheet" href="../elsewhere.css"></head>|' \
  "index.html: ../elsewhere.css, outside the folder"
refuses rooted index.html \
  's|</head>|<link rel="stylesheet" href="/local-sites/web/theme.css"></head>|' \
  "index.html: /local-sites/web/theme.css, outside the folder"
refuses off-site index.html \
  's|</head>|<link rel="stylesheet" href="https://elsewhere.example/a.css"></head>|' \
  "index.html: https://elsewhere.example/a.css, outside the folder"
refuses lacking index.html \
  's|</head>|<link rel="stylesheet" href="./missing.css"></head>|' \
  "index.html: ./missing.css, which the folder lacks"
refuses inline-style index.html \
  "s|</body>|<div style=\"background: url('../ground.png')\"></div></body>|" \
  "index.html: ../ground.png, outside the folder"
refuses srcset index.html \
  's|</body>|<img alt="" srcset="./favicon.svg 1x"></body>|' \
  "index.html: a srcset, an import map"
refuses import-map index.html \
  's|</head>|<script type="importmap">{}</script></head>|' \
  "index.html: a srcset, an import map"
refuses upper-case index.html \
  's|</head>|<LINK REL="stylesheet" HREF = "../up.css"></head>|' \
  "index.html: ../up.css, outside the folder"
refuses unquoted index.html 's|</head>|<link rel=stylesheet href=../bare.css></head>|' \
  "index.html: ../bare.css, outside the folder"
refuses inline-import index.html 's|</head>|<style>@import "../x.css";</style></head>|' \
  "index.html: ../x.css, outside the folder"
refuses inline-module index.html \
  's|</body>|<script type="module">import "../y.js";</script></body>|' \
  "index.html: ../y.js, outside the folder"
refuses unclosed index.html '\|<!-- /sites strip -->|d' \
  "index.html: the strip's ends don't pair"
opens='<!-- sites strip: localSite writes this -->' closes='<!-- /sites strip -->'
refuses swapped index.html "s|${closes}|@@|; s|${opens}|${closes}|; s|@@|${opens}|" \
  "index.html: the strip's ends don't pair"
refuses renamed index.html \
  's|sites strip: localSite writes this|strip by localSite|; s|/sites strip|/strip by localSite|' \
  "index.html: the strip is still here"
refuses one-line index.html "s|${opens}|${opens}${closes}|" \
  "index.html: the strip's ends don't pair"
refuses way-home-reworded index.html \
  's|<span class="out">|<span class="out"><a class="way-home" id="home" href="../">Home</a>|' \
  "index.html: the way home is still here"
refuses way-home-renamed index.html \
  's|<span class="out">|<span class="out"><a class="home" href="../">Your Sites</a>|' \
  "index.html: a link to the sites' home is still here"
refuses way-home-unquoted index.html \
  's|<span class="out">|<span class="out"><a href = ../ >Your Sites</a>|' \
  "index.html: a link to the sites' home is still here"
# Each way a link home may be written, by the name its folder is refused
# under: the link as it stands in the page, where the mark's line opens. The
# table is read on a descriptor of its own, so nothing a case runs can take
# its lines, and the cases tried are counted, so one read short fails. A
# climb past the folder above was held here as staying until 12 December
# 2026: a browser stops at the root, where the sites' server has the home,
# so ../../ comes to the same page as ../ does.
home_left="index.html: a link to the sites' home is still here"
tried=0
while IFS='|' read -r -u 3 name link; do
  refuses "home-${name}" index.html "s|<span class=\"out\">|<span class=\"out\">${link}|" \
    "${home_left}"
  tried=$((tried + 1))
done 3<<'LINKS'
no-slash|<a href="..">Your Sites</a>
no-slash-unquoted|<a href=..>Your Sites</a>
its-index|<a href="../index.html">Your Sites</a>
a-fragment|<a href="../#top">Your Sites</a>
a-query|<a href="../?from=system">Your Sites</a>
a-query-no-slash|<a href="..?from=system">Your Sites</a>
through-here|<a href="./../">Your Sites</a>
through-a-site|<a href="../code/../">Your Sites</a>
doubled-slash|<a href="..//">Your Sites</a>
single-quoted|<a href='../'>Your Sites</a>
upper-case|<A CLASS="home" HREF="../">Your Sites</A>
encoded-dots|<a href="%2e%2E/">Your Sites</a>
a-backslash|<a href="..\\">Your Sites</a>
an-area|<map name="ways"><area alt="Your Sites" href="../"></map>
next-line|<a href=\n"../">Your Sites</a>
tag-over-lines|<a\n  class="home"\n  href=".."\n>Your Sites</a>
value-over-lines|<a href="..\n/">Your Sites</a>
spaced-value|<a href=" ../ ">Your Sites</a>
value-over-cr-lines|<a href="..\r\n/">Your Sites</a>
no-space|<a class="home"href="../">Your Sites</a>
a-solidus|<a/href="../">Your Sites</a>
a-solidus-after-a-name|<a class/href="../">Your Sites</a>
swallowed|<p title=it's><a href="../">Your Sites</a> it's></p>
from-the-root|<a href="/">Your Sites</a>
its-index-from-the-root|<a href="/index.html">Your Sites</a>
past-the-root|<a href="../../">Your Sites</a>
past-the-root-no-slash|<a href="../..">Your Sites</a>
a-colon-in-a-folder|<a href="./a:b/../../">Your Sites</a>
an-empty-value|<a href="../" title=>Your Sites</a>
a-name-opening-with-an-equals|<a =x href="../">Your Sites</a>
an-equals-after-a-value|<a href="../"=>Your Sites</a>
an-encoded-dot-before-a-colon|<a href="a%2e:/../../">Your Sites</a>
a-form-feed|<a href="\f../">Your Sites</a>
a-vertical-tab-before|<a href="\v../">Your Sites</a>
the-first-control-before|<a href="\x01../">Your Sites</a>
the-last-control-after|<a href="../\x1f">Your Sites</a>
a-tab-in-the-dots|<a href=".\t./">Your Sites</a>
a-line-end-in-the-dots|<a href=".\n./">Your Sites</a>
a-space-before-a-colon|<a href="a b:/../../">Your Sites</a>
a-form-feed-before-a-colon|<a href="a\fb:/../../">Your Sites</a>
a-space-after-the-root|<a href="/ /../">Your Sites</a>
the-other-quote-round-a-colon|<a href="'a:/../../#'">Your Sites</a>
the-other-quote-round-a-host|<a href="'//../../../#'">Your Sites</a>
the-other-quote-in-a-value|<a title='" href="./' href="../">Your Sites</a>
a-quote-in-a-bare-value|<a href=a"/../../>Your Sites</a>
a-vertical-tab-in-a-bare-value|<a href=a\v/../../>Your Sites</a>
a-carriage-return-after-the-name|<a\rhref="../">Your Sites</a>
a-null-in-another-name|<a hre\x00f="./" href="../">Your Sites</a>
the-first-of-two|<a href="../" href="./">Your Sites</a>
its-own-scheme|<a href="http:../">Your Sites</a>
its-own-safe-scheme|<a href="https:../">Your Sites</a>
its-own-scheme-from-the-root|<a href="HTTP:/index.html">Your Sites</a>
by-xlink|<svg><a xlink:href="../">Your Sites</a></svg>
a-form|<form action="../"><button>Your Sites</button></form>
a-button|<form><button formaction="../">Your Sites</button></form>
an-input|<form><input type="submit" formaction="/" value="Your Sites"></form>
a-refresh|<meta http-equiv="refresh" content="0; url=../">
a-refresh-in-capitals|<meta http-equiv="REFRESH" content="0;../">
a-refresh-quoted|<meta http-equiv="refresh" content=" 0 , URL = '../' and more">
a-refresh-after-a-dot|<meta http-equiv="refresh" content=".5 ../">
after-a-value-of-equals-quote|<p title='="'>x="<a href=../ y="">Your Sites</a>
after-a-bare-value-holding-equals-quote|<p title=x="y> a = "<a href="../">Your Sites</a>
after-a-name-holding-equals-quote|<pa="b><a href="../">Your Sites</a>
LINKS
spellings=63
((tried == spellings)) ||
  fail "the spellings of a link home tried came to ${tried}, not the ${spellings} the table holds"
# The refusal names the address as it is written, so the link can be found,
# and says what to write where the address is the folder's own page on a
# host that serves the folder at its root: one from the root, or one that
# climbs past it.
said=$(<"${work}/home-a-fragment-said")
[[ ${said} == *"${home_left}, which leads out of the folder: ../#top" ]] ||
  fail "a link home wasn't named as it is written: ${said}"
own_page="at the host's root, where the sites have their home; the folder's own page is ./"
for rooted in "from-the-root: /" "its-index-from-the-root: /index.html" "past-the-root: ../../"; do
  said=$(<"${work}/home-${rooted%%: *}-said")
  [[ ${said} == *"which leads out of the folder: ${rooted#*: }, ${own_page}" ]] ||
    fail "a link to the host's root didn't say what to write for the folder's own page: ${said}"
done

# Each tag a browser makes of markup that could hide it, by the name its
# folder is refused under and the markup, as it stands before the page's
# end and loads ../seen.png: a tag after a value that holds an = and a
# quote, after text a browser reads no tag in, a comment, a declaration or
# a close that ends where a browser ends it, and one in text a browser may
# read as tags. Counted as the links are.
seen=0
while IFS='|' read -r -u 3 name markup; do
  refuses "tag-${name}" index.html "s|</body>|${markup}</body>|" \
    "index.html: ../seen.png, outside the folder"
  seen=$((seen + 1))
done 3<<'TAGS'
a-bare-value-ending-in-equals-quote|<p title=a=">x="<script src=../seen.png data-x=""></script>
a-value-opening-with-an-equals|<p x=="><script src=../seen.png data-x=""></script>
a-name-holding-equals-quote|<pa="b><img src="../seen.png">
a-null-in-another-name|<img sr\x00c="./favicon.svg" src="../seen.png">
the-first-of-two|<img src="../seen.png" src="./favicon.svg">
a-quote-in-a-script|<script>const said = "<p title='";</script><img src="../seen.png"><p title="'">
a-quote-in-a-style|<style>p{content:"<p title='"}</style><img src="../seen.png"><p title="'">
a-quote-in-a-title|<title><p title='</title><img src="../seen.png"><p title="'">
a-quote-in-a-textarea|<textarea><p title='</textarea><img src="../seen.png"><p title="'">
a-quote-in-an-xmp|<xmp><p title='</xmp><img src="../seen.png"><p title="'">
a-quote-in-an-iframe|<iframe><p title='</iframe><img src="../seen.png"><p title="'">
a-quote-in-a-noembed|<noembed><p title='</noembed><img src="../seen.png"><p title="'">
a-quote-in-a-noframes|<noframes><p title='</noframes><img src="../seen.png"><p title="'">
a-close-in-capitals|<style><p title='</STYLE ><img src="../seen.png"><p title="'">
a-comment-in-a-script|<script><!-- --><script></script><img src="../seen.png">
an-empty-comment-in-a-script|<script><!--><script></script><img src="../seen.png">
a-script-in-the-comment-of-a-script|<script><!--<script>--></script><img src="../seen.png">
what-only-opens-like-a-script|<script><!--<scripts></script><img src="../seen.png">
a-quote-in-a-comment|<!-- <p title=" --><img src="../seen.png"><!-- "> -->
an-empty-comment|<!--><img src="../seen.png"><!-- -->
a-comment-of-one-dash|<!---><img src="../seen.png"><!-- -->
a-comment-closed-by-a-bang|<!-- --!><img src="../seen.png"><!-- -->
a-quote-in-a-declaration|<!x <p title="><img src="../seen.png"><!x ">
a-quote-in-an-instruction|<?x <p title="><img src="../seen.png"><?x ">
a-quote-in-a-close-of-no-name|</ <p title="><img src="../seen.png"></ ">
a-quote-in-a-cdata|<![CDATA[ <p title="]]><img src="../seen.png"><![CDATA[ "> ]]>
in-the-style-of-an-svg|<svg><style><img src="../seen.png"></style></svg>
in-the-title-of-an-svg|<svg><title><img src="../seen.png"></title></svg>
in-the-plaintext-of-an-svg|<svg><plaintext><img src="../seen.png">
in-the-script-of-a-math|<math><script><img src="../seen.png"></script></math>
in-the-style-of-a-select|<select><style></select><img src="../seen.png"></style>
in-the-script-of-a-frameset|<frameset><script><frame src="../seen.png"></script></frameset>
in-a-noscript|<noscript><img src="../seen.png"></noscript>
a-desc-left-open|<svg><desc><p></svg></p></desc><style><img src="../seen.png"></style>
a-select-left-open|<select><template></select></template><style></select><img src="../seen.png">
a-close-in-a-cdata|<svg><![CDATA[ > </svg> ]]><style><img src="../seen.png"></style></svg>
a-close-in-the-script-of-a-select|<select><script></select></script><style><img src="../seen.png"></style>
a-col-in-a-template|<template><col><style></template><img src="../seen.png"></style>
a-title-after-a-col-in-a-template|<template><col><title></template><img src="../seen.png"></title>
TAGS
tags=39
((seen == tags)) ||
  fail "the tags a browser makes tried came to ${seen}, not the ${tags} the table holds"
# The same, with the address each loads: a tag from another host after a
# quoted value that holds an = and a quote, and after a link's; a tag after
# a value that ends in an =, and after a bare one holding an = and a quote;
# a bare value with a vertical tab in it, which ends none; a link's own
# background; and an address that opens with the page's own scheme.
hidden="<p title='=\"'>x=\"<script src=//elsewhere.example/x.js data-x=\"\"></script>"
refuses tag-a-value-of-equals-quote index.html "s|</body>|${hidden}</body>|" \
  "index.html: //elsewhere.example/x.js, outside the folder"
hidden="<a title='=\"'><link rel=stylesheet href=\"https://elsewhere.example/a.css\">"
refuses tag-a-link-holding-equals-quote index.html "s|</body>|${hidden}</body>|" \
  "index.html: https://elsewhere.example/a.css, outside the folder"
refuses tag-a-value-ending-in-an-equals index.html \
  's|</body>|<a href="./?q=">Search</a><link rel="stylesheet" href="../past.css"></body>|' \
  "index.html: ../past.css, outside the folder"
refuses tag-a-bare-value-holding-equals-quote index.html \
  's|</body>|<a x=ab="><link rel="stylesheet" href="https://elsewhere.example/a.css"></body>|' \
  "index.html: https://elsewhere.example/a.css, outside the folder"
refuses tag-a-vertical-tab-in-a-bare-value index.html \
  's|</body>|<img src=site.css\v/../../up.png></body>|' \
  $'index.html: site.css\v/../../up.png, outside the folder'
refuses tag-on-a-link index.html \
  's|</body>|<a href="./" background="../ground.png">Here</a></body>|' \
  "index.html: ../ground.png, outside the folder"
refuses tag-its-own-scheme index.html \
  's|</body>|<link rel="stylesheet" href="https:site.css"></body>|' \
  "index.html: https:site.css, outside the folder"

# What a browser may read as text or as tags, by what the page's tree holds
# there, is read both ways, and refused where the two don't meet again at
# its end, named by the tag whose text it is.
refuses told-apart-in-a-noscript index.html \
  "s|</body>|<noscript><p title='</noscript><img src=\"../seen.png\"><p title=\"'\"></p></body>|" \
  "index.html: the text of a <noscript>, which a browser may read as text or as tags"
refuses told-apart-in-an-svg index.html \
  's|</body>|<svg><style>a<b title="</style><img src="../seen.png">"></style></svg></body>|' \
  "index.html: the text of a <style>, which a browser may read as text or as tags"
refuses told-apart-inside-another index.html \
  's|</body>|<noscript><p>said</p><script>if (a<b) c();</script></noscript></body>|' \
  "index.html: the text of a <script>, which a browser may read as text or as tags"
refuses told-apart-in-a-cdata index.html \
  's|</body>|<svg><![CDATA[ > <p title="]]><img src="../seen.png">"> ]]></svg></body>|' \
  "index.html: the text of a <![CDATA[...]]>, which a browser may read as text or as tags"
# A page inside the page is read by no part of this, so it is refused by
# name, whatever it holds.
refuses srcdoc-loading index.html \
  's|</body>|<iframe srcdoc="<script src=//elsewhere.example/x.js></script>"></iframe></body>|' \
  "index.html: an iframe's srcdoc, a page inside the page"
refuses srcdoc-linking index.html \
  's|</body>|<iframe srcdoc="<a href=../>Your Sites</a>"></iframe></body>|' \
  "index.html: an iframe's srcdoc, a page inside the page"
# A file a browser may not read a byte a letter is refused too, whatever
# it would read in it: one opening with UTF-16's mark, and one holding an
# escape character, which in ISO-2022-JP makes an href of what is none
# here.
other_letters="UTF-16's mark or an escape character"
refuses utf-16-mark index.html '1s|^|\xff\xfe|' "index.html: ${other_letters}"
refuses an-escape index.html 's|</body>|<a hr\x1b(Bef="../">Your Sites</a></body>|' \
  "index.html: ${other_letters}"
refuses an-escape-in-a-style site.css "\$a body { background: u\x1b(Brl(../ground.png); }" \
  "site.css: ${other_letters}"
refuses srcset-on-the-next-line index.html \
  's|</body>|<img alt="" srcset\n="//elsewhere.example/x.png 1x"></body>|' \
  "index.html: a srcset, an import map"
refuses image-srcset-on-the-next-line index.html \
  's|</head>|<link rel="preload" as="image" imagesrcset\n="//elsewhere.example/x.png 1x"></head>|' \
  "index.html: a srcset, an import map"
refuses import-map-spaced index.html \
  's|</head>|<script type=" ImportMap ">{}</script></head>|' \
  "index.html: a srcset, an import map"
refuses load-beside-an-empty-value index.html \
  's|</body>|<img src="../up.png" alt=></body>|' \
  "index.html: ../up.png, outside the folder"
refuses past-a-quote index.html \
  's|</head>|<link title="a > b" rel="stylesheet" href="../past.css"></head>|' \
  "index.html: ../past.css, outside the folder"
refuses poster index.html 's|</body>|<video poster="../still.png"></video></body>|' \
  "index.html: ../still.png, outside the folder"
refuses image-set site.css "\$a body { background: image-set(\"./a.png\" 1x); }" \
  "site.css: a srcset, an import map or an image-set()"
refuses upper-url site.css "\$a body { background: URL(../shout.png); }" \
  "site.css: ../shout.png, outside the folder"
refuses tight-import site.css "\$a @IMPORT\"../tight.css\";" \
  "site.css: ../tight.css, outside the folder"
refuses global-fetch site.js "\$a void globalThis.fetch(\"../global.json\");" \
  "site.js: ../global.json, outside the folder"
refuses image index.html 's|</body>|<img alt="" src="../up.png"></body>|' \
  "index.html: ../up.png, outside the folder"
refuses tight-load index.html 's|</body>|<img alt=""src="../tight.png"></body>|' \
  "index.html: ../tight.png, outside the folder"
refuses solidus-load index.html 's|</body>|<img/src="../cut.png"></body>|' \
  "index.html: ../cut.png, outside the folder"
refuses object index.html 's|</body>|<object data="../drawn.svg"></object></body>|' \
  "index.html: ../drawn.svg, outside the folder"
refuses xlink index.html 's|</body>|<svg><use xlink:href="../marks.svg#a"></use></svg></body>|' \
  "index.html: ../marks.svg#a, outside the folder"
refuses background index.html 's|</body>|<table background="../ground.png"></table></body>|' \
  "index.html: ../ground.png, outside the folder"
refuses inline-fetch index.html \
  's|</body>|<script type="module">void fetch("../inline.json");</script></body>|' \
  "index.html: ../inline.json, outside the folder"
refuses null-in-a-module site.js "\$a // \\x00\nimport \"../hidden.js\";" \
  "site.js: ../hidden.js, outside the folder"
refuses mixed-quotes site.js "\$a void fetch(\"../it's.json\");" \
  "site.js: ../it's.json, outside the folder"
refuses spaced-fetch site.js "\$a void fetch (\"../spaced.json\");" \
  "site.js: ../spaced.json, outside the folder"
refuses wrapped site.js "\$a void fetch(\n  \"../wrapped.json\");" \
  "site.js: ../wrapped.json, outside the folder"
refuses built-whole site.js "\$a void fetch(\`\${where}\`);" \
  "site.js: \${where}, built whole as it runs"
refuses after-comment site.js "\$a /* why */ import \"../after.js\";" \
  "site.js: ../after.js, outside the folder"
refuses between-comments site.js "\$a /* a */ import \"../between.js\"; /* b */" \
  "site.js: ../between.js, outside the folder"
refuses rooted-template site.js "\$a void fetch(\`/feed/\${name}\`);" \
  "site.js: /feed/\${name}, outside the folder"
refuses data site.js "\$a void import(\"data:text/javascript,1\");" \
  "site.js: a data: address"
refuses styled-import site.css "\$a @import \"../x.css\";" \
  "site.css: ../x.css, outside the folder"
refuses importing site.js 's|from "./draw.js"|from "../draw.js"|' \
  "site.js: ../draw.js, outside the folder"
refuses bare-import site.js "\$a import \"../side.js\";" \
  "site.js: ../side.js, outside the folder"
refuses dynamic-import site.js "\$a void import(\"../later.js\");" \
  "site.js: ../later.js, outside the folder"
refuses fetching site.js "\$a void fetch(\"../sites.json\");" \
  "site.js: ../sites.json, outside the folder"
refuses styled site.css "\$a body { background: url(../ground.png); }" \
  "site.css: ../ground.png, outside the folder"
refuses two-comments site.js "\$a /* a */ /* b */ import \"../two.js\";" \
  "site.js: ../two.js, outside the folder"
refuses comment-tail site.js "\$a /*\n * why\n */ import \"../tail.js\";" \
  "site.js: ../tail.js, outside the folder"
refuses joined site.js "\$a void fetch(\"../rows/\" + name);" \
  "site.js: ../rows/, outside the folder"
refuses joined-whole site.js "\$a void fetch(\"\" + where);" \
  "site.js: a string added to, built whole as it runs"
refuses tag-template index.html "s|</body>|<img alt=\"\" src=\"./a\${x}.png\"></body>|" \
  "index.html: ./a\${x}.png, which the folder lacks"
refuses stray-quote index.html \
  "s|</body>|<a href=./ title=it's><img src=\"../stray.png\"> it's></body>|" \
  "index.html: ../stray.png, outside the folder"

# A load in the kit's own copy is judged as the site's are.
cp -rL "${kit}" "${work}/bad-kit"
chmod -R u+w "${work}/bad-kit"
printf '%s\n' 'import "../../outside.js";' >>"${work}/bad-kit/feed.js"
if bash "${standalone}" "${site}" "${work}/bad-kit" "${web}" "${work}/bad-kit-out" \
  2>"${work}/bad-kit-said"; then
  fail "a kit loading from outside the folder built anyway"
fi
grep -qF 'kit/feed.js: ../../outside.js, outside the folder' "${work}/bad-kit-said" ||
  fail "a kit loading from outside the folder didn't say so: $(<"${work}/bad-kit-said")"

# A folder laid over one already there would keep what's in it, so it's
# refused, and the folder stays as it was.
touch "${work}/over-kept"
if bash "${standalone}" "${site}" "${kit}" "${web}" "${work}" 2>"${work}/over-said"; then
  fail "a site laid over a folder already there built anyway"
fi
[[ -f ${work}/over-kept ]] || fail "a refusal to lay a site over a folder took the folder"
grep -qF 'is already there' "${work}/over-said" ||
  fail "a site laid over a folder already there didn't say so: $(<"${work}/over-said")"

# A site with no page to stand at the root fails, and leaves no folder.
cp -r "${site}" "${work}/no-index"
chmod -R u+w "${work}/no-index"
rm "${work}/no-index/index.html"
if bash "${standalone}" "${work}/no-index" "${kit}" "${web}" "${work}/no-index-out" \
  2>"${work}/no-index-said"; then
  fail "a site with no index.html built anyway"
fi
grep -qF 'no index.html' "${work}/no-index-said" ||
  fail "a site with no index.html didn't say so: $(<"${work}/no-index-said")"
[[ ! -e ${work}/no-index-out ]] || fail "a site with no index.html left its folder behind"

# A link to another site, and what only reads like a load, stay: so do a
# link whose query alone names the folder above, one to the folder itself or
# a place on its page, one to another site from the root or by a climb past
# it, one into a folder named with a colon, one to a program, one naming a
# host, whatever it climbs there, and words that only read like a link
# home, in a tag of their own or in a link's.
linked='<a href="../code/">Code</a><link rel="alternate" href="./">'
linked+='<link rel="stylesheet" href="./site.css?v=1"><p data-src="../said.png">said</p>'
linked+='<a href="../code/?back=../">Back</a><a href="./">Here</a><a href="#main">Main</a>'
linked+='<a href="/code/">Rooted</a><a href="../../code/">Past</a><a href="./a:b/">Odd</a>'
linked+='<a href="mycelium:machine/..">Row</a><p data-href="../">said</p>'
linked+='<a title="or href=../ there" href="./">Titled</a>'
linked+='<a href="//elsewhere.example/..">Host</a>'
linked+='<script type="module">const at = new URL("../up/", location.href);'
linked+="void fetch(\`./\${at.hash}.json\`);</script>"
# A link to a program or to a host stays however far its path climbs, and
# so does a link to another site after a value ending in an =, after a bare
# value holding one and a quote, by xlink:href, on an area, by a form or a
# refresh, and what a browser takes no address from: the second of two
# attributes of one name, a bare value's quote and what follows it, a name
# holding a null, a refresh with no time or no address, and an action on a
# tag that is no form's.
linked+='<a href="mycelium:machine/../../">Climb</a>'
linked+='<a href="https://elsewhere.example/a/../../../">Far</a>'
linked+='<input value="x="><a href="../code/">After</a>'
linked+='<p title=a="b>Bare</p><a href="../code/">Next</a>'
linked+='<svg><a xlink:href="../code/">Drawn</a></svg>'
linked+='<map name="ways"><area alt="Code" href="../code/"></map>'
linked+='<a href="./" href="../">First</a><img alt="" src="./favicon.svg" src="../second.png">'
linked+='<a href=../"x>Quoted</a><a hr\x00ef="../">Null</a><form=x action="../">Named</form>'
linked+='<a href=".\\t./">Slashed</a><a =href="../">Equals</a>'
linked+="<a title=\"' href='../\" href=\"./\">Other</a>"
linked+='<form action="../code/"><button formaction="">Go</button></form>'
linked+='<meta http-equiv="refresh" content="300">'
linked+='<meta http-equiv="refresh" content="0; url=../code/">'
linked+='<meta http-equiv="refresh" content="0; url ../">'
linked+='<meta http-equiv="refresh" content="; url=../">'
linked+='<meta http-equiv="refresh" content="0url=../">'
linked+='<meta name="refresh" content="0; url=../"><p action="../" formaction="../">said</p>'
changed linking index.html "s|</body>|${linked}</body>|"
printf '%s\n' '/** Read from "../nowhere.js" once. */' 'export const words = ["from", "in"];' \
  "export const rows = (name) => fetch(\`./\${name}.json\`);" \
  'export const asked = (them) => them.fetch("../theirs.json");' \
  'export const other = (notwindow) => notwindow.fetch("../theirs.json");' \
  'export const listed = (name) => fetch("./rows/" + name);' \
  >>"${work}/linking/site.js"
printf '%s\n' '/* <!-- sites strip: localSite writes this --> */' '.kept {}' \
  >>"${work}/linking/site.css"
bash "${standalone}" "${work}/linking" "${kit}" "${web}" "${work}/linking-out" ||
  fail "a site linking to another site, or with what only reads like a load, didn't build"
grep -qF '.kept {}' "${work}/linking-out/site.css" ||
  fail "a stylesheet naming the strip's marker lost the rules after it"
grep -qF '<a href="../code/">Code</a>' "${work}/linking-out/index.html" ||
  fail "the link to another site didn't stay as it was"
grep -qF '<a href="../code/?back=../">Back</a>' "${work}/linking-out/index.html" ||
  fail "a link whose query names the folder above didn't stay as it was"

# What a browser reads no tag in stays too, a link home or a load written
# there among it: a comment, the text of a script before the page's first
# svg and after its last, of a style, a title, a textarea, an xmp, an iframe,
# a noembed and a noframes, a script's comment that holds a script, a close's
# quoted value, a declaration, an instruction, a close of no name, a cdata in
# an svg, a < no letter follows, and all that follows a plaintext. So does a
# noscript whose tags load from the folder.
unread='<!-- <a href="../">Your Sites</a><img src="../in-a-comment.png"> -->'
unread+="<script>const drawn = '<a href=\"../\">Your Sites</a>"
unread+="<img src=\"../in-a-script.png\">';</script>"
unread+='<style></styles><img src="../in-a-style.png"></style>'
unread+='<title><img src="../in-a-title.png"></title>'
unread+='<textarea><a href="../">Your Sites</a></textarea>'
unread+='<xmp><img src="../in-an-xmp.png"></xmp><iframe><img src="../in-an-iframe.png"></iframe>'
unread+='<noembed><img src="../in-a-noembed.png"></noembed>'
unread+='<noframes><img src="../in-a-noframes.png"></noframes>'
unread+='<script><!--<SCRIPT ></ScRiPt ><img src="../in-a-doubled-script.png">--></script>'
unread+='</p title="><img src="../in-a-close.png">'
unread+='<!x <img src="../in-a-declaration.png"><?x <img src="../in-an-instruction.png">'
unread+='</ <img src="../in-a-close-of-no-name.png">< a href="../">Spaced</a>'
unread+='<svg><![CDATA[ <img src="../in-a-cdata.png"> ]]><title>A mark</title>'
unread+='<path d="M0 0"/></svg>'
unread+="<script>const after = '<a href=\"../\">Your Sites</a>';</script>"
unread+="<svg/><script>const closed = '<a href=\"../\">Your Sites</a>';</script>"
unread+='<select><option>One</option></select>'
unread+='<style>/* <img src="../after-a-select.png"> */</style>'
unread+='<noscript><style>p { color: red }</style>'
unread+='<img alt="" src="./favicon.svg"></noscript>'
unread+='<plaintext><a href="../">Your Sites</a><img src="../in-plain-text.png">'
changed unread index.html "s|</body>|${unread}</body>|"
sed -i "s|</head>|<script>const early = '<a href=\"../\">Your Sites</a>';</script></head>|" \
  "${work}/unread/index.html"
bash "${standalone}" "${work}/unread" "${kit}" "${web}" "${work}/unread-out" ||
  fail "a site with a link home or a load only where a browser reads no tag didn't build"
echo "the site stands alone as a folder"
