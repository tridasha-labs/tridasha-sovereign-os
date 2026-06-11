// src/tools/scikit_learn.rs

use super::register_tool;
use crate::tool_registry::{Tool, ToolId}; // ToolId is no longer used but kept for compatibility

#[derive(Default)]
pub struct Scikit-learnTool;

impl Tool for Scikit-learnTool {
    fn execute(&self, args: &[String]) -> Result<String, String> {
        let mock_path = std::env::var("MOCK_BIN_PATH").unwrap_or_else(|_| "mock_tool.bat".to_string());
        let output = std::process::Command::new(mock_path)
            .arg("scikit-learn")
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

impl Scikit-learnTool {
    pub fn register() {
        register_tool!(Scikit-learnTool, "scikit-learn");
    }
}
