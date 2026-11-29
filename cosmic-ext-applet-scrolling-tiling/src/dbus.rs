// SPDX-License-Identifier: GPL-3.0-only

use crate::layout::WorkspaceLayoutMode;

const DESTINATION: &str = "com.system76.CosmicComp";
const PATH: &str = "/com/system76/CosmicComp/ScrollingLayout";
const INTERFACE: &str = "com.system76.CosmicComp.ScrollingLayout";

pub fn active_mode(output_name: &str) -> anyhow::Result<WorkspaceLayoutMode> {
    let connection = zbus::blocking::Connection::session()?;
    let proxy = zbus::blocking::Proxy::new(&connection, DESTINATION, PATH, INTERFACE)?;
    let mode: String = proxy.call("GetActiveMode", &(output_name,))?;
    match mode.as_str() {
        "Floating" => Ok(WorkspaceLayoutMode::Floating),
        "Mosaic" => Ok(WorkspaceLayoutMode::Tiling),
        "Scrolling" => Ok(WorkspaceLayoutMode::Scrolling),
        _ => anyhow::bail!("Compositor returned an unknown workspace mode: {mode}"),
    }
}

pub fn set_active_mode(output_name: &str, mode: WorkspaceLayoutMode) -> anyhow::Result<()> {
    let connection = zbus::blocking::Connection::session()?;
    let proxy = zbus::blocking::Proxy::new(&connection, DESTINATION, PATH, INTERFACE)?;
    let mode = match mode {
        WorkspaceLayoutMode::Floating => "Floating",
        WorkspaceLayoutMode::Tiling => "Mosaic",
        WorkspaceLayoutMode::Scrolling => "Scrolling",
    };
    let _: () = proxy.call("SetActiveMode", &(output_name, mode))?;
    Ok(())
}
