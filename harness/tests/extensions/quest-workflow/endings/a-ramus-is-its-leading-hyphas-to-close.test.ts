/**
 * A ramus is its leading hypha's to close, whoever's line the run
 * that made it was on.
 *
 * On 18 December a session called regress on a ramus under its own
 * hypha, in a run lines the person typed began. The ramus's record
 * named the person, since it was made in such a run, so the regress
 * was held for their word and its row rang on their machine while
 * their keys were in another session; the session took it back 15
 * seconds on. A piece cut off a hypha is part of that hypha's work,
 * and their say stays on the hypha that leads it.
 *
 * So a ramus is written as its leading hypha's as it is made, and one
 * whose record names the person is read so as it closes, while that
 * hypha stands. A regress of one raises no row and is never silent:
 * the session of the leading hypha is told what was given up and why,
 * in the act's own answer where it regresses the ramus itself and by
 * its address where another session does, and says it to the person
 * where they asked for the piece in words or it can't tell.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { discoverQuests } from "../../../../lib/internal/quest/discovery/discovery.ts";
import { questAddress } from "../../../../lib/mesh/address.ts";
import {
	type AddressPut,
	announceAddressRoad,
} from "../../../../lib/mesh/address-road.ts";
import type { NeedWent } from "../../../../lib/mesh/need-road.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, refused, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

aHomeEachCase("ramus-to-close-");

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "ramus-to-close-hyphae-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	vi.unstubAllEnvs();
});

/** Why a session says it gives a ramus up. */
const WHY = "the tide table already covers it";

/** What the mesh answers of words that went. */
const WENT: NeedWent = {
	sent: true,
	message: "ab12cd34",
	reached: ["SKIFF1"],
	said: "Sent as TERN22.",
};

/** Who a hypha's README says asked for it, or nothing where it says none. */
const askerIn = (path: string) =>
	/^asker: "?([^"\n]+)"?$/mu.exec(readFileSync(path, "utf8"))?.[1];

/** Have the README at `path` say the person asked for its hypha, as one made before did. */
const namesThePerson = (path: string) =>
	writeFileSync(
		path,
		readFileSync(path, "utf8").replace(/^asker: .*$/mu, "asker: person"),
	);

/** A hypha as the call that made it answered: its id and its README's path. */
interface Made {
	readonly id: string;
	readonly path: string;
}

/** What a session's log keeps of it calling a tool, which ends no run. */
const CALLS = {
	role: "assistant",
	stopReason: "toolUse",
	content: [{ type: "text", text: "On it." }],
};

/**
 * A session the person typed a line to, at work on it with no reply
 * yet, so that all it does is in a run on their line: on a hypha of
 * its own titled `title`, its rows shown to them, and the words it
 * puts to a cell by address kept in `puts`, which go as `went` says
 * or have no road where it is `off`.
 */
async function aSession(title: string, went: NeedWent | "off" = WENT) {
	const pi = fakePi();
	const puts: AddressPut[] = [];
	if (went !== "off") {
		announceAddressRoad(pi.events, () => async (put) => {
			puts.push(put);
			return went;
		});
	}
	const { state, ctx, act, row } = theirSession(root, ["make it so"], true, pi);
	const log = ctx.sessionManager as SessionManager;
	log.appendMessage({
		...CALLS,
		timestamp: Date.now(),
	} as unknown as Parameters<SessionManager["appendMessage"]>[0]);
	const own = succeeded(await act({ action: "create", title }))
		.details as unknown as Made;
	/** Cut a ramus titled `named` off the hypha `leading`. */
	const cuts = async (named: string, leading: string = own.id) =>
		succeeded(
			await act({
				action: "create",
				kind: "subquest",
				title: named,
				parent: leading,
			}),
		).details as unknown as Made;
	const regress = (id: string) => act({ action: "retire", id, reason: WHY });
	const statusOf = (id: string) =>
		discoverQuests(state.questsRoot).index.quests.get(id)?.doc.frontMatter
			.status;
	return { state, act, row, puts, own, cuts, regress, statusOf };
}

