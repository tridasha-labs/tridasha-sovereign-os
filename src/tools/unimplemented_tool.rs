// src/tools/unimplemented_tool.rs

use super::register_tool;
use crate::tool_registry::{Tool, ToolId};

#[derive(Default)]
pub struct UnimplementedTool {
    pub id: ToolId,
}

impl Tool for UnimplementedTool {
    fn execute(&self, args: &[String]) -> Result<String, String> {
        // In e2e tests this will invoke a mock binary based on the tool id
        let mock_path = std::env::var("MOCK_BIN_PATH").unwrap_or_else(|_| "mock_tool.bat".to_string());
        let output = std::process::Command::new(mock_path)
            .arg(format!("{:?}", self.id))
            .args(args)
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }
}

impl UnimplementedTool {
    pub fn register(id: ToolId) {
        // Register a new instance with the specific id
        register_tool!(UnimplementedTool, id);
    }
}
