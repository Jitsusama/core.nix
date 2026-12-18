/**
 * A hypha whose record names the person, made by a session on a
 * hypha, is read again at its close from the log of the session that
 * made it.
 *
 * Until 18 December a hypha said the person asked for it wherever a
 * line of theirs stood anywhere in its maker's log, and a record so
 * made keeps the word: a fenced session can't write the line that
 * corrects it. Four rows stood on their list that day, two at
 * 12:21Z, from sessions regressing a throwaway ramus a proof had made
 * in the middle of a run: its own session calling regress, and the
 * session that made it. So a close reads the making itself: made in
 * a run no line of theirs began or came into, it closes on its
 * session's word; made on their line, or its maker's log not here,
 * not whole or not to be read, it is held as it was.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { sessionsDir } from "../../../../lib/internal/paths.ts";
import { discoverQuests } from "../../../../lib/internal/quest/discovery/discovery.ts";
import {
	ROLLOVER_RECORD,
	sessionFileName,
} from "../../../../lib/internal/session/rollover.ts";
import { questAddress } from "../../../../lib/mesh/address.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, refused, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** Why a session says it closes a hypha with something open. */
const WHY = "the proof is over";

/** The session that made the hypha, where it is not the one that closes it. */
const MAKER = "0e9a51c2-77aa-4c1d-9d3e-5b6f2a1c8e04";

/** What the harness says to a session under its own header. */
const HARNESS_SAID = automatedText("background work is reporting", "j1");

aHomeEachCase("makers-log-");

/** The folder each case keeps its hyphae under, made and removed for it. */
const scratch = scratchFolder("makers-log-hyphae-");

let root: string;

beforeEach(() => {
	root = scratch();
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	vi.unstubAllEnvs();
});

/** A hypha as the call that made it answered: its id, its README and the words said. */
interface Made {
	readonly id: string;
	readonly path: string;
	readonly said: string;
}

/**
 * What pi keeps of the call that made the hypha `made`, in the log of
 * a session then on the hypha `on`.
 */
const making = (made: Made, on: string) => ({
	role: "toolResult",
	toolCallId: "call-made",
	toolName: "hypha",
	content: [{ type: "text", text: made.said }],
	details: { ok: true, id: made.id, path: made.path, questId: on },
	isError: false,
});

/** A line a log keeps as a user's. */
const typed = (content: string) => ({ role: "user", content });

/** A reply of a session's that ended its run. */
const REPLIED = {
	role: "assistant",
	stopReason: "stop",
	content: [{ type: "text", text: "It is so." }],
};

/** Have the README at `path` say the person asked for its hypha, as one made before did. */
const namesThePerson = (path: string) =>
	writeFileSync(
		path,
		readFileSync(path, "utf8").replace(/^asker: .*$/mu, "asker: person"),
	);

/** Have the README at `readme` list the session `id` among its hypha's. */
function alsoOn(readme: string, id: string) {
	const kept = readFileSync(readme, "utf8");
	const listed = kept.replace(
		/^sessions:(?: \[\])?\n/mu,
		`sessions:\n  - id: ${id}\n    status: detached\n`,
	);
	expect(listed, "the README lists no sessions to add one to").not.toBe(kept);
	writeFileSync(readme, listed);
}

/** Keep on this machine a log of the session `id` holding `entries`. */
function logged(entries: readonly object[], id: string = MAKER) {
	const path = join(
		sessionsDir(),
		sessionFileName(id, new Date(1_797_600_000_000)),
	);
	mkdirSync(dirname(path), { recursive: true });
	const lines = entries.map((entry, at) =>
		JSON.stringify(
			"customType" in entry
				? { type: "custom", id: `m${at}`, ...entry }
				: { type: "message", id: `m${at}`, message: entry },
		),
	);
	writeFileSync(
		path,
		`${JSON.stringify({ type: "session", version: 3, id, cwd: root })}\n${lines.join("\n")}\n`,
	);
}

/**
 * A session on a hypha the person asked for by a line they typed,
 * and a hypha it made under that one whose record names the person:
 * the verbs asked of the session, the row it raised, its log told
 * each entry it `keeps`, and the hypha it made with the README of
 * the one that leads it.
 */
