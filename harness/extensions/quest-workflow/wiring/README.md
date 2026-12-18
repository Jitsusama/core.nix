# Wiring

What the hypha workflow registers with pi and the events it answers,
one file per reason to change. `../index.ts` builds the state and calls
each in turn, so it reads as the extension's table of contents.

- `parameters.ts`: the hypha tool's arguments and what each means to
  each action.
- `tool.ts`: the hypha tool as pi sees it: its guidelines, how a call
  runs and answers, and how its call and result are drawn.
- `renames.ts`: what a call that says an older word is taken as: an
  action, an argument or a hypha's long-kept name, each given the word
  the tool says now.
- `commands.ts`: the `/quest` and `/quest-resume` slash commands.
- `calls.ts`: the guards each tool call is held to, and the hypha
  records, pointers and desktop lists it leaves behind.
- `turns.ts`: what's kept current turn by turn: the plan's progress for
  away-workflow, the loaded hypha's slice and the budget.
- `session.ts`: a session's life on its hypha, from its start's
  loading, recording and hint to its shutdown's stamps and release,
  and the same stamps and release before its room's node freezes it
  at a park, with its start's settling and record at the thaw.
- `scoreboard.ts`: the loaded hypha's line on screen, and the row
  under it for its purpose in a narrow window.
- `purpose-shown.ts`: what the hypha's cell is for, read from its
  README for that line.
- `on-top.ts`: what the person put on top, said to every session as a
  standing context.
- `mission-told.ts`: what the loaded hypha's cell is for and what ends
  it, or that the hypha states neither, said as a standing context.
