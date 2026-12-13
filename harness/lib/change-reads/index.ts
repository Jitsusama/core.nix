/**
 * Change reads: the contract a package implements to say which calls
 * read one host's changes, and registers over the bus; the list of
 * hosts the change reader asks; and what a `view` or `checks` of a
 * change asks for, which every host's forms share.
 */

export {
	ENDS_A_NUMBER,
	ENDS_A_WORD,
	readsChangeState,
	STARTS_A_PROGRAM,
} from "./asked.ts";
export {
	CHANGE_READS_READY,
	CHANGE_READS_REGISTER_HOST,
	type ChangeRead,
	type ChangeReadHost,
	isChangeReadHost,
	registerChangeReadHost,
} from "./host.ts";
export {
	type ChangeReadHosts,
	hearChangeReadHosts,
	newChangeReadHosts,
} from "./hosts.ts";
