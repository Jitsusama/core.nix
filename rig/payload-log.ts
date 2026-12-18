// Observes every provider request a session sends and writes a digest of it, so what a
// model switch or an effort change does to the request is read, not guessed. It changes
// nothing: no tool, no prompt text, and it returns no payload.
import { createHash } from "node:crypto";
import { appendFileSync } from "node:fs";

const sha = (value: unknown): string =>
	createHash("sha256")
		.update(typeof value === "string" ? value : JSON.stringify(value))
		.digest("hex")
		.slice(0, 12);

const blockKinds = (content: unknown): string[] =>
	Array.isArray(content)
		? content.map((block: any) =>
				block?.cache_control ? `${block.type}*` : String(block?.type ?? typeof block),
			)
		: [typeof content];

export default function (pi: any) {
	const out = process.env.PAYLOAD_LOG;
	if (!out) return;
	pi.on("before_provider_request", (event: any, ctx: any) => {
		try {
			const payload = event.payload ?? {};
			const items: any[] = payload.messages ?? payload.input ?? payload.contents ?? [];
			const chain = createHash("sha256");
			const rows = items.map((item: any, index: number) => {
				const text = JSON.stringify(item);
				chain.update(text);
				return {
					i: index,
					role: item.role ?? item.type,
					kinds: blockKinds(item.content),
					bytes: text.length,
					sha: sha(text),
					chain: chain.copy().digest("hex").slice(0, 12),
					effort: item.output_config?.effort,
				};
			});
			const top: Record<string, unknown> = {};
			for (const [key, value] of Object.entries(payload)) {
				if (["messages", "input", "contents", "system", "tools", "instructions"].includes(key)) continue;
				top[key] = value;
			}
			const record = {
				at: Date.now(),
				model: payload.model ?? ctx?.model?.id,
				top,
				system: payload.system
					? {
							sha: sha(payload.system),
							bytes: JSON.stringify(payload.system).length,
							marks: Array.isArray(payload.system)
								? payload.system.map((block: any) => block.cache_control ?? null)
								: null,
						}
					: payload.instructions
						? { sha: sha(payload.instructions), bytes: String(payload.instructions).length }
						: null,
				tools: payload.tools
					? {
							n: payload.tools.length,
							sha: sha(payload.tools),
							bytes: JSON.stringify(payload.tools).length,
							marks: payload.tools
								.map((tool: any, index: number) => (tool.cache_control ? index : -1))
								.filter((index: number) => index >= 0),
						}
					: null,
				n: items.length,
				bytes: JSON.stringify(payload).length,
				items: rows,
			};
			appendFileSync(out, `${JSON.stringify(record)}\n`);
			if (process.env.PAYLOAD_DUMP) {
				appendFileSync(process.env.PAYLOAD_DUMP, `${JSON.stringify(payload)}\n`);
			}
		} catch (fault) {
			appendFileSync(out, `${JSON.stringify({ at: Date.now(), fault: String(fault) })}\n`);
		}
		return undefined;
	});
}
