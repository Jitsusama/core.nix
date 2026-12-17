/**
 * A compaction that falls due at a run's last turn: the run settles
 * whole, and the compaction is asked once pi rests.
 *
 * On 17 December a reply that ended `Needs you: nothing` took no row
 * back for 15 minutes 46 seconds: the workflow asked pi to compact one
 * millisecond after that reply, pi stopped a run that had nothing left,
 * and every listener of the settle read a run somebody had stopped.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ASKED_ENTRY } from "../../../lib/compaction/resume.ts";
import { endTurn } from "../../support/turn-end.ts";
import * as rig from "./trigger-rig.ts";

const completeSimple = vi.fn();
vi.mock("@earendil-works/pi-ai/compat", () => ({ completeSimple }));

const { default: compactionWorkflow } = await import(
	"../../../extensions/compaction-workflow/index.ts"
);

type AtTheEdge = Awaited<ReturnType<typeof rig.toTheEdge>>;

/** How long after a settle the workflow looks whether pi rests. */
const SETTLES_MS = 500;

/** A reply that ended by itself and called no tool. */
const whole = { stopReason: "stop" };

/** pi's word that a reply ended. */
const said = (reply: object) => ({ message: { role: "assistant", ...reply } });

/**
 * A run of one turn as pi 1.5.2 ends it: `agent_end` comes while the run
 * still counts as under way, where pi's `compact` opens by stopping it;
 * the settle then says whether anything did, and the session rests.
 */
async function runEnds({ fire, state, ctx }: AtTheEdge, reply: object = whole) {
	let stopped = false;
	const compact = ctx.compact;
	ctx.compact = (options) => {
		stopped = true;
		return compact(options);
	};
	await fire("agent_start", {}, ctx);
	await fire("message_end", said(reply), ctx);
	await fire("agent_end", { messages: [] }, ctx);
	ctx.compact = compact;
	state.idle = true;
	await fire("agent_settled", { aborted: stopped }, ctx);
	return { aborted: stopped };
}

beforeEach(() => {
	completeSimple.mockReset();
	vi.stubEnv("PI_CACHE_RETENTION", "short");
	vi.stubEnv("PI_COMPACTION_CEILING_TOKENS", undefined);
});

afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
});

describe("a compaction due at a run's last turn", () => {
	it("lets the run settle whole, then compacts once pi rests", async () => {
		const at = await rig.toTheEdge(compactionWorkflow, false);
		vi.useFakeTimers();

		const settled = await runEnds(at);

		expect(settled.aborted, "pi stopped a run with nothing left").toBe(false);
		expect(at.state.compactions).toHaveLength(0);
		vi.advanceTimersByTime(SETTLES_MS);
		expect(at.state.compactions).toHaveLength(1);
		const asks = at.entries.filter((entry) => entry.type === ASKED_ENTRY);
		expect(asks.map((entry) => entry.data)).toEqual([
			expect.objectContaining({ resume: false }),
		]);
	});

	it("applies a summary written ahead the same way", async () => {
		completeSimple.mockResolvedValue({
			stopReason: "stop",
			content: [{ type: "text", text: "## Goal" }],
			usage: {},
		});
		const at = await rig.toTheEdge(compactionWorkflow, true);
		await endTurn(at.fire, rig.ranTools, at.ctx);
		await vi.waitFor(() => expect(completeSimple).toHaveBeenCalled());
		await new Promise((r) => setTimeout(r, 0));
		vi.useFakeTimers();

		const settled = await runEnds(at);

		expect(settled.aborted, "pi stopped a run with nothing left").toBe(false);
		vi.advanceTimersByTime(SETTLES_MS);
		expect(at.state.compactions).toHaveLength(1);
	});

	it("leaves it to the run a prompt begins as the first settles", async () => {
		const at = await rig.toTheEdge(compactionWorkflow, false);
		vi.useFakeTimers();
		await runEnds(at);

		await at.fire("input", { text: "go on" }, at.ctx);
		at.state.idle = false;
		vi.advanceTimersByTime(SETTLES_MS);
		expect(at.state.compactions, "asked under a run begun").toHaveLength(0);

		// That run's own turn finds it due again, and asks as a turn does.
		await endTurn(at.fire, rig.ranTools, at.ctx);
		expect(at.state.compactions).toHaveLength(1);
	});

	it("asks nothing while pi is busy with a run a message began", async () => {
		const at = await rig.toTheEdge(compactionWorkflow, false);
		vi.useFakeTimers();
		await runEnds(at);

		at.state.idle = false;
		vi.advanceTimersByTime(SETTLES_MS);
		at.state.idle = true;
		vi.advanceTimersByTime(60_000);

		expect(at.state.compactions).toHaveLength(0);
	});

	it("drops it for a run that went on past that turn and was stopped", async () => {
		const at = await rig.toTheEdge(compactionWorkflow, false);
		vi.useFakeTimers();
		const { fire, state, ctx } = at;
		await fire("agent_start", {}, ctx);
		await fire("message_end", said(whole), ctx);
		await fire("agent_end", { messages: [] }, ctx);

		// pi goes on for words queued at the run's end, and Escape ends that.
		const settled = await runEnds(at, { stopReason: "aborted" });

		vi.advanceTimersByTime(SETTLES_MS);
		expect(settled.aborted, "a compaction was asked under it").toBe(false);
		expect(state.compactions).toHaveLength(0);
	});
});
