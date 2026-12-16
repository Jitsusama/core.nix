// A stand-in for pi in RPC mode, as far as the restart probe drives one, run by node for tests/scripts/lay-cost.test.ts and tests/lib/internal/cache/restart-probe.test.ts.
//
// It takes a prompt on stdin, sends the provider its models file names
// one request, says it settled, and ends as stdin closes. The request
// is what `request.json` in the tree it was told to load holds, with
// the prompts the session was given so far, kept in its session folder
// as pi keeps a session, and what it was started with, so a case reads
// back what the probe set around a pi.

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const args = process.argv.slice(2);
const after = (flag: string): string => args[args.indexOf(flag) + 1] ?? "";
const root = after("--extension");
const sessions = after("--session-dir");
const continued = args.includes("--continue");
const env = process.env;
const models = JSON.parse(
	readFileSync(join(env.PI_CODING_AGENT_DIR ?? "", "models.json"), "utf8"),
);

/** The prompts this session was given, this one included. */
function saidWith(message: string): string[] {
	mkdirSync(sessions, { recursive: true });
	const log = join(sessions, "said.json");
	const said: string[] = continued ? JSON.parse(readFileSync(log, "utf8")) : [];
	said.push(message);
	writeFileSync(log, JSON.stringify(said));
	return said;
}

let input = "";
process.stdin.on("data", async (chunk: Buffer) => {
	input += chunk.toString();
	const end = input.indexOf("\n");
	if (end < 0) return;
	const asked = JSON.parse(input.slice(0, end));
	input = "";
	const answer = await fetch(
		`${models.providers.anthropic.baseUrl}/v1/messages`,
		{
			method: "POST",
			headers: { "content-type": "application/json" },
			body: JSON.stringify({
				...JSON.parse(readFileSync(join(root, "request.json"), "utf8")),
				said: saidWith(asked.message),
				continued,
				loads: root,
				retention: env.PI_CACHE_RETENTION ?? null,
				session: env.PI_SESSION_ID ?? null,
				offline: env.PI_OFFLINE,
				state: env.XDG_STATE_HOME,
				agent: env.PI_CODING_AGENT_DIR,
			}),
		},
	);
	await answer.text();
	process.stdout.write(`${JSON.stringify({ type: "agent_settled" })}\n`);
});
process.stdin.on("end", () => process.exit(0));
