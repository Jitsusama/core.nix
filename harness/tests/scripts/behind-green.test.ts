/**
 * The count of machines behind the newest node build, read from what
 * this machine's node and git print.
 */
import { describe, expect, it } from "vitest";
import {
	type Ask,
	count,
	machinesIn,
	section,
	stoodIn,
} from "../../scripts/behind-green.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const OLD = Date.parse("2026-12-15T09:00:00Z") / 1000;
const NEW = Date.parse("2026-12-16T10:00:00Z") / 1000;
const GREEN = "c0ffee".padEnd(40, "0");

const MACHINES = JSON.stringify({
	Ok: {
		Machines: [
			{
				name: "kestrel",
				state: "ready",
				revision: NEW,
				made_by: "skiff",
				holds: 2,
				taken: {
					kind: "mycelium",
					ended: "took",
					at: "2026-12-16T10:40:00Z",
					path: "/nix/store/new-node",
				},
			},
			{
				name: "osprey",
				state: "ready",
				revision: OLD,
				made_by: "skiff",
				holds: 5,
			},
			{ name: "tern", state: "unreachable", revision: OLD, made_by: "skiff" },
			{ name: "skiff", state: "ready", revision: null, made_by: null },
		],
	},
});

/** A node and a git that answer as given, keeping what they were asked. */
function answers(over: Record<string, string | undefined> = {}): {
	ask: Ask;
	asked: string[];
} {
	const asked: string[] = [];
	const said: Record<string, string | undefined> = {
		"mycelium machines -o json": MACHINES,
		"mycelium stood kestrel -o json": JSON.stringify({
			machine: "kestrel",
			commit: GREEN,
			revision: NEW,
			took: "2026-12-16T10:30:00Z",
			went_back: null,
		}),
		"git ls-remote https://github.com/Jitsusama/core.nix refs/mycelium/green": `${GREEN}\trefs/mycelium/green\n`,
		...over,
	};
	return {
		asked,
		ask: async (program, args) => {
			const line = [program, ...args].join(" ");
			asked.push(line);
			return said[line];
		},
	};
}

describe("what the node prints", () => {
	it("gives each machine's name, state, build, maker, sessions and last take", () => {
		expect(machinesIn(MACHINES)?.slice(0, 2)).toEqual([
			{
				name: "kestrel",
				state: "ready",
				revision: NEW,
				madeBy: "skiff",
				holds: 2,
				taken: {
					kind: "mycelium",
					ended: "took",
					at: "2026-12-16T10:40:00Z",
					path: "/nix/store/new-node",
				},
			},
			{
				name: "osprey",
				state: "ready",
				revision: OLD,
				madeBy: "skiff",
				holds: 5,
			},
		]);
		expect(machinesIn(MACHINES)?.[3]).toMatchObject({
			name: "skiff",
			revision: undefined,
			madeBy: undefined,
		});
	});

	it("is no list of machines where it isn't one", () => {
		expect(machinesIn(undefined)).toBeUndefined();
		expect(machinesIn("mycelium: no node")).toBeUndefined();
		expect(machinesIn(JSON.stringify({ Err: "refused" }))).toBeUndefined();
	});

	it("gives how a machine's take went, with what it can't vouch for left out", () => {
		expect(
			stoodIn(
				JSON.stringify({
					machine: "osprey",
					commit: GREEN,
					took: null,
					went_back: "/nix/store/bad-node",
				}),
			),
		).toEqual({
			machine: "osprey",
			commit: GREEN,
			revision: undefined,
			took: undefined,
			wentBack: "/nix/store/bad-node",
		});
		expect(stoodIn("mycelium: osprey isn't reached")).toBeUndefined();
	});
});

describe("the count read from this machine", () => {
	it("asks each ready machine how its take went, and git what green reads", async () => {
		const { ask, asked } = answers();

		const counted = await count({ now: NOON, ask });

		expect(asked.sort()).toEqual([
			"git ls-remote https://github.com/Jitsusama/core.nix refs/mycelium/green",
			"mycelium machines -o json",
			"mycelium stood kestrel -o json",
			"mycelium stood osprey -o json",
			"mycelium stood skiff -o json",
		]);
		expect(counted).toMatchObject({
			newest: { commit: GREEN, since: "2026-12-16T10:30:00Z", on: 1 },
			behind: [{ machine: "osprey", holds: 5, made: true }],
			unsaid: ["skiff"],
			unreached: 1,
			green: GREEN,
		});
	});

	it("counts a machine that doesn't say how its take went by the list's word of its last take", async () => {
		const { ask } = answers({ "mycelium stood kestrel -o json": undefined });

		const counted = await count({ now: NOON, ask });

		expect(counted?.newest).toMatchObject({
			since: "2026-12-16T10:40:00Z",
			on: 1,
		});
		expect(counted?.behind.map((one) => one.machine)).toEqual(["osprey"]);
	});

	it("leaves green out where git doesn't answer", async () => {
		const { ask } = answers({
			"git ls-remote https://github.com/Jitsusama/core.nix refs/mycelium/green":
				undefined,
		});

		expect((await count({ now: NOON, ask }))?.green).toBeUndefined();
	});

	it("reads green from the remote it is given", async () => {
		const { ask, asked } = answers();

		await count({ now: NOON, ask, remote: "/srv/core.git" });

		expect(asked).toContain("git ls-remote /srv/core.git refs/mycelium/green");
	});

	it("is no count where the node lists no machines, which its section says", async () => {
		const { ask, asked } = answers({ "mycelium machines -o json": undefined });

		expect(await count({ now: NOON, ask })).toBeUndefined();
		expect(asked).toEqual(["mycelium machines -o json"]);
		expect(await section({ now: NOON, ask })).toContain(
			"Not read: this machine's node listed no machines.",
		);
	});

	it("gives the count as a section", async () => {
		const { ask } = answers();

		expect(await section({ now: NOON, ask })).toContain(
			"more than an hour behind: **1** of 2 that said",
		);
	});
});
