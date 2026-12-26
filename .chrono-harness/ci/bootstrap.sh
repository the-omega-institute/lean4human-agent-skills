#!/bin/sh
set -eu

# Keep one verified release selection across jobs, even if a release lands mid-run.
selection=.chrono-harness/state/tool-selection
transfer=.chrono-harness/bin/selection
if [ "${1:-}" = --selection ]; then
    digest=$(sha256sum < "$transfer/versions.toml")
    [ "${digest%% *}" = "${CHRONO_STARTUP_BINDING:?missing detector digest}" ] || {
        echo 'Tool selection differs from the detector.' >&2
        exit 1
    }
    mkdir -p "$selection"
    mv "$transfer/versions.toml" "$selection/versions.toml"
    exit 0
fi

# The generated workflow runs on ubuntu-24.04. Local setup already provides mise.
if ! command -v mise >/dev/null 2>&1; then
    : "${RUNNER_TEMP:?install mise to use the checks locally}"
    manager_dir=$(mktemp -d "$RUNNER_TEMP/template-mise.XXXXXXXX")
    curl --fail --silent --show-error --location \
        https://github.com/jdx/mise/releases/download/v2026.11.12/mise-v2026.11.12-linux-x64 \
        --output "$manager_dir/mise"
    (cd "$manager_dir" && printf '%s  mise\n' \
        9c12c24f5eac6b6357e5265e2629166cc3005459037f5d747680a99e375ff2ab | sha256sum -c -)
    chmod 700 "$manager_dir/mise"
    export PATH="$manager_dir:$PATH"
    printf '%s\n' "$manager_dir" >> "${GITHUB_PATH:?missing Actions path file}"
fi

bin=.chrono-harness/bin
mkdir -p "$bin"
# Only the executables declared as host-local entry points need links.
case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) platform=linux-x86_64 ;;
    Darwin-arm64) platform=macos-aarch64 ;;
    *) echo 'Unsupported installation platform.' >&2; exit 1 ;;
esac
config=$(jq -er --arg platform "$platform" '.platforms[$platform]' .chrono-harness/config.json)
programs=$(jq -r '.tools[].program | select(startswith(".chrono-harness/bin/"))' "$config")
[ -n "$programs" ] || { echo 'Missing registered host tools.' >&2; exit 2; }

# The aggregate runs the standalone profile for a verified dev promotion.
if [ "${GITHUB_ACTIONS:-}" = true ] && { [ "${GITHUB_JOB:-}" = standalone ] || [ "${GITHUB_JOB:-}" = aggregate ]; }; then
    profile=$(jq -er '.standalone_profile' .chrono-harness/ci/github.json)
    profile_programs=$(jq -r '.policy | if .execution_diagnostics == "chrono-log-stderr/v1" then ".chrono-harness/bin/chrono-diagnostics" else empty end' "$profile")
    if [ -n "$profile_programs" ]; then
        programs="$programs
$profile_programs"
    fi
fi

# Both native unit checks and zero-unit detection capture registered executable inputs.
hosted=false
if [ "$#" -eq 0 ] && [ "${GITHUB_ACTIONS:-}" = true ]; then
    hosted=true
    mise trust
    case "$GITHUB_JOB" in
        detect)
            sh .chrono-harness/install-tools.sh
            mkdir -p "$transfer"
            cp "$selection/versions.toml" "$transfer/"
            digest=$(sha256sum < "$transfer/versions.toml")
            printf 'binding=%s\n' "${digest%% *}" >> "$GITHUB_OUTPUT"
            ;;
        standalone) sh .chrono-harness/install-tools.sh ;;
        *)
            [ -n "$(mise vars chrono_selection)" ] || {
                echo 'Missing tool selection for this installer request and recipe.' >&2
                exit 1
            }
            mise install
            ;;
    esac
fi

ci_selected=false
runner_selected=false
while IFS= read -r program; do
    case "${program#"$bin"/}" in */*|""|.|..) echo "Invalid tool path: $program" >&2; exit 1 ;; esac
    name=${program##*/}
    case "$name" in
        cargo|rustc) tool=rust ;;
        *) tool="http:$name" ;;
    esac
    if [ "${1:-}" = --installed ]; then
        selected=$(mise ls --current --json "$tool")
        if [ "$(printf '%s\n' "$selected" | jq -er 'length')" = 0 ]; then continue; fi
    fi
    case "$tool" in
        rust) installed=$(rustup which --toolchain "$(mise current rust)" "$name") ;;
        *) installed=$(mise which "$name") ;;
    esac
    if [ -e "$program" ] && [ ! -L "$program" ]; then
        echo "A file already occupies the registered tool path: $program" >&2
        exit 1
    fi
    ln -sfn "$installed" "$program"
    case "$name" in
        chrono-ci) ci_selected=true ;;
        chrono-harness) runner_selected=true ;;
    esac
done <<EOF
$programs
EOF
if [ -n "${GITHUB_PATH:-}" ]; then
    if "$hosted"; then
        printf '%s\n' "$PWD/$bin" >> "$GITHUB_PATH"
    else
        mise bin-paths >> "$GITHUB_PATH"
    fi
fi
