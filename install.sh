#!/usr/bin/env sh
set -eu

repository="abdelhakim-sahifa/ap"
version="${AP_VERSION:-latest}"
install_dir="${AP_INSTALL_DIR:-$HOME/.local/bin}"
os="$(uname -s)"
architecture="$(uname -m)"

if [ "$architecture" != "x86_64" ]; then
  echo "AssetPrompt currently provides x86_64 release archives; detected $architecture." >&2
  exit 1
fi

case "$os" in
  Linux) target="x86_64-unknown-linux-gnu" ;;
  Darwin) target="x86_64-apple-darwin" ;;
  *)
    echo "AssetPrompt does not provide an archive for $os." >&2
    exit 1
    ;;
esac

if [ "$version" = "latest" ]; then
  download_url="https://github.com/$repository/releases/latest/download/assetprompt-$target.tar.gz"
else
  download_url="https://github.com/$repository/releases/download/$version/assetprompt-$target.tar.gz"
fi

temporary_dir="$(mktemp -d)"
trap 'rm -rf "$temporary_dir"' EXIT HUP INT TERM

echo "Downloading AssetPrompt for $target..."
curl --fail --location --silent --show-error "$download_url" --output "$temporary_dir/assetprompt.tar.gz"
tar -xzf "$temporary_dir/assetprompt.tar.gz" -C "$temporary_dir"
mkdir -p "$install_dir"
install -m 0755 "$temporary_dir/ap" "$install_dir/ap"

path_line="export PATH=\"$install_dir:\$PATH\""
updated_profile="$HOME/.profile"
path_updated=0
for candidate in "$HOME/.profile" "$HOME/.bashrc" "$HOME/.zshrc"; do
  if [ -f "$candidate" ]; then
    updated_profile="$candidate"
    break
  fi
done
touch "$updated_profile"
if ! grep -Fqx "$path_line" "$updated_profile"; then
  printf '\n%s\n' "$path_line" >> "$updated_profile"
  path_updated=1
fi

case ":$PATH:" in
  *":$install_dir:"*) ;;
  *) PATH="$install_dir:$PATH" ;;
esac
export PATH

echo "Installed ap to $install_dir/ap"
if [ "$path_updated" -eq 1 ]; then
  echo "Added $install_dir to PATH in $updated_profile"
else
  echo "Add $install_dir to PATH in your shell profile if it is not already present."
fi
echo "Run: ap --version"
