// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`PermissionWaits`]: the permission requests still waiting for an answer, so that
//! `session/cancel` answers them "cancelled", as ACP requires.

use std::sync::{Mutex, PoisonError};

use futures::channel::oneshot;
use futures::future::{Either, select};

use crate::types::{PendingAnswer, PermissionAnswer, SessionId};

/// The permission requests waiting for the person, by session.
///
/// A request is registered while its answer is awaited; [`PermissionWaits::cancel`] answers
/// every request of a session "cancelled" at once, whatever the handler's future does. An agent
/// may wait for that answer before it ends the turn it was asked to cancel: without it, Stop
/// would hang while a permission card is open (ADR 0001, ADR 0008 decision 3).
/// Resolves when the registered request is cancelled.
pub(crate) struct Cancelled(oneshot::Receiver<()>);

#[derive(Default)]
pub(crate) struct PermissionWaits {
    waiting: Mutex<Vec<(SessionId, oneshot::Sender<()>)>>,
}

impl PermissionWaits {
    /// Registers a request of `session`, before its handler is asked, so that a cancel sent
    /// while the handler runs is not missed. Pass the result to [`PermissionWaits::answer`].
    pub(crate) fn register(&self, session: SessionId) -> Cancelled {
        let (cancel, cancelled) = oneshot::channel();
        let mut waiting = self.lock();
        // Forget the requests already answered: their receiver is gone.
        waiting.retain(|(_, sender)| !sender.is_canceled());
        waiting.push((session, cancel));
        Cancelled(cancelled)
    }

    /// Waits for `answer`, or answers [`PermissionAnswer::Cancelled`] as soon as the turn of the
    /// registered request is cancelled. The handler's future is dropped in that case.
    pub(crate) async fn answer(cancelled: Cancelled, answer: PendingAnswer) -> PermissionAnswer {
        match select(answer, cancelled.0).await {
            Either::Left((answer, _)) => answer,
            Either::Right(_) => PermissionAnswer::Cancelled,
        }
    }

    /// Answers every request of `session` "cancelled"; returns how many there were.
    pub(crate) fn cancel(&self, session: &SessionId) -> usize {
        let mut waiting = self.lock();
        let (cancelled, kept) = waiting
            .drain(..)
            .partition::<Vec<_>, _>(|(of, _)| of == session);
        *waiting = kept;
        cancelled
            .into_iter()
            .filter_map(|(_, sender)| sender.send(()).ok())
            .count()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<(SessionId, oneshot::Sender<()>)>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;
    use futures::future::pending;

    fn session(id: &str) -> SessionId {
        SessionId(id.into())
    }

    fn allow() -> PendingAnswer {
        Box::pin(async { PermissionAnswer::Selected("allow".into()) })
    }

    #[test]
    fn an_answer_given_in_time_is_passed_on() {
        let waits = PermissionWaits::default();
        let answer = PermissionWaits::answer(waits.register(session("s1")), allow());
        assert_eq!(block_on(answer), PermissionAnswer::Selected("allow".into()));
        assert_eq!(waits.cancel(&session("s1")), 0);
    }

    #[test]
    fn cancel_answers_only_the_requests_of_its_session() {
        let waits = PermissionWaits::default();
        let first = waits.register(session("s1"));
        let other = waits.register(session("s2"));
        assert_eq!(waits.cancel(&session("s1")), 1);
        let first = PermissionWaits::answer(first, Box::pin(pending()));
        assert_eq!(block_on(first), PermissionAnswer::Cancelled);
        let other = PermissionWaits::answer(other, allow());
        assert_eq!(block_on(other), PermissionAnswer::Selected("allow".into()));
    }
}
