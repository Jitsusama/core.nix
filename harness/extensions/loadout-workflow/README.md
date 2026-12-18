# Loadout Workflow

Loads the tools a session seldom needs when it needs them, rather than
declaring them on every turn.

## Why

Every declared tool is read again on every turn, at the cache-read
price. The home session's first request declared 76 tools in 141,239
characters, and about 20 of them, with their rules, had not been
called once from 8 October. A tool registered with `deferred`
exposure is not declared; pi's built-in `tool_search` finds and
declares it. Since agentic-harness.pi#641, a tool added mid-session
keeps the cache, so loading one costs about the size of its
declaration.

## What It Does

- **Turns `tool_search` on** at the start of a session, so a deferred
  tool can always be loaded.
- **Says what can be loaded** in a `loadable_tools` prompt section: a
  namespace on one line with its tools, any other tool with the first
  sentence of its description. It is worked out once per runtime and
  lists loaded tools too, so the section stays the same within a
  session. It is not part of the resident block, whose freeze outlives
  a reload.
- **Loads what a skill names.** When the model reads a `SKILL.md` that
  names a deferred tool by its whole name, that tool, and the rest of
  its namespace, is declared, and the read says so.
- **Loads the tool a search names, alone.** pi's `tool_search` loads
  as many tools as its limit, ranked by the query's words. Where the
  query holds the whole name of a tool that loads on demand, what else
  the search loaded is declared no more before any model call reads
  it, and the result names it so one search more brings it. On 16
  December, in 61 sessions of one cloud room, 220 of the 326 tools
  such searches loaded were not the tool named, and 199 of those were
  never called. A query that names no tool is left as pi ran it. A
  name with an underscore names its tool anywhere. A name that is one
  plain word (`jobs`, `spend`, `ask`) names its tool only where the
  query opens with it and pi ranked that tool first, or the session
  holds it already, or the query is names alone: "ask other models
  about a change" opens with a word, not a name, and pi ranks
  `review_ask` first for it.
- **Puts down what a session stopped using.** At a compaction, a
  loaded tool nothing called or loaded since the compaction before is
  declared no more. A tool loaded again after being put down is kept
  for the rest of the session, since each coming and going makes pi
  re-send the whole rules and tools sections: on 12 November, 216 of
  560 tools put down came back, `jobs` 105 times.
- **Lists a skill or a tool only where it applies**, when the package
  config says where. A skill left out of the list can still be read by
  its path, and a tool left out of the index can still be found with
  `tool_search` or loaded by a skill that names it.
- **Names the package's skills through the link a room's node lays
  the harness under**, `/nix/var/nix/profiles/node-harness`, where
  the session runs a build beside the one that link leads to
  (`laid-names.ts`). pi says the whole skills section again when any
  skill's file is named otherwise, and a room's launcher hands pi the
  build itself, so each name held that build's folder: on 18
  December, in one cloud room's logs up to 07:00Z, the section was
  said again 112 times in 42 sessions with only that folder
  differing, about 4,600 tokens each time and read on every call
  after. Through the link a name reads the same on the next build,
  so a seat that starts again is told the section only when a skill
  is added, removed or described anew. A skill from outside the
  package, one the laid build lacks, and every skill of a session on
  a tree or a machine with no such link, is named as pi loaded it.
  Between a lay and the seat's start on it, a skill read is the laid
  build's text.
- **Waits for the session's MCP servers after a reload.** The first
  run after a reload or a restart waits, for at most 10 seconds, until
  every MCP server the session had has registered its tools again.
  Without the wait, pi built that run's prompt before the servers
  connected: a server's summary, the tools loaded from it and its line
  in the index dropped out, and came back later, rewriting the cache
  each time. A session that had no MCP server never waits, and nor
  does one whose servers this pi was never given: only a server an
  extension registered here, or one `mcp.json` names in pi's folder or
  in a project pi trusts, can come back. A session carried from a
  machine that ran another server was held the whole 10 seconds on
  every arrival until the wait was kept to those.

## Listing Skills and Tools Where They Apply

The skills list is read again on every turn too: 25,668 characters,
a fifth of a fresh session, on 25 October. The `loadout` section of
the package config (`~/.config/pi/agentic-harness.pi/config.json`)
names skills, or name prefixes ending in `*`, and the folders a
session must run under for them to be listed:

```json
{
  "sections": {
    "loadout": {
      "skills": { "harbour-quay-*": ["~/quay"] },
      "tools": { "mastery_*": ["~/src/dana.okafor.pi"] }
    }
  }
}
```

`tools` places the on-demand tools' lines in the index the same way:
the mastery tools' line is about 545 characters a turn, and they serve
only one checkout.

The most specific key wins, so `harbour-vault-guide` can be listed
everywhere beside `harbour-*` listed in one place. A key with no
folders lists its names nowhere, and a name no key names is listed
everywhere. The config is read when a session starts.

The package lists six of its own skills nowhere, under the person's
keys: `review-audit-format`, `review-council-format`,
`review-critique-format`, `review-finding-format`,
`review-judge-format` and `review-stack-format`. They are a review
round's output contracts, attached by path to the round's own isolated pi, where this
extension doesn't run, so the round still lists its contract. Listed in
every other session they cost about 2,300 characters a turn. A person's
key for them wins over the package's.

## Making a Tool Load on Demand

Register it with `exposure: "deferred"`, and give a set of tools that
go together a shared `namespace` with a description. Defer a tool
when sessions seldom call it; a tool most sessions call is cheaper
declared. A tool registered declared says why in
`tests/package/tools/declared-up-front.ts`, with the count that earns
it, or the merge gate refuses it.