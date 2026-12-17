/**
 * The desktop's to-do daemon asked from a pi window: what it tells of
 * each to-do, and the person's word given by the ask its own record
 * offered.
 */
import { describe, expect, it } from "vitest";
import type { PersonToDo } from "../../../lib/mesh/person-to-dos.ts";
import {
	type AskDesk,
	deskActs,
	deskRead,
	deskTells,
	toDoSocket,
} from "../../../lib/mesh/to-do-desk.ts";

const KEY = "QEST-20261210-SKIFF1:sign-in";

/** The ask the daemon lays on a far to-do's act. */
function askOf(act: string): Record<string, unknown> {
	return {
		ask: "act",
		act,
		item: KEY,
		of: "SKIFF1/s-skiff",
		said: '2 ["Sign in to the registry"]',
	};
}

/** A far to-do's record as the daemon serves it, `over` laid on. */
function record(over: Record<string, unknown> = {}): Record<string, unknown> {
	return {
		key: `to-do:${KEY}`,
		kind: "to-do",
		state: "now",
		far: true,
		of: "SKIFF1/s-skiff",
		acts: [
			{ key: "verb:on:waiting:done", ask: askOf("done") },
			{ key: "verb:on:waiting:notNow", ask: askOf("notNow") },
		],
		...over,
	};
}

/** A daemon that lists `records` and answers every act with `acted`. */
function daemon(
	records: readonly unknown[],
	acted: unknown = { done: true },
): { ask: AskDesk; asked: Record<string, unknown>[] } {
	const asked: Record<string, unknown>[] = [];
	return {
		asked,
		ask: async (request) => {
			asked.push(request);
			return JSON.stringify(
				request.ask === "list"
					? { id: 2, records }
					: { id: 2, ...Object(acted) },
			);
		},
	};
}

/** The to-do the record above is of, as the node lists it. */
const toDo: PersonToDo = {
	key: KEY,
	saidBy: "SKIFF1",
	saidOn: "skiff",
	toDo: {
		quest: "QEST-20261210-SKIFF1",
		id: "sign-in",
		title: "Sign in to the registry",
		minutes: 5,
		ready: true,
		said: 2,
		done: "person",
	},
};

describe("the to-do daemon, asked from a pi window", () => {
	it("serves beside the other daemons, where the machine has a runtime folder", () => {
		expect(toDoSocket({ XDG_RUNTIME_DIR: "/run/user/1000" })).toBe(
			"/run/user/1000/daemons/to-do.sock",
		);
	});

	it("tells each to-do's acts whole, and whether the person's word stands", async () => {
		const put = { said: "not now", at: "2026-12-10T10:00:00Z", current: true };
		const { ask, asked } = daemon([
			record(),
			record({ key: "to-do:Q:done", state: "done" }),
			record({ key: "to-do:Q:put-off", state: "later", joel: put }),
			record({ key: "to-do:Q:stale", joel: { ...put, current: false } }),
			{ key: "look:01b53bb1", kind: "look" },
		]);

		const desk = await deskRead(ask);

		expect(asked).toEqual([{ ask: "list", kind: "to-do" }]);
		expect(desk?.get(KEY)).toEqual({
			of: "SKIFF1/s-skiff",
			done: false,
			putOff: false,
			asks: { done: askOf("done"), notNow: askOf("notNow") },
		});
		expect(desk?.get("Q:done")).toMatchObject({ done: true, putOff: false });
		expect(desk?.get("Q:put-off")).toMatchObject({ done: false, putOff: true });
		expect(desk?.get("Q:stale")).toMatchObject({ done: false, putOff: false });
		expect(desk?.size).toBe(4);
	});

	it("offers no act a record served without the launcher's words bears", async () => {
		const { ask } = daemon([record({ acts: undefined })]);

		expect((await deskRead(ask))?.get(KEY)?.asks).toEqual({});
	});

	it("answers nothing where no daemon answers, or it lists no records", async () => {
		expect(await deskRead(async () => undefined)).toBeUndefined();
		expect(await deskRead(async () => "not json")).toBeUndefined();
		expect(
			await deskRead(async () =>
				JSON.stringify({ id: 2, error: { code: "unknown-kind" } }),
			),
		).toBeUndefined();
	});

	it("tells of the folder's own to-do, and of a far one only as its sayer's", async () => {
		const { ask } = daemon([record()]);
		const desk = await deskRead(ask);
		const own = new Map([[KEY, { done: false, putOff: false, asks: {} }]]);

		expect(deskTells(desk, toDo)?.of).toBe("SKIFF1/s-skiff");
		expect(deskTells(desk, { ...toDo, saidBy: "TERN22" })).toBeUndefined();
		expect(deskTells(own, { ...toDo, saidBy: "TERN22" })).toBeDefined();
		expect(deskTells(undefined, toDo)).toBeUndefined();
	});

	it("gives the person's word by the record's own ask, as it was given", async () => {
		const { ask, asked } = daemon([]);

		const acted = await deskActs(ask, { id: 7, ...askOf("done") });

		expect(acted).toEqual({ ok: true });
		expect(asked).toEqual([askOf("done")]);
	});

	it("says the daemon's refusal with its code, and its silence", async () => {
		const refused = daemon([], {
			error: { code: "changed", message: "another says\nit now" },
		});

		expect(await deskActs(refused.ask, askOf("done"))).toEqual({
			ok: false,
			code: "changed",
			reason: "the to-do daemon said: another says it now",
		});
		const silent = await deskActs(async () => undefined, askOf("done"));
		expect(silent).toMatchObject({
			ok: false,
			reason: expect.stringContaining("answered nothing"),
		});
	});
});
