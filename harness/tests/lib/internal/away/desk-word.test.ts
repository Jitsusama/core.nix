/**
 * The person's word that they are back, pressed at the desk: the
 * machine's word and the mark beside it turn to here as a session's
 * word turns them, a cloud machine and a run from no desk are refused,
 * and each ending says one line of its own and a status to act on.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	DESK_STATUS,
	DESK_WORD_HELP,
	deskAsked,
	saidBackAtTheDesk,
} from "../../../../lib/internal/away/desk-word.ts";
import {
	hereMarkPath,
	keepHereMark,
	publishMachineWord,
	readMachineWord,
} from "../../../../lib/internal/away/machine.ts";

let dir: string;
let word: string;

const LEFT = new Date("2026-12-12T09:00:00.000Z");
const PRESSED = new Date("2026-12-12T15:40:00.000Z");

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "desk-word-"));
	word = join(dir, "away", "machine.json");
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** The mark beside the word, as its file says it. */
const mark = (): string => readFileSync(hereMarkPath(word), "utf8");

/** A press with someone at the keys by the desktop's mark, on no cloud machine. */
const pressed = (
	desk: "someone" | "nobody" | "unmarked" | "untold" = "someone",
	marked?: number,
) =>
	saidBackAtTheDesk({
		now: PRESSED,
		word,
		room: false,
		desk,
		...(marked === undefined ? {} : { marked }),
	});

/** What the word keeps of a press, by what the desk's mark said. */
const by = (desk: string): string =>
	`said back by a press at the desk's shell, run by process ${process.ppid}, ${desk}`;

