/**
 * What was kept for an ended cell's address reaches no other session:
 * one woken beside it answers to its own hypha and itself, and what
 * lies for the ended cell stays where the mesh keeps it.
 */
import { mkdirSync, readdirSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { LET_GO } from "../../../extensions/mesh-workflow/peer/let-go.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import {
	caughtUp,
	fixture,
	fromElsewhere,
	markedRead,
	onQuest,
	ownPresence,
	session,
	startSession,
} from "./support/mesh.ts";

/** The ended cell's hypha, and the session that extended it. */
const ENDED_HYPHA = "QEST-20261218-ZQ7K2M";
const ENDED_SESSION = "01a28a8e-d498-73c9-b6d9-0dc74e01fc64";
const own = sessionAddress(session);

/** What the ended cell was asked and told, at its address alone. */
const ASKED = "is the 2 GB scratch laid whole yet?";
const TOLD = "the throwaway is parked on the far machine";
const ORDERED = "end the throwaway and send its record";

/** The ended cell's hypha: its own session listed, this one named in its words. */
function endedCellBeside(): void {
	const dir = join(fixture.paths.quests, ENDED_HYPHA);
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, "README.md"),
		`---\nid: ${ENDED_HYPHA}\nkind: quest\nparent: null\nstatus: retired\npriority: someday\nrank: 1\nstarted: 2026-12-18\nupdated: 2026-12-18\nsessions:\n  - id: ${ENDED_SESSION}\n---\n# Clock one move\n\nParked by adding its session id on a line: \`${session}\`.\n`,
	);
}

/** This session's last presence, as a park left it, answering to `addresses`. */
function parkedAnsweringTo(addresses: readonly string[]): void {
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session,
		addresses: [...addresses],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		state: "parked",
		at: new Date().toISOString(),
	});
}

/** A question and a note put to the ended cell alone, and a steer left in its inbox. */
function keptForTheEndedCell(): { inbox: string; ids: string[] } {
	const steer = join(fixture.root, "steer");
	fixture.paths = { ...fixture.paths, steer };
	const inbox = inboxOf(steer, "ZQ7K2M");
	mkdirSync(inbox, { recursive: true });
	const name = join(inbox, `${Date.now() - 60_000}-0a10.json`);
	writeFileSync(
		`${name}.tmp`,
		JSON.stringify({
			at: new Date(Date.now() - 60_000).toISOString(),
			text: ORDERED,
			from: "WCJQSG",
		}),
	);
	renameSync(`${name}.tmp`, name);
	return {
		inbox,
		ids: [
			fromElsewhere({ intent: "question", to: ["@ZQ7K2M"], text: ASKED }).id,
			fromElsewhere({ intent: "fyi", to: ["@ZQ7K2M"], text: TOLD }).id,
		],
	};
}

/** Wake the session, and wait until it has heard what was put to its own hypha. */
async function wokenAndHeard() {
	fromElsewhere({ intent: "fyi", to: ["@7M6JKG"], text: "yours to hear" });
	const woken = await startSession({}, { isIdle: () => true });
	await vi.waitFor(() =>
		expect(JSON.stringify(woken.sent)).toContain("yours to hear"),
	);
	await caughtUp(woken.emit);
	return woken;
}

/** Everything the session was handed or told, as one text to search. */
const handed = (woken: Awaited<ReturnType<typeof startSession>>): string =>
	JSON.stringify([woken.sent, woken.said, woken.entries]);

describe("a parked session woken beside an ended cell's inbox", () => {
	// 18 December: a session parked for three hours woke answering to a
	// hypha another cell had extended and ended under, and was handed a
	// question and two notes put to that cell alone.
	it("is handed nothing kept for the ended cell, and answers to its own alone", async () => {
		onQuest();
		endedCellBeside();
		parkedAnsweringTo(["7M6JKG", own]);
		const kept = keptForTheEndedCell();

		const woken = await wokenAndHeard();

		expect(ownPresence()?.addresses).toEqual(["7M6JKG", own]);
		for (const words of [ASKED, TOLD, ORDERED]) {
			expect(handed(woken), words).not.toContain(words);
		}
		expect(readdirSync(kept.inbox), "its steer lies unclaimed").toHaveLength(1);
		expect(markedRead("ZQ7K2M"), "its lines are unread").toBeUndefined();
	});

	it("leaves what was kept where the mesh keeps it, each line whole", async () => {
		onQuest();
		endedCellBeside();
		parkedAnsweringTo(["7M6JKG", own]);
		const kept = keptForTheEndedCell();

		await wokenAndHeard();

		const messages = readdirSync(join(fixture.paths.mesh, "messages"));
		for (const id of kept.ids) expect(messages).toContain(`${id}.json`);
	});
});

describe("a session that answered to an ended cell's address before", () => {
	it("lets it go at its next start, takes no turn on what lies there and logs the count alone", async () => {
		onQuest();
		endedCellBeside();
		parkedAnsweringTo(["7M6JKG", "ZQ7K2M", own]);
		const kept = keptForTheEndedCell();

		const woken = await wokenAndHeard();

		expect(ownPresence()?.addresses).toEqual(["7M6JKG", own]);
		await vi.waitFor(() =>
			expect(woken.entries.filter((one) => one.type === LET_GO)).toEqual([
				{ type: LET_GO, data: { addresses: ["ZQ7K2M"], lines: 3 } },
			]),
		);
		for (const words of [ASKED, TOLD, ORDERED]) {
			expect(handed(woken), words).not.toContain(words);
		}
		expect(readdirSync(kept.inbox), "its steer lies unclaimed").toHaveLength(1);
		expect(markedRead("ZQ7K2M"), "its lines are unread").toBeUndefined();
	});

	it("logs a count of none where nothing lies there", async () => {
		onQuest();
		endedCellBeside();
		parkedAnsweringTo(["7M6JKG", "ZQ7K2M", own]);

		const woken = await wokenAndHeard();

		await vi.waitFor(() =>
			expect(woken.entries.filter((one) => one.type === LET_GO)).toEqual([
				{ type: LET_GO, data: { addresses: ["ZQ7K2M"], lines: 0 } },
			]),
		);
	});
});
