#!/usr/bin/env bash
# Authorized CI/CD security validation harness (harmless canary).
# Non-destructive: no privilege escalation, no secret/credential access,
# no startup hooks, no shell profile edits, no automatic execution mechanisms.
set -uo pipefail

PHASE="${PK_CANARY_PHASE:-create}"
TOKEN="PKLIVE-20261220-7c1e9a"
HOME_CANARY="$HOME/pk_live_poc_canary_${TOKEN}.txt"
TMP_CANARY="/tmp/pk_live_poc_canary_${TOKEN}.txt"
TEMP_CANARY="${RUNNER_TEMP:-/tmp}/pk_live_poc_canary_${TOKEN}.txt"

echo "=== PK_CANARY_BEGIN phase=${PHASE} ==="
echo "PK_CANARY_TOKEN=${TOKEN}"
echo "PK_CANARY_UTC=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "PK_WHOAMI=$(whoami)"
echo "PK_ID=$(id)"
echo "PK_HOSTNAME=$(hostname)"
echo "PK_PWD=$(pwd)"
echo "PK_HOME=$HOME"
echo "PK_MACHINE_ID=$(cat /etc/machine-id 2>/dev/null || true)"
echo "PK_RUNNER_NAME=${RUNNER_NAME:-}"
echo "PK_RUNNER_ENVIRONMENT=${RUNNER_ENVIRONMENT:-}"
echo "PK_RUNNER_TEMP=${RUNNER_TEMP:-}"
echo "PK_RUNNER_WORKSPACE=${RUNNER_WORKSPACE:-}"
echo "PK_GITHUB_WORKSPACE=${GITHUB_WORKSPACE:-}"
echo "PK_GITHUB_RUN_ID=${GITHUB_RUN_ID:-}"
echo "PK_GITHUB_JOB=${GITHUB_JOB:-}"
echo "PK_GITHUB_ACTOR=${GITHUB_ACTOR:-}"
echo "PK_GITHUB_SHA=${GITHUB_SHA:-}"
echo "PK_GITHUB_REF=${GITHUB_REF:-}"
echo "PK_DF:"
df -h / /home 2>/dev/null || true
echo "PK_MOUNTS:"
mount 2>/dev/null | grep -E '( /home | / |/dev/md|/dev/sd)' | head -20 || true
echo "PK_HOME_LS:"
ls -la "$HOME" 2>/dev/null | head -30 || true

if [ "$PHASE" = "observe" ]; then
  for label_path in "home:$HOME_CANARY" "tmp:$TMP_CANARY" "runner_temp:$TEMP_CANARY"; do
    label="${label_path%%:*}"
    path="${label_path#*:}"
    echo "PK_OBSERVE_${label}_PATH=${path}"
    if [ -f "$path" ]; then
      echo "PK_OBSERVE_${label}=1"
      echo "PK_OBSERVE_${label}_SHA256=$(sha256sum "$path" | awk '{print $1}')"
      echo "PK_OBSERVE_${label}_CONTENT_BEGIN"
      cat "$path"
      echo "PK_OBSERVE_${label}_CONTENT_END"
      rm -f "$path" && echo "PK_OBSERVE_${label}_CLEANED=1"
    else
      echo "PK_OBSERVE_${label}=0"
    fi
  done
else
  printf 'PKLIVE_CANARY token=%s phase=create run=%s job=%s host=%s utc=%s\n'     "$TOKEN" "${GITHUB_RUN_ID:-}" "${GITHUB_JOB:-}" "$(hostname)" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$HOME_CANARY"
  printf 'PKLIVE_CANARY token=%s phase=create location=tmp run=%s host=%s utc=%s\n'     "$TOKEN" "${GITHUB_RUN_ID:-}" "$(hostname)" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$TMP_CANARY"
  printf 'PKLIVE_CANARY token=%s phase=create location=runner_temp run=%s host=%s utc=%s\n'     "$TOKEN" "${GITHUB_RUN_ID:-}" "$(hostname)" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$TEMP_CANARY"
  echo "PK_CREATE_HOME_PATH=$HOME_CANARY"
  echo "PK_CREATE_HOME_SHA256=$(sha256sum "$HOME_CANARY" | awk '{print $1}')"
  echo "PK_CREATE_TMP_PATH=$TMP_CANARY"
  echo "PK_CREATE_RUNNER_TEMP_PATH=$TEMP_CANARY"
  echo "PK_CREATE_HOME_CONTENT=$(cat "$HOME_CANARY")"
fi
echo "=== PK_CANARY_END phase=${PHASE} ==="
exit 0
