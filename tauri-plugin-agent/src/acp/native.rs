//! Shared llm-lib ACP conversation adapter for the Tauri command migration.
//!
//! This adapter currently accepts standalone workspaces only. Git work requires
//! an explicit Metatask node and must use the Metatask integration instead.

use std::path::{Path, PathBuf};

use llm_lib_v06::{
    acp::{
        session::SessionOptions,
        task_journal::{Context, TaskJournal},
        unified_cascade::{self, LiveSession, Outcome},
    },
    unified_config::{Config, Level},
};
use serde_json::Value;
use tokio::sync::watch;

/// One interactive conversation backed by the shared ACP cascade.
pub struct Conversation {
    config: Config,
    state_dir: PathBuf,
    cwd: PathBuf,
    level: Level,
    transcript: String,
    session: Option<LiveSession>,
}

/// Resolve an existing, absolute standalone workspace, rejecting Git contexts.
pub fn standalone_workspace(cwd: &Path) -> Result<PathBuf, String> {
    if !cwd.is_absolute() {
        return Err("ACP workspace must be an absolute path".into());
    }
    let cwd = cwd.canonicalize().map_err(|error| error.to_string())?;
    if !cwd.is_dir() {
        return Err("ACP workspace must be a directory".into());
    }
    // Recognise regular and linked worktrees even when their Git metadata is
    // inaccessible. Do not silently downgrade a Git task to standalone ACP.
    for dir in cwd.ancestors() {
        match std::fs::symlink_metadata(dir.join(".git")) {
            Ok(_) => return Err("Git work requires an explicit Metatask node".into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot inspect Git context: {error}")),
        }
        if dir.join("HEAD").is_file() && dir.join("objects").is_dir() && dir.join("refs").is_dir() {
            return Err("Git work requires an explicit Metatask node".into());
        }
    }
    Ok(cwd)
}

impl Conversation {
    /// Load the shared config and prepare a conversation without spawning an agent.
    pub fn new(cwd: &Path, level: Level) -> Result<Self, String> {
        let get = |name: &str| std::env::var(name).ok();
        let path = Config::path(get).map_err(|error| error.to_string())?;
        let config = Config::load_acp(&path, get).map_err(|error| error.to_string())?;
        let state_dir = Config::state_path(get).map_err(|error| error.to_string())?;
        Self::with_config(cwd, level, config, state_dir)
    }

    /// Prepare a conversation with explicit settings, useful for host integration.
    pub fn with_config(
        cwd: &Path,
        level: Level,
        config: Config,
        state_dir: PathBuf,
    ) -> Result<Self, String> {
        let cwd = standalone_workspace(cwd)?;
        // Validate the cascade before accepting a session. Each profile is
        // resolved by llm-lib at execution time, including thought_level.
        config.acp_cascade().map_err(|error| error.to_string())?;
        Ok(Self {
            config,
            state_dir,
            cwd,
            level,
            transcript: String::new(),
            session: None,
        })
    }

    /// Execute a turn, stream shared ACP events, and retain the live session.
    pub async fn turn(
        &mut self,
        input: &str,
        options: SessionOptions,
        stop: &mut watch::Receiver<bool>,
        mut emit: impl FnMut(&Value),
    ) -> Result<Outcome, String> {
        if input.trim().is_empty() {
            return Err("ACP prompt must not be empty".into());
        }
        // Recheck before each turn: a repository may have been created after
        // the conversation was opened.
        standalone_workspace(&self.cwd)?;
        let task = if self.transcript.is_empty() {
            input.to_owned()
        } else {
            format!("{}\n\nUser: {input}", self.transcript)
        };
        let mut journal = TaskJournal::create(
            &self.state_dir,
            Context::Standalone {
                cwd: self.cwd.clone(),
            },
            task,
            self.level,
        )
        .map_err(|error| error.to_string())?;
        let mut reply = String::new();
        let outcome = unified_cascade::run_live_turn(
            &mut journal,
            &self.config,
            options,
            &mut self.session,
            input,
            stop,
            |event| {
                if let Some(update) = event.get("update") {
                    if update.get("sessionUpdate").and_then(Value::as_str)
                        == Some("agent_message_chunk")
                    {
                        if let Some(text) = update.pointer("/content/text").and_then(Value::as_str)
                        {
                            reply.push_str(text);
                        }
                    }
                }
                emit(event);
            },
        )
        .await
        .map_err(|error| error.to_string());
        // Preserve partial streamed output on cancellation and failure, too.
        self.transcript
            .push_str(&format!("\n\nUser: {input}\n\nAssistant: {reply}"));
        outcome
    }

    /// Close the live ACP process when the host disposes of a conversation.
    pub async fn close(mut self) {
        if let Some(session) = self.session.take() {
            session.close().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_workspace_rejects_git_and_linked_worktree_markers() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(
            standalone_workspace(root.path()).unwrap(),
            root.path().canonicalize().unwrap()
        );
        std::fs::write(root.path().join(".git"), "gitdir: elsewhere").unwrap();
        let child = root.path().join("child");
        std::fs::create_dir(&child).unwrap();
        assert!(standalone_workspace(&child)
            .unwrap_err()
            .contains("Metatask"));
    }

    #[test]
    fn standalone_workspace_rejects_relative_or_missing_paths() {
        assert!(standalone_workspace(Path::new(".")).is_err());
        let root = tempfile::tempdir().unwrap();
        assert!(standalone_workspace(&root.path().join("missing")).is_err());
    }
}