describe("a ramus a session cuts off its own hypha in a run the person's line began", () => {
	it("names the hypha that leads it as its asker, not the person", async () => {
		const { own, cuts } = await aSession("Calm Water");

		const ramus = await cuts("The Far Gate");

		expect(askerIn(ramus.path)).toBe(questAddress(own.id));
	});

	// Counted on 18 December: the row rang on their machine while their
	// keys were in another session, and was taken back 15 seconds on.
	it("regresses on that session's word and raises no row", async () => {
		const { row, cuts, regress, statusOf } = await aSession("Calm Water");
		const ramus = await cuts("The Far Gate");

		succeeded(await regress(ramus.id));

		expect(statusOf(ramus.id)).toBe("retired");
		expect(row(), "a row was raised for the hypha's own piece").toBeUndefined();
	});

	it("tells that session, in the regress's own answer, to say what was given up where they asked for it or it can't tell", async () => {
		const { puts, cuts, regress } = await aSession("Calm Water");
		const ramus = await cuts("The Far Gate");

		const said = succeeded(await regress(ramus.id)).message;

		expect(said).toContain(
			"«The Far Gate» was a ramus of the hypha this session extends, which is that hypha's to close, so the person is told of its regress by nothing but you. Where they asked for that piece in words, or you can't tell whether they did, say in your next reply to them that it was given up and why.",
		);
		expect(puts, "the session was told by a message to itself").toEqual([]);
	});

	it("autolyses on that session's word with nothing said of giving it up", async () => {
		const { act, row, puts, cuts, statusOf } = await aSession("Calm Water");
		const ramus = await cuts("The Far Gate");

		const said = succeeded(
			await act({ action: "conclude", id: ramus.id }),
		).message;

		expect(statusOf(ramus.id)).toBe("concluded");
		expect(row(), "a row was raised for the hypha's own piece").toBeUndefined();
		expect(said).not.toContain("given up");
		expect(puts).toEqual([]);
	});
});

describe("a hypha no other leads, made in a run the person's line began", () => {
	it("names the person as its asker, and its regress is held on a row", async () => {
		const { row, own, regress, statusOf } = await aSession("Calm Water");

		const held = refused(await regress(own.id));

		expect(askerIn(own.path)).toBe("person");
		expect(held.guidance).toContain(
			"The person asked for the hypha Calm Water",
		);
		expect(statusOf(own.id)).toBe("active");
		expect(row(), "no row was raised for theirs").toBeDefined();
	});
});

describe("a ramus a session cuts off another session's hypha in a run the person's line began", () => {
	it("names the hypha that leads it as its asker, not the person and not the hypha its maker is on", async () => {
		const leads = await aSession("Calm Water");
		const other = await aSession("Far Shore");

		const ramus = await other.cuts("The Far Gate", leads.own.id);

		expect(askerIn(ramus.path)).toBe(questAddress(leads.own.id));
	});

	it("regresses with no row, and says what was given up and why to the leading hypha's session by its address", async () => {
		const leads = await aSession("Calm Water");
		const other = await aSession("Far Shore");
		const ramus = await other.cuts("The Far Gate", leads.own.id);

		const said = succeeded(await other.regress(ramus.id)).message;

		expect(other.statusOf(ramus.id)).toBe("retired");
		expect(other.row(), "a row was raised for a ramus").toBeUndefined();
		expect(other.puts).toHaveLength(1);
		expect(other.puts[0]?.to).toBe(questAddress(leads.own.id));
		expect(other.puts[0]?.text).toBe(
			`The ramus «The Far Gate» (${ramus.id}), which the hypha you extend leads, was regressed by the session that sends this: «${WHY}». A ramus is its leading hypha's to close, so the person is told of its regress by nothing but you. Where they asked for that piece in words, or you can't tell whether they did, say in your next reply to them that it was given up and why.`,
		);
		expect(said).toContain(
			`What was given up and why was said to ${questAddress(leads.own.id)}, the hypha that leads «The Far Gate» (ab12cd34): its session says it to the person where they asked for that piece or it can't tell.`,
		);
	});

	it("tells the session that regresses it to say so by address itself, where it is off the mesh", async () => {
		const leads = await aSession("Calm Water");
		const other = await aSession("Far Shore", "off");
		const ramus = await other.cuts("The Far Gate", leads.own.id);

		const said = succeeded(await other.regress(ramus.id)).message;

		expect(said).toContain(
			`What was given up was said to nobody: this session is off the mesh, so it has no road to ${questAddress(leads.own.id)}, the hypha that leads «The Far Gate». Say to ${questAddress(leads.own.id)} by its address that the ramus was regressed and why or, where no cell answers there, write it into that hypha's Journey (\`journal\` with the id ${questAddress(leads.own.id)}), before this session ends.`,
		);
	});

	it("tells that session the same where the mesh reaches no cell by the leading hypha's address", async () => {
		const leads = await aSession("Calm Water");
		const other = await aSession("Far Shore", { ...WENT, reached: [] });
		const ramus = await other.cuts("The Far Gate", leads.own.id);

		const said = succeeded(await other.regress(ramus.id)).message;

		expect(said).toContain(
			`What was given up was said to nobody: the mesh took it for ${questAddress(leads.own.id)}, the hypha that leads «The Far Gate», and reached no cell by that address.`,
		);
	});
});

