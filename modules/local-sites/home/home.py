"""Builds the home of Joel's local sites from the sites.json beside it.

It writes the list, its llms.txt and Markdown twin, and the strip at the top
of every page whose row asks for one, and puts the home's own styles in
place beside them; its keys and theme switch are the kit's
/local-sites/kit/home.js. A row may name pages of its site that say their
own kind in the strip, as "pages": {"tree.html": "test"}. The home reads
the theme's web kit from the one copy the sites share, /local-sites/web/,
and its theme-color takes each look's ground from that kit's theme.css, and
its favicon each look's tint, so both turn with the theme. A document, any
row but an app, takes its keys and theme switch from the kit's
/local-sites/kit/document.js, so what it says names every document loading
a script file of its own, which is a copy that won't learn what the kit
does next.

A live site's row comes from its declaration in Nix rather than the record,
so what the home says of it changes as the site does. The rows the Nix
config declares, as declared.json writes them, stand in for the record's row
at the same path, however it is spelled, or go first if it has none. Every
row the home lists, each as it was written, goes into rows.json beside it,
for the pages that read what each site is home to, so they read a live
site's row as its declaration says it rather than the record's. A kind a
declared row is home to stays its home: a recorded row's claim on it, by name
or by pattern, is left out of rows.json and said, since the readers would
otherwise give the kind to whichever row came first, or fault both. rows.json
says each claim taken, beside its rows, for the web-design skill's reader to
name in sites.json.

A row of sites.json the home can't read is left out alone, and every other row
is built: one that is no object, has no path, name or kind, says a kind the home
has no word for, of its own or of a page, has pages that are neither an object
nor null, or a page that is a file of the home's own, or holds what no strict reader of
rows.json takes. Each is said on standard error, on a line of its own naming the
row, by its path or by its place in the file where it has none, and why, as
faults.py, beside this, words what is wrong in a row as written. A page
that can't take its strip is said there too, and keeps the one it had. The home's
own line, on standard output, counts the rows left out and names none. A record
that isn't JSON, or holds no list of sites, stops the build, which leaves the
last one serving. So does a record that can't be opened, or one with rows of
which none can be read, and the build then fails, saying why in one line on
standard error: a home that lists nothing is worse than a stale one. Where no
home is built yet there is no last one to serve, so one is built all the same,
of the rows Nix declares, and the build fails once it is. So does one whose
folder holds a link that leads a declared row to a file of the home's own: the
row is listed, no strip is written through the link, and the link is said. It
fails by a code of its own, RECORD, since what is wrong is what sessions write
and nothing of the machine's, which is how a switch tells the two apart
(at-a-switch.py, beside this).

usage: home.py <sources> <root> <theme> [<declared>], where sources holds the
home's page and its files, root is the sites' folder, theme is the web kit's
theme.css the sites share, and declared is the rows the Nix config declares. It
rewrites index.html, index.md, rows.json and llms.txt whole, and in each
stripped page only what sits between the strip's two markers, so a run with
nothing changed leaves every file as it was. Without declared rows, a root with
no sites.json yet is left alone; with them, they make the home, the root made
if need be.
"""

import html
import json
import os
import re
import sys
from dataclasses import dataclass, field, replace
from pathlib import Path
from typing import Any

from faults import DEEPEST, KINDS, PLAIN, deep, ours, quoted, unlisted, unwritable

