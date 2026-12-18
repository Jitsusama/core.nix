/**
 * A conversation a host opens for a kind of work runs on the model its
 * machine's roles table names for that kind. A start hands the kind on
 * by one of two roads, and on a machine whose sessions live in a
 * shared host either is an open, with no command line of the
 * conversation's own. A spawn names the kind's role as the session's
 * model, `role/find`. A sprout names no model: its node lays the kind
 * in the seed the open carries (lib/roles/handed.ts), and the session
 * starts on its machine's default. Either is moved onto the role's
 * model there as in a pi started alone
 * (extensions/model-roles-workflow/started.ts).
 *
 * The table's row names the scripted provider's second model, and the
 * seal's settings default to its first, so an answer from the second
 * is the table's doing. Runs on the host's pi, as support/host-pi.ts
 * finds it, skipped saying why without one.
 */

import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { roleStartedUnder } from "../../../lib/ledger/index.ts";
import { ROLE_ENTRY, ROLE_PROVIDER } from "../../../lib/roles/index.ts";
import {
	type HostProcess,
	type Opening,
	PI_ENGINE,
	startHost,
} from "./support/host-process.ts";
import {
	answeredLast,
	entriesOf,
	onHostPi,
	ROUND_TRIP_MS,
	untilAnswered,
} from "./support/hosted-case.ts";
import { harnessUnder } from "./support/quests.ts";
import { SCRIPTED, SCRIPTED_TOO, WHOAMI } from "./support/scripted-model.ts";
import { type Seal, seal } from "./support/seal.ts";

let sealed: Seal;
let host: HostProcess | undefined;
beforeEach(async () => {
	sealed = await seal();
	host = undefined;
});
afterEach(async () => {
	await host?.kill();
	await sealed.dispose();
});

/** What the host wrote, for a failure. */
function said(): string {
	return `The host wrote:\n${host?.errors()}`;
}

/** The model the table names for finding out, as a row writes it. */
const NAMED = `${SCRIPTED_TOO.provider}/${SCRIPTED_TOO.id}`;

/** Lay a roles table under the seal whose row for finding out names {@link NAMED}. */
async function tableNamesFind(): Promise<void> {
	const config = harnessUnder(sealed, "XDG_CONFIG_HOME");
	await mkdir(config, { recursive: true });
	await writeFile(
		join(config, "config.json"),
		JSON.stringify({
			version: 1,
			sections: { roles: { table: { find: [NAMED] } } },
		}),
	);
}

/** A way a start hands its kind on, the open it makes, and what its log then keeps beside the role. */
type Road = readonly [string, Opening, Record<string, string>];

const ROADS: readonly Road[] = [
	[
		"opened on a role",
		{ model: { provider: ROLE_PROVIDER, id: "find" }, first: WHOAMI },
		{},
	],
	[
		"whose seed hands it a kind of work, naming no model",
		{ sprout: JSON.stringify({ v: 1, words: WHOAMI, kind: "find" }) },
		{ kind: "find" },
	],
];

it.for(ROADS)(
	"a conversation %s answers on the model its table names",
	{ timeout: ROUND_TRIP_MS },
	async ([_how, opening, logged], { skip }) => {
		await onHostPi(skip, said, async (pi) => {
			await tableNamesFind();
			host = await startHost({
				seal: sealed,
				engine: PI_ENGINE,
				env: { PI_HOST_PACKAGE_DIR: pi },
			});
			const folder = join(sealed.home, "work");
			await mkdir(folder, { recursive: true });

			const opened = await host.open(folder, opening);
			await untilAnswered("the first words are answered", async () =>
				answeredLast(opened.file),
			);

			const entries = entriesOf(opened.file);
			expect(
				entries.find((entry) => entry.customType === ROLE_ENTRY)?.data,
				"the log keeps what the role was moved onto",
				// The scripted model reasons at no effort, which the entry says.
			).toMatchObject({
				role: "find",
				model: `${NAMED}:off`,
				passed: [],
				...logged,
			});
			const answers = entries
				.map((entry) => entry.message)
				.filter(
					(message): message is Record<string, unknown> =>
						typeof message === "object" &&
						message !== null &&
						Reflect.get(message, "role") === "assistant",
				);
			expect(
				answers.map((message) => `${message.provider}/${message.model}`),
				"every answer came from the table's model",
			).toEqual(answers.map(() => NAMED));
			expect(answers.length, "it answered").toBeGreaterThan(0);
			// Spend by role reads the log as pi wrote it, in pi's own order.
			expect(
				roleStartedUnder(entries.map((entry) => JSON.stringify(entry))),
				"the role spend counts its turns under",
			).toBe("find");
			// The move is this session's alone: what the machine starts the
			// next session on stays as its settings said.
			const settings = JSON.parse(
				await readFile(
					join(sealed.home, ".pi", "agent", "settings.json"),
					"utf8",
				),
			);
			expect(settings, "the machine's default model").toMatchObject({
				defaultProvider: SCRIPTED.provider,
				defaultModel: SCRIPTED.id,
			});
		});
	},
);