describe("a press at the desk that says the person is back", () => {
	it("turns the word and the mark to here, dated by the press", () => {
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);

		const answer = pressed();

		expect(answer).toEqual({
			status: 0,
			line: "marked here at 2026-12-12T15:40:00.000Z: the absence said at 2026-12-12T09:00:00.000Z is over for every session on this machine",
		});
		expect(readMachineWord(word)).toEqual({
			at: PRESSED.toISOString(),
			by: by("the desk's mark fresh"),
		});
		expect(mark()).toBe("here");
		expect(statSync(hereMarkPath(word)).mtimeMs).toBe(PRESSED.getTime());
	});

	it("says in the word's trace that the machine keeps no desk mark, where it keeps none", () => {
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);

		expect(pressed("unmarked").status).toBe(0);
		expect(readMachineWord(word)?.by).toBe(
			by("on a machine that keeps no desk mark"),
		);
	});

	it("leaves a word that says here as it stands, with its time", () => {
		publishMachineWord(undefined, LEFT, word, "said back in a session");

		const answer = pressed();

		expect(answer).toEqual({
			status: 0,
			line: "the mark already says here, since 2026-12-12T09:00:00.000Z",
		});
		expect(readMachineWord(word)).toEqual({
			at: LEFT.toISOString(),
			by: "said back in a session",
		});
		expect(statSync(hereMarkPath(word)).mtimeMs).toBe(LEFT.getTime());
	});

	it("puts right a mark that says away beside a word that says here, and leaves the word its time", () => {
		publishMachineWord(undefined, LEFT, word, "said back in a session");
		keepHereMark("away", hereMarkPath(word));

		const answer = pressed();

		expect(answer).toEqual({
			status: 0,
			line: "the mark already says here, since 2026-12-12T09:00:00.000Z",
		});
		expect(mark()).toBe("here");
		expect(readMachineWord(word)).toEqual({
			at: LEFT.toISOString(),
			by: "said back in a session",
		});
	});

	it("says a word that says here stands unmarked where its mark can't be put right, and leaves the word", () => {
		publishMachineWord(undefined, LEFT, word, "said back in a session");
		rmSync(hereMarkPath(word));
		mkdirSync(hereMarkPath(word));

		const answer = pressed();

		expect(answer).toEqual({
			status: 20,
			line: `the word at ${word} says here since 2026-12-12T09:00:00.000Z, but the mark beside it couldn't be made to say so: what follows the mark still holds what is theirs until that file can be written`,
		});
		expect(readMachineWord(word)?.at).toBe(LEFT.toISOString());
	});

	it("marks here on a machine that never kept a word, and says none stood there", () => {
		const answer = pressed();

		expect(answer).toEqual({
			status: 0,
			line: `marked here at 2026-12-12T15:40:00.000Z, for every session on this machine; no word stood at ${word} before`,
		});
		expect(mark()).toBe("here");
		expect(readMachineWord(word)?.at).toBe(PRESSED.toISOString());
	});

	it("writes anew a word that can't be read, and says so", () => {
		mkdirSync(join(dir, "away"));
		writeFileSync(word, '{"away": {"since"');

		const answer = pressed();

		expect(answer).toEqual({
			status: 0,
			line: `marked here at 2026-12-12T15:40:00.000Z, for every session on this machine; the word that stood at ${word} couldn't be read and is written anew`,
		});
		expect(readMachineWord(word)).toEqual({
			at: PRESSED.toISOString(),
			by: by("the desk's mark fresh"),
		});
		expect(mark()).toBe("here");
	});

	it("writes nothing on a cloud machine, says where the press works, and ends 21", () => {
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);

		const answer = saidBackAtTheDesk({
			now: PRESSED,
			word,
			room: true,
			desk: "someone",
		});

		expect(answer).toEqual({
			status: 21,
			line: "this is a cloud machine, which keeps no mark of its own and follows the one at the machine the person sits at: nothing run here says they are back, so press it there",
		});
		expect(readMachineWord(word)?.away).toEqual({ since: LEFT.toISOString() });
		expect(mark()).toBe("away");
	});

	it("marks here where the press was shown the leave that stands", () => {
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);

		expect(pressed("someone", LEFT.getTime()).status).toBe(0);
		expect(mark()).toBe("here");
	});

	it("marks here where the press was shown a later time than the mark's", () => {
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);

		expect(pressed("someone", LEFT.getTime() + 5000).status).toBe(0);
	});

	it("weighs the mark's time and not the word's, where the leave was said again", () => {
		const again = new Date(LEFT.getTime() + 3_600_000);
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);
		publishMachineWord({ since: LEFT.toISOString() }, again, word);

		expect(readMachineWord(word)?.at).toBe(again.toISOString());
		expect(statSync(hereMarkPath(word)).mtimeMs).toBe(LEFT.getTime());
		expect(pressed("someone", LEFT.getTime()).status).toBe(0);
	});

	it("marks nothing where a newer mark says away beside a word that can't be read, and ends 22", () => {
		mkdirSync(join(dir, "away"));
		writeFileSync(word, '{"away": {"since"');
		keepHereMark("away", hereMarkPath(word), { when: LEFT });

		expect(pressed("someone", LEFT.getTime() - 60_000).status).toBe(22);
		expect(mark()).toBe("away");
	});

	it("weighs when the word was said where the mark beside it says no leave", () => {
		const before = new Date(LEFT.getTime() - 3_600_000);
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);
		keepHereMark("here", hereMarkPath(word), { when: before });

		const answer = pressed("someone", LEFT.getTime() - 60_000);

		expect(answer).toEqual({
			status: 22,
			line: `nothing was marked: the word at ${word} says away and was said at 2026-12-12T09:00:00.000Z, after 2026-12-12T08:59:00.000Z, the time of the leave this press was shown, so that one stands: the press on a line that shows it says they are back`,
		});
		expect(pressed("someone", LEFT.getTime()).status).toBe(0);
	});

	it("marks here where the mark is dated under a second after the time the press was shown, as a time cut short is", () => {
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);

		expect(pressed("someone", LEFT.getTime() - 999).status).toBe(0);
	});

	it("marks nothing where the mark is dated after the leave the press was shown, whenever that absence began, and ends 22", () => {
		const began = new Date(LEFT.getTime() - 3_600_000).toISOString();
		publishMachineWord({ since: began }, LEFT, word);

		const answer = pressed("someone", LEFT.getTime() - 1000);

		expect(answer).toEqual({
			status: 22,
			line: `nothing was marked: the mark at ${hereMarkPath(word)} says away and is dated 2026-12-12T09:00:00.000Z, after 2026-12-12T08:59:59.000Z, the time of the leave this press was shown, so that one stands: the press on a line that shows it says they are back`,
		});
		expect(readMachineWord(word)?.away).toEqual({ since: began });
		expect(mark()).toBe("away");
	});

	it("marks here where no mark says when they left, as a press shown no leave does", () => {
		mkdirSync(join(dir, "away"));
		writeFileSync(
			word,
			JSON.stringify({ away: { since: "then" }, at: "then" }),
		);

		expect(pressed("someone", 0).status).toBe(0);
	});

	it("marks nothing where the desktop's mark says nobody is at the keys, and ends 23", () => {
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);

		const answer = pressed("nobody");

		expect(answer).toEqual({
			status: 23,
			line: "nothing was marked: the desktop's own mark says nobody has touched this machine's keys in ten minutes, and only a press from the desk says they are back. A line typed in a session on this machine, then its away tool, says it too",
		});
		expect(readMachineWord(word)).toEqual({
			away: { since: LEFT.toISOString() },
			at: LEFT.toISOString(),
		});
		expect(mark()).toBe("away");
	});

	it("marks nothing for a run told of no login's runtime folder", () => {
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);

		const answer = pressed("untold");

		expect(answer).toEqual({
			status: 20,
			line: "nothing was marked: this run was told of no login's runtime folder, where the desktop keeps its mark of someone at the keys, and only a press from the desk says they are back. A line typed in a session on this machine, then its away tool, says it too",
		});
		expect(readMachineWord(word)?.away).toEqual({ since: LEFT.toISOString() });
		expect(mark()).toBe("away");
	});

	it.skipIf(process.getuid?.() === 0)(
		"says the word couldn't be written, and what to look at, where its folder can't be written",
		() => {
			publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);
			chmodSync(join(dir, "away"), 0o500);
			try {
				const answer = pressed();

				expect(answer).toEqual({
					status: 20,
					line: `the word at ${word} couldn't be written, so nothing is marked and no session heard: see whether this login may write its folder, which a fenced command never may`,
				});
				expect(readMachineWord(word)?.away).toEqual({
					since: LEFT.toISOString(),
				});
				expect(mark()).toBe("away");
			} finally {
				chmodSync(join(dir, "away"), 0o700);
			}
		},
	);

	it("says every session is back and the mark is not, where the word was written and the mark couldn't be", () => {
		publishMachineWord({ since: LEFT.toISOString() }, LEFT, word);
		rmSync(hereMarkPath(word));
		mkdirSync(hereMarkPath(word));

		const answer = pressed();

		expect(answer).toEqual({
			status: 20,
			line: `the word was written at 2026-12-12T15:40:00.000Z, so every session on this machine is back, but the mark at ${hereMarkPath(word)} doesn't say here: a session's start puts it right, and until then what follows the mark still holds what is theirs`,
		});
		expect(readMachineWord(word)).toEqual({
			at: PRESSED.toISOString(),
			by: by("the desk's mark fresh"),
		});
	});

	it("says a time the word keeps on one line, and no more than forty of it", () => {
		mkdirSync(join(dir, "away"));
		writeFileSync(
			word,
			JSON.stringify({ away: null, at: `2026\nx${"9".repeat(80)}` }),
		);

		const answer = pressed();

		expect(answer).toEqual({
			status: 0,
			line: `the mark already says here, since 2026?x${"9".repeat(34)}`,
		});
	});
});