ROMAN = ("I", "II", "III", "IV", "V", "VI")
# Where the shell's sites go, from this marker to the end of its main.
BEDS = "  <!-- the sites: home.py writes these -->"
STATUS = {"withdrawn": "turned down, kept", "settled": "settled", "growing": ""}
# What the home serves of its own, copied in since the server follows no
# link out of its root.
FILES = ("home.css", "strip.css")
# Every file of the home's own in the sites' folder, written or read, none of
# which a row's page may be: a strip there would be the home writing over its
# own work, and a row there would list the home's file as a site.
OWN = ("index.html", "index.md", "llms.txt", "rows.json", "sites.json", "favicon.svg", *FILES)
# What the home served of its own before its keys and switch were the kit's,
# taken away so no page can go on loading a copy that won't learn.
GONE = ("home.js", "theme.js")
OPEN, CLOSE = "<!-- sites strip: home.py writes this -->", "<!-- /sites strip -->"
GROUND = re.compile(r"--background:\s*([^;]+);")
# What a site marks its emphasis in, unless it takes another hue: the
# action's, which the home's own styles call --tint.
TINT = re.compile(r"--action:\s*([^;]+);")
# A colour as a stylesheet writes one, slash alpha included, and nothing that
# could close the mark's <style>, start another rule or open a comment. A var()
# is left out too: a favicon can't read the page's properties.
COLOUR = re.compile(r"(?!.*(?:var\(|/\*))[#\w(). ,%/-]+")
# A script file a page loads, by its address however it's quoted.
SCRIPT_SRC = re.compile(r"<script\b[^>]*?\bsrc\s*=\s*([\"']?)([^\"'\s>]+)\1", re.IGNORECASE)
# Where the kit's own scripts are served from, the only ones a document loads.
KIT = "/local-sites/kit/"
LIGHT = "@media (prefers-color-scheme: light)"
USAGE = "usage: home.py <sources> <root> <theme> [<declared>]"
# What the build ends by where what sessions write, the record or the sites'
# folder, is why the home isn't whole: the one failure a switch goes on past,
# since nothing of the machine's is wrong. It is the code sysexits keeps for
# a person's data, never a system's file.
RECORD = os.EX_DATAERR


@dataclass(frozen=True)
class Left:
    """A row the home leaves out: why, in words to say, and where it stood."""

    why: str
    # Its path as a site's is read, for the place a declared row takes, or none.
    path: str = ""
    # Its path as a failed build quotes it, where a declared row led off the sites.
    stray: str = ""
    # The first link in the sites' folder on the way to a page of its that is a
    # file of the home's own, or none: with one, the fault is the folder's.
    link: str = ""


@dataclass(frozen=True)
class Site:
    """One row of sites.json: a site, or one page of a site's own."""

    path: str
    name: str
    what: str
    asks: str
    when: str
    kind: str
    status: str
    strip: bool
    pages: dict[str, str]
    # The row as it was written, every field kept, for rows.json.
    row: dict[str, Any] = field(compare=False, repr=False)

    @classmethod
    def read(cls, row: object, where: str, root: Path | None) -> Site | Left:
        """Read a row as sites.json writes it, an absent field taken as empty.

        A row the home can't list is judged here, once, into why it is left
        out, so nothing that builds from a site meets a field it can't read.
        A row goes by where it is in its file until it has a path of ours,
        and its pages are found under root, the sites' folder; with no root
        the folder isn't looked in, and the caller judges its pages there.
        """
        if deep(row):
            reader = "deeper than a strict reader of rows.json takes"
            return Left(f"{where} nests past {DEEPEST} levels, {reader}")
        if not isinstance(row, dict):
            return Left(f"{where} is {quoted(row)}, not an object with a path, a name and a kind")
        if "path" not in row:
            return Left(f"{where} has no path")
        path = str(row["path"])
        if not ours(row["path"]):
            astray = f"{where} has the path {quoted(row['path'])}, no path of ours ({PLAIN})"
            return Left(astray, path, repr(row["path"]))
        if why := unlisted(row) or unwritable(row):
            return Left(f"the row {quoted(path)} {why}", path)
        site = cls(
            path=path,
            name=str(row["name"]),
            what=str(row.get("what") or ""),
            asks=str(row.get("asks") or ""),
            when=str(row.get("when") or ""),
            kind=row["kind"],
            status=str(row.get("status") or "growing"),
            strip=bool(row.get("strip")),
            pages=dict(row.get("pages") or {}),
            row=row,
        )
        return (own_page(site, root) if root else None) or site

    @property
    def kept(self) -> bool:
        """Whether it sits under Kept for Reference, turned down or settled."""
        return self.status in {"withdrawn", "settled"}

    def says(self, kind: str) -> str:
        """Its kind, then how it stands when that's worth saying."""
        status = STATUS.get(self.status, "")
        return KINDS[kind] + (f" · {status}" if status else "")


