#!/usr/bin/env bash
# Build this native Horizon mod and install it into a Horizon instance.
set -euo pipefail

repo_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
instance="${HORIZON_INSTANCE:-horizon}"
version="${HORIZON_VERSION:-}"
trust=1

usage() {
  cat <<'EOF'
Usage: ./install.sh [OPTIONS]

Builds the mod from this checkout with horizon-launcher and installs it into a
Horizon instance.

Options:
  -i, --instance NAME   Horizon instance to install into (default: horizon)
  -v, --version TAG     Installed Horizon version to build against
                        (default: the instance's current version)
      --no-trust        Do not pass --trust-native-code to horizon-launcher
  -h, --help            Show this help

Environment:
  HORIZON_LAUNCHER      Path to horizon-launcher (default: found on PATH)
  HORIZON_INSTANCE      Default instance name
  HORIZON_VERSION       Default Horizon version tag
EOF
}

while (($#)); do
  case "$1" in
    -i|--instance)
      [[ $# -ge 2 ]] || { echo "error: $1 needs a value" >&2; exit 2; }
      instance="$2"
      shift 2
      ;;
    -v|--version)
      [[ $# -ge 2 ]] || { echo "error: $1 needs a value" >&2; exit 2; }
      version="$2"
      shift 2
      ;;
    --no-trust)
      trust=0
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

launcher="${HORIZON_LAUNCHER:-}"
if [[ -z "$launcher" ]]; then
  launcher="$(command -v horizon-launcher 2>/dev/null || true)"
fi
if [[ -z "$launcher" && -x "$HOME/.local/bin/horizon-launcher" ]]; then
  launcher="$HOME/.local/bin/horizon-launcher"
fi
if [[ -z "$launcher" || ! -x "$launcher" ]]; then
  echo "error: horizon-launcher not found." >&2
  echo "Install Horizon's launcher, or set HORIZON_LAUNCHER=/path/to/horizon-launcher." >&2
  exit 1
fi

args=(native-build "$repo_dir" --instance "$instance")
if [[ -n "$version" ]]; then
  args+=(--version "$version")
fi
if ((trust)); then
  args+=(--trust-native-code)
fi

echo "Building and installing into Horizon instance '$instance'..."
exec "$launcher" "${args[@]}"
