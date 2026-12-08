// How a small record the shell keeps through its restarts is written: what
// the owner took out of For You (launcher/Now.qml), and the asks he put off
// (Sessions.qml). Each is a file of its own in the shell's state folder,
// read once as the shell starts and written whole as the record changes,
// off the shell's thread. Written as each change came, a second change a
// moment after the first made the shell's thread wait on the disk, since
// a FileView asked to write while it writes waits for the one going; and
// a write that failed said nothing, so a row he took out came back at the
// next start with no line to say why. One write is asked for at a time,
// and one wanted while another goes follows it with the record as it is
// then, as Drafts.qml writes its own, so no key waits on the disk and the
// last asked for is the last written. The one owed is asked for once the
// FileView has done saying the first is saved, never from inside that:
// it still holds the write that ended then, waits on it again, says it
// saved a second time, and lets go of the new write as it returns, so
// the new one would end unheard, with nothing to say a later one must
// wait for it.
.pragma library

// No write going, and none owed.
function idle() {
    return { writing: false, owed: false };
}

// The record now reads `text`, the file holding `held`: the state after,
// and whether to write it now. While a write goes it's owed instead. What
// the file already holds is never written again, and nothing is owed
// then: FileView says no saved for it, which would leave every write
// after it waiting (Drafts.qml).
function asked(state, text, held) {
    if (state.writing) {
        return { state: { writing: true, owed: true }, write: false };
    }
    if (text === held) {
        return { state: idle(), write: false };
    }
    return { state: { writing: true, owed: false }, write: true };
}

// A write ended, saved or not: the state after, and whether the record is
// to be asked for again, as one owed is. It stays owed until it's asked
// for, which is later (see above), so a shell stopping in between still
// writes it.
function ended(state) {
    return { state: { writing: false, owed: state.owed }, again: state.owed };
}

// Whether the record must be written as the shell stops, blocking: a
// write still going may not land, and one owed never would.
function owedAtStop(state) {
    return state.writing || state.owed;
}

// What the journal says of a write that failed, `holds` what the record
// is, as "the rows taken out of For You", and `why` the file's own word
// for it. Said once a shell, since every change would say it again.
function failedSaid(holds, why) {
    return `couldn't keep ${holds}, so they won't outlast this shell: ${why}`;
}