@dataclass(frozen=True)
class Bed:
    """One part of the home: the sites of some kinds, under a heading with a turn."""

    anchor: str
    name: str
    turn: str
    kinds: frozenset[str]


# The home's beds, in the order it reads: what runs live, what explains,
# what asks to be tried or decided, and what records. A proposal asks for a
# yes or a no, as a mock asks what was found in it, so both grow under the
# turn that says to say. Anything settled or turned down goes under Kept,
# whatever its kind.
BEDS_IN_ORDER = (
    Bed("live", "Live", "as it happens.", frozenset({"app"})),
    Bed("explained", "Explained", "in one page.", frozenset({"explainer"})),
    Bed("to-try", "To try", "and say.", frozenset({"mock", "test", "proposal"})),
    Bed("on-record", "On record", "as it was.", frozenset({"record"})),
)
KEPT = Bed("kept", "Kept", "for reference.", frozenset(KINDS))


def row(site: Site) -> str:
    """Write one site's line in the home's list."""
    e = html.escape
    asks = f'<span class="asks">{e(site.asks)}</span>' if site.asks else ""
    return (
        f'    <li><a href="{e(site.path)}"><span class="name">{e(site.name)}</span>'
        f'<span class="when">{e(site.when)}</span>'
        f'<span class="kind">{e(site.says(site.kind))}</span>'
        f'<span class="what">{e(site.what)}</span>{asks}</a></li>'
    )


def beds(sites: list[Site]) -> list[tuple[Bed, list[Site]]]:
    """Sort the sites into the home's beds, in order, leaving out the empty ones."""
    fresh = [site for site in sites if not site.kept]
    placed = [(bed, [site for site in fresh if site.kind in bed.kinds]) for bed in BEDS_IN_ORDER]
    placed.append((KEPT, [site for site in sites if site.kept]))
    return [(bed, rows) for bed, rows in placed if rows]


def bed(number: str, bed: Bed, rows: list[Site]) -> list[str]:
    """Write one bed: its numbered heading with its turn, then its sites a row each."""
    return [
        f'  <section class="bed" aria-labelledby="{bed.anchor}">',
        (
            f'    <h2 id="{bed.anchor}"><span class="numeral">{number}.</span> '
            f"{bed.name}, <em>{bed.turn}</em></h2>"
        ),
        f'    <ul class="sites" aria-label="{bed.name}">',
        *("  " + line for line in map(row, rows)),
        "    </ul>",
        "  </section>",
    ]


def standing(sites: list[Site]) -> str:
    """Say in one line how the home stands: how many grow, how many ask, how many are kept.

    Only the words: the page's standing line holds the status they're
    written in, as every live page's head does, with no glyph, since the
    home is written rather than fed.
    """
    fresh = [site for site in sites if not site.kept]
    asking = sum(bool(site.asks) for site in fresh)
    kept = len(sites) - len(fresh)
    said = [f"{len(fresh)} growing", f"{asking} asking something of you"]
    if kept:
        said.append(f"{kept} kept")
    return ' <span class="sep">·</span> '.join(said)


def home(page: str, sites: list[Site]) -> str:
    """Write the home's beds, its contents and its standing line into the page's shell."""
    placed = beds(sites)
    listing = [line for n, (b, rows) in enumerate(placed) for line in bed(ROMAN[n], b, rows)]
    contents = "\n".join(
        f'      <li><a href="#{b.anchor}"><span class="numeral">{ROMAN[n]}</span>'
        f"<em>{b.name}</em></a></li>"
        for n, (b, _) in enumerate(placed)
    )
    start = page.index(BEDS) + len(BEDS) + 1
    end = page.index("</main>")
    page = page[:start] + "\n".join(listing) + "\n" + page[end:]
    return page.replace("@contents@", contents).replace("@standing@", standing(sites))