describe("a ramus made by a session on no hypha that the person once typed to", () => {
	it("names the hypha that leads it as its asker, in a run the harness began", async () => {
		const leads = await aSession("Calm Water");
		const { ctx, act } = theirSession(root, ["make it so"], true);
		const log = ctx.sessionManager as SessionManager;
		const keeps = (entry: object) =>
			log.appendMessage({
				...entry,
				timestamp: Date.now(),
			} as unknown as Parameters<SessionManager["appendMessage"]>[0]);
		keeps({ ...CALLS, stopReason: "stop" });
		keeps({
			role: "user",
			content: automatedText("a peer is asking", "And the gate?"),
		});

		const ramus = succeeded(
			await act({
				action: "create",
				kind: "subquest",
				title: "The Far Gate",
				parent: leads.own.id,
			}),
		).details as unknown as Made;

		expect(askerIn(ramus.path)).toBe(questAddress(leads.own.id));
	});
});

describe("a ramus whose record names the person, as one made before did", () => {
	it("regresses on the word of the leading hypha's session while that hypha stands, raises no row and journals how it was read", async () => {
		const { row, own, cuts, regress, statusOf } = await aSession("Calm Water");
		const ramus = await cuts("The Far Gate");
		namesThePerson(ramus.path);

		const said = succeeded(await regress(ramus.id)).message;

		expect(statusOf(ramus.id)).toBe("retired");
		expect(row(), "a row was raised for the hypha's own piece").toBeUndefined();
		expect(said).toContain("say in your next reply to them");
		expect(journeyOf(dirname(ramus.path))).toContain(
			`Closed on its session's word as work of the hypha ${questAddress(own.id)}, which leads it: its record names the person, and a ramus is its leading hypha's to close while that hypha stands.`,
		);
	});

	it("regresses on its own session's word, which says it to the leading hypha's session by address", async () => {
		const leads = await aSession("Calm Water");
		const ramus = await leads.cuts("The Far Gate");
		namesThePerson(ramus.path);
		const its = await aSession("Far Shore");
		succeeded(await its.act({ action: "load", id: ramus.id }));

		succeeded(await its.regress(ramus.id));

		expect(its.statusOf(ramus.id)).toBe("retired");
		expect(its.row(), "a row was raised for a ramus").toBeUndefined();
		expect(its.puts.map((put) => put.to)).toEqual([questAddress(leads.own.id)]);
	});

	it("autolyses with a line unticked on its session's word, the line put to the hypha that leads it", async () => {
		const { act, row, puts, own, cuts, statusOf } =
			await aSession("Calm Water");
		const ramus = await cuts("The Far Gate");
		namesThePerson(ramus.path);
		writeFileSync(
			ramus.path,
			`${readFileSync(ramus.path, "utf8")}\n- [ ] Fit the rudder pin\n`,
		);
		succeeded(await act({ action: "load", id: ramus.id }));

		succeeded(await act({ action: "conclude", id: ramus.id }));

		expect(statusOf(ramus.id)).toBe("concluded");
		expect(row(), "a row was raised for the hypha's own piece").toBeUndefined();
		expect(puts.map((put) => put.to)).toEqual([questAddress(own.id)]);
		expect(puts[0]?.text).toContain("- [ ] Fit the rudder pin");
	});

	it("stays held for their word where the hypha that led it is sealed", async () => {
		const leads = await aSession("Calm Water");
		const ramus = await leads.cuts("The Far Gate");
		namesThePerson(ramus.path);
		const leading = leads.own.path;
		writeFileSync(
			leading,
			readFileSync(leading, "utf8").replace(
				/^status: active$/mu,
				"status: retired",
			),
		);
		const its = await aSession("Far Shore");

		const held = refused(await its.regress(ramus.id));

		expect(held.guidance).toContain(
			"The person asked for the hypha The Far Gate",
		);
		expect(its.statusOf(ramus.id)).toBe("active");
		expect(its.row(), "no row was raised for theirs").toBeDefined();
	});
});
