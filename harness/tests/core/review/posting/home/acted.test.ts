/**
 * An act the person's own machine makes for a machine the host
 * refuses: how it is asked, and what each ending says.
 *
 * A session that reads a refusal here can't ask the host anything,
 * so each sentence has to carry the machine, the cause in that
 * machine's own words, and a way on that needs no word of the
 * person's.
 */

import { describe, expect, it } from "vitest";
import {
	actedAtHome,
	type HomeAct,
	HomeActRefused,
	strictRefusal,
} from "../../../../../lib/core/review/posting/home/acted.ts";
import { ENDS } from "../../../../../lib/core/review/posting/home/wire.ts";
import type { HomeRoad, Ran } from "../../../../../lib/core/web/at-home.ts";

const PAGE = "https://github.com/harbour/quay/pull/7";

const OF: HomeAct = {
	act: "pull-update",
	word: PAGE,
	what: "the update of the pull's branch",
	moved: "Ask again where the pull is open still.",
};

const ended = (code: number | null, stdout = "", stderr = ""): Ran => ({
	code,
	stdout,
	stderr,
});

/** A node that answers each ask in turn, and keeps what it was asked. */
function node(answers: Ran[], home: string | null = "kestrel") {
	const asked: { words: readonly string[]; input: unknown }[] = [];
	const paused: number[] = [];
	const road: HomeRoad = {
		home: async () => home ?? undefined,
		acts: async (words, _signal, input) => {
			asked.push({ words, input });
			return answers.shift() ?? ended(1, "", "asked more than was answered");
		},
		pause: async (ms) => {
			paused.push(ms);
		},
	};
	return { road, asked, paused };
}

/** The refusal an ask that made nothing ends with. */
async function refusal(
	answers: Ran[],
	home: string | null = "kestrel",
): Promise<HomeActRefused> {
	const { road } = node(answers, home);
	return actedAtHome(road, OF, () => true).then(
		() => {
			throw new Error("it was made");
		},
		(error: unknown) => {
			if (error instanceof HomeActRefused) return error;
			throw error;
		},
	);
}

describe("asking the person's own machine for an act", () => {
	it("asks the machine that made this one, by the act's name and its one word", async () => {
		const { road, asked } = node([ended(0, "done")]);

		expect(await actedAtHome(road, OF, () => true)).toEqual({
			home: "kestrel",
			stdout: "done",
		});
		expect(asked).toEqual([
			{
				words: ["act", "pull-update", "--on", "kestrel", "--", PAGE],
				input: undefined,
			},
		]);
	});

	it("says it feeds the act where it has something to feed it", async () => {
		const fed = Buffer.from("a line\nand bytes");
		const { road, asked } = node([ended(0, "done")]);

		await actedAtHome(road, { ...OF, input: fed }, () => true);

		expect(asked).toEqual([
			{
				words: ["act", "pull-update", "--on", "kestrel", "--input", "--", PAGE],
				input: fed,
			},
		]);
	});

	it("asks again where that machine is busy with another's, then says it was", async () => {
		const busy = ended(
			255,
			"",
			"mycelium act: pull-update is running; ask it again",
		);
		const twice = node([busy, busy, ended(0, "done")]);

		expect((await actedAtHome(twice.road, OF, () => true)).stdout).toBe("done");
		expect(twice.paused).toEqual([20_000, 20_000]);

		const said = await refusal(Array.from({ length: 6 }, () => busy));
		expect(said.kind).toBe("busy");
		expect(said.message).toContain("each of the 6 times this machine asked");
	});

	it.each([
		["shape", ENDS.shape, "pi-pull-update-at-home: its words are --host NAME"],
		[
			"moved",
			ENDS.moved,
			"pi-pull-update-at-home: the host says it is not open",
		],
		["held", ENDS.held, "pi-pull-update-at-home: robin wrote it"],
		["failed", ENDS.failed, "pi-pull-update-at-home: gh: Validation Failed"],
		["node", 255, "mycelium act: kestrel declares no act pull-update"],
	] as const)(
		"says the machine, the cause and a way on where it ends %s",
		async (kind, code, stderr) => {
			const said = await refusal([ended(code, "", stderr)]);

			expect(said.kind).toBe(kind);
			expect(said.message).toContain("person's own machine");
			expect(said.message).toContain(
				`"${stderr.replace(/^(mycelium act|pi-pull-update-at-home): /, "")}"`,
			);
			expect(said.message).toContain("Nothing was written.");
			expect(said.message).not.toMatch(/ask the person(?! for no word)/i);
		},
	);

	it("sends what this road does not make to the steward, and what moved back to the session", async () => {
		const held = await refusal([ended(ENDS.held, "", "held")]);
		const moved = await refusal([ended(ENDS.moved, "", "moved")]);

		expect(held.message).toContain("mesh_send to: person");
		expect(held.message).toContain("lay no row for it");
		expect(moved.message).toContain(OF.moved);
		expect(moved.message).not.toContain("steward");
	});

	it.each([
		["its answer did not read", ended(0, "half an ans")],
		["it was stopped with no code", ended(null)],
		["its machine stopped it at its seconds", ended(124)],
		["its answer was cut", ended(75)],
	])(
		"says whether it was made is not known where %s, and that asking again writes nothing twice",
		async (_what, ran) => {
			const { road } = node([ran]);
			const said = await actedAtHome(road, OF, () => false).catch(
				(error: unknown) => error,
			);

			expect(said).toBeInstanceOf(HomeActRefused);
			expect(said).toMatchObject({ kind: "cut" });
			expect(String(said)).toContain("whether it was made is not known");
			expect(String(said)).toContain("writes nothing twice");
		},
	);

	it("says there is no road on a machine no machine made", async () => {
		const said = await refusal([], null);

		expect(said.kind).toBe("no-road");
		expect(said.message).toContain("no machine made this one");
	});

	it("tells a strict session whom to tell, since it asks no act", () => {
		const said = strictRefusal(OF);

		expect(said.kind).toBe("strict");
		expect(said.message).toContain("fenced strict");
		expect(said.message).toContain("the session that asked for this work");
	});
});
