// SPDX-License-Identifier: GPL-3.0-only

use std::sync::{Arc, Mutex};

use cosmic_comp_config::TilingEngine;
use futures_channel::oneshot;
use parking_lot::RwLock;
use smithay::reexports::calloop::channel;

use crate::shell::Shell;
use crate::wayland::protocols::workspace::WorkspaceHandle;

#[derive(Clone, Copy, Debug)]
pub enum LayoutMode {
    Floating,
    Mosaic,
    Scrolling,
}

#[derive(Debug)]
pub struct LayoutRequest {
    pub workspace: WorkspaceHandle,
    pub mode: LayoutMode,
    pub reply: oneshot::Sender<Result<(), String>>,
}

struct LayoutControl {
    shell: Arc<RwLock<Shell>>,
    sender: Arc<Mutex<channel::Sender<LayoutRequest>>>,
}

#[zbus::interface(name = "com.system76.CosmicComp.ScrollingLayout")]
impl LayoutControl {
    fn get_active_mode(&self, output_name: &str) -> zbus::fdo::Result<String> {
        let shell = self.shell.read();
        let workspace = shell
            .workspaces
            .active_workspace_for_output_name(output_name)
            .ok_or_else(|| zbus::fdo::Error::Failed("Output has no active workspace".into()))?;
        Ok(
            match (workspace.tiling_enabled, workspace.tiling_layer.mode()) {
                (false, _) => "Floating",
                (true, TilingEngine::Classic) => "Mosaic",
                (true, TilingEngine::Scrolling) => "Scrolling",
            }
            .into(),
        )
    }

    async fn set_active_mode(&self, output_name: &str, mode: &str) -> zbus::fdo::Result<()> {
        let mode = match mode {
            "Floating" => LayoutMode::Floating,
            "Mosaic" => LayoutMode::Mosaic,
            "Scrolling" => LayoutMode::Scrolling,
            _ => {
                return Err(zbus::fdo::Error::InvalidArgs(
                    "Unknown workspace mode".into(),
                ));
            }
        };
        let workspace = self
            .shell
            .read()
            .workspaces
            .active_workspace_for_output_name(output_name)
            .map(|workspace| workspace.handle)
            .ok_or_else(|| zbus::fdo::Error::Failed("Output has no active workspace".into()))?;
        let (reply, result) = oneshot::channel();
        self.sender
            .lock()
            .unwrap()
            .send(LayoutRequest {
                workspace,
                mode,
                reply,
            })
            .map_err(|_| zbus::fdo::Error::Failed("Compositor is stopping".into()))?;
        result
            .await
            .map_err(|_| zbus::fdo::Error::Failed("Compositor is stopping".into()))?
            .map_err(zbus::fdo::Error::Failed)
    }
}

pub async fn init(
    conn: &zbus::Connection,
    shell: Arc<RwLock<Shell>>,
    sender: Arc<Mutex<channel::Sender<LayoutRequest>>>,
) -> zbus::Result<()> {
    conn.object_server()
        .at(
            "/com/system76/CosmicComp/ScrollingLayout",
            LayoutControl { shell, sender },
        )
        .await?;
    conn.request_name("com.system76.CosmicComp").await?;
    Ok(())
}
