use serde_json::Value;

pub fn names(servers: &Value) -> Vec<String> {
    let Some(servers) = servers.as_object() else {
        return Vec::new();
    };
    servers
        .iter()
        .filter(|(_, server)| server.is_object())
        .filter(|(_, server)| server["enabled"] != false && server["disabled"] != true)
        .map(|(name, _)| name.clone())
        .collect()
}

pub fn names_in_file(file: &Value) -> Vec<String> {
    ["mcpServers", "mcp_servers"]
        .into_iter()
        .map(|key| &file[key])
        .find(|servers| servers.is_object())
        .map_or_else(|| names(file), names)
}
