// What the tests of the door's judge share: the account seated on the
// room, what a request is judged by, a request written as one line, and
// the verdict that asks about one change.

import type {
	CloudRequest,
	RequestJudgement,
} from "../../../../../lib/core/internal/guardian/cloud-request.ts";

export const SEATED = "pi-agents@acme-rooms.iam.gserviceaccount.com";

/**
 * What a request is judged by: production's one project, the seated
 * account's tokens, and `buckets`, each with the project it lies in.
 */
export function judgementOf(
	buckets: [string, string | undefined][],
): RequestJudgement {
	return {
		projects: [{ id: "acme-prod", number: "123456789012" }],
		tokensFor: [SEATED],
		buckets: new Map<string, string | undefined>(buckets),
	};
}

/** A request from `METHOD host/path`, with a body where one is given. */
export function request(line: string, body?: unknown): CloudRequest {
	const [method = "", url = ""] = line.split(" ");
	const cut = url.indexOf("/");
	return {
		method,
		host: url.slice(0, cut),
		target: url.slice(cut),
		...(body === undefined ? {} : { body: JSON.stringify(body) }),
	};
}

/** The verdict that asks about one change, for this reason. */
export function asks(production: boolean, why: string) {
	return { pass: false, ask: [{ production, why }], recorded: [] };
}
