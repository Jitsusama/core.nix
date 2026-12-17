/**
 * The to-dos a session still holds, in its presence: the key of each
 * of its own, of any quest, that its waiting folder keeps unsettled,
 * said once it has read that folder and afresh as it ends, so a reader
 * that missed a settling learns of it from the session's last word.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer, type Surroundings } from "../../../../lib/mesh/peer.ts";
import { createPresences } from "../../../../lib/mesh/presence.ts";
import {
	addWaiting,
	settleWaiting,
	type WaitingItem,
	waitingFile,
} from "../../../../lib/mesh/waiting.ts";
import { session, surroundingsAt } from "./support/presences.ts";

const QUEST = "QEST-20261025-QCXZEB";
const OTHER_QUEST = "QEST-20261021-5GV2AH";

let root: string;
let folder: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-to-dos-held-"));
	folder = join(root, "waiting");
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

/** This session's surroundings, its waiting folder among them. */
const here = (): Surroundings => ({ ...surroundingsAt(root), waiting: folder });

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

/** Lay `one` in its quest's file and say this session's to-dos, as a raise does. */
function raise(peer: ReturnType<typeof localPeer>, one: WaitingItem): void {
	const held = addWaiting(folder, one);
	peer.setToDos(held.filter((each) => each.owner?.session === session));
}

/** This session's presence, read as another process would, from the file. */
const read = () => createPresences(join(root, "presence")).of(session);

describe("the to-dos a session still holds, as it ends", () => {
	it("names the one still standing, while its to-dos themselves are said no more", () => {
		const peer = localPeer(here());
		raise(peer, item());

		peer.end();

		const ended = read();
		expect(ended?.ended, "it ended for good").toBeTypeOf("string");
		expect(ended?.toDosHeld).toEqual([`${QUEST}:eero-login`]);
		expect(ended).not.toHaveProperty("toDos");
	});

	it("holds none where it settled its to-do and ended in one breath", () => {
		const peer = localPeer(here());
		raise(peer, item());

		// As mesh_end does on its way out: settled in the file, said, ended.
		peer.setToDos(settleWaiting(folder, QUEST, "eero-login"));
		peer.end();

		expect(read()?.toDosHeld).toEqual([]);
	});

	it("lacks an end hold the person's yes settled in the file, which the session never said again", () => {
		const peer = localPeer(here());
		raise(peer, item());
		raise(peer, item({ id: "ends-unfinished-qcxzeb", title: "End it?" }));

		// Another hand: his press, settled in the file by what took it.
		settleWaiting(folder, QUEST, "ends-unfinished-qcxzeb");
		peer.end();

		expect(read()?.toDosHeld).toEqual([`${QUEST}:eero-login`]);
	});

	it("names one of a quest other than the one it has loaded, and none another session raised", () => {
		const peer = localPeer(here());
		addWaiting(folder, item({ id: "router-look", quest: OTHER_QUEST }));
		addWaiting(
			folder,
			item({
				id: "theirs",
				quest: OTHER_QUEST,
				owner: { session: "another-session", address: "5GV2AH" },
			}),
		);
		raise(peer, item());

		peer.end();

		expect(read()?.toDosHeld, "in one order, whatever the folder's").toEqual([
			`${OTHER_QUEST}:router-look`,
			`${QUEST}:eero-login`,
		]);
	});

	it("says nothing of them where a file of its folder can't be read", () => {
		const peer = localPeer(here());
		raise(peer, item());
		writeFileSync(waitingFile(folder, OTHER_QUEST), "{ torn");

		peer.end();

		expect(read()?.ended).toBeTypeOf("string");
		expect(read()).not.toHaveProperty("toDosHeld");
	});

	it("says 64 held, and nothing of them at 65", () => {
		const peer = localPeer(here());
		for (let count = 0; count < 64; count += 1) {
			addWaiting(folder, item({ id: `one-${count}` }));
		}
		peer.setToDos([]);
		const full = read()?.toDosHeld;
		addWaiting(folder, item({ id: "one-too-many" }));

		peer.end();

		expect(full).toHaveLength(64);
		expect(read()?.ended).toBeTypeOf("string");
		expect(read()).not.toHaveProperty("toDosHeld");
	});

	it("says nothing of them where it was told no folder", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setToDos([item()]);

		peer.end();

		expect(read()?.ended).toBeTypeOf("string");
		expect(read()).not.toHaveProperty("toDosHeld");
	});
});

