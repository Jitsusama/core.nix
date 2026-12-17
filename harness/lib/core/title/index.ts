export { formatTitleBlock } from "./block.ts";
export {
	detectTitleViolations,
	MAX_TITLE_LENGTH,
	TITLE_AIM,
	type TitleViolation,
	titleFromSubject,
	toTitleCase,
} from "./detect.ts";
export {
	type TitleGateConfig,
	titleGateDecision,
} from "./gate.ts";
