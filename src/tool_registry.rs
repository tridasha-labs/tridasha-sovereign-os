// src/tool_registry.rs

use std::collections::HashMap;
use std::sync::Mutex;
use lazy_static::lazy_static;

/// Trait that every tool wrapper must implement.
pub trait Tool {
    /// Execute the tool with the given arguments.
    fn execute(&self, args: &[String]) -> Result<String, String>;
}

// Enum of tool identifiers removed – using dynamic string keys

lazy_static! {
    static ref TOOL_REGISTRY: Mutex<HashMap<String, Box<dyn Tool + Sync>>> = Mutex::new(HashMap::new());
}

/// Macro used by each tool module to register itself.
#[macro_export]
macro_rules! register_tool {
    ($tool_type:ty, $id:expr) => {
        {
            let mut registry = $crate::tool_registry::TOOL_REGISTRY.lock().unwrap();
            registry.insert($id.to_string(), Box::new(<$tool_type>::default()));
        }
    };
}

/// Retrieve a tool implementation by its identifier string.
pub fn get_tool(id: &str) -> Option<std::sync::Arc<dyn Tool + Sync>> {
    let registry = TOOL_REGISTRY.lock().unwrap();
    registry.get(id).map(|b| std::sync::Arc::from(b.as_ref()))
}
