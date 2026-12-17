/**
 * What a person's Carry leaves of the session's background jobs: the
 * end of each command its close stops, a wait or one still at work,
 * asked of the jobs' keeper before the log is copied, so the
 * session's start where it lands says each in a turn of its own
 * (lib/jobs/leaving.ts), and taken back where the carry doesn't go.
 */
import { describe, expect, it } from "vitest";
import type { LeftEnd } from "../../../lib/jobs/leaving.ts";
import { session } from "./support/pausing.ts";

/** A keeper that writes what it is asked, counting each time it is taken back. */
function keeper() {
	const asked: (readonly LeftEnd[])[] = [];
	const back: number[] = [];
	return {
		asked,
		/** The asks whose record was taken back, by their order. */
		back,
		leave: (ends: readonly LeftEnd[]) => {
			const which = asked.push(ends);
			return () => {
				back.push(which);
			};
		},
	};
}

// As a session's job host names them (peer/carry-tells.ts): a command
// judged a wait as it was handed off, one known by its label alone, a
// round, which is carried and not stopped, and a timer, which its
// keeper runs again where the session lands.
const WAIT = { id: "j7", label: "sleep 600", waits: true };
const BUILD = { id: "j8", label: "pnpm test" };
const ROUND = { id: "j9", label: "council on a change", waits: false };
const TIMER = { id: "j10", label: "in 20 min", waits: false, again: true };

/** A close that fails, as its host says one. */
const unclosing = (failed: (error: unknown) => void) =>
	failed(new Error("the engine is gone"));

