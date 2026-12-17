/**
 * The to-dos sessions have waiting on the person, in /needs and in
 * what person_needs reads: listed on every machine from the node,
 * each once with whose it is and since when, and acted on as the
 * launcher's row acts where this machine can.
 */
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	type NeedsDeps,
	needsCommand,
} from "../../../extensions/mesh-workflow/needs-command.ts";
import {
	waitingRecords,
	whatWaits,
	whatWaitsText,
} from "../../../extensions/mesh-workflow/tools/person.ts";
import {
	SKIFF_QUEST as QUEST,
	saidToDo as toDo,
} from "../../lib/mesh/support/said-to-do.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";

const scratch = scratchFolder("needs-to-dos-");

/** The file the running test's put-offs are kept in. */
const words = (): string => join(scratch(), "to-dos", "words.json");

/** A week after the to-do was raised. */
const NOW = Date.parse("2026-12-17T15:00:00Z");
const KEY = `${QUEST}:sign-in`;

/** The node's list of one session on skiff saying `toDos`. */
function sessions(
	toDos: readonly unknown[] = [toDo()],
	presence: Record<string, unknown> = {},
): string {
	const session = {
		id: "s-skiff",
		address: "SKIFF1",
		machine: "skiff",
		state: "idle",
		presence: { quest: QUEST, toDos, ...presence },
	};
	return JSON.stringify({ Ok: { Sessions: [session] } });
}

/** The ask the to-do daemon lays on the to-do's act `act`. */
function askOf(act: string): Record<string, unknown> {
	return {
		ask: "act",
		act,
		item: KEY,
		of: "SKIFF1/s-skiff",
		said: '2 ["Sign in to the registry"]',
	};
}

/** The to-do's record as a to-do daemon serves it, `over` laid on. */
function record(over: Record<string, unknown> = {}): Record<string, unknown> {
	return {
		key: `to-do:${KEY}`,
		kind: "to-do",
		state: "now",
		far: true,
		of: "SKIFF1/s-skiff",
		acts: [{ ask: askOf("done") }, { ask: askOf("notNow") }],
		...over,
	};
}

/** What a run of /needs did. */
interface Ran {
	readonly ran: string[][];
	readonly told: string[];
	readonly asked: string[][];
	/** What this machine's to-do daemon was asked, where it has one. */
	readonly desk: Record<string, unknown>[];
}

/** How a run of /needs is set: what the node lists and what answers. */
interface Setting {
	readonly listing?: string;
	/** The records this machine's to-do daemon serves; none, no daemon. */
	readonly records?: readonly unknown[];
	/** What the daemon answers an act. */
	readonly acted?: Record<string, unknown>;
	readonly now?: number;
}

/** The node faked: it lists no cell, nothing said, and `listing`'s sessions. */
function nodeSays(listing: string, ran: string[][] = []): NeedsDeps["exec"] {
	return async (command, args) => {
		ran.push([command, ...args]);
		const stdout = args[0] === "sessions" ? listing : "";
		return { stdout, stderr: "", code: 0, killed: false };
	};
}

/** /needs run against fakes, where he picks each of `picks` in turn. */
async function run(picks: readonly string[], set: Setting = {}): Promise<Ran> {
	const ran: string[][] = [];
	const told: string[] = [];
	const asked: string[][] = [];
	const desk: Record<string, unknown>[] = [];
	const queue = [...picks];
	const { records } = set;
	const deps = {
		exec: nodeSays(set.listing ?? sessions(), ran),
		looks: undefined,
		ui: {
			select: async (_title: string, options: string[]) => {
				asked.push(options);
				const pick = queue.shift();
				return pick === undefined
					? undefined
					: options.find((option) => option.includes(pick));
			},
			confirm: async () => false,
			notify: (message: string) => {
				told.push(message);
			},
		},
		now: () => set.now ?? NOW,
		machine: "osprey",
		toDos: {
			words: words(),
			...(records === undefined
				? {}
				: {
						desk: async (request: Record<string, unknown>) => {
							desk.push(request);
							return JSON.stringify(
								request.ask === "list"
									? { id: 2, records }
									: { id: 2, ...(set.acted ?? { done: true }) },
							);
						},
					}),
		},
	};
	await needsCommand(deps);
	return { ran, told, asked, desk };
}

/** The row /needs lists for the to-do above. */
const ROW =
	"1. To-do: Sign in to the registry for SKIFF1, said by SKIFF1 on skiff, raised 174 h ago (now, takes 5 min)";

/** The acts a pick offers where this machine's to-do daemon serves the to-do. */
const ACTS = ["Mark it done", "Put it off", "Go to its session", "Leave it"];

