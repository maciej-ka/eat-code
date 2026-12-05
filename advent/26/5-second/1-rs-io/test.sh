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

test 1 "[9] [*9] [/2] [1->9] [oct] [bksp]" 35332647
run
