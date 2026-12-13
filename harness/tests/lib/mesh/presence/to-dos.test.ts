/**
 * A session's to-dos in its presence: said at once when they change,
 * read back by whoever reads presences, its loaded quest's alone, and
 * by no session that ended, whose list would stand as it last was.
 */
import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	// Read to tell a file written again from one left as it was.
	statSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import { createPresences } from "../../../../lib/mesh/presence.ts";
import type { WaitingItem } from "../../../../lib/mesh/waiting.ts";
import { session, surroundingsAt } from "./support/presences.ts";

const QUEST = "QEST-20261025-QCXZEB";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-to-dos-"));
	// This session has the quest loaded, as its record says.
	mkdirSync(join(root, "sessions"), { recursive: true });
	writeFileSync(
		join(root, "sessions", `${session}.json`),
		JSON.stringify({ quest: QUEST }),
	);
	mkdirSync(join(root, "quests", QUEST), { recursive: true });
	writeFileSync(
		join(root, "quests", QUEST, "README.md"),
		`---\nid: ${QUEST}\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-25\nupdated: 2026-10-25\n---\n# ${QUEST}\n`,
	);
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** An item this session raised, as its quest's file keeps it. */
function item(over: Partial<WaitingItem> = {}): WaitingItem {
	return {
		id: "eero-login",
		title: "Log in to eero",
		why: "Only he has the account",
		minutes: 2,
		window: null,
		quest: QUEST,
		ready: true,
		doneWhen: { by: "person" },
		owner: { session, address: "QCXZEB" },
		said: 1,
		...over,
	};
}

describe("a session's to-dos in its presence", () => {
	it("are said at once, read back by another reader, and gone once none waits", () => {
		const peer = localPeer(surroundingsAt(root));
		// Read as another process would, from the file.
		const read = () => createPresences(join(root, "presence")).of(session);
		expect(read()).not.toHaveProperty("toDos");

		peer.setToDos([item(), item({ id: "router-look", ready: false })]);
		const said = read()?.toDos;
		peer.setToDos([
			item({ said: 2 }),
			item({ id: "misfiled", quest: "QEST-20261021-5GV2AH" }),
		]);
		const again = read()?.toDos;
		peer.setToDos([]);

		expect(said?.map((one) => [one.id, one.ready, one.said, one.done])).toEqual(
			[
				["eero-login", true, 1, "person"],
				["router-look", false, 1, "person"],
			],
		);
		expect(
			again?.map((one) => [one.id, one.said]),
			"none of a quest it has not loaded",
		).toEqual([["eero-login", 2]]);
		expect(read()).not.toHaveProperty("toDos");
	});

	it("are written once where the same are said again, as a clock does each minute", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setToDos([item()]);
		const file = join(root, "presence", `${session}.json`);
		const before = statSync(file, { bigint: true });

		peer.setToDos([item()]);
		peer.setToDos([item()]);

		const after = statSync(file, { bigint: true });
		expect(after.mtimeNs).toBe(before.mtimeNs);
		expect(after.ino, "nor replaced").toBe(before.ino);
	});

	it("are said by no session that ended: its list would stand as it last was", () => {
		const at = surroundingsAt(root);
		const peer = localPeer(at);
		peer.setToDos([item()]);

		peer.end();

		const ended = at.presences.of(session);
		expect(ended?.ended, "it ended for good").toBeTypeOf("string");
		expect(ended).not.toHaveProperty("toDos");
	});

	it("ring no bell: a to-do said so is no want, and the session reads as it did", () => {
		const at = surroundingsAt(root);
		const peer = localPeer(at);
		const before = at.presences.of(session)?.state;

		peer.setToDos([item()]);

		expect(at.presences.of(session)).not.toHaveProperty("wants");
		expect(at.presences.of(session)?.state).toBe(before);
	});
});
