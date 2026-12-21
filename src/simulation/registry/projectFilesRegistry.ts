import cargoToml from "../../../keyboard/Cargo.toml?raw";
import buildRs from "../../../keyboard/build.rs?raw";
import themesJson from "../../../keyboard/config/themes.json?raw";
import banglaDictJson from "../../../keyboard/config/bangla_dict.json?raw";
import dictLicenseMd from "../../../keyboard/config/DICTIONARY_LICENSE.md?raw";
import mainRs from "../../../keyboard/src/main.rs?raw";
import themeSyncRs from "../../../keyboard/src/theme_sync.rs?raw";
import platformModRs from "../../../keyboard/src/platform/mod.rs?raw";
import windowsDockRs from "../../../keyboard/src/platform/windows_dock.rs?raw";
import windowsInjectRs from "../../../keyboard/src/platform/windows_inject.rs?raw";
import windowsInputRs from "../../../keyboard/src/platform/windows_input.rs?raw";
import windowsSoundRs from "../../../keyboard/src/platform/windows_sound.rs?raw";
import windowsTrayRs from "../../../keyboard/src/platform/windows_tray.rs?raw";
import registryModRs from "../../../keyboard/src/registry/mod.rs?raw";
import layoutRegistryRs from "../../../keyboard/src/registry/layout_registry.rs?raw";
import stateStoreRs from "../../../keyboard/src/registry/state_store.rs?raw";
import themeRegistryRs from "../../../keyboard/src/registry/theme_registry.rs?raw";
import banglaEngineRs from "../../../keyboard/src/registry/bangla_engine.rs?raw";
import banglaPhoneticRs from "../../../keyboard/src/registry/bangla_phonetic.rs?raw";
import wordDictRs from "../../../keyboard/src/registry/word_dict.rs?raw";
import themeSlint from "../../../keyboard/ui/styles/theme.slint?raw";
import mainSlint from "../../../keyboard/ui/main.slint?raw";
import dragHandleSlint from "../../../keyboard/ui/components/drag_handle.slint?raw";
import toolbarIconButtonSlint from "../../../keyboard/ui/components/toolbar_icon_button.slint?raw";
import suggestionBarSlint from "../../../keyboard/ui/components/suggestion_bar.slint?raw";
import suggestionsDrawerSlint from "../../../keyboard/ui/components/suggestions_drawer.slint?raw";
import keyButtonSlint from "../../../keyboard/ui/components/key_button.slint?raw";
import keyRowsSlint from "../../../keyboard/ui/components/key_rows.slint?raw";
import optionsPanelSlint from "../../../keyboard/ui/components/options_panel.slint?raw";
import emojiPanelSlint from "../../../keyboard/ui/components/emoji_panel.slint?raw";
import iconGlyphSlint from "../../../keyboard/ui/components/icon_glyph.slint?raw";
import cargoYml from "../../../.github/workflows/cargo.yml?raw";
import installerIss from "../../../keyboard/installer/bornoboard.iss?raw";

import themeMd from "../../../theme.MD?raw";
import projectInstructionMd from "../../../project instruction.MD?raw";
import architectureMd from "../../../architecture.MD?raw";
import roadmapMd from "../../../roadmap.MD?raw";
import alphaVersionMd from "../../../alpha version.MD?raw";
import betaVersionMd from "../../../beta version.md?raw";

export interface InspectedFile {
  path: string;
  group: "Config / Tokens" | "Rust Core" | "Slint UI" | "CI / Release" | "Docs";
  language: string;
  content: string;
  lines: number;
}

const countLines = (raw: string): number => raw.split(/\r?\n/).length;

const entry = (
  path: string,
  group: InspectedFile["group"],
  language: string,
  content: string
): InspectedFile => ({
  path,
  group,
  language,
  content,
  lines: countLines(content),
});

