/**
 * A host that fails to say who is signed in lays no row for the
 * person's word.
 *
 * On 16 December a session edited a change it had put up itself, in
 * the person's own name. Its host answered the ask of who is signed
 * in with a 503, so the change couldn't be told from the person's
 * own, and the edit was held on a row for their yes. A later edit of
 * the same change went through, and the row stood on their list for
 * an act already done. A host's passing fault is no question for
 * them: it is asked once more, and where it fails again the session
 * is told to make the call again, with nothing held.
 */

import { describe, expect, it } from "vitest";
import { session, told, WINDOW } from "../../support/asked-review.ts";
import { aHomeEachCase, rowsHeard } from "../../support/held-rows.ts";

aHomeEachCase("host-failed-");

/** How a host fails to say who is signed in. */
const FAILS = {
	code: 1,
	stderr: "503: service unavailable: auth provider unavailable",
};

/** The host's answer that morgan, who wrote each change, is signed in. */
const MORGAN = { stdout: JSON.stringify({ login: "morgan", name: "Morgan" }) };

const UNTOLD = /^⊘ This change's host didn't say who is signed in \(.*503/;

/** Whether a command asks the host who is signed in. */
const asksWho = (command: readonly string[]): boolean =>
	command.join(" ").includes("api user");

/**
 * A started session over a change of the signed-in person's own, whose
 * host fails the first `failing` asks of who is signed in and answers
 * each after them, with the rows it raises.
 */
const over = async (pull: number, failing: number) => {
	const made = session([pull], { "api user": MORGAN });
	const answer = made.stub.exec.getMockImplementation();
	let asked = 0;
	made.stub.exec.mockImplementation(async (file, args = []) => {
		const said = await answer?.(file, args);
		if (said === undefined) throw new Error("the stub answers every command");
		if (!asksWho([file, ...args])) return said;
		asked += 1;
		return asked > failing ? said : { ...said, stdout: "", ...FAILS };
	});
	const { row } = rowsHeard();
	await made.stub.lifecycle.get("session_start")?.(
		{ type: "session_start", reason: "startup" },
		WINDOW,
	);
	const closes = () => made.call("review_offer", pull, { action: "close" });
	const writes = () =>
		made.stub.commands
			.map((command) => command.join(" "))
			.filter((line) => /^gh pr |--method|\bmutation\b|POST/.test(line));
	const asks = () => made.stub.commands.filter(asksWho).length;
	return { closes, row, writes, asks };
};

describe("an act on a change whose host fails to say who is signed in", () => {
	it("is done where the host says who on being asked once more", async () => {
		const { closes, row, writes, asks } = await over(61, 1);

		const closed = await closes();

		expect(closed).not.toContain("didn't say who is signed in");
		expect(writes()).not.toEqual([]);
		expect(row(), "a row for their word").toBeUndefined();
		expect(asks(), "asks of who is signed in").toBe(2);
	});

	it("lays no row and tells nobody where the host fails again, and says to call again", async () => {
		const { closes, row, writes, asks } = await over(
			62,
			Number.POSITIVE_INFINITY,
		);

		const refused = await closes();

		expect(refused).toMatch(UNTOLD);
		expect(refused).toContain(
			"That is the host's failure and no question for the person, so nothing is held for their word: make the same call again in a minute, and say it to them, in a line, only once it has failed this way three times.",
		);
		expect(refused).not.toContain("a plain yes typed there");
		expect(refused).not.toContain("on a row in their launcher");
		expect(row(), "a row for their word").toBeUndefined();
		expect(told, "what their window was told").toEqual([]);
		expect(writes()).toEqual([]);
		expect(asks(), "asks of who is signed in").toBe(2);
	});

	it("is done at the next call, once the host says who", async () => {
		const { closes, row, writes } = await over(63, 2);

		expect(await closes()).toMatch(UNTOLD);
		expect(writes()).toEqual([]);
		await closes();

		expect(writes()).not.toEqual([]);
		expect(row(), "a row for their word").toBeUndefined();
	});
});