describe("the commands a person's Carry stops as the session closes", () => {
	// An ordered carry is refused while a command at work is out; the
	// person's asks nothing of the jobs, so its close stops one too.
	it("are left in its log by the jobs' keeper, each under its job, before its work is carried", async () => {
		const keeps = keeper();
		const one = session(true, async () => {}, {
			stopping: () => [WAIT, BUILD, ROUND, TIMER],
			leave: keeps.leave,
		});

		await one.pausing.carry("skiff");

		expect(one.did).toEqual(["leave", "carry to skiff", "close"]);
		expect(keeps.asked).toEqual([
			[
				{
					jobId: "j7",
					label: "sleep 600",
					text: expect.stringContaining(
						"The carry to skiff stopped `sleep 600`, a background command that only waited",
					),
				},
				{
					jobId: "j8",
					label: "pnpm test",
					text: expect.stringContaining(
						"The carry to skiff stopped `pnpm test`, a background command still at work: it did not come with the session and ended with no result. Run it again here",
					),
				},
			],
		]);
		expect(one.told, "what it left is said by its start, not here").toEqual([
			"Carrying this session's work to skiff, from outside this window.",
			"Carried to skiff; closing.",
		]);
		expect(keeps.back, "nothing is taken back of a carry that went").toEqual(
			[],
		);
	});

	// A result that had finished and was not yet said is left by the
	// same ask, so it is asked with no wait to name.
	it("are asked of the keeper with none to name too, for a result not yet said", async () => {
		const keeps = keeper();
		const one = session(true, async () => {}, {
			stopping: () => [ROUND],
			leave: keeps.leave,
		});

		await one.pausing.carry("skiff");

		expect(keeps.asked).toEqual([[]]);
	});

	// As the keeper answers for a log that can't be written, a session
	// it doesn't hold, or nobody on the bus: the carry goes, and a
	// timer is stopped for good with the rest, since nothing runs it again.
	it("are said here, in its journal too, where the keeper left nothing of them", async () => {
		const one = session(true, async () => {}, {
			stopping: () => [WAIT, BUILD, ROUND, TIMER],
			leave: () => undefined,
		});

		await one.pausing.carry("skiff");

		const line =
			"Nothing could be left in this session's log of the 3 background commands its carry to skiff stops, so nothing says where it lands that they stopped: sleep 600; pnpm test; in 20 min.";
		expect(one.did, "it is carried all the same").toEqual([
			"leave",
			"carry to skiff",
			"close",
		]);
		expect(one.told).toContain(line);
		expect(one.journal, "kept for a window nobody watches").toEqual([line]);
	});

	// Only the close stops them, so each whose end crossed runs on here.
	it("are named as still running here where it carried and couldn't close", async () => {
		const keeps = keeper();
		const one = session(true, async () => {}, {
			stopping: () => [WAIT, BUILD, ROUND],
			leave: keeps.leave,
			afterwards: unclosing,
		});

		await one.pausing.carry("skiff");

		expect(one.told.at(-1)).toBe(
			"Carried to skiff, but it couldn't close here: the engine is gone. Each run here is stopped, so the two never both work. The background commands whose ends went with it still run here, so stop them too: sleep 600; pnpm test.",
		);
		expect(keeps.back, "its ends stay where it landed").toEqual([]);
	});

	it("are taken back where its work couldn't be carried, and it stays open", async () => {
		const keeps = keeper();
		const one = session(
			true,
			async () => {
				throw new Error("the scratch folder can't be written");
			},
			{ stopping: () => [WAIT], leave: keeps.leave },
		);

		await one.pausing.carry("skiff");

		expect(keeps.back, "the one record, once").toEqual([1]);
		expect(one.did, "it never closes").toEqual(["leave", "carry to skiff"]);
		expect(one.told.at(-1)).toContain("the scratch folder can't be written");
	});

	it("are taken back where its node says the carry never left", async () => {
		const keeps = keeper();
		const one = session(true, async () => {}, {
			stopping: () => [WAIT],
			leave: keeps.leave,
			// Its close never lands, so it is here to be told.
			afterwards: () => {},
		});
		await one.pausing.carry("skiff");

		one.pausing.neverLeft();
		one.pausing.neverLeft();

		expect(keeps.back, "the one record, once").toEqual([1]);
	});

	// A Carry under way looks at the mark of the one before it, which is
	// the one that never left: what this one left goes with its copy.
	it("are kept of a Carry under way that finds the one before it never left", async () => {
		const keeps = keeper();
		let again = false;
		const one = session(
			true,
			async () => {
				if (again) one.pausing.neverLeft();
			},
			{
				stopping: () => [WAIT],
				leave: keeps.leave,
				afterwards: () => {},
			},
		);
		await one.pausing.carry("skiff");
		again = true;

		await one.pausing.carry("skiff");

		expect(keeps.asked, "each carry asks").toHaveLength(2);
		expect(keeps.back, "the first carry's record alone").toEqual([1]);
	});

	// The record of the Carry before it is then the newest in the log
	// here, and a start on it would say ends that never were.
	it("are taken back of the Carry before one that left nothing and never left", async () => {
		const keeps = keeper();
		let again = false;
		const one = session(true, async () => {}, {
			stopping: () => (again ? [] : [WAIT]),
			leave: (ends) => (again ? undefined : keeps.leave(ends)),
			afterwards: () => {},
		});
		await one.pausing.carry("skiff");
		again = true;
		await one.pausing.carry("skiff");

		one.pausing.neverLeft();

		expect(keeps.back, "the first carry's record").toEqual([1]);
	});

	// The keeper's own write is caught where it is made, so what throws
	// here is the read of what runs, or a keeper that isn't the wired one.
	it("keep it open, saying why, where what it stops can't be read", async () => {
		const keeps = keeper();
		const one = session(true, async () => {}, {
			stopping: () => {
				throw new Error("the job list is gone");
			},
			leave: keeps.leave,
		});

		await one.pausing.carry("skiff");

		expect(one.did, "nothing is asked, carried or closed").toEqual([]);
		expect(one.told.at(-1)).toBe(
			"This session's work couldn't be carried to skiff, so it stays open: the job list is gone",
		);
		one.pausing.started();
		expect(one.did, "and a run that starts goes on").toEqual([]);
	});

	// The latch is let go before anything is taken back, so a keeper
	// that can't take its record back stops no run that starts after.
	it("leave it open to run where a record can't be taken back", async () => {
		const one = session(
			true,
			async () => {
				throw new Error("the scratch folder can't be written");
			},
			{
				stopping: () => [WAIT],
				leave: () => () => {
					throw new Error("the log is gone");
				},
			},
		);

		await one.pausing.carry("skiff");

		expect(one.told.at(-1)).toContain("the scratch folder can't be written");
		one.pausing.started();
		expect(one.did, "a run that starts goes on").not.toContain("abort");
	});

	it("let both latches go where its node says it never left and a record can't be taken back", async () => {
		const one = session(true, async () => {}, {
			stopping: () => [WAIT],
			leave: () => () => {
				throw new Error("the log is gone");
			},
			afterwards: () => {},
		});
		await one.pausing.carry("skiff");

		expect(() => one.pausing.neverLeft()).not.toThrow();

		one.pausing.started();
		expect(one.did, "a run that starts goes on").not.toContain("abort");
	});

	it.each([
		[
			"the code it runs keeps it from carrying",
			{ behind: () => "its install left this harness" },
		],
		[
			"the machine wouldn't take what it holds",
			{ untakenBy: async () => "it holds ~/src/app, which no room takes" },
		],
	])("are asked of nobody where %s", async (_why, refusing) => {
		const keeps = keeper();
		const one = session(false, async () => {}, {
			stopping: () => [WAIT],
			leave: keeps.leave,
			...refusing,
		});

		await one.pausing.carry("skiff");

		expect(keeps.asked, "its run goes on, its waits with it").toEqual([]);
		expect(one.did).toEqual([]);
	});
});
