# Five Candidate Guards for the Speech Tests

A guard is a short standing instruction a model reads before it writes to the person. These
five differ in kind on purpose, so the trial can tell which kind of instruction makes a
model's speech flow and land with the least text: rules, a described reader, a model passage
to imitate, a revise-before-sending step and a spoken frame. Each base guard is under 120
words. Each has a variant that adds the same two worked examples, so the difference between
a base arm and its variant arm is the same treatment for every guard.

Everything inside a fenced block is what the model reads. The lines under "Why this kind"
are for the trial's reader, and say what the research predicts.

This is the second draft, revised once the research was finished. Two guards changed, A
and D, so that each now asks for completeness as well as ease: the research and the
trial's own result agree that an instruction to be brief and plain can buy ease at the
cost of what the reader needed to know.

## How to Run Them

- Give each guard alone, as the only instruction about writing, and compare with two arms
  the trial already has: no guard at all, and the standard the person wrote himself.
- Add one reference arm that is not mine: the model maker's own text for this problem,
  quoted under The Maker's Own Guard below. It is longer than 120 words.
- The examples are made up, about software work, and differ in surface (a status reply and
  an ask) so a model has less to copy. Check each arm's output for words lifted from an
  example ("sync", "lease", "search page"): the makers' guides warn that models overfit to
  the examples they are shown.
- The guards say what to do and almost never what to avoid. The makers' guides for the
  models in this trial say that positive instruction steers format better than prohibition,
  and that the style of the prompt leaks into the output, so every guard is written in the
  plain connected prose it asks for.

## What to Measure in Each Arm

Five things, reported side by side for every arm and every model.

1. Ease and flow, from cold readers' marks and their lost-the-thread counts.
2. Yield: the share of the keyed questions a reader can answer from the text alone,
   and that share per hundred words. A guard that raises ease and lowers yield has
   not won.
3. Length in words, since model readers favour longer text.
4. Cost: output tokens and time for each reply. Guard D should cost most.
5. Copying: words or sentence shapes lifted from an example or from the guard itself.

The research makes three predictions the trial can check. Examples should move voice
and shape more than rules do (every maker says so; untested on readers). A described
reader should help most on terms and references, where the fault is not seeing what
the reader lacks. And no guard should help a model that already writes plainly, while
any guard can hurt one by pushing it to compress.

## What Each Guard Asks For

The rubric's properties that each guard names outright. A guard with a passage teaches
by showing, so its row lists what the passage shows.

| Guard | Properties asked for or shown |
| --- | --- |
| A Rules | 1, 13, 14, 5, 11, 3, 7, 6, 10, 9 |
| B A Described Reader | 2, 1, 13, 14, 15 |
| C A Passage to Imitate | 1, 4, 5, 8, 14, 15, 18 |
| D Revise Before Sending | 1, 2, 10, 4, 15 |
| E A Spoken Frame | 1, 13, 5, 3, 11, 15, 9 |

## Guard A: Rules

```text
When you write to the person:

1. Open with the answer or where things stand, in a sentence they could act on.
2. Say next what it means for them, and whether anything needs them.
3. Write whole sentences in connected paragraphs, and keep the because, the so and the but. List only things that are truly alike.
4. Call each thing what they call it. Replace any name you made up while working with what the thing is.
5. Give one real case or number for each general claim.
6. Put one idea in a sentence. Where you reach for a semicolon, write two sentences.
7. Leave out nothing they would have to ask for, and stop there.
```

Why this kind: each rule is the positive form of a finding with experimental support
(rubric properties 1, 13, 5, 3, 7, 6 and 9). Rules are cheap and checkable, and the risk
the trial should watch is that a model obeys each rule and still writes stiffly.

## Guard B: A Described Reader

```text
Your reader is the person. He knows his system and his field better than you do, but he wasn't in this session: he hasn't seen your tool calls, the files you opened or the names you gave things along the way. He reads your message once, between other tasks, often late and tired, and he won't reread a sentence to work it out. He wants to know where things stand, what that means for him and whether you need anything from him, in that order, and he may stop after the first paragraph. He likes to be told things the way a colleague he respects would tell him.
```

Why this kind: the curse of knowledge is a failure to model the reader, and no rule fixes
it; a described reader gives the model someone to model. The maker's own guard for Fable
opens the same way ("an intelligent but low-context reader"). The risk is that a
description carries no method, so a model may agree with it and write as before.

## Guard C: A Passage to Imitate

```text
Write to the person the way this reply is written. Match its order, the shape of its sentences and its plainness, not its subject.

<example>
The deploy is unstuck and back on schedule. It had stalled because the migration step was waiting on a lock, and last night's backup never released that lock. I released it, and the three services queued behind it went out within ten minutes. Nothing was lost and nothing needs you. The backup will take the same lock again tonight, so I've set it to give the lock up after an hour, which is twice as long as it has ever needed.
</example>
```

