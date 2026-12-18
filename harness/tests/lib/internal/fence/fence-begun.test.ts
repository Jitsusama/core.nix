/**
 * How a session an agent started on the person's own machine was begun:
 * listed fenced by default or with none and why, settled under its
 * session once it stands, and what a refusal in it ends on.
 */

import { mkdtempSync, readdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	begunAs,
	begunHere,
	FENCED_AT_HOME,
	sayBegun,
	settleBegun,
	wayBack,
	wayBackOf,
} from "../../../../lib/internal/fence/fence-begun.ts";
import { afterNone } from "../../../../lib/internal/fence/fence-begun-again.ts";
import { routedSigning } from "../../../../lib/internal/fence/fence-git-route.ts";
import { liftFence } from "../../../../lib/internal/fence/fence-lifted.ts";
import { endedOn } from "../../../../lib/internal/fence/fence-route.ts";

const SESSION = "019a0000-0000-7000-8000-000000000001";
const HYPHA = "QEST-20261218-HARBOR";
const STARTER = "TERN01";

let folder: string;

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "fence-begun-"));
});

describe("how a start was begun", () => {
	it("keeps a default with who started it, and a none with its why", () => {
		sayBegun(HYPHA, { fence: "default", by: STARTER }, folder);
		sayBegun(
			SESSION,
			{ fence: "none", why: " needs\ngcloud ", by: STARTER },
			folder,
		);
		expect(begunAs(HYPHA, folder)).toEqual({ fence: "default", by: STARTER });
		expect(begunAs(SESSION, folder)).toEqual({
			fence: "none",
			why: "needs gcloud",
			by: STARTER,
		});
	});

	it("says nothing of a start nobody listed, or of a listing it can't read", () => {
		writeFileSync(join(folder, `${SESSION}.json`), "{");
		writeFileSync(join(folder, `${HYPHA}.json`), '{"fence":"none"}');
		expect(begunAs(SESSION, folder)).toBeUndefined();
		expect(begunAs(HYPHA, folder), "a none with no why").toBeUndefined();
		expect(begunAs("QEST-20261218-ABSENT", folder)).toBeUndefined();
	});

	it("takes no key that could leave its folder", () => {
		expect(() =>
			sayBegun("../elsewhere", { fence: "default" }, folder),
		).toThrow();
		expect(begunAs("../elsewhere", folder)).toBeUndefined();
	});

	it("reads a fresh pi's start under the hypha it loads, and a reopened one's under its session", () => {
		sayBegun(HYPHA, { fence: "default", by: STARTER }, folder);
		sayBegun(SESSION, { fence: "none", why: "the desktop" }, folder);
		const env = { QUEST_WORKFLOW_AUTOLOAD_ID: HYPHA };
		expect(begunHere(env, ["node", "pi"], folder)?.fence).toBe("default");
		expect(
			begunHere(env, ["node", "pi", "--session", SESSION], folder)?.fence,
		).toBe("none");
	});

	it("lists a session under its id once it stands, and takes its hypha's listing off", () => {
		sayBegun(HYPHA, { fence: "default", by: STARTER }, folder);
		expect(settleBegun(HYPHA, SESSION, folder), "its listing is moved").toBe(
			true,
		);
		expect(begunAs(SESSION, folder)).toEqual({ fence: "default", by: STARTER });
		expect(readdirSync(folder)).toEqual([`${SESSION}.json`]);
		expect(settleBegun(HYPHA, SESSION, folder), "nothing left to settle").toBe(
			false,
		);
		expect(settleBegun(undefined, SESSION, folder), "handed no hypha").toBe(
			false,
		);
	});

	// The risk desk, 18 December: a none listed under a hypha whose pi
	// never stood stayed, and lifted the fence a later start on that
	// hypha declared, so none was had over a declared fence by order.
	it("reads a hypha's listing only for the start it was written for: an old one says nothing", () => {
		const said = new Date("2026-12-18T05:00:00Z");
		sayBegun(HYPHA, { fence: "none", why: "the desktop" }, folder, said);
		const env = { QUEST_WORKFLOW_AUTOLOAD_ID: HYPHA };
		const argv = ["node", "pi"];

		const soon = new Date("2026-12-18T05:14:00Z");
		expect(begunHere(env, argv, folder, soon)?.fence).toBe("none");
		const later = new Date("2026-12-18T05:16:00Z");
		expect(begunHere(env, argv, folder, later)).toBeUndefined();
		expect(
			settleBegun(HYPHA, SESSION, folder, later),
			"an old one is not settled",
		).toBe(false);
		expect(begunAs(SESSION, folder)).toBeUndefined();
		expect(readdirSync(folder), "and is taken off").toEqual([]);

		// The risk desk again: one dated ahead read as fresh until that day.
		sayBegun(HYPHA, { fence: "none", why: "the desktop" }, folder, later);
		const before = new Date("2026-12-18T05:14:00Z");
		expect(
			begunHere(env, argv, folder, before),
			"one dated ahead of now says nothing",
		).toBeUndefined();
	});

	it("keeps a session's own word over its hypha's next start", () => {
		sayBegun(SESSION, { fence: "none", why: "the desktop" }, folder);
		sayBegun(HYPHA, { fence: "default", by: STARTER }, folder);
		expect(
			settleBegun(HYPHA, SESSION, folder),
			"nothing is moved over it",
		).toBe(false);
		expect(begunAs(SESSION, folder)?.fence).toBe("none");
	});
});

