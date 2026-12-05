// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! From the library's types to Sidekicks' own, and back. The only module, with `connection`,
//! that names the library's schema.

use agent_client_protocol::v1::schema::{
    self as acp, ContentBlock, PermissionOptionKind, RequestPermissionOutcome,
    RequestPermissionRequest, RequestPermissionResponse, SelectedPermissionOutcome, SessionUpdate,
};

use crate::types::{
    AgentInfo, Command, PermissionAnswer, PermissionKind, PermissionOption, PermissionRequest,
    SessionId, StopReason, Update,
};

pub(crate) fn agent_info(info: Option<acp::Implementation>) -> AgentInfo {
    info.map_or_else(
        || AgentInfo {
            name: String::new(),
            version: String::new(),
            title: None,
        },
        |info| AgentInfo {
            name: info.name,
            version: info.version,
            title: info.title,
        },
    )
}

pub(crate) fn session_id(id: &acp::SessionId) -> SessionId {
    SessionId(id.0.to_string())
}

pub(crate) fn stop_reason(reason: acp::StopReason) -> StopReason {
    match reason {
        acp::StopReason::MaxTokens => StopReason::MaxTokens,
        acp::StopReason::MaxTurnRequests => StopReason::MaxTurnRequests,
        acp::StopReason::Refusal => StopReason::Refusal,
        acp::StopReason::Cancelled => StopReason::Cancelled,
        // `EndTurn`, and any reason a later version adds: the turn is over.
        _ => StopReason::EndTurn,
    }
}

fn text(block: ContentBlock) -> Option<String> {
    match block {
        ContentBlock::Text(text) => Some(text.text),
        _ => None,
    }
}

/// The updates Sidekicks uses; `None` for the others (the client keeps working).
pub(crate) fn update(update: SessionUpdate) -> Option<Update> {
    match update {
        SessionUpdate::AgentMessageChunk(chunk) => text(chunk.content).map(Update::Message),
        SessionUpdate::AgentThoughtChunk(chunk) => text(chunk.content).map(Update::Thought),
        SessionUpdate::ToolCall(call) => Some(Update::ToolCall {
            id: call.tool_call_id.0.to_string(),
            title: call.title,
        }),
        SessionUpdate::ToolCallUpdate(call) => Some(Update::ToolCallUpdate {
            id: call.tool_call_id.0.to_string(),
            title: call.fields.title,
        }),
        SessionUpdate::AvailableCommandsUpdate(commands) => Some(Update::Commands(
            commands
                .available_commands
                .into_iter()
                .map(|command| Command {
                    name: command.name,
                    description: command.description,
                })
                .collect(),
        )),
        _ => None,
    }
}

fn permission_kind(kind: PermissionOptionKind) -> PermissionKind {
    match kind {
        PermissionOptionKind::AllowOnce => PermissionKind::AllowOnce,
        PermissionOptionKind::AllowAlways => PermissionKind::AllowAlways,
        PermissionOptionKind::RejectAlways => PermissionKind::RejectAlways,
        // `RejectOnce`, and any kind a later version adds: the safe reading is a refusal.
        _ => PermissionKind::RejectOnce,
    }
}

pub(crate) fn permission_request(request: RequestPermissionRequest) -> PermissionRequest {
    PermissionRequest {
        session: session_id(&request.session_id),
        tool_call: request.tool_call.tool_call_id.0.to_string(),
        title: request.tool_call.fields.title.unwrap_or_default(),
        options: request
            .options
            .into_iter()
            .map(|option| PermissionOption {
                id: option.option_id.0.to_string(),
                name: option.name,
                kind: permission_kind(option.kind),
            })
            .collect(),
    }
}

pub(crate) fn permission_response(answer: PermissionAnswer) -> RequestPermissionResponse {
    RequestPermissionResponse::new(match answer {
        PermissionAnswer::Selected(id) => {
            RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(id))
        }
        PermissionAnswer::Cancelled => RequestPermissionOutcome::Cancelled,
    })
}
