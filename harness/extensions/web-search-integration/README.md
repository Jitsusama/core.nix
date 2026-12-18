# Web Search Extension

Gives the agent the ability to search the web and read web
pages using a headless Chrome browser.

## Tools

**`web_search`**: Searches the web and returns titles, URLs and
snippets. The agent uses this to research best practices, look
up APIs, understand problem domains and so on. DuckDuckGo is the
primary provider; Bing is the fallback when DuckDuckGo returns
nothing or errors.

**`web_read`**: Fetches a URL and captures it as a bundle of
representations written to the caller's private bundle directory: article
markdown (extracted with defuddle), the rendered inner text, the
DOM and bounded screenshot tiles. The tool returns a compact
manifest of file paths plus a short excerpt, so the agent opens
only the representation it needs with `read` (offset/limit for
prose, viewing a screenshot tile as an image) or `grep`, instead
of pulling every representation into context.

Screenshots are captured as fixed-width vertical tiles, each
kept under the model provider's image dimension limit, so a long
page can never produce an image the model rejects. A page taller
than the tile budget is truncated and the manifest says so.

Each conversation's bundles live under the XDG state tree in a
folder named for its session id, with an owner record, so a hosted
conversation's manifest paths still open after its host restarts.
A plain-pi quit with no read under way removes the caller's
bundles. Every other ending keeps them: a reload, a switch, a fork
or a rollover carries a conversation on whose manifests name them,
a read the job host carried on may still be writing them, and a
hosted quit is a host stop that will resume its conversations. Session
start reaps a folder only when its owner is proven gone and, for a
hosted conversation, no host holds it; unknown ownership is kept
rather than guessed from age. The old temp-dir layouts are still
swept.

A capture also goes a week after anything was last written in it,
whoever owns its folder (`lib/core/web/aging.ts`): a conversation a
host holds for weeks would else keep every page it read. A session's
start runs the pass, awaited by nothing and at most once a day for
the machine, by a stamp in the root. It takes whole captures only,
the folders a read makes, never a session's folder or its ownership
record, and at most 20,000 entries or 256 MiB a pass, the rest an
hour on. The cost is a manifest's path, cited over a week ago in a
session still open, naming a file that is gone: read the page again.
A browser session idle for the week loses its capture's folder so
too, and its sink makes the folder again at its next write. A
capture past the bound that won't go is counted in the pass's stamp.
A machine takes nothing until a pass of it has counted a capture
past the bound: that pass counts them and the bytes they hold, the
work sweep's journal says both, and the pass after it takes them.
Nothing takes a hosted conversation's captures when its host closes
it, since a closed conversation is opened again, by its host or in
plain pi, and cites them still.

## A Page of the Person's Own Machine

On a machine that holds the person's Chrome profile a read carries
the cookies that profile keeps for the page's host, so a page behind
a sign-in reads as the person sees it. It carries none for a page the
machine itself serves: `localhost` and any name under it, a loopback
address, or a name that resolves to one or to no address here. A
server there may take a
cookie as proof that the browser asking is the person's own and let
its page act as the person, and a read, or a browser a session
drives, must never be that browser. Such a page reads signed out; the
same rule holds for `browser_go` with `cookies`
(`lib/core/web/cookies/this-machine.ts`).

## A Page Behind a Sign-In

A machine made for the work, as a cloud one, holds no browser profile
of the person's, so a page behind a sign-in reads there as its
sign-in page. Such a read is asked of the person's own machine: the
reader asks its node for the act `signed-in-page` on the machine
that made this one, with the URL as its one word, that machine reads
the page with the cookies of its own browser, and the page comes
back as the bundle any read gives, its manifest saying where it was
read. The cookie never crosses (`lib/core/web/at-home.ts`).

- **Which hosts** is that machine's to say: its act's row lists
  them, its node refuses any other before anything runs, and the
  program the act runs, `scripts/pi-page-at-home.ts`, refuses any
  other again. A row's `--under` words hold a host to addresses,
  and the page leaves without its scripts, its hidden inputs'
  values and its token meta tags.
- **Never** for a strict session, the kind that reads a stranger's
  text, nor where a sign-in page was the page asked for, nor on a
  machine no machine made: each reads as before.
- **A refusal is said in words** with its kind in the answer's
  details (`homeRead`): the host is not on the list (`unlisted`),
  the page asks a sign-in there too (`sign-in`), that machine was
  reading for others each of six asks (`busy`), the answer was cut
  short on its way (`cut`), the node began no read, as where home
  is not reached or it takes no such ask (`node`), or the page
  could not be read there (`failed`).
