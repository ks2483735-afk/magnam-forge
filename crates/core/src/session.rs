use crate::types::{Agent, Id, Message, Task};
use anyhow::Result;
use std::collections::HashMap;

/// A running session: one task, its agents, and message history.
#[derive(Debug, Clone)]
pub struct Session {
    pub task: Task,
    pub agents: Vec<Agent>,
    pub messages: Vec<Message>,
}

impl Session {
    pub fn new(task: Task, agents: Vec<Agent>) -> Self {
        Self {
            task,
            agents,
            messages: Vec::new(),
        }
    }

    pub fn add_message(&mut self, msg: Message) {
        self.messages.push(msg);
    }

    pub fn agent_named(&self, name: &str) -> Option<&Agent> {
        self.agents.iter().find(|a| a.name == name)
    }

    pub fn messages_for_task(&self, task_id: Id) -> Vec<&Message> {
        self.messages.iter().filter(|m| m.task_id == task_id).collect()
    }
}

/// In-memory session store. Later this will be backed by SQLite.
#[derive(Debug, Clone, Default)]
pub struct SessionStore {
    sessions: HashMap<Id, Session>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(&mut self, session: Session) -> Id {
        let id = session.task.id.clone();
        self.sessions.insert(id.clone(), session);
        id
    }

    pub fn get(&self, id: &Id) -> Option<&Session> {
        self.sessions.get(id)
    }

    pub fn get_mut(&mut self, id: &Id) -> Option<&mut Session> {
        self.sessions.get_mut(id)
    }

    pub fn add_message(&mut self, id: &Id, msg: Message) -> Result<()> {
        match self.sessions.get_mut(id) {
            Some(s) => {
                s.add_message(msg);
                Ok(())
            }
            None => anyhow::bail!("session not found: {id}"),
        }
    }
}