def looks(theme: Path) -> dict[str, str]:
    """Each look's ground and tint in the kit's theme.css, by the placeholder each fills.

    The kit writes the dark look first and the light one under its media query,
    so the first of each on either side of that query is the look's own. What
    the kit doesn't name, or doesn't write as a colour, or a theme that isn't
    there, is left out, and a value refused as no colour is said on stderr.
    """
    css = theme.read_text(encoding="utf-8") if theme.exists() else ""
    dark_side, _, light_side = css.partition(LIGHT)
    found = {}
    for look, side in (("dark", dark_side), ("light", light_side)):
        for role, pattern in (("ground", GROUND), ("tint", TINT)):
            named = pattern.search(side)
            if not named:
                continue
            if COLOUR.fullmatch(value := named[1].strip()):
                found[f"@{look}-{role}@"] = value
            else:
                print(f"home: the {look} look's {role}, {value!r}, is no colour", file=sys.stderr)
    return found


def grounds(page: str, theme: Path) -> str:
    """Fill the page's theme-color with each look's ground from the kit's theme.css.

    Without both, the page names no ground rather than one that would drift
    from the kit's.
    """
    kit = looks(theme)
    if not {"@dark-ground@", "@light-ground@"} <= kit.keys():
        return "".join(line for line in page.splitlines(keepends=True) if "-ground@" not in line)
    return page.replace("@dark-ground@", kit["@dark-ground@"]).replace(
        "@light-ground@", kit["@light-ground@"]
    )


def marked(mark: str, theme: Path) -> str:
    """Draw the home's mark, its favicon, in each look's tint from the kit's theme.css.

    A favicon can't read the page's properties, so the colours are written in.
    A look the kit names no tint for takes the other look's, and where it names
    neither the mark draws in currentColor, which a favicon draws black.
    """
    kit = looks(theme)
    dark, light = kit.get("@dark-tint@"), kit.get("@light-tint@")
    mark = mark.replace("@dark-tint@", dark or light or "currentColor")
    return mark.replace("@light-tint@", light or dark or "currentColor")


def llms(root: Path, sites: list[Site]) -> str:
    """Write the home's llms.txt, each site linking its own twin where it has one."""
    lines = [
        "# Joel's local sites",
        "",
        "> Every site made for Joel on this machine, newest first, each saying what it is",
        "> and what it asks of him. Built from sites.json.",
        "",
    ]
    for site in sites:
        target = site.path + ("llms.txt" if site.path.endswith("/") else "")
        if target.endswith(".html") and (root / f"{target[:-5]}.md").exists():
            target = f"{target[:-5]}.md"
        asks = f" Asks: {site.asks}" if site.asks else ""
        lines.append(
            f"- [{site.name}]({target}): {KINDS[site.kind].lower()}, {site.when}. {site.what}{asks}"
        )
    return "\n".join(lines) + "\n"


def twin(sites: list[Site]) -> str:
    """Write the home's Markdown twin: the same list, for a reader that takes text."""
    lines = [
        "# Your Sites",
        "",
        "Everything made just for you lives here, on this machine, newest first.",
        "",
    ]
    for site in sites:
        asks = f" Asks: {site.asks}" if site.asks else ""
        lines.append(
            f"- [{site.name}]({site.path}) ({KINDS[site.kind].lower()}, {site.when}): "
            f"{site.what}{asks}"
        )
    return "\n".join(lines) + "\n"


def strip(site: Site, page: str, kind: str) -> str:
    """Write the strip a page opens with: the way home, its kind, when, and its ask."""
    e = html.escape
    way_home = "../" * page.count("/") or "./"
    status = STATUS.get(site.status, "")
    bits = [
        f'<a href="{way_home}">All your sites</a>',
        f"<span>{e(KINDS[kind])}</span>",
        # An app's own line says how live it is, so the strip says only when
        # it was built, never a word that reads as how it stands.
        f"<span>{'built' if kind == 'app' else 'as of'} {e(site.when)}</span>",
    ]
    if status:
        bits.append(f"<span>{e(status)}</span>")
    if site.asks:
        bits.append(f'<span class="asks">Asks: {e(site.asks)}</span>')
    return (
        f'{OPEN}\n<link rel="stylesheet" href="{way_home}strip.css">\n'
        f'<nav class="sites-strip" aria-label="Your sites">{" ".join(bits)}</nav>\n{CLOSE}'
    )


