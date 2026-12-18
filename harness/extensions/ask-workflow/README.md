# Ask Extension

A structured question tool the agent uses to gather input
during planning, investigation or any workflow that needs
clarification.

## How It Works

The agent calls the `ask` tool with one or more questions,
each with predefined options. You pick from the options or
type a free-form response. When there are multiple questions,
they're navigated via a tab bar.

The tool loads on demand: a session reads one line of it in the
index of tools that load on demand, and `tool_search` declares it
when the agent has a question to put.

A question can name a `recommended` option. You see it marked
as recommended. While you are away (see
[away-workflow](../away-workflow/)) nothing is asked: the
recommendation is taken, or the agent is told to decide from the
evidence and say what it chose, and every answer is listed for
you when you are back.

A single question left unanswered a few seconds says its choices
on the session's want, so the launcher's Needs You can show them
and answer it where you are: what you pick or type there is taken
as if picked or typed here (the mesh workflow's `answer` steer).
Several questions at once say only their words, so they are
answered in the window.

A single question can also be cleared from there, with no answer
at all. Its want says it clears, and a clearing given at a window
of yours, as the machine's node vouches, takes the question off
the screen: the agent is told you cleared it, that it is no yes
and no no, to take no recommendation and to go on by a road that
does not need the answer. A clearing the node vouched no window
for changes nothing, and the question stands.

A session its host bound with no screen of pi's has no window of
pi's to answer in. There a single question is said at once, its
words whole beside its choices, for the window that reads the
session from its machine's node to draw, and what you pick or
type there is taken the same way. Several questions at once are
not said yet, and the agent is told to ask them one at a time.
A gate is not said yet either: one that waits on your yes there is
refused in words that say the session could not ask, and the agent
is told to say in its reply what waits on you, which you read in
that window.

A question never holds its session for long. Left unanswered
five minutes, or asked while your screen is locked or you are
away from it, it parks: it comes off the screen, goes on your
look list in the launcher, and the agent is told it was parked
unanswered, so it carries on with what doesn't depend on it. A
short question keeps its words and up to four short choices
there; what you pick comes back to the session as a message.
Otherwise the look opens the session's window, where you answer
in your own words. A parked question takes no recommendation:
only away mode decides for you.

Whether you're there is read from the shell's files in the
runtime folder: `quickshell-locked` saying `locked`, or
`quickshell-away` saying `away` (ten minutes with no input and
nothing keeping the screen awake). With neither, a question parks
only on the five minutes. The reasoning is in `parking.ts`.

A session its node says was started as a rehearsal
(`lib/internal/session/rehearsal.ts`) parks nothing. Its question
stands the five minutes whatever those files say of you, then comes
down, on no look list, and the agent is told a rehearsal's asks
reach no person.

Any skill or extension can rely on this tool being available.
