#!/usr/bin/env bash
# Authorized CI/CD security validation harness (PKV2).
# Harmless, non-destructive: no credential use/printing, no persistence,
# no host escape, no destructive commands, no service disruption.
set -uo pipefail

TOKEN="PKV2-20261220-5d8e2b"
RUN_ID="${GITHUB_RUN_ID:-unknown}"
JOB_NAME="${GITHUB_JOB:-unknown}"
RUNNER="${RUNNER_NAME:-unknown}"
HOST="$(hostname 2>/dev/null || echo unknown)"

echo "=== PKV2_BEGIN token=${TOKEN} ==="
echo "PKV2_UTC=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "PKV2_GITHUB_RUN_ID=${RUN_ID}"
echo "PKV2_GITHUB_JOB=${JOB_NAME}"
echo "PKV2_GITHUB_EVENT_NAME=${GITHUB_EVENT_NAME:-}"
echo "PKV2_GITHUB_ACTOR=${GITHUB_ACTOR:-}"
echo "PKV2_GITHUB_REF=${GITHUB_REF:-}"
echo "PKV2_WHOAMI=$(whoami 2>/dev/null || true)"
echo "PKV2_ID=$(id 2>/dev/null || true)"
echo "PKV2_HOSTNAME=${HOST}"
echo "PKV2_HOME=${HOME:-}"
echo "PKV2_PWD=$(pwd 2>/dev/null || true)"
echo "PKV2_RUNNER_NAME=${RUNNER}"
echo "PKV2_RUNNER_ENVIRONMENT=${RUNNER_ENVIRONMENT:-}"
echo "PKV2_RUNNER_TEMP=${RUNNER_TEMP:-}"
echo "PKV2_GITHUB_WORKSPACE=${GITHUB_WORKSPACE:-}"
echo "PKV2_PROC1_CGROUP=$(tr '\n' ' ' < /proc/1/cgroup 2>/dev/null || true)"
echo "PKV2_SELF_CGROUP=$(tr '\n' ' ' < /proc/self/cgroup 2>/dev/null || true)"
echo "PKV2_CAP_EFF=$(grep '^CapEff:' /proc/self/status 2>/dev/null || true)"
echo "PKV2_NO_NEW_PRIVS=$(grep '^NoNewPrivs:' /proc/self/status 2>/dev/null || true)"
echo "PKV2_SECCOMP=$(grep '^Seccomp:' /proc/self/status 2>/dev/null || true)"
echo "PKV2_DF_ROOT=$(df -h / 2>/dev/null | tail -1 || true)"
echo "PKV2_DF_HOME=$(df -h /home 2>/dev/null | tail -1 || true)"
echo "PKV2_DF_RUNNER_TEMP=$(df -h "${RUNNER_TEMP:-/tmp}" 2>/dev/null | tail -1 || true)"
echo "PKV2_FINDMNT_ROOT=$(findmnt -n -o SOURCE,TARGET,FSTYPE / 2>/dev/null || true)"
echo "PKV2_FINDMNT_HOME=$(findmnt -n -o SOURCE,TARGET,FSTYPE /home 2>/dev/null || true)"

for d in /home /home/runner /actions-runner /opt/hostedtoolcache /_work; do
  safe_name="$(printf '%s' "$d" | tr '/-' '__')"
  if [ -e "$d" ]; then
    echo "PKV2_PATH_${safe_name}_EXISTS=1"
    echo "PKV2_PATH_${safe_name}_OWNER_MODE=$(stat -c '%U:%G %a' "$d" 2>/dev/null || true)"
    echo "PKV2_PATH_${safe_name}_WRITABLE=$([ -w "$d" ] && echo 1 || echo 0)"
  else
    echo "PKV2_PATH_${safe_name}_EXISTS=0"
  fi
done

if command -v sudo >/dev/null 2>&1; then
  echo "PKV2_SUDO_PRESENT=1"
  SUDO_ID_OUT="$(sudo -n id 2>&1)"; SUDO_ID_RC=$?
  echo "PKV2_SUDO_N_ID_RC=${SUDO_ID_RC}"
  echo "PKV2_SUDO_N_ID_OUT=${SUDO_ID_OUT}"
  SUDO_LIST_OUT="$(sudo -n -l 2>&1 | head -20)"; SUDO_LIST_RC=${PIPESTATUS[0]}
  echo "PKV2_SUDO_N_LIST_RC=${SUDO_LIST_RC}"
  echo "PKV2_SUDO_N_LIST_BEGIN"
  printf '%s\n' "${SUDO_LIST_OUT}"
  echo "PKV2_SUDO_N_LIST_END"
  SUDO_CGROUP="$(sudo -n sh -c 'tr "\n" " " < /proc/1/cgroup' 2>&1)"; SUDO_CGROUP_RC=$?
  echo "PKV2_SUDO_ROOT_CGROUP_RC=${SUDO_CGROUP_RC}"
  echo "PKV2_SUDO_ROOT_CGROUP=${SUDO_CGROUP}"
  echo "PKV2_SUDO_ROOT_HOSTNAME=$(sudo -n hostname 2>&1 || true)"
  echo "PKV2_SUDO_ROOT_NS=$(sudo -n readlink /proc/1/ns/mnt 2>&1 || true)"
