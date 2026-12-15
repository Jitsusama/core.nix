# The throw guard of the folder's cases: what runs a case's shell and fails it
# where a line of the shell threw while the cases ran, whatever the run ended
# in. The Wi-Fi cases and the Go To cases are built with it
# (checks/networks.nix, checks/sessions.nix), and
# the-wifi-cases-fail-on-a-throw holds the guard itself to planted runs. Given
# to each place's file beside checks/helpers.nix, which is long enough.
{ pkgs, ... }:
let
  # What Qt says of a line that threw or a value it couldn't assign: any error
  # a file's line threw, as Quickshell says one, and the words Qt's own use,
  # which also catch its unbracketed "file:///.../X.qml:12: TypeError:" and a
  # throw said with no file at all. A binding that quietly comes out undefined
  # into a `var` says nothing, so it passes unseen.
  threw = pkgs.lib.concatStringsSep "|" [
    ''\.(qml|js)\[[0-9-]+:[0-9-]+\]: [A-Za-z]*Error:''
    "TypeError"
    "ReferenceError"
    "RangeError"
    "SyntaxError"
    "EvalError"
    "URIError"
    "Unable to assign"
  ];

  # Sets `failed` where `said` holds a line Qt says threw, and stops the build
  # where grep itself fails, as on a pattern an edit broke, so a guard that
  # can't read is never taken for one that found nothing.
  judged = ''
    found=0
    grep -aE '${threw}' said || found=$?
    case $found in
      0)
        echo "a line threw, named nothing or couldn't be assigned while the cases ran"
        failed=1
        ;;
      1) ;;
      *)
        echo "what the shell said couldn't be read for a throw (grep exited $found)"
        exit 2
        ;;
    esac
  '';

  # Runs a case's shell.qml with `shell`, then judges what it said
  # whatever the run ended in, failed or timed out: a plain pipeline would end
  # the build under set -e before the guard read a throw that caused the
  # failure. Kept whole, and given its shell, so the-wifi-cases-fail-on-a-throw
  # runs it with stand-ins and holds every Wi-Fi case to running it with qs.
  ranJudged = shell: ''
    set -o pipefail
    ran=0
    timeout 60 ${shell} -p shell.qml 2>&1 | tee said || ran=$?
    failed=0
    if [ "$ran" -eq 124 ]; then
      echo "the cases were still running after 60 s"
      failed=1
    elif [ "$ran" -ne 0 ]; then
      echo "the cases ended failed (exit $ran)"
      failed=1
    fi
    ${judged}
  '';

  # How a case ends once ranJudged and any script reading what was said
  # have judged it: failed where either found something. Kept whole, so the
  # throw guard's check finds it after ranJudged in every case's build.
  verdict = ''
    if [ "$failed" -ne 0 ]; then
      exit 1
    fi
  '';
in
{
  inherit judged ranJudged verdict;
}
