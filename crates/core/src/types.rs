use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// A unique identifier for any runnable entity in Magnam Forge.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Id(pub String);

impl Id {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

impl Default for Id {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A named AI agent. Each agent is bound to exactly one provider + model
/// and owns a set of tools + skills.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: Id,
    pub name: String,
    pub role: String,              // e.g. "planner", "worker", "reviewer"
    pub system_prompt: String,
    pub model_id: String,
    pub provider: String,
    pub tools: Vec<String>,        // tool names this agent may call
    pub skills: Vec<String>,       // skill names this agent may use
    pub token_budget: Option<u32>,
}

/// Provider metadata. Describes how to reach a provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub base_url: String,
    pub protocol: ProviderProtocol,
    pub models: Vec<ModelInfo>,
}

/// Protocol family supported by a provider.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProviderProtocol {
    OpenAICompatible,
    AnthropicCompatible,
    Generic,
}

/// Catalog entry for a single model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub context_window: u32,
    pub cost_input_per_1m: Option<f64>,
    pub cost_output_per_1m: Option<f64>,
    pub supports_tools: bool,
    pub supports_vision: bool,
}

/// A unit of work being executed by an agent team.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: Id,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub artifacts: Vec<Artifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskStatus {
    Pending,
    Planning,
    InProgress,
    Review,
    Completed,
    Failed,
    Paused,
    Stopped,
}

/// A message on the agent message bus.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: Id,
    pub task_id: Id,
    pub from_agent: Option<String>,
    pub to_agent: Option<String>,
    pub kind: MessageKind,
    pub content: String,
    pub timestamp: DateTime<Utc>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageKind {
    Plan,
    Assign,
    Handoff,
    Result,
    ApprovalRequested,
    ApprovalGranted,
    ApprovalDenied,
    Error,
    Thought,
    ToolCall,
    ToolResult,
}

/// An artifact produced during a run (file edit, command output, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub id: Id,
    pub kind: ArtifactKind,
    pub path: Option<String>,
    pub content: Option<String>,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArtifactKind {
    FileEdit,
    CommandOutput,
    Diff,
    Commit,
    Text,
}

/// A context packet handed off when switching an agent's model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextPacket {
    pub task_id: Id,
    pub project_tree: String,
    pub git_status: Option<String>,
    pub git_diff: Option<String>,
    pub progress_summary: String,
    pub task_summary: String,
    pub conversation_summary: String,
    pub target_token_budget: u32,
    pub pending_approvals: Vec<Id>,
}