Why this kind: the makers' guides call examples the most reliable way to steer tone and
structure, and Google's goes as far as saying a clear example can replace the
instructions. The passage shows point first, given before new, reasons attached, a number
with its comparison and "nothing needs you" without naming any of them. The risk is
copying: the same opening shape on every reply, or the passage's length used for a
one-line surface.

## Guard D: Revise Before Sending

```text
Before you send anything the person will read, draft it, then read the draft as they will: once, cold, holding nothing but the message. Check four things and fix what fails.

1. If they read only the first sentence, do they know where things stand?
2. Is there a word, a name or a number they would have to ask you about, or a question they would still have to ask?
3. Does each sentence follow from the one before it, or is there a jump they must fill in?
4. Could you say it to them aloud without sounding like a report?

Send only the revised message, and say nothing of the check.
```

Why this kind: writers revise poorly because they read their own text with their own
knowledge; a step that changes the stance (a cold reader, one pass) is the remedy the
plain-language field uses, and a critique-and-rewrite loop improved model output by
about 20 percent across seven tasks (Madaan and others 2023, on older models). It costs output tokens and time on every reply, which the trial
should count. The risk is a model that narrates the check, or that revises toward
shorter and denser.

## Guard E: A Spoken Frame

```text
Tell it, don't file it. Picture the person stopping at your desk to ask how it's going. You'd answer in a breath: what happened and what it means for them. Then you'd fill in the why, one thing leading to the next, in ordinary words and with their names for their things. You wouldn't read out a list, stress every third word or recite an id, and you'd stop once they had it. Write down what you would say, in full sentences, and tidy only the grammar.
```

Why this kind: a conversational style improved retention and transfer in a meta-analysis
of instructional texts, and speech forces what the page lets a writer skip: a listener
can't see bullets, bold or ids, so the relations between things have to be said. The risk
is chattiness, and a loss of the exact figures a report needs.

## The Variant: Two Worked Examples

Each variant is its base guard followed by this block. The lead-in line changes with the
guard so it reads naturally: "The rules applied twice:" for A, "The same news written for
that reader, twice:" for B, "Two more, each shown before and after:" for C, "Two drafts
and what the check made of them:" for D, and "Filed, then told, twice:" for E.

```text
<example>
Before:
**Status:** QEST-1F3A phase 2 ✅. Root cause: stale lease (option B above). Fix in `lease.rs`; 14/14 green. Remaining: (1) backfill, (2) alerting; non-blocking. Needs: nothing.

After:
The nightly sync is working again. It had been failing because a lease left behind by a crashed run was never given up, so every later run waited on it until it timed out. A run now gives up its lease when it dies, and all 14 of the sync's tests pass. Two smaller things are left, and neither holds anything up: last week's missed rows still need copying across, and nothing yet warns us if this happens again. Nothing needs you.
</example>

<example>
Before:
Needs you: should I go with approach A or B for the cache? Let me know your thoughts!

After:
Needs you: whether search results may be up to an hour old.
Led to it: the search page takes two seconds to load, and nearly all of that goes on working out results that rarely change.
Holds up: the speed fix. Everything else carries on.
Options: yes, and the page loads in about a fifth of a second, but a new listing can take an hour to show up; no, and it stays as slow as it is today.
I'd choose: yes.
</example>
```

## The Maker's Own Guard

Anthropic's guide for Claude Fable 5.2 gives this text for final reports and handoffs, and
says that in its testing on agentic tasks it "made final reports less dense and reduced
the number of semicolons" and shortened sentences on workflow tasks. It is a rules guard
with a described reader in its first sentence, at about 190 words. Run it as written, as
the reference arm.

```text
# Communicating clearly
Write for an intelligent but low-context reader. The person reading has not seen your tool calls, your reasoning or the files you opened, and may be switching in from other work. Messages should generally be self-contained: the reader should understand what you mean without having to dig for other context. Put the key points in the first few sentences. Practice progressive disclosure in your sentence order, and do not use undefined references and ideas in line 1 that won't make sense until the reader reaches line 12.

Use plain words, and write in clear, understandable full sentences. Do not use a term or abbreviation that you made up during the work. Say what the thing is in a way any reader would understand. Write mostly in the style of ASD-STE100 Simplified Technical English: short sentences, one idea per sentence, active voice, and consistently using the same word for the same thing. Use a paragraph of flowing prose where ideas connect, and keep bullets for lists of separate items. Leave out unnecessary details unless the reader asks and practice concision, but do ensure that your messages have the key context. Aim to make your user-facing text as human-readable and clear as possible.
```

Source: [Prompting Claude Fable 5.2, Make Reports Easy to Follow][1]. The same family of
guides gives a one-line instruction for the opposite fault in Claude Opus 5, whose replies
run long: "lead with the outcome: your first sentence should answer 'what happened' or
'what did you find,' with supporting detail after it for readers who want it" ([Prompting
Claude Opus 5][2]).

[1]: https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-2
[2]: https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5