describe("the to-dos sessions have waiting on the person, in /needs", () => {
	it("lists one said by a session on another machine, with its own since", async () => {
		const { asked, ran } = await run([]);

		expect(ran).toContainEqual(["mycelium", "sessions", "-o", "json"]);
		expect(asked[0]).toEqual([ROW]);
	});

	it("lists none its session marked done, or names as held no longer", async () => {
		const settled = await run([], { listing: sessions([]) });
		const gone = await run([], {
			listing: sessions([toDo()], { toDosHeld: [] }),
		});

		for (const { asked, told } of [settled, gone]) {
			expect(asked).toEqual([]);
			expect(told).toEqual([
				"Your look list couldn't be read: this session keeps no look list",
			]);
		}
	});

	it("lists them on a machine with no to-do daemon, where a pick offers no done", async () => {
		const { asked, ran, told } = await run(["To-do:", "Go to its session"]);

		expect(asked).toEqual([
			[ROW],
			["Put it off", "Go to its session", "Leave it"],
		]);
		expect(ran.at(-1)).toEqual(["xdg-open", "mycelium:cell/SKIFF1@skiff/go"]);
		expect(told.join("\n")).not.toContain("to-do");
	});

	it("keeps one put off here off the list however old the word grows", async () => {
		const put = await run(["To-do:", "Put it off"]);
		expect(put.told).toContain(
			"Put off: it stays off this list until its session says it anew.",
		);

		const years = 5 * 365 * 24 * 60 * 60 * 1000;
		for (const now of [NOW + 60_000, NOW + years]) {
			expect((await run([], { now })).asked, String(now)).toEqual([]);
		}
	});

	it("lists one put off again once its session raises it anew", async () => {
		await run(["To-do:", "Put it off"]);

		const anew = sessions([toDo({ raisedAt: "2026-12-17T14:00:00.000Z" })]);
		const { asked } = await run([], { listing: anew });

		expect(asked[0]?.[0]).toContain("raised 60 min ago");
	});

	it("gives a done by the daemon's own ask, as the launcher's row does", async () => {
		const { asked, desk, told } = await run(["To-do:", "Mark it done"], {
			records: [record()],
		});

		expect(asked[1]).toEqual(ACTS);
		expect(desk).toEqual([{ ask: "list", kind: "to-do" }, askOf("done")]);
		expect(told).toContain(
			"Marked done: this machine's to-do daemon keeps it and tells SKIFF1.",
		);
	});

	it("says a done the daemon refused, and what to do of one that changed", async () => {
		const changed = await run(["To-do:", "Mark it done"], {
			records: [record()],
			acted: { error: { code: "changed", message: "its row moved" } },
		});
		const refused = await run(["To-do:", "Mark it done"], {
			records: [record()],
			acted: { error: { code: "refused", message: "nowhere to keep it" } },
		});

		expect(changed.told).toContain(
			"It wasn't marked done: the to-do changed or left since this list was read. Here is the list as it stands now.",
		);
		// The list is read again and shown, with no command handed to him.
		expect(changed.asked).toEqual([[ROW], ACTS, [ROW]]);
		expect(refused.asked).toEqual([[ROW], ACTS]);
		expect(refused.told).toContain(
			"It wasn't marked done: the to-do daemon said: nowhere to keep it.",
		);
	});

	it("gives a put-off to the daemon too, where its record offers it", async () => {
		const { desk } = await run(["To-do:", "Put it off"], {
			records: [record()],
		});

		expect(desk.at(-1)).toEqual(askOf("notNow"));
	});

	it("says a put-off the daemon refused, kept on this list alone", async () => {
		const { told } = await run(["To-do:", "Put it off"], {
			records: [record()],
			acted: { error: { code: "refused", message: "nowhere to keep it" } },
		});

		expect(told).toContain(
			"Put off on this list alone, until its session says it anew: the to-do daemon said: nowhere to keep it.",
		);
	});

	it("lists none the daemon tells as done or put off by him already", async () => {
		const put = { said: "not now", at: "2026-12-16T10:00:00Z", current: true };
		for (const told of [record({ state: "done" }), record({ joel: put })]) {
			const { asked } = await run([], { records: [told] });

			expect(asked, JSON.stringify(told)).toEqual([]);
		}
	});

	it("offers no done on one whose record bears no act, and goes on by its session", async () => {
		const { asked } = await run(["To-do:", "Leave it"], {
			records: [record({ acts: undefined })],
		});

		expect(asked[1]).toEqual(["Put it off", "Go to its session", "Leave it"]);
	});
});

describe("the to-dos sessions have waiting on the person, as a session reads them", () => {
	it("says each with whose it is and how long since it was raised", async () => {
		const waits = await whatWaits(
			nodeSays(sessions()),
			undefined,
			NOW,
			undefined,
			undefined,
			{},
			{ words: words() },
		);

		expect(whatWaitsText(waits, NOW)).toContain(
			[
				"To-dos sessions have waiting on the person, ready first (each says its session, how long ago that session first raised it, and how long it takes):",
				"- Sign in to the registry for SKIFF1, said by SKIFF1 on skiff, raised 174 h ago (now, takes 5 min)",
			].join("\n"),
		);
		expect(waitingRecords(waits)).toContainEqual({
			type: "to-do",
			key: KEY,
			saidBy: "SKIFF1",
			saidOn: "skiff",
			since: "2026-12-10T09:00:00.000Z",
			quest: QUEST,
			id: "sign-in",
			title: "Sign in to the registry",
			why: "Only the person holds the key",
			minutes: 5,
			ready: true,
			said: 2,
			done: "person",
		});
	});

	it("says how many the person's word keeps off the list, and none of them", async () => {
		await run(["To-do:", "Put it off"]);

		const waits = await whatWaits(
			nodeSays(sessions()),
			undefined,
			NOW,
			undefined,
			undefined,
			{},
			{ words: words() },
		);

		const text = whatWaitsText(waits, NOW);
		expect(text).toContain(
			"None.\n1 more left off: the person's word, done or put off, stands on it until its session says it anew.",
		);
		expect(text).not.toContain("registry");
	});

	it("says the to-dos unread where the node's answer lists no sessions", async () => {
		const waits = await whatWaits(
			nodeSays('{"Err":"no node"}'),
			undefined,
			NOW,
			undefined,
			undefined,
			{},
			{ words: words() },
		);

		expect(whatWaitsText(waits, NOW)).toContain(
			"The to-dos couldn't be read: mycelium sessions answered nothing this harness reads",
		);
	});
});
