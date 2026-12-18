/**
 * What an ordered carry that stands asks of its session's background
 * commands: a new one that would hold the session is not begun and is
 * told why, one that only waits is, and the order is looked at as the
 * session's last such command ends. The cases over a whole session
 * wait out no tick of its looks' clock, which comes once a minute.
 */

import { afterEach, describe, expect, it } from "vitest";
import {
	barredByOrder,
	lookOnceFree,
} from "../../../extensions/mesh-workflow/peer/order-bars.ts";
import { REFUSAL_ENTRY } from "../../../extensions/mesh-workflow/peer/refusal-kept.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { until } from "../../support/until.ts";
import { ownBoard } from "./support/mesh.ts";
import {
	refusedFor as refusedOff,
	viewedAndSeated,
	viewedGone,
} from "./support/viewed.ts";

const QUEST = "QEST-20261217-0RD3RB";

/** An order kept for the session, a node's unless `by` says whose. */
const stands = (by = "node@kestrel") => ({
	to: "osprey",
	by,
	until: new Date("2026-12-17T12:00:00.000Z"),
});

const BUILD = { command: "pnpm check", background: true };

describe("a bash call asked of the background", () => {
	it("is not begun while an ordered carry stands, and is told until when, why and what to do instead", () => {
		expect(barredByOrder(stands(), "s-1", BUILD)).toBe(
			"A carry to osprey that the mycelium node on kestrel chose stands for this session until 2026-12-17T12:00:00.000Z, and it goes once nothing holds it here. A new background command would hold it, so this one was not started. Run it in the foreground where it is short, or start it once this session has landed on osprey.",
		);
	});

	it("is told it asked the carry itself where it did", () => {
		const own = { ...stands("WCJQSG"), itself: true as const };
		expect(barredByOrder(own, "s-1", BUILD)).toMatch(
			/^A carry to osprey it asked of itself stands for this session until /,
		);
	});

	it.each([
		[
			"only to wait",
			{ command: "sleep 600; tail -5 out.log", background: true },
		],
		[
			"only to wait until a file says a run ended",
			{
				command: "while ! grep -q rc= out.log; do sleep 10; done",
				background: true,
			},
		],
	])("is begun %s, though an order stands", (_, input) => {
		expect(barredByOrder(stands(), "s-1", input)).toBeUndefined();
	});

	it("is begun where no order stands", () => {
		expect(barredByOrder(undefined, "s-1", BUILD)).toBeUndefined();
	});
});

describe("a bash call not asked of the background", () => {
	it.each([
		["one that says nothing of it", { command: "pnpm check" }],
		["one that says no", { command: "pnpm check", background: false }],
	])("is begun though an order stands: %s", (_, input) => {
		expect(barredByOrder(stands(), "s-1", input)).toBeUndefined();
	});
});

describe("an order that stands, as a background command ends", () => {
	/** An ordering that counts its looks, with `kept` standing or none. */
	const ordering = (kept: boolean) => {
		const looks = { count: 0 };
		return {
			looks,
			stands: () => (kept ? stands() : undefined),
			look: async () => {
				looks.count += 1;
			},
		};
	};

	it("is looked at once no call of the session holds heavy work", () => {
		const one = ordering(true);

		lookOnceFree(() => one, { held: () => [] })();

		expect(one.looks.count).toBe(1);
	});

	it("is left to the clock while another call still holds some", () => {
		const one = ordering(true);

		lookOnceFree(() => one, { held: () => [["2", "background j8"]] })();

		expect(one.looks.count).toBe(0);
	});

	it("is not looked at where none stands", () => {
		const one = ordering(false);

		lookOnceFree(() => one, { held: () => [] })();

		expect(one.looks.count).toBe(0);
	});
});

/** What bash answers a call it hands to the background as `job`. */
const handedOff = (job: string) =>
	`Running as background command ${job}. Its result will arrive as a message of its own when it ends.`;

/** What a session is refused a carry for while commands of its own are out. */
const LEASED = "heavy on background j7";

const refusedFor = () => refusedOff(QUEST);

afterEach(() => viewedGone(QUEST));

/**
 * A session no window views, with a job host to hand its commands to,
 * two scripts of its own out in the background as j7 and j8, each
 * claiming heavy work as any script nothing reads does, and its node's
 * order refused for them: standing for an hour where `kept`, spent by
 * the refusal where not.
 */
async function orderedOverCommands(kept: boolean) {
	const one = await viewedAndSeated(QUEST);
	one.window.open = false;
	one.on("jobs:ask:v1", (answer) => (answer as (host: object) => void)({}));
	for (const [call, job] of [
		["1", "j7"],
		["2", "j8"],
	]) {
		await one.fire("tool_call", {
			toolName: "bash",
			toolCallId: call,
			input: { command: `bash /srv/skiff/${job}.sh`, background: true },
		});
		await one.fire("tool_result", {
			toolCallId: call,
			content: [{ type: "text", text: handedOff(job ?? "") }],
		});
	}
	// On the board before it is ordered, where the order reads them.
	await until("both commands' leases", () => ownBoard().length === 2);
	const node = `node@${thisMachine()}`;
	one.steered({
		act: "ordered-carry",
		why: "this machine is being emptied",
		by: node,
		from: node,
		...(kept
			? { standsUntil: new Date(Date.now() + 3_600_000).toISOString() }
			: {}),
	});
	await until(
		"its carry to be refused for its commands",
		() => refusedFor()?.includes(LEASED) === true,
		10_000,
	);
	// Kept in its log after the file its node reads, as it is judged.
	await until("its refusal to be kept in its log", () =>
		one.entries.some(({ type }) => type === REFUSAL_ENTRY),
	);
	if (kept) {
		await until("its order to stand", () =>
			one.told.some((text) => text.includes("stands through this refusal")),
		);
	}
	/** Whether the order was taken up again since: gone, or refused anew. */
	const takenAgain = () =>
		one.told.some((text) => text.includes("Carried to")) ||
		refusedFor()?.includes(LEASED) === false;
	/** The background command `job`, handed off by `call`, ends. */
	const ends = (call: string, job: string) =>
		one.emit("jobs:finished:v1", {
			jobId: job,
			kind: "shell",
			toolCallId: call,
			failed: false,
		});
	/** What a bash call numbered `call` is answered as it is called. */
	const called = (call: string, command: string) =>
		one.fire("tool_call", {
			toolName: "bash",
			toolCallId: call,
			input: { command, background: true },
		});
	return { ...one, takenAgain, ends, called };
}

// Given 30 s, so one that hangs says so soon.
describe("a session ordered to carry over commands of its own", () => {
	it("begins no new background command while its order stands, and begins one that only waits", async () => {
		const one = await orderedOverCommands(true);

		expect(await one.called("3", "pnpm test")).toEqual({
			block: true,
			reason: expect.stringContaining(
				"A new background command would hold it, so this one was not started.",
			),
		});
		expect(await one.called("4", "sleep 600")).toBeUndefined();
	}, 30_000);

	it("begins one that would run in place, under a script's call", async () => {
		const one = await orderedOverCommands(true);

		expect(await one.called("5/1", "pnpm test")).toBeUndefined();
	}, 30_000);

	it("begins one where its order was spent by the refusal", async () => {
		const one = await orderedOverCommands(false);

		expect(await one.called("3", "pnpm test")).toBeUndefined();
	}, 30_000);

	it("is taken up again as its last command ends, before its clock ticks", async () => {
		const one = await orderedOverCommands(true);

		one.ends("1", "j7");
		one.ends("2", "j8");

		await until("its order to be taken up again", one.takenAgain, 10_000);
	}, 30_000);
});
