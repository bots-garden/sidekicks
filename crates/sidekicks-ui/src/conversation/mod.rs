// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The conversation view (ADR 0008): the messages of a channel with their parts, the turn
//! state, Stop, the queue, the permission cards, the stuck-agent banner, the context usage gauge
//! and the message box.
//!
//! The view talks to the domain through a
//! [`Conversations`](sidekicks_app::conversation::Conversations) service and listens to the
//! [`ChannelEvent`](sidekicks_app::conversation::ChannelEvent)s of the bus;
//! [`ConversationState`] holds its copy of the channel as signals.
//!
//! Go reference: `frontend/src/lib/panels/ConversationPanel.svelte`, `chat/Composer.svelte`,
//! `chat/MessageView.svelte`, `composer.ts`, `conversation.ts`.

mod composer;
mod follow;
mod history;
mod message_list;
mod message_row;
mod model;
mod part_view;
mod permission_card;
mod permission_model;
mod state;
mod stuck_banner;
mod style;
mod tool_card;
mod tool_model;
mod turn_line;
mod usage_gauge;
mod view;

pub use composer::{Composer, ComposerActions, ComposerProps};
pub use follow::{Follow, NEAR_BOTTOM};
pub use history::PromptHistory;
pub use message_list::{MessageColumn, MessageColumnProps, MessageList, MessageListProps};
pub use message_row::message_row;
pub use model::{Activity, STUCK_AFTER, ending, tool_status, trailing_failures};
pub use part_view::{LinkHandler, PartView, PartViewProps, thought};
pub use permission_card::{PermissionActions, permission_card};
pub use permission_model::{
    AskedPermission, asks, is_irreversible, is_main_option, kind_name, main_detail, option_text,
    outcome_name, outcome_text,
};
pub use state::ConversationState;
pub use stuck_banner::{StuckBanner, StuckBannerProps};
pub use style::CONVERSATION_CSS;
pub use tool_card::tool_card;
pub use tool_model::{
    DIFF_CONTEXT, DIFF_SHOWN_ROWS, DiffRow, FOLD_AFTER_CHARS, FOLD_AFTER_LINES, OUTPUT_SHOWN_CHARS,
    OUTPUT_SHOWN_LINES, card_title, clip, diff_rows, starts_folded, status_mark, status_name,
    tool_kind,
};
pub use turn_line::turn_line;
pub use usage_gauge::{UsageGauge, UsageGaugeProps, tokens, usage_share};
pub use view::{ConversationView, ConversationViewProps};
