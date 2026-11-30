use crate::types::ContextPacket;

/// Builds the context packet handed off when switching models.
#[derive(Debug, Default)]
pub struct ContextBuilder {
    project_tree: Option<String>,
    git_status: Option<String>,
    git_diff: Option<String>,
    progress_summary: Option<String>,
    task_summary: Option<String>,
    conversation_summary: Option<String>,
    target_token_budget: u32,
    pending_approvals: Vec<String>,
}

impl ContextBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn project_tree(mut self, tree: String) -> Self {
        self.project_tree = Some(tree);
        self
    }

    pub fn git_status(mut self, status: String) -> Self {
        self.git_status = Some(status);
        self
    }

    pub fn git_diff(mut self, diff: String) -> Self {
        self.git_diff = Some(diff);
        self
    }

    pub fn progress_summary(mut self, summary: String) -> Self {
        self.progress_summary = Some(summary);
        self
    }

    pub fn task_summary(mut self, summary: String) -> Self {
        self.task_summary = Some(summary);
        self
    }

    pub fn conversation_summary(mut self, summary: String) -> Self {
        self.conversation_summary = Some(summary);
        self
    }

    pub fn target_token_budget(mut self, budget: u32) -> Self {
        self.target_token_budget = budget;
        self
    }

    pub fn pending_approval(mut self, id: String) -> Self {
        self.pending_approvals.push(id);
        self
    }

    pub fn build(self) -> ContextPacket {
        ContextPacket {
            task_id: crate::types::Id::new(),
            project_tree: self.project_tree.unwrap_or_default(),
            git_status: self.git_status,
            git_diff: self.git_diff,
            progress_summary: self.progress_summary.unwrap_or_default(),
            task_summary: self.task_summary.unwrap_or_default(),
            conversation_summary: self.conversation_summary.unwrap_or_default(),
            target_token_budget: self.target_token_budget,
            pending_approvals: self
                .pending_approvals
                .into_iter()
                .map(|s| crate::types::Id(s))
                .collect(),
        }
    }
}

/// Serialize a context packet into a compact system prompt prefix.
pub fn render_packet_prefix(packet: &ContextPacket) -> String {
    format!(
        r#"You are continuing a Magnam Forge task. Context packet below:
- Project tree: {}
- Git status: {}
- Git diff: {}
- Progress: {}
- Task summary: {}
- Conversation summary: {}
- Token budget: {}
- Pending approvals: {} items

Resume from where the previous model left off."#,
        packet.project_tree,
        packet.git_status.as_deref().unwrap_or("none"),
        packet.git_diff.as_deref().unwrap_or("none"),
        packet.progress_summary,
        packet.task_summary,
        packet.conversation_summary,
        packet.target_token_budget,
        packet.pending_approvals.len()
    )
}
