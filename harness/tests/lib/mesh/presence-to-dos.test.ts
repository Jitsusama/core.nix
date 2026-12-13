/**
 * The to-dos a presence says: each item by its fields and by one word
 * of how it will be known, never a check's command, held to its shape
 * as it is said and again as it is read.
 */
import { describe, expect, it } from "vitest";
import { toDosSaid, toDosToSay } from "../../../lib/mesh/presence-to-dos.ts";
import type { WaitingItem } from "../../../lib/mesh/waiting.ts";

const QUEST = "QEST-20261025-QCXZEB";

/** An item as a quest's file keeps it, `over` laid on. */
function item(over: Partial<WaitingItem> = {}): WaitingItem {
	return {
		id: "eero-login",
		title: "Log in to eero",
		why: "Only he has the account",
		minutes: 2,
		window: "pi: the mesh",
		quest: QUEST,
		ready: true,
		doneWhen: { by: "person" },
		owner: { session: "this-session", address: "QCXZEB" },
		...over,
	};
}

describe("the to-dos a presence says", () => {
	it("says an item by each field a far launcher lays, and nothing else of it", () => {
		const [said] = toDosToSay([
			item({
				when: "tonight",
				minutes: 20_000,
				at: "2026-12-14T09:00:00-05:00",
				// As mesh_wait takes it: a time that names no zone.
				deadline: "2026-12-15T17:00:00",
				where: { machine: "kestrel", window: "pi: the mesh" },
				steps: ["Open the app", "Sign in"],
				raisedAt: "2026-12-13T19:00:00.000Z",
				checkedAt: "2026-12-13T19:05:00.000Z",
				said: 3,
				ready: false,
				readyWhen: { signal: "boot" },
			}),
		]);

		expect(said).toEqual({
			quest: QUEST,
			id: "eero-login",
			title: "Log in to eero",
			why: "Only he has the account",
			minutes: 10_080,
			ready: false,
			when: "tonight",
			at: "2026-12-14T14:00:00.000Z",
			deadline: new Date("2026-12-15T17:00:00").toISOString(),
			machine: "kestrel",
			steps: ["Open the app", "Sign in"],
			raisedAt: "2026-12-13T19:00:00.000Z",
			said: 3,
			done: "person",
			readyBy: "signal:boot",
		});
	});

	it("says a check as the one word and a file as its kind, never a command or a path, and how it readies only while it isn't", () => {
		const said = toDosToSay([
			item({
				doneWhen: { check: "test -e /home/robin/.config/eero/token" },
				ready: false,
				readyWhen: { check: "pgrep -x eero" },
			}),
			item({
				id: "token",
				doneWhen: { signal: "file:/home/robin/.config/eero/token" },
				ready: true,
				readyWhen: { check: "pgrep -x eero" },
			}),
		]);

		expect(said.map((one) => [one.done, one.readyBy])).toEqual([
			["signal:file", undefined],
			["check", "check"],
		]);
		expect(JSON.stringify(said)).not.toMatch(/eero\/token|pgrep/);
	});

	it("counts an item from before sayings were counted as said no time", () => {
		const counts = toDosToSay([
			item(),
			item({ id: "odd", said: -2 }),
			item({ id: "half", said: 1.5 }),
		]).map((one) => one.said);

		expect(counts).toEqual([0, 0, 0]);
	});

	it("holds each word to one line with its credentials out of sight", () => {
		const key = `sk-ant-${"a".repeat(40)}`;
		const [said] = toDosToSay([
			item({
				title: `Paste ${key}\ninto the form`,
				why: "It is his\u2028alone",
				steps: [`Copy ${key}`, "Paste\tit"],
			}),
		]);

		expect(JSON.stringify(said)).not.toContain(key);
		expect(said?.title).not.toMatch(/\n/);
		expect(said?.why).toBe("It is his alone");
		expect(said?.steps?.[1]).toBe("Paste it");
	});

	it("says those ready first, sixteen at most, and one for each quest and id", () => {
		const many = Array.from({ length: 20 }, (_, at) =>
			item({ id: `item-${at}`, ready: at >= 10 }),
		);

		const said = toDosToSay([...many, item({ id: "item-10", title: "Twice" })]);

		expect(said).toHaveLength(16);
		expect(said.slice(0, 11).map((one) => one.id)).toEqual([
			...Array.from({ length: 10 }, (_, at) => `item-${at + 10}`),
			"item-0",
		]);
		expect(said.filter((one) => one.title === "Twice")).toEqual([]);
	});

	it("leaves out an item out of shape, whole", () => {
		const odd = { ...item({ id: "no-how" }), doneWhen: { by: "nobody" } };
		const signal = item({ id: "odd-signal", doneWhen: { signal: "tide" } });
		const unready = item({
			id: "odd-ready",
			ready: false,
			readyWhen: { signal: "signin:Eero Home" },
		});
		// What names a thing is said whole or not at all.
		const named = [
			item({ id: "odd\u202eid" }),
			item({ id: "a".repeat(201) }),
			item({ id: "far", quest: "QEST\u202e-20261025-QCXZEB" }),
		];

		const said = toDosToSay([
			odd as WaitingItem,
			signal,
			unready,
			...named,
			item({ id: "blank", title: " " }),
			item(),
		]);

		expect(said.map((one) => one.id)).toEqual(["eero-login"]);
	});
});