- **What comes back is bounded** by that machine's row, so a large
  page comes without its screenshot tiles, then with its DOM cut
  short, and the manifest says which. A page's scripts and styles
  from a host off the list don't load there.
- **The page's own scripts stay there**: the DOM comes back without
  its script elements, since a page writes tokens and signed
  addresses into them and one of those is used with no cookie.

## Tokens

Some pages let a reader in by a token a command on the machine hands
out. A machine with no signed-in browser of yours has only that, so
the package's config can name such hosts:

```json
{ "sections": { "web": { "tokens": [
  { "host": "pages.example", "under": true,
    "command": ["mint", "token", "pages.example"] },
  { "host": "data.example", "cookie": "NAME",
    "command": ["mint", "token", "data.example"] },
  { "host": "docs.example", "path": "/handbook",
    "command": ["mint", "token", "docs.example"] }
] } } }
```

`host` is a host's name in lower case with no port, and with `under`
every host under it too. Use `under` only for a host whose every
name is its owner's: a name under it that another party serves is
sent the token as well. `command` is run as written, through no
shell and with no terminal to ask on, in your home folder, at each
read of such a host, and what it prints is the token: one word of
printable characters, with ten seconds to print it. Its program is a
bare name or a whole path. `cookie` names the cookie it is sent as;
left out, it is sent as `Authorization: Bearer`. `path` names the one
part of the host a read may ask for with the token, that path and
what is under it: name it wherever the pages that need the token
live in one place, since without it any address of the host is read
as the machine. It holds which address is lent a token, not what the
page there goes on to ask of its own origin. An address that writes
a slash as an escape is under no path.

Each key the section or a rule gains is a breaking one for a session
started before the version that reads it: a config that says it
sends that session's reads no token, with a note under each, until
the session starts again. `path` and `browser` are such keys.

`browser` says a browser the browser tools send to the host is lent
the token too; left out, only a page read is
([browser-integration](../browser-integration/README.md#tokens) says
what that lets a session do). A read that was sent a token says so
in a line under its answer.

The token goes with what the page that was asked for asks of its own
origin, over https on its usual port, and with no other: not with
what the page loads from elsewhere, not with the hop a redirect
makes to another origin or the way back from one, and not with what
a frame inside the page or a worker asks, the origin's own frames
among them. Once the tab is sent to another origin's page, or to the
origin by way of one, the token is spent for the rest of the read. A
bearer header the page sets itself stays. The browser is
given no token to keep, so the next read asks its command anew; a
cookie the host hands back for the token is kept as any cookie a
page sets is, in the jar every read shares. A token is never written
to the bundle's manifest or said in an answer.

A command that fails, runs past its time or prints what is no token
sends nothing, and the read goes on without one. The token is the
command's once it exits, so one that leaves something running with
its output held open still gives it. Where none is given, the read's
answer, a manifest or a failure, ends on a note that names the host
and the program. Where this account's home folder, in which the
command is run, can't be had, no command is asked and the note says
the folder, not the program. A rule that
can't be taken as written, a key of the section that is not read, or
a section written beside `sections` sends no token anywhere, so a
slip sends one nowhere it wasn't meant for: the window is told as a
session starts, and each read's answer says so while it lasts,
though it failed before it asked for a token. A config that can't be
read at all sends none either and each read says so, since one that
stops being readable while a session runs is told to no window; one
that isn't there says nothing. A
token that was given and did not let the read in gets no note, and
the page read is then most often a sign-in page. While a page is
sent a token the browser's cache is off for it
(`lib/internal/web/tokens.ts`, `lib/core/web/token.ts`,
`lib/core/web/token-rules.ts`).

## Requirements

- Google Chrome installed (or set `CHROME_PATH` env var)
- Dependencies: `puppeteer-core`, `defuddle`, `jsdom`

## How It Works

A headless Chrome instance launches on first use and gets
reused across tool calls, closing itself after five idle minutes
or when the process exits. On plain pi a quit with no read under
way closes it too. In a host it is shared by every
conversation in the process, so one conversation's quit leaves it
running and adds no exit listener of its own. Search tries DuckDuckGo's
HTML interface first and falls back to Bing's; Google blocks
headless browsers, so it is not used. Page reading renders the
full page (including JavaScript) before extracting content.
