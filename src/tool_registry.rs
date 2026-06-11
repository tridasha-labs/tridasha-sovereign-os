// src/tool_registry.rs

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::Arc;
use lazy_static::lazy_static;

/// Trait that every tool wrapper must implement.
pub trait Tool: Send + Sync {
    /// Execute the tool with the given arguments.
    fn execute(&self, args: &[String]) -> Result<String, String>;
}

pub struct ToolId;

#[allow(non_upper_case_globals)]
impl ToolId {
    pub const Aws: &'static str = "AWS";
    pub const Git: &'static str = "Git";
    pub const Kubectl: &'static str = "Kubectl";
    pub const Npm: &'static str = "Npm";
    pub const Docker: &'static str = "Docker";
}

lazy_static! {
    static ref TOOL_REGISTRY: Mutex<HashMap<String, Arc<dyn Tool>>> = Mutex::new(HashMap::new());
}

/// Helper function to register a tool.
pub fn register(id: &str, tool: Arc<dyn Tool>) {
    let mut registry = TOOL_REGISTRY.lock().unwrap();
    registry.insert(id.to_string(), tool);
}

/// Macro used by each tool module to register itself.
#[macro_export]
macro_rules! register_tool {
    ($tool_type:ty, $id:expr) => {
        {
            $crate::tool_registry::register($id, std::sync::Arc::new(<$tool_type>::default()));
        }
    };
}

/// Retrieve a tool implementation by its identifier string.
pub fn get_tool(id: &str) -> Option<Arc<dyn Tool>> {
    let registry = TOOL_REGISTRY.lock().unwrap();
    registry.get(id).cloned()
}
