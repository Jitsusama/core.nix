/**
 * Steers left in a session's inbox before it starts, as the launcher
 * leaves a Pause on a parked row, for the tests of a start over one:
 * the inbox itself, what is left in it, and a Pause taken back while
 * the start is open still.
 */

import {
	mkdirSync,
	readdirSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { sessionAddress } from "../../../../lib/mesh/address.ts";
import { inboxOf } from "../../../../lib/mesh/steer.ts";
import { until } from "../../../support/until.ts";
import { fixture, session } from "./mesh.ts";

/** The session's steer inbox, named in the fixture's paths. */
export function itsInbox(): string {
	const steer = join(fixture.root, "steer");
	fixture.paths = { ...fixture.paths, steer };
	return inboxOf(steer, sessionAddress(session));
}

/** Steers left in the session's inbox before it starts, in this order. */
export function left(...steers: Record<string, string>[]): void {
	const inbox = itsInbox();
	mkdirSync(inbox, { recursive: true });
	const from = Date.now() - 60 * 1000;
	steers.forEach((body, at) => {
		const name = join(inbox, `${from + at}-0a1${at}.json`);
		const said = { at: new Date(from + at).toISOString(), ...body };
		writeFileSync(`${name}.tmp`, JSON.stringify(said));
		renameSync(`${name}.tmp`, name);
	});
}

/**
 * Takes back the Pause left for the session before its first look,
 * has it `look`, and waits that look out: a stop a cell signed does
 * nothing, and its going says the look has taken the inbox.
 */
export async function pauseTakenBack(look: () => unknown): Promise<void> {
	const inbox = itsInbox();
	for (const name of readdirSync(inbox)) rmSync(join(inbox, name));
	left({ act: "stop", from: "WCJQSG" });
	await look();
	await until(
		"the first look",
		() => !readdirSync(inbox).some((name) => name.endsWith("-0a10.json")),
		10_000,
	);
}
