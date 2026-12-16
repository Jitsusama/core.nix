/**
 * An older log of a session lying directly in pi's store, put aside as
 * one in a folder beneath it is. A pi given the store as its session
 * folder keeps its logs there and opens one there before any beneath,
 * so a session begun so, carried away and carried back, whose log is
 * placed in the folder pi keeps for where it arrived, was begun again
 * on the copy it left: on 16 December 2026 three sessions on three
 * machines stood so, one 168 lines behind the log that came.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	HOLDS_MORE,
	olderLogsAside,
} from "../../../../lib/internal/carry/older-logs.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const SESSION = "01a19111-older";
const NAME = `2026-11-07_${SESSION}.jsonl`;
const NOW = Date.parse("2026-12-16T05:00:00.000Z");
/** What a log put aside at `NOW` is named with, after its own name. */
const ASIDE = ".aside-20261216T050000000Z";

/** A message's line, as pi writes one. */
const message = (text: string) =>
	JSON.stringify({
		type: "message",
		timestamp: "2026-11-07T09:00:00.000Z",
		message: { role: "user", content: text },
	});

/** A log of `session` at `path`, holding each of `said` as a message. */
function logAt(path: string, session = SESSION, ...said: string[]): string {
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(
		path,
		[
			JSON.stringify({ type: "session", id: session }),
			...said.map(message),
			"",
		].join("\n"),
	);
	return path;
}

/** Why a file named as the session's log and shut is said, as a pattern. */
const UNREAD =
	"it is named as a log of the session and couldn't be read \\(EACCES: .+\\), so whether it is one isn't known";
/** Why a name that can't be looked at is said, as a pattern. */
const UNLOOKED =
	"it couldn't be looked at \\(EACCES: .+\\), so whether it is, or holds, an older log of the session isn't known";
/** What is said of the place at `path` that couldn't be seen, and `why`. */
const saidOf = (path: string, why: string) =>
	expect.stringMatching(new RegExp(`^${path}: ${why}$`, "u"));

describe("an older log of a session lying directly in pi's store", () => {
	it("is put aside beside itself, as one in a folder beneath the store is", () => {
		const store = folder(made, "store");
		const placed = logAt(
			join(store, "--scratch--", NAME),
			SESSION,
			"one",
			"two",
		);
		const top = logAt(join(store, NAME), SESSION, "one");
		const beneath = logAt(
			join(store, "--home-src-app--", NAME),
			SESSION,
			"one",
		);

		const older = olderLogsAside(SESSION, placed, store, NOW);

		expect(older).toEqual({
			aside: [`${beneath}${ASIDE}`, `${top}${ASIDE}`],
			kept: [],
			unseen: [],
		});
		expect(
			readdirSync(store).filter((name) => name.endsWith(".jsonl")),
			"pi lists no log of it directly in the store",
		).toEqual([]);
	});

	it("is left, saying why, where it holds a message the log that came doesn't", () => {
		const store = folder(made, "store");
		const placed = logAt(join(store, "--scratch--", NAME), SESSION, "one");
		const top = logAt(join(store, NAME), SESSION, "one", "typed here");

		expect(olderLogsAside(SESSION, placed, store, NOW)).toEqual({
			aside: [],
			kept: [`${top}: ${HOLDS_MORE}`],
			unseen: [],
		});
	});

	it("is passed by where it is another session's, or under a name pi didn't give it", () => {
		const store = folder(made, "store");
		const placed = logAt(join(store, "--scratch--", NAME));
		const others = [
			logAt(join(store, "2026-11-07_other.jsonl"), "other"),
			// Named as this session's, and another's by what it holds.
			logAt(join(store, `2026-10-01_${SESSION}.jsonl`), "another"),
			logAt(join(store, "renamed-by-hand.jsonl")),
			logAt(join(store, `${NAME}.bak`)),
		];

		expect(olderLogsAside(SESSION, placed, store, NOW)).toEqual({
			aside: [],
			kept: [],
			unseen: [],
		});
		for (const other of others) {
			expect(existsSync(other), `${other} is left`).toBe(true);
		}
	});

	// A log placed directly in the store is in a folder pi reads whole,
	// so one of the session's beside it is in its way whatever its name.
	it("is taken by what it holds, whatever it is named, where the placed log lies there too", () => {
		const store = folder(made, "store");
		const placed = logAt(join(store, NAME), SESSION, "one", "two");
		const renamed = logAt(join(store, "renamed-by-hand.jsonl"), SESSION, "one");
		const others = logAt(join(store, "2026-11-07_other.jsonl"), "other");

		expect(olderLogsAside(SESSION, placed, store, NOW)).toEqual({
			aside: [`${renamed}${ASIDE}`],
			kept: [],
			unseen: [],
		});
		expect(existsSync(others), "another session's log there is left").toBe(
			true,
		);
		expect(existsSync(placed), "the placed one stands").toBe(true);
	});

	// A link is whoever made it's word of where a log lies, so it is no
	// log of the store's own and is never renamed.
	it("is passed by where it is a link to a log of the session, or no plain file", () => {
		const store = folder(made, "store");
		const placed = logAt(join(store, "--scratch--", NAME), SESSION, "one");
		const elsewhere = logAt(join(folder(made, "else"), NAME), SESSION, "one");
		symlinkSync(elsewhere, join(store, NAME));
		mkdirSync(join(store, `2026-10-01_${SESSION}.jsonl`));

		expect(olderLogsAside(SESSION, placed, store, NOW)).toEqual({
			aside: [],
			kept: [],
			unseen: [],
		});
		expect(readdirSync(store).sort()).toEqual(
			["--scratch--", `2026-10-01_${SESSION}.jsonl`, NAME].sort(),
		);
	});

	it.skipIf(process.getuid?.() === 0)(
		"is said once where it is named as the session's and couldn't be read",
		() => {
			const store = folder(made, "store");
			const placed = logAt(join(store, "--scratch--", NAME), SESSION, "one");
			const shut = logAt(join(store, NAME), SESSION, "one");
			const others = logAt(join(store, "2026-11-07_other.jsonl"), "other");
			chmodSync(shut, 0o000);
			chmodSync(others, 0o000);

			const older = olderLogsAside(SESSION, placed, store, NOW);

			expect(older.unseen).toEqual([saidOf(shut, UNREAD)]);
			expect([older.aside, older.kept]).toEqual([[], []]);
		},
	);

	// The store's top is looked at once for a file and a folder both.
	it.skipIf(process.getuid?.() === 0)(
		"says each name once where the store lists its names and lets none be looked at",
		() => {
			const store = folder(made, "store");
			const placed = logAt(join(folder(made, "placed"), NAME), SESSION, "one");
			const top = logAt(join(store, NAME), SESSION, "one");
			const beneath = join(store, "--b--");
			mkdirSync(beneath);
			chmodSync(store, 0o400);

			try {
				const older = olderLogsAside(SESSION, placed, store, NOW);

				expect(older.unseen).toEqual([
					saidOf(beneath, UNLOOKED),
					saidOf(top, UNLOOKED),
				]);
				expect([older.aside, older.kept]).toEqual([[], []]);
			} finally {
				// So the folder can be taken out whatever failed above.
				chmodSync(store, 0o700);
			}
		},
	);
});
