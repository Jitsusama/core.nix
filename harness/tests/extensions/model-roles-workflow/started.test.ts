/**
 * A session started on a role: the models registered for the roles,
 * the one move onto what the role runs on here, the machine's default
 * where the table names nothing it can ask, and the way back onto the
 * model that answered a session started again. A session handed a
 * kind of work in place of a role is started-kind.test.ts's.
 */

import { describe, expect, it } from "vitest";
import {
	registerWorkRoles,
	resolvedHere,
} from "../../../extensions/model-roles-workflow/started.ts";
import { ROLE_ENTRY, WORK_ROLE_NAMES } from "../../../lib/roles/index.ts";
import { fakePi } from "../../support/fake-pi.ts";
import {
	ASTRA,
	answer,
	FABLE,
	FIND,
	type Given,
	levelled,
	NEON,
	OPUS,
	session,
} from "./role-session.ts";

describe("roles as models", () => {
	it("registers every role under the provider role, at any effort", () => {
		const { virtual } = session([FABLE]);
		expect(virtual.map(({ provider, id }) => ({ provider, id }))).toEqual(
			WORK_ROLE_NAMES.map((id) => ({ provider: "role", id })),
		);
		expect(virtual[0]?.thinkingLevels, "a start may name any effort").toEqual([
			"off",
			"minimal",
			"low",
			"medium",
			"high",
			"xhigh",
			"max",
		]);
	});

	it("registers nothing, and hears no session's start, on a pi with no virtual models", () => {
		const pi = fakePi({ registerVirtualModel: undefined as never });
		expect(() => registerWorkRoles(pi)).not.toThrow();
		// Its end alone, to take its listener off the bus a kind is said on.
		expect([...pi.recorded.handlers.keys()]).toEqual(["session_shutdown"]);
	});

	it("loads on a pi with no bus to hear a kind on", () => {
		const pi = fakePi({ events: undefined as never });
		expect(() => registerWorkRoles(pi)).not.toThrow();
	});

	it("listens for a session's start and its end alone, so no session pays for it at each turn", () => {
		const { pi } = session([FABLE]);
		expect([...pi.recorded.handlers.keys()]).toEqual([
			"session_shutdown",
			"session_start",
		]);
	});
});