describe("what a run exits with", () => {
	it("has six statuses, and ends a press that marked nothing above node's own", () => {
		expect(DESK_STATUS).toEqual({
			marked: 0,
			unmarked: 20,
			askedWrongly: 2,
			noMarkHere: 21,
			newerLeave: 22,
			nobodyAtTheKeys: 23,
		});
		// Node keeps 1 to 13 for its own endings, and a signal's begin at 128.
		for (const status of Object.values(DESK_STATUS).filter((s) => s > 2)) {
			expect(status).toBeGreaterThan(13);
			expect(status).toBeLessThan(126);
		}
	});

	it("says in its help the statuses it ends on", () => {
		expect(DESK_WORD_HELP).toContain(
			"exits 0 once the mark reads here, 20 where",
		);
		expect(DESK_WORD_HELP).toContain("2 when asked wrongly, and 21 on a cloud");
		expect(DESK_WORD_HELP).toContain("22 where a leave newer than");
		expect(DESK_WORD_HELP).toContain("23 where nobody is at the keys");
		expect(DESK_WORD_HELP).toContain("press, never by itself");
	});
});

describe("what a run of the command is asked", () => {
	it("takes back, alone", () => {
		expect(deskAsked(["back"])).toEqual({ act: "back" });
	});

	it("says its help wherever it is asked for", () => {
		expect(deskAsked(["back", "--help"])).toEqual({ help: true });
	});

	it("takes with back the time of the leave the press was shown, a whole count of milliseconds", () => {
		expect(deskAsked(["back", "--marked", "1797066000000"])).toEqual({
			act: "back",
			marked: 1797066000000,
		});
	});

	it("refuses no act, another act, words after back and a time that is no whole count, naming the call", () => {
		for (const args of [
			[],
			["away"],
			["back", "now"],
			["back", "--marked"],
			["back", "--marked", "soon"],
			["back", "--marked", "12.5"],
			["back", "--marked", "1797066000000", "more"],
			["back", "--marked", "9".repeat(17)],
			["back", "--marked", "1797066000"],
			["back", "--since", "1797066000000"],
		]) {
			const asked = deskAsked(args);
			expect("wrong" in asked && asked.wrong).toContain("run `pi-here back`");
		}
	});

	it("says a count of seconds is none of milliseconds", () => {
		const asked = deskAsked(["back", "--marked", "1797066000"]);

		expect("wrong" in asked && asked.wrong).toContain(
			"thirteen digits or more, so no count of seconds",
		);
	});

	it("says back a word nobody knows whole on one line, and no more than forty of it", () => {
		const asked = deskAsked([`a\nb${"x".repeat(100)}`]);

		expect("wrong" in asked && asked.wrong).toMatch(
			/^"a\\nbx{37}" is no act of this command/,
		);
	});
});