def stripped(text: str, block: str) -> str | None:
    """Put a page's strip in place, replacing the old one or putting a new one first.

    A page with no strip yet, no skip link and no <body> on a line of its own
    has nowhere for one to go, and gets None.
    """
    if OPEN in text:
        old = re.escape(OPEN) + ".*?" + re.escape(CLOSE)
        return re.sub(old, lambda _: block, text, flags=re.DOTALL)
    # After the skip link, so it stays the first thing a Tab reaches.
    skip = re.search(r"<a class=\"skip\"[^\n]*\n", text)
    body = text.find("<body>\n")
    if not skip and body < 0:
        return None
    at = skip.end() if skip else body + len("<body>\n")
    return text[:at] + "\n" + block + "\n" + text[at:]


def restrip(path: Path, block: str) -> str | None:
    """Write a page's strip into its file where the page is there, or say why it can't be."""
    try:
        if not path.exists():
            return None
        fresh = stripped(path.read_text(encoding="utf-8"), block)
        if fresh is None:
            return "it has no skip link and no <body> on a line of its own for one to follow"
        write(path, fresh)
    except UnicodeDecodeError:
        return "it isn't UTF-8"
    except OSError as error:
        return f"it can't be read or written ({error.strerror or error})"
    return None


def lands(path: str, page: str | None = None) -> str:
    """Say where under the sites' folder a row's strip goes: its own page's, or a page it names.

    The one place that says it, for the strips written, the page judged as the
    home's own before one is, and the pages read for their scripts, so the
    three can't part. A row's own page is its path, or the index.html of the
    folder its path names; a page it names is its path and then that name,
    as written, even where the name is nothing.
    """
    if page is None:
        return path + ("index.html" if path.endswith("/") else "")
    return path + page


def linked(root: Path, page: str) -> str:
    """Name the first link on the way to a page under the sites' folder, or nothing."""
    way = root
    for step in Path(page).parts:
        way /= step
        if way.is_symlink():
            return way.relative_to(root).as_posix()
    return ""


def own_page(site: Site, root: Path) -> Left | None:
    """Say a page of a site's that is a file of the home's own, as why its row is left out.

    Its own page and each it names are judged as the very file their strips
    would be written to (lands, then inside), links followed, so no spelling
    of the way to one of the home's files gets by. A link in the sites' folder
    on the way there is named too, for a declared row, which Nix wrote right.
    """
    own = {(root / name).resolve(): name for name in OWN}
    for page in (None, *site.pages):
        at = lands(site.path, page)
        file = inside(root, at)
        if file and (name := own.get(file)):
            named = "" if page is None else f" {quoted(page)}"
            why = f"the row {quoted(site.path)} has the home's own {name} for its page{named}"
            # The home's file can be the link itself, leading to the site's page.
            link = linked(root, at) or (name if (root / name).is_symlink() else "")
            return Left(why, site.path, link=link)
    return None


def without(why: str, root: Path) -> None:
    """Say why the record gives the home no row, ending the build where a last one stands.

    A home that lists nothing where the last one listed sites is worse than a
    stale one, so where the home's page is there that build stays, and this
    one ends by RECORD. With no home built yet there is none to keep, and the
    live sites would have no home at all, so the build goes on without the
    record, for whoever called to end it by RECORD once the home is written.
    """
    if (root / "index.html").is_file():
        print(f"home: {why}, so the last build stays", file=sys.stderr)
        sys.exit(RECORD)
    none = "so this one is built with none of the record's rows"
    print(f"home: {why}, and no home is built yet, {none}", file=sys.stderr)


def recorded(record: Path) -> list[Any]:
    """Read the record's rows, refusing one that can't be opened, isn't JSON or holds no list.

    No record yet is no rows. One that is no plain file is refused before it
    is read, since a pipe nobody writes to never ends; a folder is left for
    the system to refuse in its own words.
    """
    if record.exists() and not (record.is_file() or record.is_dir()):
        message = "it is no plain file"
        raise OSError(message)
    text = record.read_text(encoding="utf-8") if record.exists() else '{"sites": []}'
    found = json.loads(text)
    rows = found.get("sites") if isinstance(found, dict) else None
    if isinstance(rows, list):
        return rows
    message = "it holds no list of sites"
    raise ValueError(message)


