"""A stand-in for an account busy with pipes: holds COUNT open, then asks for one more.

usage: memory-tune-pipes.py COUNT

It prints the bytes a new pipe holds, and then the bytes it holds once asked to grow to
1 MiB, as a call's recorder asks of its own, or `refused` where the kernel won't let it.
"""

import fcntl
import os
import resource
import sys

# Linux's own asks of a pipe, which Python names only on some builds.
F_SETPIPE_SZ = 1031
F_GETPIPE_SZ = 1032
GROWN = 1 << 20

count = int(sys.argv[1])
# Each pipe is two descriptors, so the account's limit on those is raised past them.
most = 2 * count + 64
resource.setrlimit(resource.RLIMIT_NOFILE, (most, most))
held = [os.pipe() for _ in range(count)]
new, _ = os.pipe()
print(fcntl.fcntl(new, F_GETPIPE_SZ))
try:
    print(fcntl.fcntl(new, F_SETPIPE_SZ, GROWN))
except PermissionError:
    print("refused")
