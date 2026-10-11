//! Pure (Tauri-independent) native-bridge validation, unit-testable on any CI.

use serde::Serialize;

/// Phase 1 command allowlist. Must equal `COMMAND_IDS` in
/// `packages/command_registry/src/commands.ts` (checked by a unit test).
pub const ALLOWED_COMMANDS: [&str; 18] = [
    "project.open",
    "project.save",
    "history.undo",
    "history.redo",
    "view.pan",
    "view.zoom",
    "view.fit_piece",
    "selection.piece",
    "selection.segment",
    "selection.anchor",
    "anchor.move",
    "measure.distance",
    "validation.run",
    "generation.open_plan",
    "generation.execute",
    "interchange.inspect_dxf",
    "interchange.export_dxf",
    "job.cancel",
];

/// Maximum serialized size of one invocation (bytes).
pub const MAX_INVOCATION_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, thiserror::Error)]
#[serde(tag = "code", content = "detail", rename_all = "snake_case")]
pub enum BridgeError {
    #[error("invocation exceeds {MAX_INVOCATION_BYTES} bytes")]
    PayloadTooLarge,
    #[error("invocation must be an object with 'commandId' and 'args' only")]
    MalformedInvocation,
    #[error("command '{0}' is not on the allowlist")]
    UnknownCommand(String),
    #[error("command '{0}' is recognised but not yet wired to the kernel")]
    NotYetWired(String),
    #[error("invalid argument '{0}'")]
    InvalidArgument(String),
    #[error("refused: {0}")]
    Refused(String),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KernelInfo {
    pub engine: &'static str,
    pub engine_version: &'static str,
    pub canonical_unit: &'static str,
    pub tolerance_profile: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BridgeResponse {
    pub command_id: String,
    pub accepted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<pattern_editor::EditorState>,
}

pub fn kernel_info() -> KernelInfo {
    let tol = pattern_domain::ToleranceProfile::synthetic_dev();
    KernelInfo {
        engine: "pattern-cad-kernel",
        engine_version: env!("CARGO_PKG_VERSION"),
        canonical_unit: "mm",
        tolerance_profile: format!("{}@{}", tol.profile_id, tol.version),
    }
}

/// Validate shape, size and command ID of a UI invocation.
pub fn validate_invocation(value: &serde_json::Value) -> Result<String, BridgeError> {
    let size = serde_json::to_vec(value)
        .map_err(|_| BridgeError::MalformedInvocation)?
        .len();
    if size > MAX_INVOCATION_BYTES {
        return Err(BridgeError::PayloadTooLarge);
    }
    let obj = value.as_object().ok_or(BridgeError::MalformedInvocation)?;
    if obj.len() != 2 || !obj.get("args").is_some_and(|a| a.is_object()) {
        return Err(BridgeError::MalformedInvocation);
    }
    let id = obj
        .get("commandId")
        .and_then(|v| v.as_str())
        .ok_or(BridgeError::MalformedInvocation)?;
    if !ALLOWED_COMMANDS.contains(&id) {
        return Err(BridgeError::UnknownCommand(id.chars().take(64).collect()));
    }
    Ok(id.to_owned())
}

/// Validate, then route to the kernel. Commands without kernel wiring yet
/// return `NotYetWired` (visible to the operator, never silently ignored).
pub fn handle(
    value: serde_json::Value,
    kernel: &mut crate::kernel::KernelState,
) -> Result<BridgeResponse, BridgeError> {
    let id = validate_invocation(&value)?;
    let state = kernel.dispatch(&id)?;
    Ok(BridgeResponse {
        command_id: id,
        accepted: true,
        state: Some(state),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn allowlist_matches_typescript_registry() {
        let ts = include_str!("../../../../packages/command_registry/src/commands.ts");
        let start = ts
            .find("export const COMMAND_IDS = [")
            .expect("COMMAND_IDS present");
        let end = start + ts[start..].find("] as const").expect("end of list");
        let ids: Vec<&str> = ts[start..end]
            .lines()
            .filter_map(|l| l.trim().strip_prefix('"'))
            .filter_map(|l| l.split('"').next())
            .collect();
        assert_eq!(ids, ALLOWED_COMMANDS.to_vec());
    }

    #[test]
    fn accepts_allowlisted_command() {
        let v = json!({"commandId": "history.undo", "args": {}});
        assert_eq!(validate_invocation(&v), Ok("history.undo".into()));
        let mut k = crate::kernel::KernelState::synthetic_demo();
        // Nothing to undo yet: refused with a reason, not silently accepted.
        assert!(matches!(handle(v, &mut k), Err(BridgeError::Refused(_))));
        let r = handle(json!({"commandId": "selection.anchor", "args": {}}), &mut k).unwrap();
        assert!(r.accepted && r.state.is_some());
        assert_eq!(
            handle(json!({"commandId": "project.save", "args": {}}), &mut k),
            Err(BridgeError::NotYetWired("project.save".into()))
        );
    }

    #[test]
    fn rejects_unknown_and_malformed() {
        assert!(matches!(
            validate_invocation(&json!({"commandId": "shell.exec", "args": {}})),
            Err(BridgeError::UnknownCommand(_))
        ));
        for bad in [
            json!("history.undo"),
            json!({"commandId": "history.undo"}),
            json!({"commandId": "history.undo", "args": []}),
            json!({"commandId": "history.undo", "args": {}, "extra": 1}),
            json!({"commandId": 5, "args": {}}),
        ] {
            assert_eq!(
                validate_invocation(&bad),
                Err(BridgeError::MalformedInvocation)
            );
        }
    }

    #[test]
    fn rejects_oversized_payload() {
        let big = "x".repeat(MAX_INVOCATION_BYTES);
        let v = json!({"commandId": "anchor.move", "args": {"note": big}});
        assert_eq!(validate_invocation(&v), Err(BridgeError::PayloadTooLarge));
    }

    #[test]
    fn kernel_reports_mm_and_profile() {
        let k = kernel_info();
        assert_eq!(k.canonical_unit, "mm");
        assert_eq!(k.tolerance_profile, "SYNTHETIC_DEV@1");
    }
}
