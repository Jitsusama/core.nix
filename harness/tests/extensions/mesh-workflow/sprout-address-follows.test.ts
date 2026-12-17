/**
 * What mesh_sprout says of the address of the session it starts,
 * where no id minted for that session's hypha went with the ask;
 * where one did, sprout-address-said.test.ts.
 *
 * The person, 9 December 2026: "please give me the cell id of the
 * cell created so i can follow along". The node answers a start
 * before its session stands, so no answer holds an address, and a
 * session read nothing that said one would come: it told the person
 * a machine and a hold, which name no cell they can follow. Where the
 * node sends it, the address comes after, in a finding of the node's
 * to the session that asked, so the answer says to look for it there
 * and to pass it on to a person who asked for the start.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import { sproutFrom } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import type { Ran, RunProgram } from "../../../lib/mesh/sprout.ts";
import { startSession } from "./support/mesh.ts";

afterEach(() => {
	vi.unstubAllEnvs();
});

/** A runner that answers `ran` whatever it is asked. */
const answering =
	(ran: Ran): RunProgram =>
	async () =>
		ran;

/** What the node answers of a session it started. */
const STARTED = JSON.stringify({
	Ok: {
		Started: {
			machine: "skiff",
			held: "01JHELD",
			folder: "/home/joel/src/core.nix",
			attach: ["mycelium", "attach", "01JHELD"],
		},
	},
});

/** What a worker's sprout answers: the lane's hold and its machine. */
const SPROUTED = JSON.stringify({
	Ok: { Sprouted: { held: "221afaaf", machine: "skiff" } },
});

/** A worker's own machine, which names each start it asks beside it. */
const worker = { worker: true, name: () => "sprout-17-4bca" };

/** That the address is not in the answer, and where it comes from. */
const FOLLOWS =
	/Its address is not in this answer: where the node sends it, a finding that opens with the address comes to this session once the new session stands\./u;

/** What to do with it where the person asked for the start. */
const PASSED_ON =
	/Where the person asked for this start, tell them in this reply that its address follows, and say it to them in the reply that reads that finding\./u;

/** The words of an answer. */
const said = (answer: { content: readonly { text: string }[] }): string =>
	answer.content.map((part) => part.text).join("");

describe("what mesh_sprout says of the address of the session it starts", () => {
	it("says of a session the node started that its address follows in a finding", async () => {
		const answer = await sproutFrom(
			{ words: "tea" },
			"/work",
			"42P0R4",
			answering({ code: 0, stdout: STARTED, stderr: "" }),
		);

		expect(said(answer)).toMatch(FOLLOWS);
		expect(said(answer)).toMatch(PASSED_ON);
	});

	it("keeps the command that joins it as the answer's last words", async () => {
		const answer = await sproutFrom(
			{ words: "tea" },
			"/work",
			"42P0R4",
			answering({ code: 0, stdout: STARTED, stderr: "" }),
		);

		expect(said(answer)).toMatch(/with: mycelium attach 01JHELD$/u);
	});

	it("says the same of a lane begun under a name beside a worker's machine", async () => {
		const answer = await sproutFrom(
			{ words: "tea", machine: "skiff" },
			"/work",
			"42P0R4",
			answering({ code: 0, stdout: SPROUTED, stderr: "" }),
			undefined,
			worker,
		);

		expect(said(answer)).toMatch(/^Sprouted on skiff, held there as 221afaaf/u);
		expect(said(answer)).toMatch(FOLLOWS);
		expect(said(answer)).toMatch(PASSED_ON);
	});

	it("says the same of a lane that was asked and may not yet run", async () => {
		const answer = await sproutFrom(
			{ words: "tea" },
			"/work",
			"42P0R4",
			answering({ code: 0, stdout: SPROUTED, stderr: "" }),
			undefined,
			worker,
		);

		expect(said(answer)).toMatch(/^Asked on skiff, held there as 221afaaf/u);
		expect(said(answer)).toMatch(FOLLOWS);
		expect(said(answer)).toMatch(PASSED_ON);
	});

	it("says nothing of an address where nothing started", async () => {
		const answer = await sproutFrom(
			{ words: "tea" },
			"/work",
			"42P0R4",
			answering({
				code: 1,
				stdout: `${JSON.stringify({ Err: "no machine takes it" })}\n`,
				stderr: "",
			}),
		);

		expect(said(answer)).toMatch(/^⊘ Nothing was sprouted: /u);
		expect(said(answer)).not.toMatch(/address/u);
	});

	it("says in the tool's own words that the address is said or follows, and is passed on", async () => {
		const started = await startSession();
		const tool = started.tools.get("mesh_sprout") as unknown as {
			description?: string;
		};

		expect(tool.description).toMatch(
			/The answer says the address the new session will stand as, or that none is known yet\. Where the node sends it, a finding follows once that session stands, opening with the address it stands as\. A start the person asked for is told to them with its address in the first reply that reads one\.$/u,
		);
	});
});
