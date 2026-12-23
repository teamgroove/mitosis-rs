#!/bin/sh
# Installs mitosis-rs (and mitosis-rs-build) from a GitHub release.
#
#   curl -fsSL https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/scripts/install.sh | sh
#
# Options:
#   --version <tag>   Release tag, e.g. v0.0.1 (default: latest release)
#   --dir <path>      Destination directory (default: ~/.local/bin)
#   -h, --help        This help
#
# Environment:
#   MITOSIS_RS_REPO        GitHub repo (default: teamgroove/mitosis-rs)
#   MITOSIS_RS_BASE_URL    Base URL for releases (default: GitHub release URL)
set -eu

REPO="${MITOSIS_RS_REPO:-teamgroove/mitosis-rs}"
BASE_URL="${MITOSIS_RS_BASE_URL:-https://github.com/${REPO}/releases}"

die() {
  printf 'install.sh: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<'EOF'
Installs mitosis-rs from a GitHub release.

Usage:
  install.sh [--version <tag>] [--dir <path>]

Options:
  --version <tag>   Release tag, e.g. v0.0.1 (default: latest release)
  --dir <path>      Destination directory (default: ~/.local/bin)
  -h, --help        This help

The matching tarball is chosen based on OS/architecture (and glibc/musl on
Linux x64) and verified against the release's SHA256SUMS.
EOF
}

version=""
bindir=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --version)
      [ "$#" -ge 2 ] || die "--version requires a value"
      version="$2"
      shift 2
      ;;
    --version=*)
      version="${1#--version=}"
      shift
      ;;
    --dir)
      [ "$#" -ge 2 ] || die "--dir requires a path"
      bindir="$2"
      shift 2
      ;;
    --dir=*)
      bindir="${1#--dir=}"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      die "unknown option: $1 (see --help)"
      ;;
  esac
done

if [ -z "$bindir" ]; then
  [ -n "${HOME:-}" ] || die "HOME is not set; please specify --dir"
  bindir="${HOME}/.local/bin"
fi

if [ -n "$version" ]; then
  tag="v${version#v}"
else
  tag=""
fi

is_musl() {
  if [ -e /lib/ld-musl-x86_64.so.1 ] || [ -e /lib/ld-musl-aarch64.so.1 ]; then
    return 0
  fi
  if command -v ldd >/dev/null 2>&1 && ldd --version 2>&1 | grep -qi musl; then
    return 0
  fi
  return 1
}

os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
  Linux)
    case "$arch" in
      x86_64|amd64)
        if is_musl; then
          triple="x86_64-unknown-linux-musl"
        else
          triple="x86_64-unknown-linux-gnu"
        fi
        ;;
      aarch64|arm64)
        triple="aarch64-unknown-linux-gnu"
        ;;
      *)
        die "unsupported architecture: $arch ($os)"
        ;;
    esac
    ;;
  Darwin)
    case "$arch" in
      arm64|aarch64)
        triple="aarch64-apple-darwin"
        ;;
      x86_64)
        triple="x86_64-apple-darwin"
        ;;
      *)
        die "unsupported architecture: $arch ($os)"
        ;;
    esac
    ;;
  *)
    die "unsupported operating system: $os (Linux and macOS; Windows see release ZIP)"
    ;;
esac

tmp="$(mktemp -d 2>/dev/null || mktemp -d -t mitosis-rs)"
trap 'rm -rf "$tmp"' 0
trap 'exit 1' 1 2 15

fetch() {
  url="$1"
  dest="$2"
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL --retry 3 -o "$dest" "$url"
  elif command -v wget >/dev/null 2>&1; then
    wget -q -O "$dest" "$url"
  else
    die "curl or wget is required"
  fi
}

if [ -n "$tag" ]; then
  release_base="${BASE_URL}/download/${tag}"
  sums_url="${release_base}/SHA256SUMS"
  asset="mitosis-rs-${tag}-${triple}.tar.gz"
  archive_url="${release_base}/${asset}"
else
  release_base="${BASE_URL}/latest/download"
  sums_url="${release_base}/SHA256SUMS"
fi

printf 'Downloading SHA256SUMS from %s\n' "$sums_url" >&2
fetch "$sums_url" "${tmp}/SHA256SUMS"

if [ -z "$tag" ]; then
  asset="$(awk -v suffix="-${triple}.tar.gz" '
    $2 ~ /^mitosis-rs-v/ && substr($2, length($2) - length(suffix) + 1) == suffix {
      print $2
      exit
    }
  ' "${tmp}/SHA256SUMS")"
  [ -n "$asset" ] || die "no matching release asset for ${triple} in SHA256SUMS"
  archive_url="${release_base}/${asset}"
fi

expected="$(awk -v f="$asset" '$2 == f { print $1; exit }' "${tmp}/SHA256SUMS")"
[ -n "$expected" ] || die "no SHA256 entry for ${asset} in SHA256SUMS"

printf 'Downloading %s\n' "$archive_url" >&2
fetch "$archive_url" "${tmp}/${asset}"

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  elif command -v openssl >/dev/null 2>&1; then
    openssl dgst -sha256 "$1" | awk '{print $NF}'
  else
    die "no SHA256 tool found (sha256sum, shasum or openssl)"
  fi
}

actual="$(sha256_file "${tmp}/${asset}" | tr 'A-F' 'a-f')"
expected="$(printf '%s' "$expected" | tr 'A-F' 'a-f')"
if [ "$actual" != "$expected" ]; then
  die "SHA256 mismatch for ${asset}: expected ${expected}, got ${actual}"
fi
printf 'SHA256 OK: %s\n' "$actual" >&2

mkdir -p "${tmp}/unpack"
if ! tar -xzf "${tmp}/${asset}" -C "${tmp}/unpack"; then
  die "failed to extract tarball ${asset}"
fi

[ -f "${tmp}/unpack/mitosis-rs" ] || die "mitosis-rs missing from archive"

mkdir -p "$bindir"
if command -v install >/dev/null 2>&1; then
  install -m 0755 "${tmp}/unpack/mitosis-rs" "${bindir}/mitosis-rs"
  if [ -f "${tmp}/unpack/mitosis-rs-build" ]; then
    install -m 0755 "${tmp}/unpack/mitosis-rs-build" "${bindir}/mitosis-rs-build"
  fi
else
  cp "${tmp}/unpack/mitosis-rs" "${bindir}/mitosis-rs"
  chmod 0755 "${bindir}/mitosis-rs"
  if [ -f "${tmp}/unpack/mitosis-rs-build" ]; then
    cp "${tmp}/unpack/mitosis-rs-build" "${bindir}/mitosis-rs-build"
    chmod 0755 "${bindir}/mitosis-rs-build"
  fi
fi

installed_version="$("${bindir}/mitosis-rs" --version 2>/dev/null || true)"
printf 'Installed: %s (%s)\n' "${bindir}/mitosis-rs" "${installed_version:-unknown version}"

case ":${PATH:-}:" in
  *":${bindir}:"*) ;;
  *)
    # shellcheck disable=SC2016 # $PATH should be printed literally in the hint.
    printf 'Note: %s is not in PATH. For example:\n  export PATH="%s:$PATH"\n' "$bindir" "$bindir" >&2
    ;;
esac
