/**
 * Say the person is back at this machine, as the desk's shell runs it
 * at their press:
 *
 *     node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *         <install>/scripts/pi-here.ts back [--marked MILLISECONDS]
 *
 * The machine's mark says whether the person is there, and turns to
 * `here` only on their word. Back at the keys and working outside pi
 * they say it in no session, so the shell shows the mark says away and
 * runs this when they press that line (lib/internal/away/desk-word.ts
 * says why keys alone end nothing). It writes the machine's word as a
 * session's away tool does, so every session ends its absence.
 *
 * One line is said: on stdout what was marked, on stderr why it
 * wasn't. It exits 0 once the mark reads here, 20 where it doesn't,
 * which the line explains, 2 when asked wrongly, and 21 on a cloud
 * machine, which keeps no mark: a shell never offers the press there.
 * With `--marked`, the time the leave its line showed was said at, it
 * exits 22 where a newer leave stands. It exits 23 where nobody is at
 * the keys by the desktop's mark, the one refusal a key there ends.
 * Node's own 1 (a throw, a file it can't parse or can't find) is no
 * word of the door's: that run failed, and pressing again is safe.
 * `--help` says this on stdout.
 */

import {
	DESK_STATUS,
	DESK_WORD_HELP,
	deskAsked,
	saidBackAtTheDesk,
} from "../lib/internal/away/desk-word.ts";

const asked = deskAsked(process.argv.slice(2));
if ("help" in asked) {
	process.stdout.write(DESK_WORD_HELP);
} else if ("wrong" in asked) {
	process.stderr.write(`pi-here: ${asked.wrong}\n`);
	process.exitCode = DESK_STATUS.askedWrongly;
} else {
	const answer = saidBackAtTheDesk({ marked: asked.marked });
	const marked = answer.status === DESK_STATUS.marked;
	(marked ? process.stdout : process.stderr).write(`pi-here: ${answer.line}\n`);
	process.exitCode = answer.status;
}
