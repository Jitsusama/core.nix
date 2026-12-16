/**
 * Whom a session may end: itself, and no other. Until 16 December a
 * session marked an orchestrator ended the sessions under its mark on
 * its machine; what a session ends now is found by `selfEndTarget`
 * alone, and the tool refuses any other address (hosted-end.test.ts).
 */

import { describe, expect, it } from "vitest";
import * as ending from "../../../lib/mesh/end.ts";
import { selfEndTarget } from "../../../lib/mesh/end.ts";

const owner = { pid: 4242, startedAt: 1, startTicks: 99 };

describe("ending a session by address", () => {
	it("finds a target for a session's own end alone", () => {
		expect(Object.keys(ending)).toEqual(["selfEndTarget"]);
	});
});

describe("a session ending its own conversation", () => {
	const inHost = {
		addresses: ["HOSTED"],
		session: "hosted-session",
		owner,
		hosted: { host: "work-background", conversation: "hosted-session" },
	};

	it("names its host and conversation, whatever sits above its work", () => {
		expect(selfEndTarget("hosted-session", "HOSTED", [inHost])).toEqual({
			address: "HOSTED",
			session: "hosted-session",
			owner: { ...owner, host: "work-background", session: "hosted-session" },
		});
	});

	it("names a pi of its own by its process alone, with no conversation to close", () => {
		const { hosted: _held, ...plain } = inHost;

		expect(selfEndTarget("hosted-session", "HOSTED", [plain])).toEqual({
			address: "HOSTED",
			session: "hosted-session",
			owner,
		});
	});

	it("names no host a pi of its own's owner carries, so its end closes no other conversation", () => {
		const carrying = {
			addresses: ["HOSTED"],
			session: "hosted-session",
			owner: { ...owner, host: "work-background", session: "another-session" },
		};

		expect(selfEndTarget("hosted-session", "HOSTED", [carrying])).toEqual({
			address: "HOSTED",
			session: "hosted-session",
			owner,
		});
	});

	it("is refused where its presence names no process, or doesn't read", () => {
		const refused = (present: Parameters<typeof selfEndTarget>[2]) => {
			const target = selfEndTarget("hosted-session", "HOSTED", present);
			return "refused" in target ? target.refused : undefined;
		};
		const { owner: _owner, ...unowned } = inHost;

		expect(refused([unowned])).toMatch(/names no process/);
		expect(refused([]), "no presence of its own").toMatch(
			/doesn't read here, so whether it runs in a pi host is not known/,
		);
		expect(refused([]), "no presence of its own").not.toMatch(
			/a pi of its own/,
		);
	});
});
