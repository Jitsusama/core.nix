# The Command and Its Own Node: Cases Kept Apart

`guarded.rs` holds the cases of the networks a node guards as the
command reads them, a module of the command's `its_own_node` cases
that shares their helpers: a command and a link's dialled end each
read what their node answers, in its order; a dialled end asks
nothing of what answers as another account; a refusal, another
answer, a hang-up and no node each read as no network; and a dialled
end's ask reads its node from a thread a runtime sets apart, as an
end that asks again puts it.