describe("the to-dos a session still holds, while it runs", () => {
	it("are said from its first presence: none held where no folder was ever made", () => {
		const peer = localPeer(here());
		const first = read()?.toDosHeld;

		raise(peer, item());

		expect(first, "read as the peer is made").toEqual([]);
		expect(read()?.toDosHeld).toEqual([`${QUEST}:eero-login`]);
		expect(read()?.ended).toBeUndefined();
	});

	it("are read anew by a peer made anew, whatever the last one said", () => {
		const at = here();
		const before = localPeer(at);
		raise(before, item());
		raise(before, item({ id: "router-look" }));
		const last = read()?.toDosHeld;
		// Settled by another hand while no peer of it read.
		settleWaiting(folder, QUEST, "router-look");

		// A reload in place: a new peer over the same presence.
		localPeer(at);

		expect(last).toEqual([`${QUEST}:eero-login`, `${QUEST}:router-look`]);
		expect(read()?.toDosHeld).toEqual([`${QUEST}:eero-login`]);
	});

	it("are read at a park, and stand as they were then: a parked peer reads nothing more and ends nothing", () => {
		const peer = localPeer(here());
		raise(peer, item());
		raise(peer, item({ id: "router-look" }));
		// Settled by another hand since it last said its to-dos.
		settleWaiting(folder, QUEST, "router-look");

		peer.park();
		settleWaiting(folder, QUEST, "eero-login");
		peer.end();

		const parked = read();
		expect(parked?.state).toBe("parked");
		expect(parked?.ended).toBeUndefined();
		expect(parked?.toDosHeld).toEqual([`${QUEST}:eero-login`]);
	});

	it("name none of a quest kept home, whose to-dos no presence says either", () => {
		mkdirSync(join(root, "quests", OTHER_QUEST), { recursive: true });
		writeFileSync(
			join(root, "quests", OTHER_QUEST, "README.md"),
			`---\nid: ${OTHER_QUEST}\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 2\nstarted: 2026-10-21\nupdated: 2026-10-21\ndocuments: home\n---\n# ${OTHER_QUEST}\n`,
		);
		const peer = localPeer(here());
		addWaiting(folder, item({ id: "router-look", quest: OTHER_QUEST }));
		raise(peer, item());
		const running = read()?.toDosHeld;

		peer.end();

		expect(running).toEqual([`${QUEST}:eero-login`]);
		expect(read()?.toDosHeld).toEqual([`${QUEST}:eero-login`]);
	});

	it("are read as said by a reader only whole: a list past 64, or with a key out of shape, says nothing", () => {
		const peer = localPeer(here());
		raise(peer, item());
		const file = join(root, "presence", `${session}.json`);
		const said = () => createPresences(join(root, "presence")).of(session);
		const written = JSON.stringify(said());
		const rewrite = (toDosHeld: unknown) =>
			writeFileSync(
				file,
				JSON.stringify({ ...JSON.parse(written), toDosHeld }),
			);

		rewrite(Array.from({ length: 65 }, (_, count) => `${QUEST}:one-${count}`));
		const tooMany = said();
		rewrite([`${QUEST}:eero-login`, 7]);
		const notAName = said();
		rewrite([`${QUEST}:eero\u0007login`]);
		const unshown = said();
		rewrite([` ${QUEST}:eero-login`]);
		const padded = said();
		rewrite([]);

		expect(tooMany).not.toHaveProperty("toDosHeld");
		expect(notAName).not.toHaveProperty("toDosHeld");
		expect(unshown).not.toHaveProperty("toDosHeld");
		expect(padded).not.toHaveProperty("toDosHeld");
		expect(said()?.toDosHeld).toEqual([]);
	});
});
