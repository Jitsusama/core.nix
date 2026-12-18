# Correction Capture Extension

Turns the steering you do in a session into durable behavioural
rules, so a lesson taught once is standing guidance in every
session after.

## What It Does

Registers one tool, `capture_lesson`, that the agent invokes when
you ask it to remember a lesson or turn a correction into a rule.
There is no command; you drive it by talking.

- With no arguments, it reads the current session, distills the
  corrections into drafted behavioural rules using a cheap side
  model, and returns them without filing anything. You review the
  draft, refine it by talking, and only then file it.
- With `rules`, it files the rule texts you approved into the
  governance store, and keeps any other as a draft.
- With `list`, it returns the filed rules and counts the drafts
  kept; with `drafts`, it returns those drafts; with `remove` and
  a rule id, it deletes a rule you approved the removal of.

## Only on a Line You Typed

A filed rule is told to every later session as standing guidance,
so the model's call alone files nothing and removes nothing. A
session that read a stranger's text, a pull request or a page,
could otherwise be talked into filing what that text asked for.

The tool reads the session's own log, as pi holds it in memory. A
rule is filed where a reply of the agent's held the rule's words
whole and the next thing said was a line you typed; a rule is
removed where a reply held the filed rule's words the same way.
White space apart, the words must match what would be filed, so a
rule reworded after your answer is shown again first. A tool's
answer never counts as shown, the drafting call's own included,
and neither does a reply with a tool's answer between it and your
line. Your line is read as typed, not for what it says: whether it
was a yes is the agent's to read.

Three kinds of session file and remove none, whatever their log
holds: one whose commands run strict, since it reads what
strangers wrote; one that runs for another session, as a subagent
does; and one its node says was started with no person. A session
in the agent fence is none of these, and files as any other does.

A refusal says the machine, the cause and what to do, and asks you
nothing: the draft shown in a reply is the only ask. What was
refused is kept in `governance/drafts.json`, the newest fifty,
where any session on the machine reads it with `drafts` and files
it once you have answered. A draft is nobody's rule and is never
put in a prompt.

Each rule filed or removed adds one line to
`governance/filings.jsonl`, readable by your account alone: when,
which act, the rule's id, the sha256 of its words, the session,
the hypha it extended and the time of your line. Never your words
or the rule's.

## Where the Rules Are Laid From Another Machine

Rules spread one way, whole, from the machine that is their
source. A rule filed on a machine they are laid on never reaches
the source, and changes the file so that no newer rules are laid
over it. Such a machine is known by what a lay leaves beside the
rules, `rules.json.signed` or `rules.json.before-` and eight hex
digits. There the rules are left untouched: a rule you answered
is kept as a draft with the time of your line, to be filed in a
session at the source, and a removal is refused. Nothing carries
such a draft to the source yet, and a machine laid on only once,
onto no file, holds neither mark and files as a source does.

## How It Works

The distillation runs through the shared side-completion helper
(`lib/completion`), which asks the side model the package's config
names (the advisor's README says how), or else a GLM-shaped model
from the registry, and runs one completion off the agent's own loop. The
model is asked for a JSON array of short imperative rules; the
reply is parsed back into a clean list.

Filed rules live in a human-editable JSON file under the data
directory (`governance/rules.json`), so a bad rule is easy to fix
or delete by hand; a rule the tool files names the session that
filed it as its source. The rules ride the prompt coordinator as a
resident block, so a lesson captured in one session is injected
into the system prompt of the next. They are also the watch-list
the advisor reviews turns against: capture files a rule, the
advisor enforces it.

## Rules for One Kind of Work

The resident block is read again on every turn, so a rule for one
kind of work can say when it applies, by hand in `rules.json`:

- `"when": {"skill": "aesthetic"}` keeps it out of the resident
  block and says it when that skill's `SKILL.md` is read, the moment
  that work starts.
- `"when": {"file": "flake.nix"}` keeps it resident only in a
  session whose working folder, or a folder above it, holds that
  file.

A rule with no `when` is resident everywhere. Core's store keeps the
field when it files or removes other rules, and the advisor watches
every rule whatever its `when`. A rule said with a skill is in the
conversation rather than the prompt, so a compaction can drop it;
the next read of the skill says it again.

## Category

Integration: it bridges the session to a side model to produce
durable rules, and shares the governance store with the advisor.
