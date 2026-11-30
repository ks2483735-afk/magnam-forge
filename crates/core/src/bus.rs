use crate::types::{Agent, Id, Message, MessageKind};
use anyhow::Result;
use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::debug;

/// Broadcast-based message bus. Agents subscribe to topics they care about
/// and publish messages that are routed by `to_agent`.
#[derive(Clone)]
pub struct Bus {
    inner: Arc<BusInner>,
}

#[derive(Debug, Clone)]
struct BusInner {
    subscribers: DashMap<String, Vec<broadcast::Sender<Message>>>,
    tx: broadcast::Sender<Message>,
}

impl Default for Bus {
    fn default() -> Self {
        Self::new()
    }
}

impl Bus {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1024);
        Self {
            inner: Arc::new(BusInner {
                subscribers: DashMap::new(),
                tx,
            }),
        }
    }

    pub fn subscribe(&self, agent_name: &str) -> broadcast::Receiver<Message> {
        let rx = self.inner.tx.subscribe();
        // Keep a clone of the sender so we can re-broadcast to specific agents
        let tx_clone = self.inner.tx.clone();
        self.inner
            .subscribers
            .entry(agent_name.to_string())
            .or_default()
            .push(tx_clone);
        debug!("subscribed agent {}", agent_name);
        rx
    }

    pub fn publish(&self, msg: Message) -> Result<()> {
        debug!(
            "publish {} -> {:?}: {}",
            msg.from_agent.as_deref().unwrap_or("system"),
            msg.to_agent.as_deref().unwrap_or("broadcast"),
            msg.content.chars().count()
        );
        self.inner.tx.send(msg)?;
        Ok(())
    }

    /// Send a plan message to a supervisor agent.
    pub fn plan(&self, task_id: Id, agent: &Agent, content: &str) -> Result<()> {
        self.publish(Message {
            id: Id::new(),
            task_id,
            from_agent: Some("supervisor".into()),
            to_agent: Some(agent.name.clone()),
            kind: MessageKind::Plan,
            content: content.to_string(),
            timestamp: chrono::Utc::now(),
            metadata: serde_json::json!({}),
        })
    }

    /// Request approval for an action.
    pub fn approval_requested(
        &self,
        task_id: Id,
        requesting_agent: &str,
        content: &str,
    ) -> Result<()> {
        self.publish(Message {
            id: Id::new(),
            task_id,
            from_agent: Some(requesting_agent.to_string()),
            to_agent: None,
            kind: MessageKind::ApprovalRequested,
            content: content.to_string(),
            timestamp: chrono::Utc::now(),
            metadata: serde_json::json!({}),
        })
    }

    pub fn error(&self, task_id: Id, from_agent: &str, content: &str) -> Result<()> {
        self.publish(Message {
            id: Id::new(),
            task_id,
            from_agent: Some(from_agent.to_string()),
            to_agent: None,
            kind: MessageKind::Error,
            content: content.to_string(),
            timestamp: chrono::Utc::now(),
            metadata: serde_json::json!({}),
        })
    }

    pub fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}
