// Says its one word into a Mac's own log as an error, which is where
// health follows a Mac's day (errors and faults alone): the one way a
// job of the account's is heard there. A shell has none of its own,
// since logger's lines are filed as plain ones at every priority, read
// on a Mac on 17 December 2026, where this call's line was filed as an
// error under the program's own name.
//
// The word is said as it is given, to anyone who reads the log, so
// whoever calls this gives it nothing a stranger wrote. health names a
// line by the program that said it, which is why says-an-error.nix
// builds this under the name of the job it speaks for.
//
// Usage: PROGRAM WORD. Exits 0 once said and 64 when called wrongly.
#include <os/log.h>

int main(int count, char **words) {
  if (count != 2) {
    return 64;
  }
  os_log_error(OS_LOG_DEFAULT, "%{public}s", words[1]);
  return 0;
}
