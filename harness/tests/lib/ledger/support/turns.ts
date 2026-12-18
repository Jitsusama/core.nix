/**
 * A session log's lines as the ledger's tests of tool calls write them:
 * an assistant's turn making calls, and what bash answered one.
 */

/** An assistant's line, `id`, making each of `calls`. */
export function assistant(
	id: string,
	calls: Array<{ id: string; name: string; args: unknown }>,
): string {
	return JSON.stringify({
		id,
		type: "message",
		timestamp: "2026-09-21T17:55:00.000Z",
		message: {
			role: "assistant",
			model: "claude-opus-5",
			usage: { input: 1, output: 1, cost: { total: 0.1 } },
			content: calls.map((c) => ({
				type: "toolCall",
				id: c.id,
				name: c.name,
				arguments: c.args,
			})),
		},
	});
}

/** Bash's answer to the call \`callId\`, an error where \`isError\`. */
export function result(callId: string, text: string, isError = false): string {
	return JSON.stringify({
		id: `r-${callId}`,
		type: "message",
		timestamp: "2026-09-21T17:55:01.000Z",
		message: {
			role: "toolResult",
			toolCallId: callId,
			toolName: "bash",
			isError,
			content: [{ type: "text", text }],
		},
	});
}
