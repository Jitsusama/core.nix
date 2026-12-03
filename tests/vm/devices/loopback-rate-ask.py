"""Ask a capture camera for a frame interval spelled exactly, and say what its driver reads back.

loopback-rate-vm-test.py asks through this as Chromium does, 10000/300000 for 30 fps, since
v4l2-ctl can only spell an interval its own way, and reads the answer as PipeWire does, by
VIDIOC_G_PARM, rather than from sysfs.

Usage: loopback-rate-ask DEVICE NUMERATOR/DENOMINATOR
"""

import fcntl
import os
import struct
import sys

# struct v4l2_streamparm: a u32 buffer type and a 200-byte union, whose capture part holds the
# time per frame as two u32s 8 bytes in.
SIZE = 204
INTERVAL = 12
CAPTURE = 1
G_PARM = (3 << 30) | (SIZE << 16) | (ord("V") << 8) | 21
S_PARM = (3 << 30) | (SIZE << 16) | (ord("V") << 8) | 22


def main() -> None:
    """Set the interval, then print the driver's own reading of it as N/D."""
    device, spelling = sys.argv[1], sys.argv[2]
    numerator, denominator = (int(part) for part in spelling.split("/"))
    camera = os.open(device, os.O_RDWR | os.O_NONBLOCK)
    try:
        asked = bytearray(struct.pack("I", CAPTURE) + bytes(SIZE - 4))
        fcntl.ioctl(camera, G_PARM, asked)
        struct.pack_into("II", asked, INTERVAL, numerator, denominator)
        fcntl.ioctl(camera, S_PARM, asked)
        read = bytearray(struct.pack("I", CAPTURE) + bytes(SIZE - 4))
        fcntl.ioctl(camera, G_PARM, read)
    finally:
        os.close(camera)
    print("{}/{}".format(*struct.unpack_from("II", read, INTERVAL)))


main()
