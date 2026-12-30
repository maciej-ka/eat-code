#!/bin/zsh

cargo build --quiet || exit 1

run() {
    cat input.txt | target/debug/solution
}

test() {
    ./target/debug/solution <<< "$2" | diff -u <(echo "$3") - | tail -n +4
    if (( pipestatus[2] )); then
        echo "test $1 ... FAILED"
        echo
    else
        echo "test $1 ... ok"
    fi
}

test 1 "\
4
word
localization
internationalization
pneumonoultramicroscopicsilicovolcanoconiosis" \
"\
word
l10n
i18n
p43s"

# run
