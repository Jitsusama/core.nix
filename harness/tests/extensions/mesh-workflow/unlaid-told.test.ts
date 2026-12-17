/**
 * The one telling at the bound: on a worker machine, a session whose
 * row for the person's say is still unmarked two minutes after it was
 * written is told so once, in a line that starts its turn, since
 * nothing else wakes a session at rest there. The bound is the same
 * whether or not the machine was ever sent the word `laid` for
 * another row, and a word that comes later tells nothing.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	createWaits,
	type WaitsOn,
} from "../../../extensions/mesh-workflow/peer/waits.ts";
import type { Waiting } from "../../../extensions/mesh-workflow/wait.ts";
import { addWaiting, type WaitingItem } from "../../../lib/mesh/waiting.ts";
import { takeLaid, UNLAID_AFTER_MS } from "../../../lib/mesh/waiting-laid.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-unlaid";
const QUEST = "QEST-20261021-7M6JKG";
const ROW = "ends-unfinished-a1b2c3";
/** When the row was written, as its saying's number holds it. */
const WRITTEN = 1_797_192_000_000;
const DUE = WRITTEN + UNLAID_AFTER_MS;

let roots: string[] = [];
afterEach(() => {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** The row a session's own end wrote, `over` what it says. */
const row = (over: Partial<WaitingItem> = {}): WaitingItem => ({
	id: ROW,
	title: "A session means to stop with your ask unfinished",
	why: "The ferry timetable page you asked for is not live.",
	minutes: 2,
	window: null,
	quest: QUEST,
	ready: true,
	doneWhen: { by: "person" },
	steps: ["Read what is not delivered"],
	owner: { session: SESSION, address: ADDRESS },
	said: WRITTEN,
	...over,
});

/** A session holding `held`, on a worker machine unless `home`. */
function sessionHolding(
	held: readonly WaitingItem[],
	{ home = false, idle = true } = {},
) {
	const folder = mkdtempSync(join(tmpdir(), "unlaid-told-"));
	roots.push(folder);
	for (const one of held) addWaiting(folder, one);
	const sent: { said: string; turn?: boolean; as?: string }[] = [];
	const waiting: Waiting = {
		folder,
		quest: () => QUEST,
		window: () => undefined,
		owner: () => ({ session: SESSION, address: ADDRESS }),
	};
	const m: WaitsOn = {
		settleWatch: undefined,
		waitClock: undefined,
		settleClock: undefined,
		turnAsked: false,
		waitCheckMs: 3_600_000,
		waiting,
		env: home ? {} : { MYCELIUM_WORKER_SOCKET: join(folder, "worker.sock") },
		pi: {
			sendMessage: (message, options) => {
				sent.push({
					said: String(message.content),
					...(options?.triggerTurn === undefined
						? {}
						: { turn: options.triggerTurn }),
					...(options?.deliverAs === undefined
						? {}
						: { as: options.deliverAs }),
				});
			},
		},
		ctx: { isIdle: () => idle },
		pausing: { paused: false },
		leasing: { lapsed: async () => [] },
		own: undefined,
		resumes: undefined,
	};
	return { folder, waiting, sent, waits: createWaits(m) };
}

describe("a row for the person's say on a worker machine the word laid has not come for", () => {
	it("is told to its session once, in a line that starts its turn, two minutes after it was written", async () => {
		const one = sessionHolding([row()]);

		await one.waits.tellUnlaid(DUE - 1);
		expect(one.sent, "inside its two minutes").toEqual([]);
		await one.waits.tellUnlaid(DUE);

		expect(one.sent.length, "one line").toBe(1);
		expect(one.sent[0]?.turn, "that starts its turn").toBe(true);
		expect(one.sent[0]?.said).toBe(
			`Not confirmed at the person's side two minutes on: their machine's to-do daemon has not said the word \`laid\` for the row ${ROW} this session wrote for their say, so nothing here can tell whether they can read it. Put it to them by this session's own road, once: end this reply on a \`Needs you:\` line (\`Blocked:\` while they are away) saying what is undelivered and what ending now would leave undone, offering that this session carry on or stay resting, and saying plainly that a word typed in this session can't end it. Where this session already wrote that line, it stands word for word: write no other. Nothing ends, and the row stands for their own answer.`,
		);

		await one.waits.tellUnlaid(DUE + 60_000);
		await one.waits.tellUnlaid(DUE + 3_600_000);
		expect(one.sent.length, "once for the row").toBe(1);
	});

	it("is told once more only for a later saying of the row", async () => {
		const one = sessionHolding([row()]);
		await one.waits.tellUnlaid(DUE);
		const anew = DUE + 600_000;
		addWaiting(one.folder, row({ said: anew }));

		await one.waits.tellUnlaid(anew + UNLAID_AFTER_MS - 1);
		expect(one.sent.length, "inside the later saying's two minutes").toBe(1);
		await one.waits.tellUnlaid(anew + UNLAID_AFTER_MS);
		await one.waits.tellUnlaid(anew + UNLAID_AFTER_MS + 60_000);

		expect(one.sent.length).toBe(2);
	});

	it("is handed over after the run under way where its session is at work", async () => {
		const one = sessionHolding([row()], { idle: false });

		await one.waits.tellUnlaid(DUE);

		expect(one.sent.map((line) => line.as)).toEqual(["followUp"]);
	});

	it("is told the same on a machine that was sent the word for another row, and nothing once its own word comes later", async () => {
		const one = sessionHolding([row()]);
		// Another item's word, which marks nothing of this row.
		takeLaid(one.waiting, { want: `to-do:${QUEST}:gone`, raised: 3 });

		await one.waits.tellUnlaid(DUE);
		expect(one.sent.length, "the same bound everywhere").toBe(1);
		const own = { want: `to-do:${QUEST}:${ROW}`, raised: WRITTEN };
		expect(takeLaid(one.waiting, own), "its word, late").toBe(true);
		await one.waits.tellUnlaid(DUE + 3_600_000);

		expect(one.sent.length, "nothing is told of the late word").toBe(1);
	});

	it.each([
		["a row marked laid", [row({ laid: WRITTEN })], {}],
		["an item mesh_wait wrote", [row({ id: "eero-login" })], {}],
		[
			"another session's row",
			[row({ owner: { session: "s-other", address: "D4E5F6" } })],
			{},
		],
		["a row at home, where the launcher reads it", [row()], { home: true }],
	])("tells nothing of %s", async (_, held, where) => {
		const one = sessionHolding(held, where);

		await one.waits.tellUnlaid(DUE + 3_600_000);

		expect(one.sent).toEqual([]);
	});
});
