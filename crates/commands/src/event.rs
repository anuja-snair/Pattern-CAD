//! Domain events: identifiers and change summaries only — never full payloads,
//! coordinates or customer data (FND-050).

use pattern_domain::{CommandId, PieceId};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DomainEvent {
    pub event_type: &'static str,
    pub command_id: CommandId,
    pub piece_id: Option<PieceId>,
    pub affected_ids: Vec<String>,
}