describe("a session started on a role", () => {
	it("is moved onto the role's first candidate at the table's effort, and its log says so", async () => {
		const { pi, moved, levels, settledProviders, notices, start } = session([
			ASTRA,
			OPUS,
			FABLE,
		]);
		await start(FIND);
		expect(moved).toEqual([ASTRA]);
		expect(levels).toEqual(["high"]);
		expect(pi.recorded.entries).toEqual([
			{
				customType: ROLE_ENTRY,
				data: { role: "find", model: "openai/astra:high", rank: 0, passed: [] },
			},
		]);
		expect(settledProviders, "nothing to settle").toEqual([]);
		expect(notices, "nothing to warn of").toEqual([]);
	});

	it("passes over a candidate this machine can't ask, and its log names it", async () => {
		const { pi, moved, levels, start } = session([OPUS, FABLE]);
		await start(FIND);
		expect(moved).toEqual([OPUS]);
		expect(levels).toEqual(["medium"]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			rank: 1,
			passed: ["openai/astra:high"],
		});
	});

	it("settles a passed candidate's credentials before it passes it for good", async () => {
		const { pi, moved, settledProviders, start } = session([OPUS], {
			settles: [ASTRA],
			machine: NEON,
		});
		await start(FIND);
		expect(settledProviders, "the passed one's and the default's").toEqual([
			["openai", "google"],
		]);
		expect(moved, "the first choice, once pi knew it could ask it").toEqual([
			ASTRA,
		]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({ rank: 0, passed: [] });
	});

	it("keeps the effort the start itself named over the table's", async () => {
		const { pi, levels, start } = session([ASTRA], {
			argv: ["--model", "role/find:low"],
		});
		await start(FIND);
		expect(levels).toEqual(["low"]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			model: "openai/astra:low",
		});
	});

	it("puts back the level it was started at where neither the start's words nor the table names one", async () => {
		const { pi, moved, levels, start } = session([FABLE], { startedAt: "low" });
		await start({ provider: "role", id: "report" });
		expect(moved).toEqual([FABLE]);
		expect(levels, "pi's move had set its settings' default").toEqual(["low"]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			model: "anthropic/fable:low",
		});
	});

	it("says in its log the level pi held it to, not the one asked for", async () => {
		const { pi, levels, start } = session([ASTRA], { holdsTo: "medium" });
		await start(FIND);
		expect(levels, "the table's was asked for").toEqual(["high"]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			model: "openai/astra:medium",
		});
	});

	it("is moved onto the machine's default model where it can ask none of the role's", async () => {
		const { pi, moved, levels, trusts, start } = session([NEON], {
			machine: NEON,
		});
		await start(FIND);
		expect(moved).toEqual([NEON]);
		expect(levels, "the level pi started it at stands").toEqual(["xhigh"]);
		expect(pi.recorded.entries[0]?.data).toEqual({
			role: "find",
			model: "google/neon:xhigh",
			rank: -1,
			passed: ["openai/astra:high", "anthropic/opus:medium"],
		});
		expect(
			trusts.every((trusted) => !trusted),
			"the folder's own settings are read as the session trusts it",
		).toBe(true);
	});

	it("is moved onto the machine's default for a role the table leaves out", async () => {
		const { moved, start } = session([ASTRA, OPUS, FABLE], { machine: OPUS });
		await start({ provider: "role", id: "watch" });
		expect(moved).toEqual([OPUS]);
	});

	it("stays as it is where the machine's default is one it can't ask, is a role, or can't be read", async () => {
		const stays = async (machine: Given["machine"], why: string) => {
			// As pi lists them: the roles beside the models, each one it can ask.
			const { pi, moved, start } = session([NEON, FIND], { machine });
			await start(FIND);
			expect(moved, why).toEqual([]);
			expect(pi.recorded.entries, why).toEqual([]);
		};
		await stays(undefined, "settings that name no default");
		await stays(OPUS, "a default with no credentials here");
		await stays(FIND, "a default that is a role itself");
		await stays(() => {
			throw new Error("settings held by another process");
		}, "settings that can't be read");
	});

	it("stays as it is where pi refuses the move", async () => {
		const { pi, moved, start } = session([ASTRA], { refuses: [ASTRA] });
		await start(FIND);
		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("is told, and its log keeps, why the machine's own rows aren't read", async () => {
		const warning = "the roles section of /etc/config.json is not read: odd";
		const { pi, notices, start } = session([ASTRA], { warning });
		await start(FIND);
		expect(notices).toEqual([
			`role/find runs as the package ships it, since this machine's own rows are not read: ${warning}`,
		]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({ warning });
	});

	it("keeps the warning in its log where it has no window to say it in", async () => {
		const { pi, notices, start } = session([ASTRA], {
			warning: "odd",
			headless: true,
		});
		await start(FIND);
		expect(notices).toEqual([]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({ warning: "odd" });
	});
});

describe("a session started again on its role", () => {
	it("goes back onto the model that answered it last, at the effort it was asked at, whatever the table says now", async () => {
		const { pi, moved, levels, start } = session([ASTRA, OPUS], {
			branch: [levelled("high"), answer(ASTRA), levelled("low"), answer(OPUS)],
			startedAt: "max",
		});
		await start(FIND);
		expect(moved, "not the table's first").toEqual([OPUS]);
		expect(levels).toEqual(["low"]);
		expect(pi.recorded.entries, "its first start's entry stands").toEqual([]);
	});

	it("takes the effort its restart named over the one it was asked at", async () => {
		const { levels, start } = session([OPUS], {
			branch: [levelled("low"), answer(OPUS)],
			argv: ["--model", "role/find:high"],
		});
		await start(FIND);
		expect(levels).toEqual(["high"]);
	});

	it("settles the credentials of the model that answered it before giving it up", async () => {
		const { moved, settledProviders, start } = session([ASTRA], {
			branch: [answer(OPUS)],
			settles: [OPUS],
		});
		await start(FIND);
		expect(settledProviders).toEqual([["anthropic"]]);
		expect(moved, "not the table's first, which it could ask at once").toEqual([
			OPUS,
		]);
	});

	it("is resolved as a fresh start is where the model that answered it is gone or refused", async () => {
		const gone = session([ASTRA], { branch: [answer(NEON)] });
		await gone.start(FIND);
		expect(gone.moved, "a model pi no longer has").toEqual([ASTRA]);

		const refused = session([ASTRA, OPUS], {
			branch: [answer(OPUS)],
			refuses: [OPUS],
		});
		await refused.start(FIND);
		expect(refused.settledProviders, "asked once more, settled").toEqual([
			["anthropic"],
		]);
		expect(refused.moved, "a model pi won't move it to").toEqual([ASTRA]);
		expect(refused.pi.recorded.entries).toHaveLength(1);
	});

	it("counts a call that failed or was stopped as no answer", async () => {
		const { moved, levels, start } = session([ASTRA, OPUS], {
			branch: [
				{ type: "model_change" },
				{ type: "message", message: { role: "user" } },
				answer(OPUS, "error"),
				answer(OPUS, "aborted"),
			],
		});
		await start(FIND);
		expect(moved, "resolved by the table").toEqual([ASTRA]);
		expect(levels).toEqual(["high"]);
	});
});

describe("a session started on a plain model", () => {
	it("is left alone", async () => {
		const { pi, moved, levels, settledProviders, start } = session(
			[ASTRA, OPUS, FABLE],
			{ machine: FABLE, branch: [answer(ASTRA)] },
		);
		await start(OPUS);
		expect(moved).toEqual([]);
		expect(levels).toEqual([]);
		expect(settledProviders).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("is left alone on a model of a provider named role that is no role", async () => {
		const { moved, start } = session([ASTRA, NEON], { machine: NEON });
		await start({ provider: "role", id: "ponder" });
		expect(moved).toEqual([]);
	});
});

describe("a request made while the session is still on a role", () => {
	it("goes to the model that answered the session last, at the level it answered at", async () => {
		const { route } = session([ASTRA, OPUS]);
		expect(
			await route("find", {
				previous: { model: OPUS, thinkingLevel: "low" },
			}),
		).toEqual({ model: OPUS, thinkingLevel: "low" });
	});

	it("retries on the model that failed rather than rewriting the context to another", async () => {
		const { route } = session([ASTRA, OPUS]);
		expect(
			await route("find", {
				reason: "retry",
				failed: { model: OPUS },
				previous: { model: ASTRA, thinkingLevel: "high" },
			}),
		).toEqual({ model: OPUS, thinkingLevel: "xhigh" });
	});

	it("goes to the role's first candidate at the table's effort where nothing has answered yet", async () => {
		const { route } = session([OPUS]);
		expect(await route("find")).toEqual({
			model: OPUS,
			thinkingLevel: "medium",
		});
	});

	it("goes at the effort the start named, over the table's", async () => {
		const { route } = session([OPUS], { argv: ["--thinking", "low"] });
		expect(await route("find")).toMatchObject({ thinkingLevel: "low" });
	});

	it("goes to the machine's default model at the session's own level where the table names none it can ask", async () => {
		const { route } = session([NEON], { machine: NEON });
		expect(await route("find")).toEqual({
			model: NEON,
			thinkingLevel: "xhigh",
		});
	});

	it("fails saying which candidates it passed and what to do where there is no model to ask", async () => {
		const { route } = session([NEON]);
		await expect(route("find")).rejects.toThrow(
			/role\/find names no model this machine can ask.*openai\/astra:high, anthropic\/opus:medium.*pi's settings name no default model.*roles section/u,
		);
		await expect(route("watch")).rejects.toThrow("the table names none");
	});

	it("fails saying its settings couldn't be read, where that is why it has no default", async () => {
		const { route } = session([NEON], {
			machine: () => {
				throw new Error("pi's settings couldn't be read: held");
			},
		});
		await expect(route("find")).rejects.toThrow(
			"no default model is known to take their place (pi's settings couldn't be read: held)",
		);
	});
});

describe("how every role resolves in a session", () => {
	it("says each role's model, its rank and what it passed, in the order the roles are said", async () => {
		const { deps, ctx, settledProviders } = session([OPUS, FABLE], {
			machine: FABLE,
		});
		const { resolved, warning } = await resolvedHere(
			ctx(undefined) as never,
			deps,
		);
		expect(warning).toBeUndefined();
		expect(resolved.map((one) => one.role)).toEqual(WORK_ROLE_NAMES);
		expect(resolved.find((one) => one.role === "find")).toEqual({
			role: "find",
			model: OPUS,
			level: "medium",
			rank: 1,
			passed: ["openai/astra:high"],
		});
		expect(
			resolved.find((one) => one.role === "watch"),
			"a role the table leaves out runs on the machine's default",
		).toEqual({ role: "watch", model: FABLE, rank: -1, passed: [] });
		expect(settledProviders, "a reading settles nothing").toEqual([]);
	});

	it("hands on why the machine's own rows aren't read", async () => {
		const { deps, ctx } = session([OPUS], { warning: "the section is odd" });
		const { warning } = await resolvedHere(ctx(undefined) as never, deps);
		expect(warning).toBe("the section is odd");
	});
});
