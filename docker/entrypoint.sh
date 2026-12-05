#!/bin/bash
# Starts ferrotta in a container. /data is the installation's folder and the only place that
# outlives the container: it holds .env, content/, and storage/. Everything else belongs to
# the image and is linked in, so a newer image brings its own.
set -euo pipefail

cd /data

prepare() {
    for part in public docs resources; do
        # A real folder was put there on purpose, such as templates of one's own.
        if [ -L "$part" ] || [ ! -e "$part" ]; then
            ln -sfn "/app/$part" "$part"
        fi
    done

    [ -d content ] || cp -R /app/content content
    mkdir -p storage/app/public storage/app/private storage/logs

    if [ ! -f .env ]; then
        sed -e 's/^APP_ENV=.*/APP_ENV=production/' -e 's/^APP_DEBUG=.*/APP_DEBUG=false/' /app/.env.example > .env
    fi

    if [ -z "${APP_KEY:-}" ] && ! grep -Eq '^APP_KEY=.+' .env; then
        ferrotta key:generate
    fi

    ferrotta migrate --force
}

case "${1:-all}" in
    all)
        prepare

        ferrotta queue:work &
        parts=$!
        ferrotta schedule:work &
        parts="$parts $!"
        ferrotta &
        parts="$parts $!"

        all_running() {
            for part in $parts; do
                kill -0 "$part" 2>/dev/null || return 1
            done
        }

        asked_to_stop=false
        trap 'asked_to_stop=true' TERM INT

        # The three belong together: when one stops, the container stops, and Docker's
        # restart policy brings all of them back.
        while [ "$asked_to_stop" = false ] && all_running; do
            sleep 1 &
            wait $! || true
        done

        kill -TERM $parts 2>/dev/null || true
        wait

        [ "$asked_to_stop" = true ] || exit 1
        ;;
    server)
        prepare
        exec ferrotta
        ;;
    queue)
        exec ferrotta queue:work
        ;;
    scheduler)
        exec ferrotta schedule:work
        ;;
    *)
        exec ferrotta "$@"
        ;;
esac
