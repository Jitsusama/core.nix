/**
 * A session that came on without its scratch's archive has it laid
 * once it has landed, as a run of it begins, and a run is told what
 * its arrival's record then says: an arrival waits a minute for the
 * archive alone and nothing looked for it after, so a slow share's
 * archive lay beside its done file while the session worked on
 * without its notes. The laying is a program of its own, asked off
 * the pi's thread, which under a host is every conversation's.
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { arrivalRecordOf } from "../../../lib/internal/carry/arrival-record.ts";
import { PI_CARRY } from "../../../lib/internal/carry/ordered.ts";
import {
	LAID_LATE_TOLD,
	laysLate,
} from "../../../lib/internal/carry/scratch-late.ts";
import { takesLaid } from "../../../lib/internal/carry/scratch-taken.ts";
import { scratchLacksSaid } from "../../../lib/internal/carry/scratch-told.ts";
import { turnAway } from "../../../lib/internal/session/turned-away.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { giveSteer, inboxOf, readyOf } from "../../../lib/mesh/steer.ts";
import { FROM_MACHINE } from "../../../lib/mesh/steer-who.ts";
import { cameWithout } from "../../lib/internal/carry/support/came-without.ts";
import {
	context,
	folder,
	loaded,
	NOW,
	putBack,
	QUEST,
	SESSION,
	sent,
} from "./support/pi.ts";

afterEach(putBack);

/** The session come on without its archive a minute ago, in folders of its own. */
const cameOnWithout = () =>
	cameWithout({
		workspaces: folder("workspaces"),
		left: join(folder("left"), QUEST),
		held: folder("held"),
		session: SESSION,
		quest: QUEST,
		came: NOW - 60_000,
	});

/**
 * What stands in for `pi-carry lays` in a pi under test: the same
 * laying and then the same taking away, in this process, off no
 * room, with how often it was asked; it ends once `ends` does where
 * one is given.
 */
function laying(workspaces: string, ends?: Promise<void>) {
	const asked: string[] = [];
	const lays = async (session: string) => {
		asked.push(session);
		await ends;
		laysLate({ workspaces, session, now: NOW, room: false });
		takesLaid({ workspaces, session, now: NOW });
	};
	return { asked, lays };
}

/** What a run is given as it begins. */
interface Given {
	message: {
		customType: string;
		content: string;
		display: boolean;
		details: { late?: string };
	};
}

/** A run of the session beginning in `handlers`' pi: what the run is given. */
async function begins(handlers: ReturnType<typeof loaded>, ctx: unknown) {
	const handler = handlers.get("before_agent_start");
	if (handler === undefined) throw new Error("nothing hears a run begin");
	return (await handler({ messageType: "user" }, ctx)) as Given | undefined;
}

/** A turn of a run under way beginning in `handlers`' pi, after its first. */
async function goesOn(handlers: ReturnType<typeof loaded>, ctx: unknown) {
	const handler = handlers.get("turn_start");
	if (handler === undefined) throw new Error("nothing hears a turn begin");
	await handler({ turnIndex: 1, timestamp: NOW }, ctx);
}

/** What the session was steered, by the type of each. */
const steered = () =>
	sent.map(({ message, how }) => ({
		type: (message as Given["message"]).customType,
		how,
	}));

