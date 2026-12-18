/**
 * A hypha a cell asked for, one of whose sessions kept its log on
 * another machine, closes on the one word that machine says of the
 * lines the person typed to that session, and stays open where no
 * word is believed.
 *
 * Such a session's log can't be read here, and what can't be read
 * stayed open with no row: the close was to be asked on the machine
 * that keeps the log. A hypha whose two sessions kept their logs on
 * two machines was then refused on both, each naming the other (18
 * December). So each machine says beside the README what its own logs
 * hold, never a line's words (lib/internal/quest/sessions/lines-said.ts).
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { thisMachine } from "../../../../lib/internal/machine/machine.ts";
import { sessionsDir } from "../../../../lib/internal/paths.ts";
import {
	linesSaidPath,
	sayLine,
} from "../../../../lib/internal/quest/sessions/lines-said.ts";
import type { LineWord } from "../../../../lib/internal/session/line-unanswered.ts";
import { sessionFileName } from "../../../../lib/internal/session/rollover.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { refused, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** Another session on the hypha, whose log this machine keeps. */
const ANOTHER = "0e9a51c2-77aa-4c1d-9d3e-5b6f2a1c8e04";

/** A line the person writes. */
const THEIRS = "and mend the far gate too";

aHomeEachCase("far-word-");

/** The folder each case keeps its hyphae under, made and removed for it. */
const scratch = scratchFolder("far-word-hyphae-");

let root: string;

beforeEach(() => {
	root = scratch();
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	vi.unstubAllEnvs();
});

/**
 * A hypha whose record names a cell as its asker, made and loaded in
 * a session whose own log holds no line of the person's: its close,
 * the row it raised and the hypha's README.
 */
async function aCellsHypha() {
	const { state, act, row } = theirSession(root, [], true);
	const made = succeeded(await act({ action: "create", title: "Calm Water" }));
	const readme = (made.details as { path: string }).path;
	writeFileSync(
		readme,
		readFileSync(readme, "utf8").replace(/^id: /mu, "asker: CELL42\nid: "),
	);
	const retire = () =>
		act({
			action: "retire",
			id: state.questId ?? "",
			reason: "no longer wanted",
		});
	return { state, row, readme, retire };
}

/** What a session's reply said, as a log's line that is no user's. */
type Replied = { readonly replied: string };

/**
 * Keep on this machine a log of the session {@link ANOTHER} holding
 * `lines`, each its user's or a finished reply of its own.
 */
function logged(lines: readonly (string | Replied)[]) {
	const at = new Date(1_796_763_809_000);
	const path = join(sessionsDir(), sessionFileName(ANOTHER, at));
	const entries = lines.map((content, index) => ({
		type: "message",
		id: `m${index}`,
		timestamp: new Date(at.getTime() + index * 1000).toISOString(),
		parentId: index === 0 ? null : `m${index - 1}`,
		message:
			typeof content === "string"
				? { role: "user", content, timestamp: index }
				: {
						role: "assistant",
						stopReason: "stop",
						content: [{ type: "text", text: content.replied }],
						timestamp: index,
					},
	}));
	const opening = { type: "session", version: 3, id: ANOTHER, cwd: root };
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(
		path,
		[opening, ...entries].map((entry) => `${JSON.stringify(entry)}\n`).join(""),
	);
}

describe("a cell's hypha with a session whose log another machine keeps", () => {
	/** A second session another machine keeps the log of. */
	const FAR = "1f0b62d3-88bb-4d2e-8e4f-6c7a3b2d9f15";

	/** A listing of the session `id` by the process `instance` on `machine`. */
	const listing = (machine: string, instance: string, id: string) => ({
		id,
		status: "detached",
		instanceId: instance,
		process: {
			hostId: machine,
			pid: 2,
			startToken: "Fri Dec 18 05:46:18 2026",
		},
	});

	/**
	 * Have osprey list the session `id` of the hypha of `readme`, and
	 * say `word` of the newest line the person typed in it, where it
	 * says one.
	 */
	function keptOnOsprey(readme: string, word?: LineWord, id: string = FAR) {
		const dir = dirname(readme);
		mkdirSync(join(dir, "attachments"), { recursive: true });
		writeFileSync(
			join(dir, "attachments", "sessions-from-osprey.json"),
			JSON.stringify({ sessions: [listing("osprey", "p1", id)], gone: [] }),
		);
		if (word === undefined) return;
		const since = "2026-12-18T05:46:18.000Z";
		sayLine(dir, { id, instance: "p1", word, since }, "osprey");
	}

	it("retires on the session's word where that machine says their newest line there had its reply", async () => {
		const { state, readme, retire } = await aCellsHypha();
		keptOnOsprey(readme, "answered");

		succeeded(await retire());

		expect(state.questStatus).toBe("retired");
	});

	it("retires on the session's word where that machine says they typed nothing to it", async () => {
		const { state, readme, retire } = await aCellsHypha();
		keptOnOsprey(readme, "never");

		succeeded(await retire());

		expect(state.questStatus).toBe("retired");
	});

	it("is held on a row where that machine says their newest line there has no finished reply", async () => {
		const { row, readme, retire } = await aCellsHypha();
		keptOnOsprey(readme, "unanswered");

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.asked).toContain("got no finished reply");
	});

	it("stays open with no row where that machine says no word, and names it as the one to ask", async () => {
		const { row, readme, retire } = await aCellsHypha();
		keptOnOsprey(readme);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		const told = refused(held).guidance;
		expect(told).toContain("may have written in a session");
		expect(told).toContain(
			"Ask a cell on osprey, which lists that session, to regress it there by its id",
		);
		expect(row(), "a row was raised on a maybe").toBeUndefined();
	});

	// The first of the two asks that close such a hypha: refused here,
	// it leaves what this machine's logs say for the close asked there.
	it("says beside the record what the log of a detached session here held, though it is refused", async () => {
		const { readme, retire } = await aCellsHypha();
		const here = listing(thisMachine(), "p7", ANOTHER);
		const kept = readFileSync(readme, "utf8");
		writeFileSync(
			readme,
			kept.replace(
				/^sessions:(?: \[\])?\n/mu,
				`sessions:\n  - id: ${here.id}\n    status: detached\n    instanceId: p7\n    process:\n      hostId: ${here.process.hostId}\n      pid: 2\n      startToken: "${here.process.startToken}"\n`,
			),
		);
		logged([THEIRS, { replied: "The far gate is mended." }]);
		keptOnOsprey(readme);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		const said = JSON.parse(
			readFileSync(linesSaidPath(dirname(readme)), "utf8"),
		);
		expect(said.lines).toEqual([
			{ id: ANOTHER, instance: "p7", word: "answered" },
		]);
	});
});