describe("the to-dos read from a presence", () => {
	const said = {
		quest: QUEST,
		id: "eero-login",
		title: "Log in to eero",
		minutes: 2,
		ready: true,
		said: 1,
		done: "person",
	};

	it("reads back what was said, as it was said", () => {
		const whole = toDosToSay([
			item({
				said: 2,
				doneWhen: { signal: "signin:eero" },
				steps: ["Sign in"],
			}),
		]);

		expect(toDosSaid(JSON.parse(JSON.stringify(whole)))).toEqual({
			toDos: whole,
		});
	});

	it("reads none where none is said, or what is said is no list", () => {
		expect(toDosSaid(undefined)).toEqual({});
		expect(toDosSaid({ 0: said })).toEqual({});
		expect(toDosSaid([])).toEqual({});
	});

	it("passes over an entry that says how in a word of its own, a command among them", () => {
		const read = toDosSaid([
			{ ...said, id: "a", done: "rm -rf /" },
			{ ...said, id: "b", done: "signal:tide" },
			{ ...said, id: "c", readyBy: "soon" },
			{ ...said, id: "d", done: "check", check: "curl example.test" },
			{ ...said, id: "e", done: "signal:file:/home/robin/notes" },
			{ ...said, id: "f", done: "signal:file" },
			"no entry",
			{ ...said, quest: "" },
		]);

		expect(read.toDos).toEqual([
			{ ...said, id: "d", done: "check" },
			{ ...said, id: "f", done: "signal:file" },
		]);
	});

	it("reads its first sixty-four entries and says sixteen of them", () => {
		const entries = [
			...Array.from({ length: 64 }, () => "no entry"),
			{ ...said, id: "past-the-read" },
		];
		const many = Array.from({ length: 30 }, (_, at) => ({
			...said,
			id: `item-${at}`,
		}));

		expect(toDosSaid(entries)).toEqual({});
		expect(toDosSaid(many).toDos).toHaveLength(16);
	});

	it("holds what it reads to one line, a bounded count and a time with its zone", () => {
		const [read] =
			toDosSaid([
				{
					...said,
					title: "Log in\nto eero",
					minutes: 1e9,
					ready: "yes",
					why: "w ".repeat(450),
					said: "twice",
					at: "2026-12-14 09:00",
					checkedAt: "2026-12-13T19:05:00.000Z",
					steps: Array.from({ length: 12 }, (_, at) => `Step ${at}`),
					machine: "kes\u202etrel",
				},
			]).toDos ?? [];

		expect(read).toEqual({
			...said,
			title: "Log in to eero",
			why: `${"w ".repeat(200)}...`,
			minutes: 0,
			ready: false,
			said: 0,
			steps: Array.from({ length: 8 }, (_, at) => `Step ${at}`),
		});
	});
});