// Red for the way back: on 18 December a cell fenced at home had no
// words for what to do when the fence refused its work, and its starter
// no word to begin it again by.
describe("a refusal in a session begun fenced by default", () => {
	const refused = [
		{ type: "text", text: "error: gpg failed to sign the data" },
	] as const;

	// Red for a host: on 18 December a session the background host held on
	// the desktop, begun fenced by default, had its refused command end on
	// no way back. Its shell read how it was begun from an environment
	// that names no hypha, before its start had listed it under its id.
	it("ends on the way back in a hosted session, whose environment names no hypha", () => {
		sayBegun(HYPHA, { fence: "default", by: STARTER }, folder);
		const hosted = { PI_SESSION_ID: SESSION };
		const started = wayBack(begunHere(hosted, ["node", "pi"], folder));
		expect(started, "as its shell is drawn, nothing is read").toBeUndefined();
		expect(
			wayBackOf(SESSION, started, folder),
			"nor before its start settles it",
		).toBeUndefined();

		settleBegun(HYPHA, SESSION, folder);

		expect(wayBackOf(SESSION, started, folder)).toContain(
			`its starter, ${STARTER}, by address`,
		);
	});

	it("keeps what its start read where its id is listed nowhere", () => {
		expect(wayBackOf(SESSION, "as its start read it", folder)).toBe(
			"as its start read it",
		);
	});

	it("ends on its starter's address and how that cell begins it again with none", () => {
		sayBegun(SESSION, { fence: "default", by: STARTER }, folder);
		const back = wayBack(begunAs(SESSION, folder));
		const routed = routedSigning(refused, () => {}) ?? [];
		const ended = endedOn(routed, back ?? "");
		const last = ended.at(-1)?.text ?? "";
		expect(back).toBeDefined();
		expect(last).toMatch(/^error: gpg failed to sign the data/);
		expect(last).toContain("work record");
		expect(last.trimEnd().split("\n").at(-1)).toBe(back);
		expect(back).toContain(`its starter, ${STARTER}, by address`);
		expect(back).toContain("begin it again with none");
		expect(back).toContain("fence none and the reason");
		expect(back).toContain("keeps this session and its log");
	});

	// 18 December: a cell begun again kept the node's refusals, since its
	// node judges a sense by the strictest fence it ever saw the session
	// in, and the words had promised it everything back. The node is now
	// asked to lower that fence, but only for a session that has ended,
	// and a node older than the ask lowers nothing.
	it("says what brings back what the node refuses a session once seen fenced, and the way where it doesn't", () => {
		const back = wayBack({ fence: "default", by: STARTER }) ?? "";
		expect(back, "what a begin-again always frees").toContain(
			"its commands run with no fence from its next",
		);
		expect(back, "what the node refuses, by example").toContain(
			"as a sense of Slack or mail where its table keeps those for unfenced cells, comes back",
		);
		expect(back, "what brings it back").toContain(
			"comes back only where the node lowers the fence it kept",
		);
		expect(back, "when the node is asked to").toContain(
			"where the session has ended before it is begun again",
		);
		expect(back, "and the way where it didn't").toContain(
			"Where it didn't, ask for a fresh session with none in its place.",
		);
		expect(
			back,
			"it no longer says a begin-again never brings it back",
		).not.toContain("stays refused to this session");
	});

	it("names the senses among what a cell fenced at home is refused", () => {
		expect(FENCED_AT_HOME).toContain("senses on Slack and mail.");
	});

	// A machine's owner may let the daemon of the home's devices through
	// its fence (`fence-machine-through.ts`), so the words say them
	// refused only where no door is laid: said refused everywhere, a
	// starter on a machine that lays one would ask for no fence at all.
	it("says home devices are refused only where no door is laid", () => {
		expect(FENCED_AT_HOME).toContain("home devices where no door is laid,");
	});

	// 18 December: the words said a fenced cell at home is refused senses
	// on changes, and the proof start there, fenced by default, was taken
	// one: its node's table opens that repository's changes to every cell,
	// and the forges a fence's own doors reach to a fenced one. Which
	// senses a fence costs is the table's to say, so no words here say a
	// change is refused, to a starter or in a refusal's way back.
	it("says of no change that a fenced cell is refused a sense on it", () => {
		const back = wayBack({ fence: "default", by: STARTER }) ?? "";
		const none = afterNone({
			session: SESSION,
			lowering: { kind: "unknown" },
		});
		for (const said of [FENCED_AT_HOME, back, none]) {
			expect(said).toMatch(/Slack (and|or) mail/);
			expect(said).not.toMatch(/\bchanges?\b(?! host)/);
		}
	});

	it("names the cell that started it where no address was kept", () => {
		expect(wayBack({ fence: "default" })).toContain(
			"the cell that started it, by address",
		);
	});

	it("has no way back where its fence was no default: a none, or a start nobody listed", () => {
		expect(wayBack({ fence: "none", why: "the desktop" })).toBeUndefined();
		expect(wayBack(undefined)).toBeUndefined();
	});

	it("is begun again with none by listing its session: its pi lifts the fence it was declared", () => {
		const started = () => ({ PI_SANDBOX: "fence", PI_FENCE_DECLARED: "1" });
		const argv = ["node", "pi", "--session", SESSION];
		const none = (env: NodeJS.ProcessEnv) =>
			begunHere(env, argv, folder)?.fence === "none";
		const fenced = started();
		expect(
			liftFence(fenced, "linux", () => "outside", none),
			"a default is not lifted",
		).toBe(false);
		expect(fenced.PI_SANDBOX, "a default keeps its fence").toBe("fence");
		sayBegun(SESSION, { fence: "none", why: "gcloud", by: STARTER }, folder);
		const again: NodeJS.ProcessEnv = started();
		expect(
			liftFence(again, "linux", () => "outside", none),
			"one listed none is lifted",
		).toBe(true);
		expect(again).toEqual({});
	});

	it("never lifts strict, whatever its starter listed", () => {
		sayBegun(SESSION, { fence: "none", why: "gcloud" }, folder);
		const env = { PI_SANDBOX: "strict" };
		expect(
			liftFence(
				env,
				"linux",
				() => "outside",
				() => true,
			),
			"strict is not lifted",
		).toBe(false);
		expect(env.PI_SANDBOX).toBe("strict");
	});
});
