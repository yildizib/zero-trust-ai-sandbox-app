//! The record of a session: where it comes from. Later phases use the origin and the parent;
//! until then every session is started by the user.

use serde::{Deserialize, Serialize};

use crate::ids::{ProjectId, SessionId};

/// Who started a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionOrigin {
    /// The user started it.
    User,
    /// A scheduled job started it.
    Scheduled,
    /// Another session started it; that session is its parent.
    Child { parent: SessionId },
}

/// What is known about a session when it is created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionRecord {
    pub id: SessionId,
    pub project: ProjectId,
    pub origin: SessionOrigin,
}

impl SessionRecord {
    /// Records a session.
    pub fn new(id: SessionId, project: ProjectId, origin: SessionOrigin) -> Self {
        Self {
            id,
            project,
            origin,
        }
    }

    /// The session that started this one, if a session did.
    pub fn parent(&self) -> Option<SessionId> {
        match self.origin {
            SessionOrigin::Child { parent } => Some(parent),
            SessionOrigin::User | SessionOrigin::Scheduled => None,
        }
    }
}
