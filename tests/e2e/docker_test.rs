// tests/e2e/docker_test.rs

use std::env;
use std::path::PathBuf;
use tridasha_omni_mind::tool_registry::{get_tool, ToolId};

#[test]
fn test_docker_wrapper() {
    // Point the wrapper to the mock binary
    let mock_path = PathBuf::from(env::current_dir().unwrap())
        .join("src")
        .join("tests")
        .join("e2e")
        .join("mocks")
        .join("docker_mock.bat");
    env::set_var("MOCK_BIN_PATH", mock_path.to_str().unwrap());

    let tool = get_tool(ToolId::Docker).expect("Docker tool not registered");
    let result = tool.execute(&["run".to_string(), "hello_world".to_string()]);
    assert!(result.is_ok());
    let output = result.unwrap();
    // The mock prints JSON with args, ensure it contains the command
    assert!(output.contains("\"docker\""));
    assert!(output.contains("run"));
    assert!(output.contains("hello_world"));
}
