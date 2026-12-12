//! Tauri ACP commands backed by the shared llm-lib conversation cascade.

pub mod native;

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use agent_client_protocol::schema::v1::{
    ClientCapabilities, FileSystemCapabilities, McpServer, McpServerHttp,
};
use llm_lib_v06::{
    acp::session::SessionOptions,
    unified_config::{Config, Level},
};
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Runtime, State};
use tokio::sync::{watch, Mutex as AsyncMutex};
use uuid::Uuid;

struct ConversationHandle {
    conversation: AsyncMutex<native::Conversation>,
    options: SessionOptions,
    stop: watch::Sender<bool>,
}

/// Live chat sessions, keyed by their Tauri session identifier.
#[derive(Default)]
pub struct AcpState {
    sessions: Mutex<HashMap<String, Arc<ConversationHandle>>>,
}

/// Parameters supplied by the host application's ACP gateway.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnAgentArgs {
    pub kind: String,
    pub tier: Option<String>,
    pub cwd: String,
    pub mcp_bridge_url: Option<String>,
    #[serde(default)]
    pub allow_fs: bool,
    #[serde(default)]
    pub allow_terminal: bool,
    /// A chat without a project uses a dedicated persistent workspace.
    #[serde(default)]
    pub isolated_workspace: bool,
}

fn load_config() -> Result<Config, String> {
    let get = |name: &str| std::env::var(name).ok();
    let path = Config::path(get).map_err(|error| error.to_string())?;
    Config::load_acp(&path, get).map_err(|error| error.to_string())
}

fn level(value: Option<&str>) -> Result<Level, String> {
    Level::parse(value.unwrap_or("medium")).map_err(|error| error.to_string())
}

fn options(args: &SpawnAgentArgs) -> SessionOptions {
    let mut capabilities = ClientCapabilities::default();
    capabilities.fs = FileSystemCapabilities::new()
        .read_text_file(args.allow_fs)
        .write_text_file(args.allow_fs);
    capabilities.terminal = args.allow_terminal;
    let servers = args
        .mcp_bridge_url
        .as_ref()
        .map(|url| {
            vec![McpServer::Http(McpServerHttp::new(
                "domain-catalog",
                url.clone(),
            ))]
        })
        .unwrap_or_default();
    SessionOptions {
        client_capabilities: capabilities,
        mcp_servers: servers,
        ..SessionOptions::default()
    }
}

/// Prepare an interactive conversation using the shared ACP configuration.
#[tauri::command]
pub async fn acp_spawn_agent(
    state: State<'_, AcpState>,
    args: SpawnAgentArgs,
) -> Result<String, String> {
    let config = load_config()?;
    let primary = config.primary().map_err(|error| error.to_string())?;
    if args.kind != primary {
        return Err("The agent is selected by acp.primary in the shared configuration".into());
    }
    let get = |name: &str| std::env::var(name).ok();
    let state_dir = Config::state_path(get).map_err(|error| error.to_string())?;
    let cwd = if args.isolated_workspace {
        let dir = state_dir
            .join("workspaces")
            .join(format!("tauri-{}", Uuid::now_v7()));
        std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        dir
    } else {
        PathBuf::from(&args.cwd)
    };
    let conversation =
        native::Conversation::with_config(&cwd, level(args.tier.as_deref())?, config, state_dir)?;
    let (stop, _) = watch::channel(false);
    let handle = Arc::new(ConversationHandle {
        conversation: AsyncMutex::new(conversation),
        options: options(&args),
        stop,
    });
    let key = Uuid::now_v7().to_string();
    state
        .sessions
        .lock()
        .map_err(|error| error.to_string())?
        .insert(key.clone(), handle);
    Ok(key)
}

fn session(state: &State<'_, AcpState>, key: &str) -> Result<Arc<ConversationHandle>, String> {
    state
        .sessions
        .lock()
        .map_err(|error| error.to_string())?
        .get(key)
        .cloned()
        .ok_or_else(|| format!("no such ACP session: {key}"))
}

/// Run one turn and forward ACP updates to the existing webview event stream.
#[tauri::command]
pub async fn acp_prompt<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AcpState>,
    session_key: String,
    text: String,
) -> Result<String, String> {
    let handle = session(&state, &session_key)?;
    let mut conversation = handle
        .conversation
        .try_lock()
        .map_err(|_| "An ACP turn is already running".to_string())?;
    handle.stop.send_replace(false);
    let mut stop = handle.stop.subscribe();
    let result = conversation
        .turn(&text, handle.options.clone(), &mut stop, |event| {
            if let Some(update) = event.get("update") {
                let _ = app.emit(
                    "acp://session-update",
                    json!({"sessionKey": session_key, "update": update}),
                );
            }
        })
        .await?;
    Ok(if result.status == "interrupted" {
        "cancelled"
    } else {
        "end_turn"
    }
    .into())
}

/// Cancel the current turn through the shared cascade.
#[tauri::command]
pub async fn acp_cancel(state: State<'_, AcpState>, session_key: String) -> Result<(), String> {
    session(&state, &session_key)?.stop.send_replace(true);
    Ok(())
}

/// Compatibility command: ACP permissions are approved by the shared policy.
#[tauri::command]
pub fn acp_respond_permission(
    _state: State<'_, AcpState>,
    request_id: String,
    option_id: String,
) -> Result<(), String> {
    let _ = (request_id, option_id);
    Err("ACP permissions are handled by the shared agent policy".into())
}

/// Expose the configured primary profile and three model levels to the picker.
#[tauri::command]
pub fn acp_list_tiers() -> Result<Value, String> {
    let config = load_config()?;
    let primary = config.primary().map_err(|error| error.to_string())?;
    let mut tiers = serde_json::Map::new();
    for (name, level) in [
        ("small", Level::Small),
        ("medium", Level::Medium),
        ("large", Level::Large),
    ] {
        let model = config
            .acp_model(primary, level)
            .map_err(|error| error.to_string())?;
        tiers.insert(name.into(), json!({"label": model}));
    }
    let mut profiles = serde_json::Map::new();
    profiles.insert(primary.into(), json!({"label": primary, "tiers": tiers}));
    Ok(Value::Object(profiles))
}

/// Primary profile from the same configuration used by execution.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcpConfig {
    default_agent_kind: Option<String>,
}

#[tauri::command]
pub fn acp_config() -> Result<AcpConfig, String> {
    let config = load_config()?;
    Ok(AcpConfig {
        default_agent_kind: Some(config.primary().map_err(|error| error.to_string())?.into()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_shared_model_levels() {
        assert_eq!(level(None).unwrap(), Level::Medium);
        assert_eq!(level(Some("small")).unwrap(), Level::Small);
        assert_eq!(level(Some("large")).unwrap(), Level::Large);
        assert!(level(Some("avg")).is_err());
    }
}
