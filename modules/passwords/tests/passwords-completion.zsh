# Completes passwords commands in a real zsh line editor, through zpty,
# with the completion `passwords completion zsh` writes, which is the
# terminal kit's, and the real passwords, which the script asks on each
# Tab. It fails unless each start offers what passwords' help lists
# there, and offers no command that reached an entry before the daemon
# answered the launcher alone. A completion here
# prints each match, a bar and how it's shown, between two NULs, and then
# the shell exits, so it's read to the end. Only the matches are held to,
# since how each is described is passwords' to change.
completion=$1
here=$PWD
mkdir -p dot
cp $completion _passwords
# The PATH is set again here, since a machine's /etc/zshenv, which zsh
# reads whatever it's told, may set its own.
cat > dot/.zshrc <<EOF
PROMPT=''
PATH=$PATH
fpath=($here \$fpath)
autoload -Uz compinit
compinit -u -D
zstyle ':completion:*' list-grouped false
zstyle ':completion:*' insert-tab false
EOF
cat >> dot/.zshrc <<'EOF'
compadd() {
  if [[ ${@[1,(i)(-|--)]} == *-(O|A|D)\ * ]]; then
    builtin compadd "$@"
    return $?
  fi
  typeset -a __hits
  builtin compadd -A __hits "$@"
  [[ -n $__hits ]] || return
  print -rl -- $__hits
}
_message() { print -r -- "(said) ${@[-1]}" }
bindkey '^I' complete-word
null-line() { echo -E - $'\0' }
compprefuncs=(null-line)
comppostfuncs=(null-line exit)
echo ready
EOF

zmodload zsh/zpty
integer failed=0
# What typing the words and Tab offers, one match to a line.
offered() {
  local line said
  zpty z env -i HOME=$here TERM=xterm ZDOTDIR=$here/dot PATH=$PATH zsh -d -i
  zpty -r z line '*ready*'
  zpty -w -n z "$1"$'\t'
  while zpty -r z line; do said+=$line; done
  zpty -d z 2>/dev/null
  said=${said//$'\r'/}
  print -r -- "${${said#*$'\0'}%%$'\0'*}" | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g; /^$/d'
}
# Fails unless every one of the matches wanted is among those offered.
expect() {
  local typed=$1 wanted
  local -a got
  shift
  got=("${(@f)$(offered $typed)}")
  for wanted in "$@"; do
    if (( ! ${got[(Ie)$wanted]} )); then
      print -r -- "\"$typed\" didn't offer $wanted; it offered:"
      print -rl -- "  "$^got
      failed=1
    fi
  done
}
# Fails if any of the matches unwanted is among those offered.
refuse() {
  local typed=$1 unwanted
  local -a got
  shift
  got=("${(@f)$(offered $typed)}")
  for unwanted in "$@"; do
    if (( ${got[(Ie)$unwanted]} )); then
      print -r -- "\"$typed\" offered $unwanted, which it shouldn't"
      failed=1
    fi
  done
}

expect 'passwords ' keys daemon completion
refuse 'passwords ' find list details show copy code let-in health audit names
expect 'passwords k' keys
# help is asked with --help, so it isn't offered as a command.
refuse 'passwords ' help
expect 'passwords keys -' --json --format --color --help --version
expect 'passwords completion ' zsh
expect 'passwords --color ' auto always never
# A word cut short is read as it will be when the line is entered.
expect 'passwords comp ' zsh
# Nothing follows a command that's gone, nor a word no command answers to.
refuse 'passwords find ' keys daemon completion
refuse 'passwords kyes ' keys daemon completion
exit $failed