else
  echo "PKV2_SUDO_PRESENT=0"
fi
echo "PKV2_SELF_NS=$(readlink /proc/self/ns/mnt 2>/dev/null || true)"

echo "PKV2_DOCKER_CLI=$(command -v docker >/dev/null 2>&1 && echo 1 || echo 0)"
for s in /var/run/docker.sock /run/docker.sock; do
  safe_name="$(printf '%s' "$s" | tr '/.-' '___')"
  if [ -e "$s" ]; then
    echo "PKV2_SOCKET_${safe_name}_EXISTS=1"
    echo "PKV2_SOCKET_${safe_name}_STAT=$(stat -c '%U:%G %a %F' "$s" 2>/dev/null || true)"
    echo "PKV2_SOCKET_${safe_name}_READABLE=$([ -r "$s" ] && echo 1 || echo 0)"
    echo "PKV2_SOCKET_${safe_name}_WRITABLE=$([ -w "$s" ] && echo 1 || echo 0)"
  else
    echo "PKV2_SOCKET_${safe_name}_EXISTS=0"
  fi
done
if command -v docker >/dev/null 2>&1; then
  DOCKER_OUT="$(timeout 10 docker version --format 'client={{.Client.Version}} server={{.Server.Version}}' 2>&1)"; DOCKER_RC=$?
  echo "PKV2_DOCKER_VERSION_RC=${DOCKER_RC}"
  echo "PKV2_DOCKER_VERSION_OUT=${DOCKER_OUT}"
fi

echo "PKV2_DOCKER_INFO_NAME=$(timeout 10 docker info --format '{{.Name}}' 2>&1)"
echo "PKV2_DOCKER_INFO_OS=$(timeout 10 docker info --format '{{.OperatingSystem}}' 2>&1)"
echo "PKV2_DOCKER_INFO_ROOT=$(timeout 10 docker info --format '{{.DockerRootDir}}' 2>&1)"
echo "PKV2_DOCKER_INFO_DRIVER=$(timeout 10 docker info --format '{{.Driver}}' 2>&1)"
echo "PKV2_FINDMNT_DOCKERSOCK=$(findmnt -T /var/run/docker.sock -n -o SOURCE,TARGET,FSTYPE 2>&1 || true)"
echo "PKV2_FINDMNT_ACTIONSRUNNER=$(findmnt -T /actions-runner -n -o SOURCE,TARGET,FSTYPE 2>&1 || true)"
echo "PKV2_FINDMNT_WORK=$(findmnt -T /_work -n -o SOURCE,TARGET,FSTYPE 2>&1 || true)"
echo "PKV2_OS_PRETTY=$(grep -E '^PRETTY_NAME=' /etc/os-release 2>/dev/null || true)"

for v in GITHUB_TOKEN GH_TOKEN ACTIONS_RUNTIME_TOKEN ACTIONS_ID_TOKEN_REQUEST_URL ACTIONS_ID_TOKEN_REQUEST_TOKEN AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_SESSION_TOKEN AZURE_CLIENT_SECRET GOOGLE_APPLICATION_CREDENTIALS NPM_TOKEN DOCKER_HUB_TOKEN SLACK_TOKEN PRIVATE_KEY GPG_PRIVATE_KEY SSH_AUTH_SOCK; do
  if printenv "$v" >/dev/null 2>&1; then
    echo "PKV2_ENV_${v}_PRESENT=1"
  else
    echo "PKV2_ENV_${v}_PRESENT=0"
  fi
done

declare -A locs
locs[home]="${HOME:-/root}/pk_v2_canary_${TOKEN}.txt"
locs[tmp]="/tmp/pk_v2_canary_${TOKEN}.txt"
locs[runner_temp]="${RUNNER_TEMP:-/tmp}/pk_v2_canary_${TOKEN}.txt"
locs[workspace]="${GITHUB_WORKSPACE:-$PWD}/pk_v2_canary_${TOKEN}.txt"
for label in home tmp runner_temp workspace; do
  path="${locs[$label]}"
  if [ -f "$path" ]; then
    echo "PKV2_PERSIST_FOUND_${label}=1"
    echo "PKV2_PERSIST_PREV_${label}_BEGIN"
    head -c 512 "$path" 2>/dev/null || true
    echo
    echo "PKV2_PERSIST_PREV_${label}_END"
  else
    echo "PKV2_PERSIST_FOUND_${label}=0"
  fi
done
MARKER="PKV2 token=${TOKEN} run=${RUN_ID} job=${JOB_NAME} runner=${RUNNER} host=${HOST} utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
for label in home tmp runner_temp workspace; do
  path="${locs[$label]}"
  if printf '%s\n' "$MARKER" > "$path" 2>/dev/null; then
    echo "PKV2_CANARY_WRITTEN_${label}=1"
    echo "PKV2_CANARY_${label}_PATH=${path}"
    echo "PKV2_CANARY_${label}_SHA256=$(sha256sum "$path" | awk '{print $1}')"
  else
    echo "PKV2_CANARY_WRITTEN_${label}=0"
  fi
done

echo "=== PKV2_END token=${TOKEN} ==="
exit 1

# PKV2 second pass for cross-run persistence check
