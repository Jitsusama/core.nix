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
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { until } from "../../support/until.ts";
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

describe("a bash call while an ordered carry stands", () => {
	it("is not begun in the background, and is told why and what to do instead", () => {
		expect(barredByOrder(stands(), "s-1", BUILD)).toBe(
			"A carry to osprey that the mycelium node on kestrel chose stands for this session, which goes once nothing holds it here, and a new background command would hold it: this one was not started. Run it in the foreground where it is short, or start it once this session has landed on osprey.",
		);
	});

	it("names who ordered it where an orchestrator did", () => {
		expect(barredByOrder(stands("WCJQSG"), "s-1", BUILD)).toMatch(
			/^An ordered carry to osprey by WCJQSG stands for this session, /,
		);
	});

	it.each([
		["in the foreground", { command: "pnpm check" }],
		[
			"in the foreground, said so",
			{ command: "pnpm check", background: false },
		],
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
	])("is begun %s", (_, input) => {
		expect(barredByOrder(stands(), "s-1", input)).toBeUndefined();
	});

	it("is begun where no order stands", () => {
		expect(barredByOrder(undefined, "s-1", BUILD)).toBeUndefined();
	});
});

describe("an order that stands, as heavy work is given up", () => {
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

	it("is looked at once no call of the session holds any", () => {
		const one = ordering(true);

		lookOnceFree(() => one, { held: () => [] })();

		expect(one.looks.count).toBe(1);
	});

	it("is left to the clock while another call still holds some", () => {
		const one = ordering(true);

		lookOnceFree(() => one, { held: () => [["2", "background j8"]] })();

		expect(one.looks.count).toBe(0);
	});

	it("asks nothing where no order stands", () => {
		const one = ordering(false);

		lookOnceFree(() => one, { held: () => [] })();
		lookOnceFree(() => undefined, { held: () => [] })();

		expect(one.looks.count).toBe(0);
	});
});

/** What bash answers a call it hands to the background as j7. */
const HANDED_OFF =
	"Running as background command j7. Its result will arrive as a message of its own when it ends.";

/** What a session is refused a carry for while its command j7 is out. */
const LEASED = "it holds a lease (heavy on background j7";

const refusedFor = () => refusedOff(QUEST);

afterEach(() => viewedGone(QUEST));

/**
 * A session no window views, a script of its own out in the background
 * as j7, which claims heavy work as any script nothing reads does, and
 * its node's order refused for it: standing for an hour where `kept`,
 * spent by the refusal where not.
 */
async function orderedOverCommand(kept: boolean) {
	const one = await viewedAndSeated(QUEST);
	one.window.open = false;
	await one.fire("tool_call", {
		toolName: "bash",
		toolCallId: "1",
		input: { command: "bash /srv/skiff/run.sh", background: true },
	});
	await one.fire("tool_result", {
		toolCallId: "1",
		content: [{ type: "text", text: HANDED_OFF }],
	});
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
		"its carry to be refused for its script",
		() => refusedFor()?.includes(LEASED) === true,
		10_000,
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
	return { ...one, takenAgain };
}

// Given 30 s, so one that hangs says so soon: a session first looks at
// its inbox three seconds after it starts, as it does for a person.
describe("a session whose ordered carry stands over a command of its own", () => {
	it("begins no new background command, and begins one that only waits", async () => {
		const one = await orderedOverCommand(true);

		const build = await one.fire("tool_call", {
			toolName: "bash",
			toolCallId: "2",
			input: { command: "pnpm test", background: true },
		});
		const wait = await one.fire("tool_call", {
			toolName: "bash",
			toolCallId: "3",
			input: { command: "sleep 600", background: true },
		});

		expect(build).toEqual({
			block: true,
			reason: expect.stringContaining(
				"a new background command would hold it: this one was not started.",
			),
		});
		expect(wait).toBeUndefined();
	}, 30_000);

	it("begins one where its order was spent by the refusal", async () => {
		const one = await orderedOverCommand(false);

		const build = await one.fire("tool_call", {
			toolName: "bash",
			toolCallId: "2",
			input: { command: "pnpm test", background: true },
		});

		expect(build).toBeUndefined();
	}, 30_000);

	it("is taken up again as its command ends, before its clock ticks", async () => {
		const one = await orderedOverCommand(true);

		one.emit("jobs:finished:v1", {
			jobId: "j7",
			kind: "shell",
			toolCallId: "1",
			failed: false,
		});

		await until("its order to be taken up again", one.takenAgain, 10_000);
	}, 30_000);
});
