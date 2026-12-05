//! Agent-turn lifecycle state for `ChatWidget`.

use std::collections::HashSet;
use std::time::Instant;

use ruxex_utils_sleep_inhibitor::SleepInhibitor;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum SteerHint {
    Hidden,
    Pending,
    Acknowledged,
}

#[derive(Debug)]
pub(super) struct TurnLifecycleState {
    pub(super) sleep_inhibitor: SleepInhibitor,
    /// Tracks whether ruxex-core currently considers an agent turn to be in progress.
    pub(super) agent_turn_running: bool,
    pub(super) last_turn_id: Option<String>,
    pub(super) steer_hint: SteerHint,
    pub(super) budget_limited_turn_ids: HashSet<String>,
    /// Completion labels already inserted into this thread's visible history.
    pub(super) rendered_completion_turn_ids: HashSet<String>,
    pub(super) goal_status_active_turn_started_at: Option<Instant>,
}

impl TurnLifecycleState {
    pub(super) fn new(prevent_idle_sleep: bool) -> Self {
        Self {
            sleep_inhibitor: SleepInhibitor::new(prevent_idle_sleep),
            agent_turn_running: false,
            last_turn_id: None,
            steer_hint: SteerHint::Hidden,
            budget_limited_turn_ids: HashSet::new(),
            rendered_completion_turn_ids: HashSet::new(),
            goal_status_active_turn_started_at: None,
        }
    }

    pub(super) fn start(&mut self, now: Instant) {
        self.steer_hint = SteerHint::Hidden;
        self.agent_turn_running = true;
        self.goal_status_active_turn_started_at = Some(now);
        self.sleep_inhibitor.set_turn_running(/*turn_running*/ true);
    }

    pub(super) fn finish(&mut self) {
        self.steer_hint = SteerHint::Hidden;
        self.agent_turn_running = false;
        self.goal_status_active_turn_started_at = None;
        self.sleep_inhibitor
            .set_turn_running(/*turn_running*/ false);
    }

    pub(super) fn restore_running(&mut self, running: bool, now: Instant) {
        self.steer_hint = SteerHint::Hidden;
        self.agent_turn_running = running;
        self.goal_status_active_turn_started_at = running.then_some(now);
        self.sleep_inhibitor.set_turn_running(running);
    }

    pub(super) fn acknowledge_last_visible_steer(
        &mut self,
        turn_id: &str,
        no_pending_steers: bool,
        review_mode: bool,
    ) {
        if no_pending_steers
            && self.steer_hint == SteerHint::Pending
            && self.agent_turn_running
            && self.last_turn_id.as_deref() == Some(turn_id)
            && !review_mode
        {
            self.steer_hint = SteerHint::Acknowledged;
        }
    }

    pub(super) fn reset_thread(&mut self) {
        self.finish();
        self.last_turn_id = None;
        self.budget_limited_turn_ids.clear();
        self.rendered_completion_turn_ids.clear();
    }

    pub(super) fn mark_budget_limited(&mut self, turn_id: String) {
        self.budget_limited_turn_ids.insert(turn_id);
    }

    pub(super) fn take_budget_limited(&mut self, turn_id: &str) -> bool {
        self.budget_limited_turn_ids.remove(turn_id)
    }
}

#[cfg(test)]
mod tests {
    use super::SteerHint;
    use super::TurnLifecycleState;
    use std::time::Instant;

    #[test]
    fn only_the_last_visible_steer_is_acknowledged_for_the_active_turn() {
        let mut state = TurnLifecycleState::new(false);
        state.start(Instant::now());
        state.last_turn_id = Some("turn".into());
        state.steer_hint = SteerHint::Pending;

        state.acknowledge_last_visible_steer("other", true, false);
        assert_eq!(state.steer_hint, SteerHint::Pending);
        state.acknowledge_last_visible_steer("turn", false, false);
        assert_eq!(state.steer_hint, SteerHint::Pending);
        state.acknowledge_last_visible_steer("turn", true, true);
        assert_eq!(state.steer_hint, SteerHint::Pending);
        state.acknowledge_last_visible_steer("turn", true, false);
        assert_eq!(state.steer_hint, SteerHint::Acknowledged);
    }
}
