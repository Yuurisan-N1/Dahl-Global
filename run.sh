#!/usr/bin/env bash
set -u

BINARY="./target/release/dahl-bot"
LOG_FILE="dahl-bot.log"
SESSION_NAME="dahl-bot"

build_release() {
    echo "Building release binary..."
    if ! cargo build --release; then
        echo "Build failed, aborting."
        exit 1
    fi
}

prepare() {
    if [ ! -x "$BINARY" ] || [ "Cargo.toml" -nt "$BINARY" ]; then
        build_release
    fi
}

mode_build() {
    build_release
}

mode_run() {
    prepare
    "$BINARY" run
}

mode_create() {
    prepare
    if [ -z "${2:-}" ]; then
        echo "Usage: ./run.sh create <n>"
        exit 1
    fi
    "$BINARY" create "$2"
}

mode_enroll() {
    prepare
    if [ -z "${2:-}" ]; then
        echo "Usage: ./run.sh enroll <n>"
        exit 1
    fi
    "$BINARY" enroll "$2"
}

mode_probe() {
    prepare
    "$BINARY" probe
}

mode_selftest() {
    prepare
    "$BINARY" selftest
}

mode_bg() {
    prepare
    nohup "$BINARY" create "${1:-1}" >> "$LOG_FILE" 2>&1 &
    echo "Started in the background with log in $LOG_FILE"
}

mode_screen() {
    prepare
    if command -v screen > /dev/null 2>&1; then
        screen -dmS "$SESSION_NAME" "$BINARY" run
        echo "Started inside screen session $SESSION_NAME"
    else
        echo "screen is not installed on this machine"
        exit 1
    fi
}

mode_stop() {
    if command -v screen > /dev/null 2>&1 && screen -list | grep -q "$SESSION_NAME"; then
        screen -S "$SESSION_NAME" -X quit
        echo "Screen session $SESSION_NAME was stopped"
    fi
    if pkill -f "$BINARY run" 2> /dev/null; then
        echo "Background process was stopped"
    fi
    echo "Nothing else is running"
}

case "${1:-run}" in
    build) mode_build ;;
    run) mode_run ;;
    create) mode_create "$@" ;;
    enroll) mode_enroll "$@" ;;
    probe) mode_probe ;;
    selftest) mode_selftest ;;
    bg) mode_bg ;;
    screen) mode_screen ;;
    stop) mode_stop ;;
    *)
        echo "Usage: ./run.sh build run create enroll probe selftest bg screen stop"
        exit 1
        ;;
esac