def inside(root: Path, page: str) -> Path | None:
    """Find the file a row names under root, or None when the name would lead out of it."""
    path = (root / page).resolve()
    return path if path.is_relative_to(root.resolve()) else None


def own_scripts(root: Path, sites: list[Site]) -> list[str]:
    """Name each document whose pages load a script file of their own, with the files.

    A page that can't be read is passed over rather than failing the build,
    since this only reports. An address is the page's to write, so each is
    quoted as any value of a row's is, for the line it is said on.
    """
    owning = []
    for site in (site for site in sites if site.kind != "app"):
        scripts = []
        for page in [lands(site.path), *(lands(site.path, page) for page in site.pages)]:
            path = inside(root, page)
            try:
                text = path.read_text(encoding="utf-8", errors="replace") if path else ""
            except OSError:
                continue
            sources = (source for _, source in SCRIPT_SRC.findall(text))
            scripts += [s for s in sources if not s.startswith(KIT) or ".." in s]
        if scripts:
            # Each named once, though several of its pages load it.
            owning.append(f"{site.path} ({', '.join(map(quoted, dict.fromkeys(scripts)))})")
    return owning


def write(path: Path, text: str) -> None:
    """Write a file only when it changes, so a run with nothing new touches nothing.

    It writes a copy beside the file and renames it over, so the server never
    sends a page half written. The copy's name is this build's own, since the
    path unit can start a build beside a switch's, and two writing under one
    name take each other's copy away. What stands there is compared as bytes,
    so a file that is no UTF-8 is written over rather than read.
    """
    if not path.exists() or path.read_bytes() != text.encode():
        fresh = path.with_name(f".{path.name}.{os.getpid()}.new")
        fresh.write_text(text, encoding="utf-8")
        fresh.replace(path)


def lay(path: Path, text: str | None) -> bool:
    """Write a file of the home's own, or take it away where there is no text, and say if it did.

    The sites' folder is the sessions' to write, so what stands there in a
    file's way, a folder of its name among them, is no fault of the machine's:
    it is said in one line and passed over, for the build to end by RECORD
    with the rest of the home written.
    """
    try:
        if text is None:
            path.unlink(missing_ok=True)
        else:
            write(path, text)
    except OSError as error:
        done, why = "taken away" if text is None else "written", error.strerror or error
        folder = "in the sites' folder"
        print(f"home: {path.name} {folder} can't be {done} ({why}): passed over", file=sys.stderr)
        return False
    return True


def live(declared: Path, root: Path) -> tuple[list[Site], bool]:
    """Read the rows Nix declares, refusing one that leads off the sites or can't be listed.

    A row that only a link in the sites' folder leads to a file of the home's
    own is no fault of Nix's, which declared it right, but of the folder,
    which sessions write. It is listed all the same, since its site is served
    from its mount whatever the folder holds, with no strip to write through
    the link, and said, naming the link. The second value says whether no row
    was such a one.
    """
    rows = json.loads(declared.read_text(encoding="utf-8"))["sites"]
    # The folder isn't looked in as a row is read, since what it holds is judged below.
    read = [
        Site.read(row, f"declared row {place}", None) for place, row in enumerate(rows, start=1)
    ]
    left = [row for row in read if isinstance(row, Left)]
    if strays := [row.stray for row in left if row.stray]:
        message = f"declared rows {', '.join(strays)} lead off the sites"
        raise ValueError(message)
    sites = [row for row in read if isinstance(row, Site)]
    owned = {site.path: own for site in sites if (own := own_page(site, root))}
    left += [own for own in owned.values() if not own.link]
    if left:
        message = f"the declared rows can't be listed: {'; '.join(row.why for row in left)}"
        raise ValueError(message)
    listed = "listed all the same, as Nix declares it, with no strip written"
    for own in owned.values():
        by = f"by the link {quoted(own.link)} in the sites' folder"
        print(f"home: {own.why}, {by}: {listed}", file=sys.stderr)
    return [replace(site, strip=False) if site.path in owned else site for site in sites], not owned