export const KEYBOARD_SOURCE_FILES: readonly InspectedFile[] = [
  entry("keyboard/config/themes.json", "Config / Tokens", "json", themesJson),
  entry("keyboard/config/bangla_dict.json", "Config / Tokens", "json", banglaDictJson),
  entry("keyboard/config/DICTIONARY_LICENSE.md", "Config / Tokens", "markdown", dictLicenseMd),
  entry("keyboard/Cargo.toml", "Rust Core", "toml", cargoToml),
  entry("keyboard/build.rs", "Rust Core", "rust", buildRs),
  entry("keyboard/src/main.rs", "Rust Core", "rust", mainRs),
  entry("keyboard/src/theme_sync.rs", "Rust Core", "rust", themeSyncRs),
  entry("keyboard/src/platform/mod.rs", "Rust Core", "rust", platformModRs),
  entry("keyboard/src/platform/windows_dock.rs", "Rust Core", "rust", windowsDockRs),
  entry("keyboard/src/platform/windows_inject.rs", "Rust Core", "rust", windowsInjectRs),
  entry("keyboard/src/platform/windows_input.rs", "Rust Core", "rust", windowsInputRs),
  entry("keyboard/src/platform/windows_sound.rs", "Rust Core", "rust", windowsSoundRs),
  entry("keyboard/src/platform/windows_tray.rs", "Rust Core", "rust", windowsTrayRs),
  entry("keyboard/src/registry/mod.rs", "Rust Core", "rust", registryModRs),
  entry("keyboard/src/registry/layout_registry.rs", "Rust Core", "rust", layoutRegistryRs),
  entry("keyboard/src/registry/state_store.rs", "Rust Core", "rust", stateStoreRs),
  entry("keyboard/src/registry/theme_registry.rs", "Rust Core", "rust", themeRegistryRs),
  entry("keyboard/src/registry/bangla_engine.rs", "Rust Core", "rust", banglaEngineRs),
  entry("keyboard/src/registry/bangla_phonetic.rs", "Rust Core", "rust", banglaPhoneticRs),
  entry("keyboard/src/registry/word_dict.rs", "Rust Core", "rust", wordDictRs),
  entry("keyboard/ui/styles/theme.slint", "Slint UI", "slint", themeSlint),
  entry("keyboard/ui/main.slint", "Slint UI", "slint", mainSlint),
  entry("keyboard/ui/components/icon_glyph.slint", "Slint UI", "slint", iconGlyphSlint),
  entry("keyboard/ui/components/toolbar_icon_button.slint", "Slint UI", "slint", toolbarIconButtonSlint),
  entry("keyboard/ui/components/drag_handle.slint", "Slint UI", "slint", dragHandleSlint),
  entry("keyboard/ui/components/suggestion_bar.slint", "Slint UI", "slint", suggestionBarSlint),
  entry("keyboard/ui/components/suggestions_drawer.slint", "Slint UI", "slint", suggestionsDrawerSlint),
  entry("keyboard/ui/components/options_panel.slint", "Slint UI", "slint", optionsPanelSlint),
  entry("keyboard/ui/components/emoji_panel.slint", "Slint UI", "slint", emojiPanelSlint),
  entry("keyboard/ui/components/key_rows.slint", "Slint UI", "slint", keyRowsSlint),
  entry("keyboard/ui/components/key_button.slint", "Slint UI", "slint", keyButtonSlint),
  entry("keyboard/installer/bornoboard.iss", "CI / Release", "inno", installerIss),
  entry(".github/workflows/cargo.yml", "CI / Release", "yaml", cargoYml),
];

export const PROJECT_DOC_FILES: readonly InspectedFile[] = [
  entry("alpha version.MD", "Docs", "markdown", alphaVersionMd),
  entry("beta version.md", "Docs", "markdown", betaVersionMd),
  entry("theme.MD", "Docs", "markdown", themeMd),
  entry("architecture.MD", "Docs", "markdown", architectureMd),
  entry("project instruction.MD", "Docs", "markdown", projectInstructionMd),
  entry("roadmap.MD", "Docs", "markdown", roadmapMd),
];
