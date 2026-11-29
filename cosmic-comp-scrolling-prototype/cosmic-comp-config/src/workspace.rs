// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};

use crate::EdidProduct;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceConfig {
    pub workspace_mode: WorkspaceMode,
    #[serde(default)]
    pub workspace_layout: WorkspaceLayout,
    #[serde(default)]
    pub action_on_typing: Action,
    #[serde(default = "default_wraparound")]
    pub workspace_wraparound: bool,
}

fn default_wraparound() -> bool {
    true
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self {
            workspace_mode: WorkspaceMode::default(),
            workspace_layout: WorkspaceLayout::default(),
            action_on_typing: Action::default(),
            workspace_wraparound: default_wraparound(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceMode {
    #[default]
    OutputBound,
    Global,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceLayout {
    #[default]
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    #[default]
    None,
    OpenLauncher,
    OpenApplications,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputMatch {
    pub name: String,
    pub edid: Option<EdidProduct>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedWorkspace {
    pub output: OutputMatch,
    pub tiling_enabled: bool,
    #[serde(default)]
    pub tiling_engine: crate::TilingEngine,
    pub id: Option<String>,
    pub name: Option<String>,
}

#[cfg(test)]
mod pinned_mode_tests {
    use super::PinnedWorkspace;
    use crate::TilingEngine;

    #[test]
    fn old_pinned_workspace_without_engine_still_loads() {
        let saved =
            r#"(output:(name:"eDP-1",edid:None),tiling_enabled:true,id:Some("desk"),name:None)"#;
        let workspace: PinnedWorkspace = ron::from_str(saved).unwrap();
        assert_eq!(workspace.tiling_engine, TilingEngine::Classic);
    }

    #[test]
    fn scrolling_mode_round_trips_for_pinned_workspace() {
        let saved = r#"(output:(name:"eDP-1",edid:None),tiling_enabled:true,tiling_engine:Scrolling,id:Some("desk"),name:None)"#;
        let workspace: PinnedWorkspace = ron::from_str(saved).unwrap();
        assert_eq!(workspace.tiling_engine, TilingEngine::Scrolling);
        let restored: PinnedWorkspace =
            ron::from_str(&ron::to_string(&workspace).unwrap()).unwrap();
        assert_eq!(restored, workspace);
    }
}