def declaring(read: list[Site | Left], declared: list[Site]) -> list[Site | Left]:
    """Put each declared row in its recorded row's place, or first when none is recorded.

    Paths match however a session spelled them ("grove", "./grove/"), and a
    path the record holds twice keeps only its first place, so a declared
    site is listed once. A recorded row the home would leave out gives its
    place as any other does, and goes unsaid, since the declared row is the
    one read there.
    """
    by_path = {folder(site.path): site for site in declared}
    recorded_paths = {folder(site.path) for site in read}
    placed: list[Site | Left] = [
        site for site in declared if folder(site.path) not in recorded_paths
    ]
    taken: set[str] = set()
    for site in read:
        key = folder(site.path)
        if key not in by_path:
            placed.append(site)
        elif key not in taken:
            placed.append(by_path[key])
            taken.add(key)
    return placed


def set_aside(placed: list[Site | Left]) -> list[Left]:
    """Say each row the home leaves out, on a line of its own, and give them."""
    unread = [each for each in placed if isinstance(each, Left)]
    for each in unread:
        print(f"home: {each.why}: left out", file=sys.stderr)
    return unread


def kind_of(home: object) -> str | None:
    """Say the kind a home claims, a kind's name or a pattern's kind, or None.

    A home of any other shape claims nothing, as its readers take it, so a
    session's slip is left as it was written rather than failing the build.
    """
    kind = home.get("kind") if isinstance(home, dict) else home
    return kind if isinstance(kind, str) else None


def leaving(sites: list[Site], declared: list[Site]) -> tuple[list[Site], list[dict[str, str]]]:
    """Leave each kind a declared row is home to with it, taking it from the recorded rows.

    It gives each claim it took as its kind, the recorded row's path as
    written and the path of the declared row home to the kind, the first
    when two are, for rows.json to say and the log to quote, since only the
    home knows which rows are declared.
    """
    owners: dict[str, str] = {}
    for site in declared:
        for home in site.row.get("homes") or []:
            kind = kind_of(home)
            if kind is not None:
                owners.setdefault(kind, site.row["path"])
    # The declared rows themselves, the very ones declaring placed.
    theirs = {id(site) for site in declared}
    left: list[Site] = []
    taken: list[dict[str, str]] = []
    for site in sites:
        homes = site.row.get("homes")
        if id(site) in theirs or not isinstance(homes, list):
            left.append(site)
            continue
        kept = [home for home in homes if kind_of(home) not in owners]
        for home in homes:
            kind = kind_of(home)
            if home in kept or kind is None:
                continue
            claim = {"kind": kind, "from": site.row["path"], "to": owners[kind]}
            # A row claiming a kind twice, by name and by pattern, is said once.
            if claim not in taken:
                taken.append(claim)
        left.append(site if kept == homes else replace(site, row={**site.row, "homes": kept}))
    return left, taken


def folder(path: str) -> str:
    """Say a row's path as one folder name and a slash, however it was spelled."""
    return "/".join(part for part in path.split("/") if part not in {"", "."}) + "/"


def strips(root: Path, sites: list[Site]) -> int:
    """Write the strip of each page whose site asks for one, and count those pages.

    A page that can't take its strip is said and passed over: the home is
    written by now, and every page after it still wants its own.
    """
    pages: dict[str, tuple[Site, str]] = {}
    for site in (site for site in sites if site.strip):
        pages[lands(site.path)] = (site, site.kind)
        pages.update({lands(site.path, page): (site, kind) for page, kind in site.pages.items()})
    for page, (site, kind) in pages.items():
        path = inside(root, page)
        if path and (why := restrip(path, strip(site, page, kind))):
            print(f"home: the strip of {quoted(page)} wasn't written: {why}", file=sys.stderr)
    return len(pages)


