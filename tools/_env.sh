# Shared settings for tools/*. Source it; don't run it.
GODOT_VERSION="4.7.2-stable"
GODOT_DIR="${GODOT_DIR:-$HOME/.local/godot}"
GODOT="${GODOT:-$GODOT_DIR/Godot_v${GODOT_VERSION}_linux.x86_64}"
TEMPLATES_DIR="$HOME/.local/share/godot/export_templates/${GODOT_VERSION/-/.}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# Keep Godot from importing build outputs and pipeline intermediates.
mkdir -p "$ROOT/build" && touch "$ROOT/build/.gdignore"
# Software Vulkan (Mesa lavapipe) when there is no GPU; harmless when there is one.
if [ -f /usr/share/vulkan/icd.d/lvp_icd.json ] && ! command -v nvidia-smi >/dev/null 2>&1; then
  export VK_ICD_FILENAMES="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
fi
need_godot() {
  [ -x "$GODOT" ] || { echo "Godot $GODOT_VERSION not found at $GODOT; run tools/install_godot" >&2; exit 2; }
}
# Run Godot under a virtual display if there is no real one.
with_display() {
  if [ -n "${DISPLAY:-}" ]; then "$@"; else xvfb-run -a -s "-screen 0 1920x1080x24" "$@"; fi
}
