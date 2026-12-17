/**
 * The person's own machine as the guards ask it: read from the config
 * at each asking, nothing where the config names none, and nothing
 * with one word to the person where the config couldn't be read,
 * whether the session has a screen or not.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import { toldWorkplace } from "../../../../lib/internal/priority/told-workplace.ts";
import type { SettledWorkplace } from "../../../../lib/internal/workplace/workplace.ts";
import type { AsideContext } from "../../../../lib/ui/aside.ts";

/** A session that keeps what its person is warned of on its screen. */
function session(hasUI = true): AsideContext & { warned: string[] } {
	const warned: string[] = [];
	const ui = {
		notify: (said: string, level?: string) => {
			warned.push(`${level}: ${said}`);
		},
	} as AsideContext["ui"];
	return { warned, hasUI, ui };
}

/** The person's own machine alone, of what a reader of `place` tells a guard. */
function toldOwnMachine(place: () => Promise<SettledWorkplace>) {
	const told = toldWorkplace(place);
	return async (ctx: AsideContext) => (await told(ctx)).ownMachine;
}

/** A config that settles to each of `places` in turn, the last from then on. */
function config(...places: (SettledWorkplace | Error)[]) {
	const read = { times: 0 };
	const settle = async () => {
		const place = places[Math.min(read.times, places.length - 1)];
		read.times += 1;
		if (place instanceof Error) throw place;
		return place ?? {};
	};
	return { read, settle };
}

// What else a fault undoes is said beside it; the reader's own cases
// hold each line whole (told-workplace.test.ts).
const WARNING =
	/^No heavy build is refused on this machine(?:, and none of its runs is timed)?: .*, so nothing says whether it is the person's own(?: or which projects are timed)?\. `hypha config` names the file\.$/u;

afterEach(() => vi.restoreAllMocks());

describe("the person's own machine, as a guard asks it", () => {
	it("is the one the config names", async () => {
		const own = toldOwnMachine(config({ ownMachine: "tern" }).settle);
		const here = session();

		expect(await own(here)).toBe("tern");
		expect(here.warned).toEqual([]);
	});

	// A config set or mended while a session runs counts at the next
	// asking, and one that broke for a moment disarms nothing after it
	// (council 000026, F1 and F19).
	it("is read anew at each asking", async () => {
		const { read, settle } = config(
			{},
			{ unread: { ownMachine: "config", timedProjects: "config" } },
			{ ownMachine: "tern" },
		);
		const own = toldOwnMachine(settle);
		const here = session();

		expect(await own(here), "told none").toBeUndefined();
		expect(await own(here), "broken for a moment").toBeUndefined();
		expect(await own(here), "set since").toBe("tern");
		expect(read.times).toBe(3);
	});

	it("is none, unwarned, where the config names none", async () => {
		const own = toldOwnMachine(config({}).settle);
		const here = session();

		expect(await own(here)).toBeUndefined();
		expect(here.warned).toEqual([]);
	});

	it.each([
		// A config that won't load leaves every key unread, never one.
		[
			"config",
			{ ownMachine: "config", timedProjects: "config" },
			"this machine's package config couldn't be read",
		],
		["shape", { ownMachine: "shape" }, "isn't in the shape read"],
		["beside", { ownMachine: "beside" }, 'is written beside "sections"'],
		[
			"second",
			{ ownMachine: "second" },
			'a second workplace is written beside "sections"',
		],
	] as const)(
		"is none where the config's word is unread as %s, said once between its askers",
		async (_how, unread, why) => {
			const own = toldOwnMachine(config({ unread }).settle);
			const one = session();
			const other = session();

			// Asked at once and then again, as two guards on one call do.
			expect(await Promise.all([own(one), own(other)])).toEqual([
				undefined,
				undefined,
			]);
			expect(await own(other)).toBeUndefined();

			const warned = [...one.warned, ...other.warned];
			expect(warned).toHaveLength(1);
			expect(warned[0]?.replace(/^warning: /u, "")).toMatch(WARNING);
			expect(warned[0]).toContain(why);
		},
	);

	// A session with no screen is where a fault is least likely to be
	// seen, so it is said there too, on standard error (council 000026,
	// F2).
	it("says it on standard error where the session has no screen", async () => {
		const written: string[] = [];
		vi.spyOn(process.stderr, "write").mockImplementation((chunk) => {
			written.push(String(chunk));
			return true;
		});
		const own = toldOwnMachine(
			config({ unread: { ownMachine: "shape" } }).settle,
		);
		const here = session(false);

		expect(await own(here)).toBeUndefined();

		expect(here.warned, "no screen is written to").toEqual([]);
		expect(written).toHaveLength(1);
		expect(written[0]?.trimEnd()).toMatch(WARNING);
	});

	// Said once while the config stays broken, and again where it was
	// read since and broke anew: the read isn't kept, so a flag that
	// latched would leave every later break unsaid (council 000027,
	// F34).
	it("says each break of the config once, a mended one's next break anew", async () => {
		const own = toldOwnMachine(
			config(
				{ unread: { ownMachine: "shape" } },
				{ unread: { ownMachine: "shape" } },
				{ ownMachine: "tern" },
				{ unread: { ownMachine: "config", timedProjects: "config" } },
				{ unread: { ownMachine: "config", timedProjects: "config" } },
			).settle,
		);
		const here = session();

		for (const _ of [1, 2, 3, 4, 5]) await own(here);

		expect(here.warned).toHaveLength(2);
		expect(here.warned[0]).toContain("isn't in the shape read");
		expect(here.warned[1]).toContain("couldn't be read");
	});

	// A config mended only halfway, out of one fault and into another,
	// is another thing to mend, so it is said (council 000028, F56).
	it("says a config that breaks another way, though it was never read between", async () => {
		const own = toldOwnMachine(
			config(
				{ unread: { ownMachine: "config", timedProjects: "config" } },
				{ unread: { ownMachine: "shape" } },
				{ unread: { ownMachine: "shape" } },
				{ unread: { ownMachine: "beside" } },
			).settle,
		);
		const here = session();

		for (const _ of [1, 2, 3, 4]) await own(here);

		expect(here.warned).toHaveLength(3);
		expect(here.warned[0]).toContain("couldn't be read");
		expect(here.warned[1]).toContain("isn't in the shape read");
		expect(here.warned[2]).toContain('is written beside "sections"');
	});

	// A reader that throws before it hands back a promise fails no
	// shell call either (council 000027, F37).
	it("takes a reader that throws outright as a config that couldn't be read", async () => {
		const own = toldOwnMachine(() => {
			throw new Error("no reader");
		});
		const here = session();

		expect(await own(here)).toBeUndefined();
		expect(here.warned).toHaveLength(1);
	});

	// The guards fail open on a config they can't read; a shell call
	// never fails for it (council 000026, F5).
	it("takes a read that throws as a config that couldn't be read", async () => {
		const own = toldOwnMachine(
			config(new Error("no leave"), { ownMachine: "tern" }).settle,
		);
		const here = session();

		expect(await own(here)).toBeUndefined();
		expect(here.warned).toHaveLength(1);
		expect(here.warned[0]).toContain(
			"this machine's package config couldn't be read",
		);
		expect(await own(here), "read again, not kept").toBe("tern");
	});
});
