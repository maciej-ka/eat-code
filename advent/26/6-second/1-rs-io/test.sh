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

# test 1 "2026-8
# 6-9,8
# 1-4,6
# 5-2026,6,2
# 9-2,4
# 3-1
# 8-3" 6

run