describe("a session that came on without its scratch's archive", () => {
	it("has it laid as the first run begins after it landed, and is told in that run, once", async () => {
		const one = await cameOnWithout();
		const { asked, lays } = laying(one.workspaces);
		const handlers = loaded({ workspaces: one.workspaces, lays });
		const { ctx } = context("tui");

		expect(
			await begins(handlers, ctx),
			"a run before it landed is given nothing",
		).toBeUndefined();
		expect(asked, "nothing is asked while it hasn't landed").toEqual([]);

		one.lands();
		const given = await begins(handlers, ctx);

		expect(given?.message.customType).toBe(LAID_LATE_TOLD);
		expect(given?.message.display, "it is shown").toBe(true);
		expect(given?.message.details).toEqual({
			late: new Date(NOW).toISOString(),
		});
		expect(given?.message.content).toContain(
			`wasn't laid as the session started here and was laid at ${new Date(NOW).toISOString()}: 1 file, 4 bytes, those that stood there the same among them.`,
		);
		expect(readFileSync(join(one.scratch, "labs/out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(
			await begins(handlers, ctx),
			"the next run is given nothing more",
		).toBeUndefined();
		expect(asked, "it is asked for once").toEqual([SESSION]);
	});

	it("holds a run's beginning no longer than it is given, tells that run its scratch is being laid, and the run after the laying ended what was", async () => {
		const one = await cameOnWithout();
		let ends: () => void = () => undefined;
		const ended = new Promise<void>((done) => {
			ends = done;
		});
		const { asked, lays } = laying(one.workspaces, ended);
		const handlers = loaded({ workspaces: one.workspaces, lays, lookMs: 5 });
		const { ctx } = context("tui");
		one.lands();

		const during = await begins(handlers, ctx);

		expect(during?.message.customType).toBe("carry-scratch-laying");
		expect(during?.message.display, "it is shown").toBe(true);
		expect(during?.message.details, "it names no late reading").toEqual({});
		expect(during?.message.content).toContain(
			"The archive of this session's scratch has landed and is being laid into it now, which this run wasn't held for: ",
		);
		expect(
			await begins(handlers, ctx),
			"the next is given nothing more, with the laying still under way",
		).toBeUndefined();

		ends();
		await ended;
		const given = await begins(handlers, ctx);

		expect(given?.message.content).toContain("1 file, 4 bytes, ");
		expect(asked, "it is asked for once, however many runs began").toEqual([
			SESSION,
		]);
	});

	it("has it laid inside a run that was under way as it landed, at the next turn that run begins, and steers the run of it then and once the laying ended", async () => {
		const one = await cameOnWithout();
		let ends: () => void = () => undefined;
		const ended = new Promise<void>((done) => {
			ends = done;
		});
		const { asked, lays } = laying(one.workspaces, ended);
		const handlers = loaded({ workspaces: one.workspaces, lays, lookMs: 5 });
		const { ctx } = context("tui");

		expect(
			await begins(handlers, ctx),
			"the run begins before it landed and is given nothing",
		).toBeUndefined();
		await goesOn(handlers, ctx);
		expect(asked, "a turn before it landed asks nothing").toEqual([]);
		expect(steered()).toEqual([]);

		one.lands();
		await goesOn(handlers, ctx);

		expect(asked, "the first turn after it landed asks for it").toEqual([
			SESSION,
		]);
		expect(steered(), "and the run is told it is being laid").toEqual([
			{ type: "carry-scratch-laying", how: { deliverAs: "steer" } },
		]);
		await goesOn(handlers, ctx);
		expect(
			steered(),
			"a turn with the laying still under way is told nothing more",
		).toHaveLength(1);

		ends();
		await ended;
		await goesOn(handlers, ctx);

		expect(steered()[1]).toEqual({
			type: LAID_LATE_TOLD,
			how: { deliverAs: "steer" },
		});
		const told = sent[1]?.message as Given["message"];
		expect(told.details).toEqual({ late: new Date(NOW).toISOString() });
		expect(told.content).toContain("1 file, 4 bytes, ");
		await goesOn(handlers, ctx);
		expect(
			await begins(handlers, ctx),
			"the next run is given nothing more",
		).toBeUndefined();
		expect(steered(), "nor is a later turn").toHaveLength(2);
		expect(asked, "it is asked for once").toEqual([SESSION]);
	});

	it("steers nothing at a turn in a pi that turned the session away", async () => {
		const one = await cameOnWithout();
		const { asked, lays } = laying(one.workspaces);
		const handlers = loaded({ workspaces: one.workspaces, lays });
		const { ctx } = context("tui");
		one.lands();
		turnAway(SESSION, "it runs on kestrel");

		await goesOn(handlers, ctx);

		expect(asked).toEqual([]);
		expect(steered()).toEqual([]);
	});

	it("is told by a pi that laid nothing, from the record, unless its log holds that telling", async () => {
		const one = await cameOnWithout();
		one.lands();
		laysLate({
			workspaces: one.workspaces,
			session: SESSION,
			now: NOW,
			room: false,
		});
		const late = new Date(NOW).toISOString();
		const { asked, lays } = laying(one.workspaces);

		const untold = await begins(
			loaded({ workspaces: one.workspaces, lays }),
			context("tui").ctx,
		);
		const told = await begins(
			loaded({ workspaces: one.workspaces, lays }),
			context("tui", undefined, [
				{
					type: "custom_message",
					customType: LAID_LATE_TOLD,
					details: { late },
				},
			]).ctx,
		);

		expect(untold?.message.details).toEqual({ late });
		expect(
			told,
			"a session whose log holds it is told no more",
		).toBeUndefined();
		expect(
			asked,
			"the first pi asks for the archive laid already, to be taken away, and the second finds none",
		).toEqual([SESSION]);
		expect(existsSync(one.archive), "the archive").toBe(false);
	});

	it("asks nothing in a pi that turned the session away, whose copy runs elsewhere", async () => {
		const one = await cameOnWithout();
		const { asked, lays } = laying(one.workspaces);
		const handlers = loaded({ workspaces: one.workspaces, lays });
		const { ctx } = context("tui");
		one.lands();
		turnAway(SESSION, "it runs on kestrel");

		expect(await begins(handlers, ctx)).toBeUndefined();
		expect(asked).toEqual([]);
		expect(existsSync(join(one.scratch, "labs/out.txt")), "a file laid").toBe(
			false,
		);
	});

	it("tells a run nothing where the session was turned away while its beginning was held", async () => {
		const one = await cameOnWithout();
		const lays = async (session: string) => {
			laysLate({
				workspaces: one.workspaces,
				session,
				now: NOW,
				room: false,
			});
			turnAway(SESSION, "it runs on kestrel");
		};
		const handlers = loaded({ workspaces: one.workspaces, lays });
		one.lands();

		expect(await begins(handlers, context("tui").ctx)).toBeUndefined();
	});

	it("gives a run nothing where no arrival of the session is recorded", async () => {
		const handlers = loaded({ workspaces: join(folder("none"), "missing") });
		const { ctx } = context("tui");

		expect(await begins(handlers, ctx)).toBeUndefined();
	});

	it("fails no run where its look throws, and where the laying it asked for does", async () => {
		const one = await cameOnWithout();
		one.lands();
		const { ctx } = context("tui");
		const unlooked = loaded({
			workspaces: one.workspaces,
			now: () => {
				throw new Error("no clock");
			},
		});
		const unlaid = loaded({
			workspaces: one.workspaces,
			lays: () => Promise.reject(new Error("no such program")),
		});

		expect(await begins(unlooked, ctx)).toBeUndefined();
		expect(await begins(unlaid, ctx)).toBeUndefined();
	});
});

/**
 * What the arrival of the session that came on at `scratch` steered
 * it of the archive still on its way, as it then wrote it into an
 * inbox under a folder of its own; answers that folder and the
 * steers that wait in the session's inbox by now.
 */
function steeredOfIt(scratch: string) {
	const steers = folder("steers");
	const record = arrivalRecordOf(scratch, SESSION);
	const { scratch: laid } = JSON.parse(readFileSync(record, "utf8"));
	giveSteer(steers, sessionAddress(SESSION), {
		text: scratchLacksSaid(SESSION, laid, "kestrel", record),
		from: FROM_MACHINE,
		by: PI_CARRY,
		at: new Date(NOW - 60_000).toISOString(),
	});
	const inbox = inboxOf(steers, sessionAddress(SESSION));
	const waits = () => readyOf(readdirSync(inbox));
	return { steers, waits };
}

describe("what its arrival steered such a session of the archive still on its way", () => {
	it("waits in its inbox while a run is told nothing, and is taken back as a run is told the archive was laid", async () => {
		const one = await cameOnWithout();
		const { steers, waits } = steeredOfIt(one.scratch);
		const { lays } = laying(one.workspaces);
		const handlers = loaded({ workspaces: one.workspaces, lays, steers });
		const { ctx } = context("tui");

		expect(await begins(handlers, ctx), "before it landed").toBeUndefined();
		expect(waits(), "what waits before it landed").toHaveLength(1);

		one.lands();
		const given = await begins(handlers, ctx);

		expect(given?.message.customType).toBe(LAID_LATE_TOLD);
		expect(waits(), "what waits once the run is told").toEqual([]);
	});

	it("waits on while a run is only told the laying is under way", async () => {
		const one = await cameOnWithout();
		const { steers, waits } = steeredOfIt(one.scratch);
		let ends: () => void = () => undefined;
		const ended = new Promise<void>((done) => {
			ends = done;
		});
		const { lays } = laying(one.workspaces, ended);
		const handlers = loaded({
			workspaces: one.workspaces,
			lays,
			steers,
			lookMs: 5,
		});
		const { ctx } = context("tui");
		one.lands();

		const during = await begins(handlers, ctx);

		expect(during?.message.customType).toBe("carry-scratch-laying");
		expect(waits(), "what waits while it is laid").toHaveLength(1);

		ends();
		await ended;
		await begins(handlers, ctx);

		expect(waits(), "what waits once the run is told").toEqual([]);
	});

	it("waits on in a pi that turned the session away, which tells a run nothing", async () => {
		const one = await cameOnWithout();
		const { steers, waits } = steeredOfIt(one.scratch);
		const { lays } = laying(one.workspaces);
		const handlers = loaded({ workspaces: one.workspaces, lays, steers });
		const { ctx } = context("tui");
		one.lands();
		turnAway(SESSION, "it runs on kestrel");

		expect(await begins(handlers, ctx)).toBeUndefined();
		await goesOn(handlers, ctx);

		expect(waits(), "what waits for the pi its copy runs in").toHaveLength(1);
	});

	it("is taken back as a turn of a run under way is steered that it was laid", async () => {
		const one = await cameOnWithout();
		const { steers, waits } = steeredOfIt(one.scratch);
		const { lays } = laying(one.workspaces);
		const handlers = loaded({ workspaces: one.workspaces, lays, steers });
		const { ctx } = context("tui");
		one.lands();

		await goesOn(handlers, ctx);

		expect(steered().at(-1)?.type).toBe(LAID_LATE_TOLD);
		expect(waits()).toEqual([]);
	});
});
