#!/bin/bash
title="$1"
message="$2"
event="$3"

case "$event" in
  stop)
    mac_sound="Frog"
    win_sound="Default"
    ;;
  permission-request)
    mac_sound="Hero"
    win_sound="SMS"
    ;;
  *)
    mac_sound=""
    win_sound=""
    ;;
esac

json_escape() {
  local s="${1//\\/\\\\}"
  s="${s//\"/\\\"}"
  printf '%s' "$s"
}

title_json=$(json_escape "$title")
msg_json=$(json_escape "$message")

if [ -n "$win_sound" ]; then
  body="{\"title\":\"$title_json\",\"message\":\"$msg_json\",\"sound\":\"$win_sound\"}"
else
  body="{\"title\":\"$title_json\",\"message\":\"$msg_json\"}"
fi

case "$(uname -s)" in
  Darwin)
    if [ -n "$mac_sound" ]; then
      osascript -e "display notification \"$message\" with title \"$title\" sound name \"$mac_sound\""
    else
      osascript -e "display notification \"$message\" with title \"$title\""
    fi
    ;;
  Linux)
    if grep -qi microsoft /proc/version 2>/dev/null; then
      printf '%s' "$body" | curl -s -X POST http://localhost:6960/notify \
        -H "Content-Type: application/json" \
        --data-binary @-
    else
      notify-send "$title" "$message"
    fi
    ;;
  MINGW*|MSYS*|CYGWIN*)
    printf '%s' "$body" | curl -s -X POST http://localhost:6960/notify \
      -H "Content-Type: application/json" \
      --data-binary @-
    ;;
esac
