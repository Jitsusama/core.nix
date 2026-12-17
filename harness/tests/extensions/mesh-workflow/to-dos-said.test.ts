/**
 * What a session has waiting on its person, said in its presence: as
 * it raises, says again and settles an item, as it starts on what it
 * raised before, and at each tick of its looks' clock.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	addWaiting,
	waitingFile,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";
import {
	agreed,
	dir,
	node,
	useStandInNode,
} from "../../support/worker-node.ts";
import {
	QUEST,
	TO_DO,
	telling,
	useAsksClock,
	waiting,
} from "./support/asks.ts";
import { noNode, onQuest, ownPresence, session } from "./support/mesh.ts";

useStandInNode();
useAsksClock();
afterEach(() => {
	vi.restoreAllMocks();
});

/** The item the fixture's to-do makes, as another writer would keep it. */
const kept = (id: string, owner = session) => ({
	...TO_DO,
	id,
	doneWhen: { by: "person" } as const,
	window: null,
	quest: QUEST,
	ready: true,
	owner: { session: owner, address: "7M6JKG" },
});

/** The ids its presence says, with how often each was said. */
const said = () => ownPresence()?.toDos?.map((one) => [one.id, one.said]);

describe("what a session has waiting on its person, in its presence", () => {
	it("is said as it is raised, under a number that only grows, and gone as it settles", async () => {
		onQuest();
		const { raise } = await telling();
		expect(ownPresence()).not.toHaveProperty("toDos");

		await raise(TO_DO);
		const first = ownPresence()?.toDos;
		await raise({ ...TO_DO, title: "Log in to eero again" });
		const again = ownPresence()?.toDos;
		await raise({ id: TO_DO.id, done: true });
		const settled = ownPresence();
		// A saying's number is its time: the next shares no millisecond.
		await new Promise((resolve) => setTimeout(resolve, 2));
		await raise(TO_DO);
		const numbers = [first, again, ownPresence()?.toDos].map(
			(list) => list?.[0]?.said ?? 0,
		);

		expect(first).toMatchObject([
			{
				quest: QUEST,
				id: TO_DO.id,
				title: TO_DO.title,
				why: TO_DO.why,
				minutes: 2,
				ready: true,
				steps: TO_DO.steps,
				done: "person",
			},
		]);
		expect(again).toMatchObject([{ title: "Log in to eero again" }]);
		expect(settled).not.toHaveProperty("toDos");
		expect(numbers[0]).toBeGreaterThan(0);
		expect(numbers[1]).toBeGreaterThan(numbers[0] ?? 0);
		expect(
			numbers[2],
			"raised again once settled, it is no earlier saying",
		).toBeGreaterThan(numbers[1] ?? 0);
	});

	it("keeps the number in the quest's file, where a far answer's is held against it", async () => {
		onQuest();
		const { raise } = await telling();

		const at = Date.parse("2026-12-13T20:00:00.000Z");
		// The clock held still, for this case alone.
		vi.useFakeTimers({ toFake: ["Date"], now: at });

		await raise(TO_DO);
		await raise(TO_DO);

		expect(
			waitingOf(waiting(), QUEST).map((one) => one.said),
			"one past the last while the clock stands still",
		).toEqual([at + 1]);
		expect(said()).toEqual([[TO_DO.id, at + 1]]);
	});

	it("is said as a session starts on what it raised before and what one that ended left, and none another holds", async () => {
		onQuest();
		addWaiting(waiting(), { ...kept("its-own"), said: 4 });
		addWaiting(waiting(), kept("another's", "session-elsewhere"));
		const left = kept("left-behind", "session-ended");
		addWaiting(waiting(), {
			...left,
			owner: { ...left.owner, state: "ended" },
		});
		// A file is whatever was written to it: an item in this quest's
		// that names another quest is said under neither.
		const file = waitingFile(waiting(), QUEST);
		const held = JSON.parse(readFileSync(file, "utf8"));
		held.items.push({ ...kept("misfiled"), quest: "QEST-20261021-5GV2AH" });
		writeFileSync(file, JSON.stringify(held));

		await telling();

		expect(said()).toEqual([
			["its-own", 4],
			["left-behind", 0],
		]);
	});

	it("follows the file at each tick of the clock: what settled goes, what it took up comes", async () => {
		onQuest();
		const { raise } = await telling();
		await raise(TO_DO);
		addWaiting(waiting(), kept("laid-since"));
		const ids = () => said()?.map(([id]) => id);
		expect(ids(), "nothing told it of the file yet").toEqual([TO_DO.id]);

		await vi.advanceTimersByTimeAsync(60_000);
		const taken = ids();
		addWaiting(waiting(), kept(TO_DO.id, "session-elsewhere"));
		await vi.advanceTimersByTimeAsync(60_000);

		expect(taken).toEqual([TO_DO.id, "laid-since"]);
		expect(said(), "one another session now holds is that one's").toEqual([
			["laid-since", 0],
		]);
		// A file that can't be read says nothing new: what was said stands.
		writeFileSync(waitingFile(waiting(), QUEST), "{");
		await vi.advanceTimersByTimeAsync(60_000);
		expect(said(), "nor does a torn file say none waits").toEqual([
			["laid-since", 0],
		]);
	});

	// The person's own machine judges, of a signal, only its own boot,
	// switch and sign-in, and only for an item that names it.
	it("keeps nothing on a worker machine for a signal no machine would hear for it", async () => {
		onQuest();
		await node(agreed());
		vi.spyOn(process, "getuid").mockReturnValue((process.getuid?.() ?? 0) + 1);
		const { raise } = await telling({
			...noNode(),
			MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock"),
		});
		const waits = (signal: string, machine?: string) =>
			raise({ ...TO_DO, doneWhen: { signal }, machine });

		for (const signal of ["file:/tmp/flag", "device:key", "signin:eero"]) {
			expect(await waits(signal, "osprey"), signal).toMatch(
				/^Nothing was kept: nothing hears .* for an item raised on this machine/,
			);
		}
		for (const signal of ["boot", "switch"]) {
			expect(await waits(signal), signal).toMatch(
				/^Nothing was kept: .* names no machine/,
			);
		}
		expect(
			await raise({
				...TO_DO,
				doneWhen: { by: "person" },
				readyWhen: { signal: "file:/tmp/flag" },
			}),
			"what it waits for before he can do it, too",
		).toMatch(/^Nothing was kept: /);
		expect(waitingOf(waiting(), QUEST), "none of them kept").toEqual([]);

		// A switch to a commit is its own session's to hear, of any machine
		// the person works at or of the one it names.
		for (const machine of [undefined, "osprey"]) {
			expect(await waits("switch:0123abc", machine), machine).toMatch(
				/^Wrote eero-login on this machine .* this session asks its node /s,
			);
			await raise({ id: TO_DO.id, done: true });
		}

		// Written, and never said kept where nothing confirms it.
		expect(await waits("boot", "osprey")).toMatch(
			/^Wrote eero-login on this machine /,
		);
		expect(await raise({ id: TO_DO.id, done: true })).toMatch(
			/no longer waits/,
		);
	});
});
