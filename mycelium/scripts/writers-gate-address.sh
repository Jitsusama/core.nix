# shellcheck shell=bash
# The writers' gate's rule of the address a head's commits bear. The
# gate reads it from origin's main, as the gate itself is read, once
# it holds the head, its base, its log, the folder that lies in,
# `address_red`, which ends the run on a refusal, and
# `address_judged`, which the last line here tells the head: so the
# rule a head is held to is main's and never the head's own copy.

: "${H:?writers-gate.sh reads this once it holds a head}" "${base:?}" "${L:?}" "${out:?}"
# The gate's own setting, said to a reader of this file alone.
set -uo pipefail
# The one address the head's commits bear is main's own, or nothing
# is run: main's host merges a head's commits as they are written,
# and nothing after this run reads them. Main's own stands in most
# of the author's and committer's fields of the last 200 commits
# under origin's main that are not merges, read each run and written
# nowhere, so no address stands in this file and none in a line
# that judges one. An address is compared as written. Fewer than 20
# such commits, or no address in more than half of their fields, is
# said as unable to tell and passed on no guess. What git says where
# it can't read either stands in the log above the line that ends
# the run. Each field of the head's is read behind a letter, so one
# that is empty is still a line: a head whose commits bear no address
# is refused, not read as a head that brings no commit.
count_call="git log --no-merges -200 --format='%ae%n%ce' refs/remotes/origin/main"
count_call+=" | sort | uniq -c | sort -rn"
names_call="git log --format='%h %ae %ce' ${base}..${H}"
bears=$(git log --no-show-signature --format='a%ae%nc%ce' "${base}..${H}" 2>> "${out}/said.git") ||
  address_red "git could not read the commits of ${H:0:12} over main, so nothing reads what" \
    "address they bear and nothing was run; what git said stands above this line." \
    "\`${names_call}\` in this checkout says it again: mend what it names, then run this again."
if [[ -z ${bears} ]]; then
  echo "the head brings no commit over main, so it bears no address to judge" >> "${L}"
else
  brought=$(($(grep -c '' <<< "${bears}") / 2))
  ! grep -qx '[ac]' <<< "${bears}" ||
    address_red "a commit of ${H:0:12} bears no address, as its author's or as its committer's," \
      "and main takes a head under one. \`${names_call}\` names each commit's, and" \
      "\`${count_call}\` counts main's, its first line the one main bears. Nothing was run:" \
      "write the head's commits again under that one, then run this again."
  bears=$(cut -c2- <<< "${bears}" | sort -u)
  [[ ${bears} != *$'\n'* ]] ||
    address_red "the commits of ${H:0:12} bear more than one address, author's and committer's" \
      "together, and main takes a head under one. \`${names_call}\` names each commit's, and" \
      "\`${count_call}\` counts main's, its first line the one main bears. Nothing was run:" \
      "write the head's commits again under that one, then run this again."
  mains=$(git log --no-show-signature --no-merges -200 --format='%ae%n%ce' \
    refs/remotes/origin/main 2>> "${out}/said.git") ||
    address_red "git could not read the last commits under origin's main, so nothing reads" \
      "what address they bear and nothing was run; what git said stands above this line." \
      "\`${count_call}\` in this checkout says it again: mend what it names, then run this again."
  fields=$(grep -c . <<< "${mains}") || fields=0
  ((fields >= 40)) ||
    address_red "this run can't tell which address main bears: $((fields / 2)) commits that are" \
      "not merges stand under origin's main, and it takes 20 to tell. Nothing is passed on a" \
      "guess and nothing was run: \`${count_call}\` counts what stands, and whoever keeps" \
      "main's merge rules says which address a head is written under."
  most=$(sort <<< "${mains}" | uniq -c | sort -rn | sed -n '1p')
  read -r most_in mains_own <<< "${most}"
  ((most_in * 2 > fields)) ||
    address_red "this run can't tell which address main bears: of the last $((fields / 2))" \
      "commits under origin's main that are not merges, no one address stands in more than" \
      "half of the author's and committer's fields. Nothing is passed on a guess and nothing" \
      "was run: \`${count_call}\` counts them, and whoever keeps main's merge rules says which" \
      "address a head is written under."
  [[ ${bears} == "${mains_own}" ]] ||
    address_red "the commits of ${H:0:12} bear another address than main's own, which is the" \
      "one most of the last 200 commits under origin's main that are not merges bear, author's" \
      "and committer's each counted. \`${names_call}\` names each commit's, and" \
      "\`${count_call}\` counts main's, its first line the one main bears. Nothing was run:" \
      "write the head's commits again under that one, then run this again."
  brings="${brought} commits bear"
  ((brought != 1)) || brings="one commit bears"
  echo "the head's ${brings} the one address main does" >> "${L}"
fi
# The last line: a copy that ends before it has judged nothing.
address_judged "${H}"
