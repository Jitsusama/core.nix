// A stand-in for pi in RPC mode, as far as the restart probe drives one, run by node for tests/scripts/lay-cost.test.ts and tests/lib/internal/cache/restart-probe.test.ts.
//
// It takes a prompt on stdin, sends the provider its models file names
// one request, says it settled, and ends as stdin closes. The request
// is what `request.json` in the tree it was told to load holds, led by
// the prompts the session was given so far as its messages, kept in
// its session folder as pi keeps a session, unless the tree names
// messages of its own. What it was started with goes in the request's
// `metadata`, so a case reads back what the probe set around a pi. A
// tree whose request says `asides` sends that many requests more
// before its own, as an extension's side call would.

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
	const { asides = 0, ...request } = JSON.parse(
		readFileSync(join(root, "request.json"), "utf8"),
	);
	const said = saidWith(asked.message);
	for (let nth = 1; nth <= asides + 1; nth++) {
		const answer = await fetch(
			// The query is what pi's own client asks the path with.
			`${models.providers.anthropic.baseUrl}/v1/messages?beta=true`,
			{
				method: "POST",
				headers: { "content-type": "application/json" },
				body: JSON.stringify({
					messages: said.map((content) => ({ role: "user", content })),
					...request,
					metadata: {
						nth,
						continued,
						loads: root,
						args,
						cwd: process.cwd(),
						retention: env.PI_CACHE_RETENTION ?? null,
						session: env.PI_SESSION_ID ?? null,
						fleet: env.SUBAGENT_RUN_ID ?? null,
						offline: env.PI_OFFLINE,
						state: env.XDG_STATE_HOME,
						config: env.XDG_CONFIG_HOME,
						agent: env.PI_CODING_AGENT_DIR,
					},
				}),
			},
		);
		await answer.text();
	}
	process.stdout.write(`${JSON.stringify({ type: "agent_settled" })}\n`);
});
process.stdin.on("end", () => process.exit(0));
