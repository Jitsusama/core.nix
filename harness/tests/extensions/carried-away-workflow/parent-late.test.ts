/**
 * A session that came on a rolled log has the whole log that follows
 * it laid as its pi starts it here, where that log has landed by
 * then, and else as a run of it begins: between two machines no
 * pace holds apart, the whole log lands a moment after the arrival
 * placed the rolled one, so a session that then takes no run kept
 * the machine it left holding the only whole log until it took one.
 */
import { afterEach, describe, expect, it } from "vitest";
import { SESSION } from "../../lib/internal/carry/support/arriving.ts";
import { removeAll } from "../../lib/internal/carry/support/machines.ts";
import {
	CAME,
	rolledArrivals,
} from "../../lib/internal/carry/support/rolled-arrival.ts";
import { context, loaded, putBack, start } from "./support/pi.ts";

const made: string[] = [];
afterEach(() => {
	putBack();
	removeAll(made);
});

const { carriedRolled, arrived } = rolledArrivals(made);

/**
 * The session arrived on its rolled log, its whole log yet to land,
 * in a pi that keeps which sessions it asked a laying for.
 */
async function cameOnRolled() {
	const { from } = await carriedRolled();
	const { placed, store, lands, workspaces } = await arrived(from, true);
	const asked: string[] = [];
	const handlers = loaded({
		workspaces,
		sessions: store,
		now: CAME,
		lays: async (session) => {
			asked.push(session);
		},
	});
	const { ctx } = context("tui", placed, [], SESSION);
	const begins = () =>
		handlers.get("before_agent_start")?.({ messageType: "user" }, ctx);
	return { asked, lands, begins, starts: () => start(handlers, ctx) };
}

describe("a session that came on a rolled log, its whole log following", () => {
	it("has the whole log's laying asked as its pi starts it, where it has landed by then, and no more at a run", async () => {
		const { asked, lands, begins, starts } = await cameOnRolled();
		lands();

		await starts();

		expect(asked, "asked at the start, before any run").toEqual([SESSION]);
		await begins();
		expect(asked, "a run that begins asks nothing more").toEqual([SESSION]);
	});

	it("has it asked as a run begins, where it landed after the pi started the session", async () => {
		const { asked, lands, begins, starts } = await cameOnRolled();

		await starts();
		expect(asked, "nothing is asked before it lands").toEqual([]);
		lands();
		await begins();

		expect(asked).toEqual([SESSION]);
	});
});
