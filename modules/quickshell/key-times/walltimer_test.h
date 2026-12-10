// The wall timer's cases (walltimer_test.cpp), kept apart from
// keytimes_test.cpp, whose main runs them, so each file is read whole.
#pragma once

// The monotonic clock in milliseconds, as keytimes_test.cpp reads it.
double monotonicNow();

// Whether every case of WallTimer held, each that didn't said on stderr.
bool wallTimed();
