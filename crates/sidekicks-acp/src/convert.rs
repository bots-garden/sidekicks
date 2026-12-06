// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! From the library's types to Sidekicks' own, and back. The only module, with `connection`,
//! that names the library's schema.

use agent_client_protocol::v1::schema::{
    self as acp, ContentBlock, PermissionOptionKind, PlanEntryPriority, PlanEntryStatus,
    RequestPermissionOutcome, RequestPermissionRequest, RequestPermissionResponse,
    SelectedPermissionOutcome, SessionUpdate, ToolCallStatus,
};

use crate::types::{
    AgentInfo, PermissionAnswer, PermissionKind, PermissionOption, PermissionRequest, SessionId,
    StopReason,
};
use crate::update::{
    Command, PlanEntry, PlanPriority, PlanStatus, ToolCall, ToolCallUpdate, ToolKind, ToolStatus,
    Update, Usage,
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
        SessionUpdate::ToolCall(call) => Some(Update::ToolCall(ToolCall {
            id: call.tool_call_id.0.to_string(),
            title: call.title,
            kind: tool_kind(call.kind),
            status: tool_status(call.status),
        })),
        SessionUpdate::ToolCallUpdate(call) => Some(Update::ToolCallUpdate(ToolCallUpdate {
            id: call.tool_call_id.0.to_string(),
            title: call.fields.title,
            kind: call.fields.kind.map(tool_kind),
            status: call.fields.status.map(tool_status),
        })),
        SessionUpdate::Plan(plan) => Some(Update::Plan(
            plan.entries.into_iter().map(plan_entry).collect(),
        )),
        SessionUpdate::UsageUpdate(usage) => Some(Update::Usage(Usage {
            used: usage.used,
            size: usage.size,
        })),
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

fn tool_kind(kind: acp::ToolKind) -> ToolKind {
    match kind {
        acp::ToolKind::Read => ToolKind::Read,
        acp::ToolKind::Edit => ToolKind::Edit,
        acp::ToolKind::Delete => ToolKind::Delete,
        acp::ToolKind::Move => ToolKind::Move,
        acp::ToolKind::Search => ToolKind::Search,
        acp::ToolKind::Execute => ToolKind::Execute,
        acp::ToolKind::Think => ToolKind::Think,
        acp::ToolKind::Fetch => ToolKind::Fetch,
        acp::ToolKind::SwitchMode => ToolKind::SwitchMode,
        // `Other`, and any kind a later version adds.
        _ => ToolKind::Other,
    }
}

fn tool_status(status: ToolCallStatus) -> ToolStatus {
    match status {
        ToolCallStatus::InProgress => ToolStatus::InProgress,
        ToolCallStatus::Completed => ToolStatus::Completed,
        ToolCallStatus::Failed => ToolStatus::Failed,
        // `Pending`, and any status a later version adds: not known to be running.
        _ => ToolStatus::Pending,
    }
}

fn plan_entry(entry: acp::PlanEntry) -> PlanEntry {
    PlanEntry {
        content: entry.content,
        priority: match entry.priority {
            PlanEntryPriority::High => PlanPriority::High,
            PlanEntryPriority::Low => PlanPriority::Low,
            _ => PlanPriority::Medium,
        },
        status: match entry.status {
            PlanEntryStatus::InProgress => PlanStatus::InProgress,
            PlanEntryStatus::Completed => PlanStatus::Completed,
            _ => PlanStatus::Pending,
        },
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
    let fields = request.tool_call.fields;
    PermissionRequest {
        session: session_id(&request.session_id),
        tool_call: request.tool_call.tool_call_id.0.to_string(),
        title: fields.title.unwrap_or_default(),
        kind: fields.kind.map(tool_kind),
        raw_input: fields.raw_input.map(|input| input.to_string()),
        locations: fields
            .locations
            .unwrap_or_default()
            .into_iter()
            .map(|location| location.path)
            .collect(),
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
