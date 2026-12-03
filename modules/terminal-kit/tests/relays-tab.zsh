# Types into a real zsh line editor, through zpty, with the kit's
# completion script written for a stand-in command, `thing`, which
# answers lines given here rather than a help's, so what's held is the
# script's own work and zsh's: the Rust tests hold what a command
# answers, and can't reach these. It fails unless Tab keeps the order
# the command answered in, puts a word holding a colon on the line
# whole, gives the command each typed word with its quoting off and
# unexpanded, and runs no word as code, typed or answered.
#
# Tab is bound to menu-complete, which puts the next match on the line
# at each press in the order zsh keeps them, so the line after each
# press says that order. A key then prints the line between two NULs
# and ends the shell, so it's read to the end.
script=$1
here=$PWD
mkdir -p dot bin
sed 's/NAME/thing/g' $script > _thing
# The stand-in: it keeps the words it was asked with, one a line, and
# answers by the word before the one being typed. Each line is shaped
# as the kit's are, a word, a tab and its meaning, the tab there even
# where the meaning is empty, as an option's values come; `lone` alone
# comes with no tab.
cat > bin/thing <<'EOF'
#!/bin/sh
[ "$1" = __complete ] && [ "$2" = -- ] || exit 64
shift 2
printf '%s\n' "$@" > asked
for word; do before=$last last=$word; done
tab=$(printf '\t')
case $before in
code) printf '%s\n' "\$(touch ran)${tab}A word that would run" ;;
tick) printf '%s\n' "\`touch ran\`${tab}Another" ;;
glob) printf '%s\n' "*${tab}A word that would match files" ;;
slash) printf '%s\n' "back\\slash${tab}" ;;
bare) printf '%s\n' "zulu${tab}" "alpha${tab}" "host:8080${tab}" ;;
plain) printf '%s\n' lone ;;
*)
  printf '%s\n' "zulu${tab}Answered first, last by its letters" \
    "alpha${tab}Answered second" "host:8080${tab}A word: with a colon" \
    "mike${tab}" "--color=always${tab}A value joined to its option"
  ;;
esac
EOF
chmod +x bin/thing
# The PATH is set again here, since a machine's /etc/zshenv, which zsh
# reads whatever it's told, may set its own.
cat > dot/.zshrc <<EOF
PROMPT=''
PATH=$here/bin:$PATH
fpath=($here \$fpath)
autoload -Uz compinit
compinit -u -D
# What the script gives zsh's _describe, each word with its meaning, is
# kept a line each, since the line typed shows only the word.
autoload -Uz +X _describe
functions[_described]=\$functions[_describe]
_describe() { print -rl -- "\${(@P)@[-1]}" > $here/described; _described "\$@" }
EOF
cat >> dot/.zshrc <<'EOF'
zstyle ':completion:*' insert-tab false
bindkey '^I' menu-complete
said() { print -r -- $'\0'"$BUFFER"$'\0'; exit }
zle -N said
bindkey '^X' said
echo ready
EOF

zmodload zsh/zpty
integer failed=0
# The line as it stands after the keys are typed.
line_after() {
  local line said
  zpty z env -i HOME=$here TERM=xterm ZDOTDIR=$here/dot PATH=$PATH zsh -d -i
  zpty -r z line '*ready*'
  zpty -w -n z "$1"$'\x18'
  while zpty -r z line; do said+=$line; done
  zpty -d z 2>/dev/null
  said=${said//$'\r'/}
  print -r -- "${${said#*$'\0'}%%$'\0'*}"
}
# Fails unless the script last gave zsh these, each a word, a colon and
# its meaning, or the word bare.
expect_given() {
  local -a got
  got=("${(@f)$(< described)}")
  if [[ ${(j:|:)got} != ${(j:|:)@} ]]; then
    print -r -- "the script gave zsh ${(j:|:)got}, not ${(j:|:)@}"
    failed=1
  fi
}
# Fails unless typing the keys leaves the line wanted.
expect() {
  local got
  got=$(line_after $1)
  if [[ $got != $2 ]]; then
    print -r -- "typing ${(qqqq)1} left the line ${(qqqq)got}, not ${(qqqq)2}"
    failed=1
  fi
}

# The order answered, never zsh's own, which would put alpha first.
expect $'thing \t' 'thing zulu'
expect $'thing \t\t' 'thing alpha'
expect $'thing \t\t\t' 'thing host:8080'
# One given no meaning keeps its place among those given one.
expect $'thing \t\t\t\t' 'thing mike'
expect $'thing \t\t\t\t\t' 'thing --color=always'
# Its colon is what keeps it there: zsh lists a word given bare after
# every one given with a meaning.
expect_given 'zulu:Answered first, last by its letters' 'alpha:Answered second' \
  'host\:8080:A word: with a colon' 'mike:' '--color=always:A value joined to its option'
# Words that are all given none, as an option's values are, keep theirs,
# and there each is given bare.
expect $'thing bare \t' 'thing bare zulu'
expect $'thing bare \t\t' 'thing bare alpha'
expect $'thing bare \t\t\t' 'thing bare host:8080'
expect_given zulu alpha 'host\:8080'
# A line with no tab is a word with no meaning all the same, never one
# that means itself.
expect $'thing plain \t' 'thing plain lone '
expect_given lone
# A colon parts a word from its meaning for zsh's _describe, and one
# within a word, or its meaning, parts nothing.
expect $'thing ho\t' 'thing host:8080 '
# A value joined to its option is one word, matched and put whole.
expect $'thing --color=al\t' 'thing --color=always '
# A word answered goes on the line quoted, and nothing runs it.
expect $'thing code \t' 'thing code \$\(touch\ ran\) '
expect $'thing tick \t' 'thing tick \`touch\ ran\` '
expect $'thing glob \t' 'thing glob \* '
expect $'thing slash \t' 'thing slash back\\slash '
# A word typed reaches the command as the line would give it, its
# quoting off, and nothing expands it on the way.
expect $'thing \'$(touch ran)\' "a b" c\\ d *\t' $'thing \'$(touch ran)\' "a b" c\\ d *'
asked=("${(@f)$(< asked)}")
wanted=('$(touch ran)' 'a b' 'c d' '*')
if [[ ${(j:|:)asked} != ${(j:|:)wanted} ]]; then
  print -r -- "the command was asked with ${(j:|:)asked}, not ${(j:|:)wanted}"
  failed=1
fi
if [[ -e ran ]]; then
  print -r -- "a word was run as code: it made the file ran"
  failed=1
fi
exit $failed
