//! The states of a session and the moves between them.

use serde::{Deserialize, Serialize};

/// Where a session is in its loop (design 2.13). Approval and outbox states come with E10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Waiting for the user.
    Idle,
    /// Preparing what goes to the model.
    BuildingContext,
    /// Receiving the answer of the model.
    Answering,
    /// The tool calls of the answer go through schema check and policy.
    EvaluatingTools,
    /// The tools that were allowed are running.
    RunningTools,
    /// Stopped until the user goes on.
    Paused,
}

impl State {
    /// Whether the session may move from this state to `to`.
    pub fn can_go(self, to: State) -> bool {
        use State::{Answering, BuildingContext, EvaluatingTools, Idle, Paused, RunningTools};
        matches!(
            (self, to),
            (Idle, BuildingContext)
                | (BuildingContext, Answering | Paused)
                | (Answering, Idle | EvaluatingTools | Paused)
                | (EvaluatingTools, RunningTools | Paused)
                | (RunningTools, BuildingContext | Paused)
                | (Paused, Idle)
        )
    }
}

/// Why a session paused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PauseReason {
    /// The user pressed stop.
    UserStopped,
    /// The model could not be reached or its answer stopped half way.
    ModelFailed,
}
