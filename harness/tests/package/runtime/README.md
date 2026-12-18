# Rules a Running Session Keeps

State and processes while the package runs: session state is keyed by
session rather than held for the process, a turn's end has one listener,
a reviewer's run gets one grace to flush, one way to be stopped, and
a journal bound on disk, every clock, pace and bound has its row in
one table, every ask's take names what became of its answer, and
every handler of a session's shutdown says what it does where the
session is frozen in place of quitting.

`session-state.ts` finds the sites the keyed-state test counts.
`session-state-waiting.txt` lists the sites still to be keyed, and only
shrinks; `session-state-exempt.txt` lists those that are process
infrastructure, with why.

`clocks.ts` reads the number each constant of the code says, a
module's by its syntax and a script's by its line, and weighs
the code against the table `every-clock-has-its-row.test.ts` holds it
to, a row a file under `data/clocks/`. The one array the table began
as, `data/clocks.json`, is read no more and fails where it stands
again. `clocks-waiting.txt` lists the constants named like a clock
that have no row yet. A line that no longer waits fails; a line added
is a reviewer's to refuse. A line may say a file's folder in place of
the file, for the one file whose name this folder may not say, and
then stands for one constant.

`shutdowns.ts` finds each file of the package's code that hears a
session's shutdown, by the event's name said as a string, and weighs
them against the table `every-shutdown-says-its-freeze.test.ts` holds
them to, a row a file under `data/shutdowns/`: a room's node may
freeze a parked session where it stands and end it frozen, when no
handler runs, so each says whether its work is done before the
freeze, at the thaw, or is harmless to skip. A handler with no row
fails, as does a row whose file hears none.