def build(sources: Path, root: Path, theme: Path, declared: Path | None = None) -> tuple[str, bool]:
    """Build the home in root from its sources, root's sites.json, the theme and declared rows.

    It says what it did, and whether what sessions write let it build the home
    whole, or exits saying why the last build stays.
    """
    record = root / "sites.json"
    # With no record yet, the declared rows alone make the home, making the
    # sites' folder on a machine's first switch, before any document is there.
    if not record.exists():
        if not declared:
            return "home: no sites.json yet, so nothing to build", True
        root.mkdir(parents=True, exist_ok=True)
    # A record caught half written, or broken by a slip, leaves the last good
    # build serving and says why, since the next change to it builds again.
    # One nested past what Python's parser walks is such a slip too. One that
    # can't be opened is no slip the next write mends, so the build fails.
    whole = True
    try:
        rows = recorded(record)
    except OSError as error:
        without(f"{record} can't be opened ({error.strerror or error})", root)
        rows, whole = [], False
    except (ValueError, RecursionError) as error:
        return f"home: sites.json can't be read ({error}), so the last build stays", True
    read = [
        Site.read(row, f"row {place} of sites.json", root)
        for place, row in enumerate(rows, start=1)
    ]
    # Nix wrote the declared rows, so a fault in them is the build's, and fails
    # it, but for a link in the sites' folder that misleads one, which is said.
    rows_declared, unlinked = live(declared, root) if declared else ([], True)
    placed = declaring(read, rows_declared) if declared else read
    # A row the home can't read is left out, and said on a line of its own,
    # so the rest are built and whoever wrote it can find why it isn't there.
    # A row's path becomes the home's link to it, so one that would lead
    # anywhere but a page of the sites' own is among them. The home's own
    # line counts them, and names none a second time.
    unread = set_aside(placed)
    # With no row of the record read, the home would list nothing of it.
    if unread and not any(isinstance(each, Site) for each in read):
        without("no row of sites.json can be read", root)
        whole = False
    whole = whole and unlinked
    sites = [each for each in placed if isinstance(each, Site)]
    # Only then, so a claim is said taken from a row the readers would see.
    sites, taken = leaving(sites, rows_declared)
    laid = [lay(root / name, (sources / name).read_text(encoding="utf-8")) for name in FILES]
    mark = (sources / "favicon.svg").read_text(encoding="utf-8")
    laid.append(lay(root / "favicon.svg", marked(mark, theme)))
    shell = (sources / "index.html").read_text(encoding="utf-8")
    paged = lay(root / "index.html", grounds(home(shell, sites), theme))
    # Only once the page that no longer loads them is in place.
    laid += [paged, *(lay(root / name, None) for name in GONE if paged)]
    laid.append(lay(root / "llms.txt", llms(root, sites)))
    laid.append(lay(root / "index.md", twin(sites)))
    # What the home took is said beside the rows, since they don't say which
    # are declared; the system's and Code's readers read only "sites", and
    # the web-design skill's reader names each claim in "taken".
    listed = {"sites": [site.row for site in sites], "taken": taken}
    laid.append(lay(root / "rows.json", json.dumps(listed, indent=2) + "\n"))
    whole = whole and all(laid)

    pages = strips(root, sites)
    kept = sum(site.kept for site in sites)
    said = f"home: {len(sites) - kept} sites, {kept} kept; strips on {pages} pages"
    owning = own_scripts(root, sites)
    said += f"; scripts of their own in {', '.join(owning)}" if owning else ""
    said += f"; left out {len(unread)} row{'s' if len(unread) > 1 else ''}" if unread else ""
    left = ", ".join(f"{each['kind']!r} from {each['from']!r}" for each in taken)
    return said + (f"; homes left to the declared sites: {left}" if taken else ""), whole


if __name__ == "__main__":
    # The program, its two folders and the theme, then the declared rows when given.
    given, with_rows = 4, 5
    if len(sys.argv) not in {given, with_rows}:
        sys.exit(USAGE)
    rows = Path(sys.argv[given]) if len(sys.argv) == with_rows else None
    theme = Path(sys.argv[3])
    # A caller still on the old shape hands the declared rows where the theme
    # now goes, which would read as a theme naming nothing.
    if theme.suffix != ".css":
        sys.exit(f"home: the theme {theme} isn't a stylesheet; {USAGE}")
    if not theme.exists():
        print(f"home: the theme {theme} isn't there, so no look is named", file=sys.stderr)
    said, whole = build(Path(sys.argv[1]), Path(sys.argv[2]), theme, rows)
    print(said)
    sys.exit(0 if whole else RECORD)
