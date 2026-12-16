/**
 * What a bash call answers with, for a test of what the shell workflow
 * does once a command has ended: the text it said and the exit it had,
 * in the shape pi's bash tool gives its result.
 */
import type { AgentToolResult } from "@earendil-works/pi-coding-agent";

/** A bash result saying `text`, failed where `exit` is not zero. */
export const said = (text: string, exit = 0): AgentToolResult<undefined> => ({
	content: [{ type: "text", text }],
	details: undefined,
	structuredContent: {
		output: text,
		truncated: false,
		exit_code: exit,
		wall_time_seconds: 1,
	},
	...(exit !== 0 ? { isError: true } : {}),
});
