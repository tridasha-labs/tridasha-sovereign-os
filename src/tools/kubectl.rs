// src/tools/kubectl.rs

use super::register_tool;
use crate::tool_registry::{Tool, ToolId};

#[derive(Default)]
pub struct KubectlTool;

impl Tool for KubectlTool {
    fn execute(&self, args: &[String]) -> Result<String, String> {
        let mock_path = std::env::var("MOCK_BIN_PATH").unwrap_or_else(|_| "kubectl".to_string());
        let output = std::process::Command::new(mock_path)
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

impl KubectlTool {
    pub fn register() {
        register_tool!(KubectlTool, ToolId::Kubectl);
    }
}
