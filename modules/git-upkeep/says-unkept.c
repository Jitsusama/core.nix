// Says, as an error in a Mac's own log, that git's upkeep finished
// none of the last nights it ran, or that the log of its nights can't
// be read: the one way a job of the account's is heard where health
// follows a Mac's day, which is by errors and faults alone. A shell
// has no way of its own, since logger's lines are filed as plain ones
// at every priority, read on a Mac on 17 December 2026, where a call
// such as these was filed as an error under the program's own name.
//
// Its words are fixed here and it is given the count of nights, or
// the word that picks the other line, and nothing more, so nothing a
// stranger wrote can be said through it; unkept.sh, which calls it,
// says the same words to its own log, and a check holds the two to
// them. health names a line by the program that said it, which is why
// says-unkept.nix builds this under the job's name.
//
// Usage: PROGRAM NIGHTS, a count from 1 to 99 in digits, or PROGRAM
// unread. Exits 0 once said and 64 when called wrongly.
#include <os/log.h>
#include <stdlib.h>
#include <string.h>

int main(int count, char **words) {
  if (count != 2) {
    return 64;
  }
  if (strcmp(words[1], "unread") == 0) {
    os_log_error(OS_LOG_DEFAULT, "git upkeep: the log of its nights can't be read");
    return 0;
  }
  if (words[1][0] < '0' || words[1][0] > '9') {
    return 64;
  }
  char *rest;
  long nights = strtol(words[1], &rest, 10);
  if (*rest != '\0' || nights < 1 || nights > 99) {
    return 64;
  }
  os_log_error(OS_LOG_DEFAULT, "git upkeep: no finished run in the last %ld nights it ran", nights);
  return 0;
}
