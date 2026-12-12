# Displays help message
default:
    @just --list

## Development commands

# Launch the GUI package
[working-directory: 'gui']
run: (clippy "cyrano-gui")
    dx serve --release -p cyrano-gui

# Cleans the build artifacts
clean:
    cargo clean

# Run clippy on a specific package
clippy PKG:
    cargo clippy -p {{PKG}} --all-targets -- -D warnings

# Run clippy on all packages
clippy-all:
    cargo clippy --workspace --all-targets -- -D warnings

# Run unit tests on a specific package
test PKG: (clippy PKG)
    cargo test -p {{PKG}}

# Run benches on a specific package
bench PKG: (clippy PKG)
    cargo bench -p {{PKG}}

## Production

# Builds the full project
build:
    cargo build --release --workspace

## Release

app_title := "Cyrano"
app_slug := "cyrano"
bin_name := "cyrano-gui"
dist_dir := "dist"
stage_dir := "target/release-staging"
release_targets := "x86_64-unknown-linux-gnu:linux:x86_64 x86_64-pc-windows-gnu:windows:x86_64"

# Regenerates the Tailwind stylesheet that the release builds embed
[private]
css:
    dx build --release -p cyrano-gui

# Checks that a release can be cut from the current checkout
[private]
verify-release VERSION:
    #!/usr/bin/env bash
    set -euo pipefail
    fail() { echo "error: $1" >&2; exit 1; }

    [[ "{{VERSION}}" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] \
        || fail "'{{VERSION}}' is not a version tag like v1.2.3 or v1.2.3-rc.1"

    [[ -z "$(git status --porcelain)" ]] || fail "the working tree has uncommitted changes"

    git rev-parse -q --verify "refs/tags/{{VERSION}}" >/dev/null \
        || fail "tag {{VERSION}} does not exist locally (git tag -a {{VERSION}} -m '{{app_title}} {{VERSION}}')"
    [[ "$(git rev-parse '{{VERSION}}^{commit}')" == "$(git rev-parse HEAD)" ]] \
        || fail "tag {{VERSION}} does not point at HEAD"
    git ls-remote --exit-code --tags origin "refs/tags/{{VERSION}}" >/dev/null \
        || fail "tag {{VERSION}} is not pushed (git push origin {{VERSION}})"

    git fetch -q origin main
    git merge-base --is-ancestor "{{VERSION}}^{commit}" origin/main \
        || fail "tag {{VERSION}} is not on main"

    crate_version="$(sed -n 's/^version = "\(.*\)"/\1/p' gui/Cargo.toml | head -1)"
    [[ "{{VERSION}}" == "v$crate_version" ]] \
        || fail "tag {{VERSION}} does not match cyrano-gui version $crate_version"

    [[ -f .github/release-header.md ]] || fail ".github/release-header.md is missing"
    gh auth status >/dev/null 2>&1 || fail "gh is not authenticated (gh auth login)"

# Builds and packages the binaries of every platform into dist/
[private]
dist VERSION: css
    #!/usr/bin/env bash
    set -euo pipefail
    root="$PWD"
    host="$(rustc -vV | sed -n 's/^host: //p')"

    rm -rf "{{dist_dir}}" "{{stage_dir}}"
    mkdir -p "{{dist_dir}}" "{{stage_dir}}"

    version="{{VERSION}}"
    version="${version#v}"

    for entry in {{release_targets}}; do
        IFS=: read -r target os arch <<< "$entry"
        rustup target add "$target"
        if [[ "$target" == "$host" ]]; then
            cargo build --release -p cyrano-gui --target "$target"
        else
            cargo zigbuild --release -p cyrano-gui --target "$target"
        fi

        ext=""
        [[ "$target" == *-windows-* ]] && ext=".exe"

        name="{{app_slug}}_${version}_${os}_${arch}"
        mkdir -p "{{stage_dir}}/$name"
        cp "target/$target/release/{{bin_name}}$ext" "{{stage_dir}}/$name/{{app_slug}}$ext"
        cp LICENSE THIRD_PARTY.md README.md "{{stage_dir}}/$name/"

        if [[ -n "$ext" ]]; then
            (cd "{{stage_dir}}" && zip -qr "$root/{{dist_dir}}/$name.zip" "$name")
        else
            tar -czf "{{dist_dir}}/$name.tar.gz" -C "{{stage_dir}}" "$name"
        fi
    done

    (cd "{{dist_dir}}" && sha256sum * > checksums.txt)
    rm -rf "{{stage_dir}}"

# Builds every platform into dist/ and publishes a GitHub release for an existing pushed tag (e.g. just release v1.0.0)
release VERSION: (verify-release VERSION) (dist VERSION)
    #!/usr/bin/env bash
    set -euo pipefail

    for pattern in "_linux_*.tar.gz" "_windows_*.zip" "checksums.txt"; do
        compgen -G "{{dist_dir}}/*$pattern" >/dev/null \
            || { echo "error: no $pattern artifact in {{dist_dir}}/, but the release header names it" >&2; exit 1; }
    done

    prerelease=false
    [[ "{{VERSION}}" == *-* ]] && prerelease=true

    gh release create "{{VERSION}}" {{dist_dir}}/* \
        --verify-tag \
        --title "{{app_title}} {{VERSION}}" \
        --notes-file .github/release-header.md \
        --generate-notes \
        --prerelease="$prerelease"