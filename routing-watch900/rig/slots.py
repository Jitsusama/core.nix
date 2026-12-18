#!/usr/bin/env python3
"""Eight requests at once, over every script of this rig together.

  with slots.one(): <ask the relay>

Each request takes one of eight lock files under <the rig's folder>/../slots (SLOTS names
another folder, SLOT_COUNT another count) and gives it back when its answer has come, so
a replay, the labels, the carried-on turns and the judges can run side by side without
this machine ever having more than eight requests out. It also waits while the machine's
one-minute load is past 96.
"""
import fcntl
import os
import random
import time

DIR = os.environ.get("SLOTS") or os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "slots")
COUNT = int(os.environ.get("SLOT_COUNT", "8"))


def load_ok():
    try:
        return float(open("/proc/loadavg").read().split()[0]) <= 96
    except (OSError, ValueError):
        return True


class one:
    def __enter__(self):
        os.makedirs(DIR, exist_ok=True)
        while True:
            if load_ok():
                for i in random.sample(range(COUNT), COUNT):
                    fd = os.open(os.path.join(DIR, str(i)), os.O_CREAT | os.O_RDWR, 0o660)
                    try:
                        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                        self.fd = fd
                        return self
                    except BlockingIOError:
                        os.close(fd)
                time.sleep(0.03)     # short, so a waiter is not starved by askers that take a slot again at once
            else:
                time.sleep(10)

    def __exit__(self, *exc):
        fcntl.flock(self.fd, fcntl.LOCK_UN)
        os.close(self.fd)
        return False