async function aMadeHypha() {
	const { state, ctx, act, row } = theirSession(root, ["make it so"], true);
	const leads = succeeded(await act({ action: "create", title: "Calm Water" }))
		.details as { id: string; path: string };
	const answered = succeeded(
		await act({ action: "create", title: "A Proof", parent: leads.id }),
	);
	const made: Made = {
		...(answered.details as { id: string; path: string }),
		said: answered.message,
	};
	namesThePerson(made.path);
	const log = ctx.sessionManager as SessionManager;
	const keeps = (...entries: readonly object[]) => {
		for (const entry of entries) {
			log.appendMessage({
				...entry,
				timestamp: Date.now(),
			} as unknown as Parameters<SessionManager["appendMessage"]>[0]);
		}
	};
	const regress = () => act({ action: "retire", id: made.id, reason: WHY });
	const status = () =>
		discoverQuests(state.questsRoot).index.quests.get(made.id)?.doc.frontMatter
			.status;
	/** The id of the session that made it. */
	const here = ctx.sessionManager.getSessionId();
	return { row, keeps, regress, status, made, leads, here };
}

/** Another session, which no line of the person's stands in, with the hypha `id` loaded. */
async function itsOwnSession(id: string) {
	const { act, row } = theirSession(root, [], true);
	succeeded(await act({ action: "load", id }));
	return { row, regress: () => act({ action: "retire", id, reason: WHY }) };
}

describe("a hypha whose record names the person, made by a session on a hypha in a run no line of theirs began", () => {
	it("regresses on the word of the session that made it, raises no row and journals whose log it was read from", async () => {
		const { row, keeps, regress, status, made, leads, here } =
			await aMadeHypha();
		keeps(REPLIED, typed(HARNESS_SAID), making(made, leads.id));

		succeeded(await regress());

		expect(status()).toBe("retired");
		expect(row(), "a row was raised for the session's own").toBeUndefined();
		expect(journeyOf(dirname(made.path))).toContain(
			`Closed on its session's word as work of the hypha ${questAddress(leads.id)}: its record names the person, and the log of the session that made it, ${here}, shows it was made in a run no line of theirs began.`,
		);
	});

	it("regresses on the word of its own session, by the log of the session that made it, and raises no row", async () => {
		const { made, leads, status } = await aMadeHypha();
		alsoOn(leads.path, MAKER);
		logged([
			typed("make it so"),
			REPLIED,
			typed(HARNESS_SAID),
			making(made, leads.id),
		]);
		const { row, regress } = await itsOwnSession(made.id);

		succeeded(await regress());

		expect(status()).toBe("retired");
		expect(row(), "a row was raised for the session's own").toBeUndefined();
		expect(journeyOf(dirname(made.path))).toContain(
			`the log of the session that made it, ${MAKER}`,
		);
	});
});

describe("a hypha whose record names the person stays held for their word", () => {
	/** That the regress was held as theirs, on a row. */
	const held = (answer: Parameters<typeof refused>[0], row: () => unknown) => {
		expect(refused(answer).guidance).toContain(
			"The person asked for the hypha A Proof",
		);
		expect(row(), "no row was raised for theirs").toBeDefined();
	};

	it("where its maker's log shows it was made in a run a line of theirs began", async () => {
		const { row, keeps, regress, made, leads } = await aMadeHypha();
		keeps(making(made, leads.id));

		held(await regress(), row);
	});

	it("where no log this machine holds keeps its making", async () => {
		const { row, keeps, regress } = await aMadeHypha();
		keeps(REPLIED, typed(HARNESS_SAID));

		held(await regress(), row);
	});

	it("where the session that made it is listed and its log is not on this machine", async () => {
		const { made, leads } = await aMadeHypha();
		alsoOn(leads.path, MAKER);
		const { row, regress } = await itsOwnSession(made.id);

		held(await regress(), row);
	});

	it("where the session that made it was on no hypha as it did", async () => {
		const { row, keeps, regress, made } = await aMadeHypha();
		keeps(REPLIED, typed(HARNESS_SAID), making(made, made.id));

		held(await regress(), row);
	});

	it("where its maker's log rolled and holds nothing that ended a run before the making", async () => {
		const { made, leads } = await aMadeHypha();
		alsoOn(leads.path, MAKER);
		logged([
			{
				customType: ROLLOVER_RECORD,
				data: { parentSession: "older.jsonl", parentLeaf: "m9", carried: {} },
			},
			making(made, leads.id),
		]);
		const { row, regress } = await itsOwnSession(made.id);

		held(await regress(), row);
	});
});
