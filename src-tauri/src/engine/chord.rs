use crate::config::model::InputTrigger;

#[derive(Debug, PartialEq)]
pub enum ChordAction {
    None,
    FlushHoldDown(InputTrigger),
    ExecuteCombo(String),
    SuppressUp,
    PassthroughUp,
    ReplayTap(InputTrigger),
}
#[derive(Default)]
enum State {
    #[default]
    Idle,
    Pending {
        trigger: InputTrigger,
        x: i32,
        y: i32,
        deadline: u64,
        threshold: i32,
    },
    Passthrough(InputTrigger),
    Consumed(InputTrigger),
}
type Combo = (InputTrigger, Vec<InputTrigger>, InputTrigger, String);

#[derive(Default)]
pub struct ChordStateMachine {
    state: State,
    combos: Vec<Combo>,
}
impl ChordStateMachine {
    pub fn set_combos(&mut self, mut combos: Vec<Combo>) {
        combos.sort_by_key(|(_, extra_holds, _, _)| std::cmp::Reverse(extra_holds.len()));
        self.combos = combos;
    }
    pub fn is_tracking(&self, trigger: &InputTrigger) -> bool {
        match &self.state {
            State::Idle => false,
            State::Pending { trigger: hold, .. }
            | State::Consumed(hold)
            | State::Passthrough(hold) => hold.matches(trigger),
        }
    }
    pub fn is_pending(&self) -> bool {
        matches!(self.state, State::Pending { .. })
    }
    pub fn passthrough_trigger(&self) -> Option<&InputTrigger> {
        match &self.state {
            State::Passthrough(trigger) => Some(trigger),
            _ => None,
        }
    }
    pub fn can_start(&self) -> bool {
        matches!(self.state, State::Idle)
    }
    pub fn passthrough(&self) -> bool {
        matches!(self.state, State::Passthrough(_))
    }
    pub fn on_primary_down(
        &mut self,
        trigger: InputTrigger,
        x: i32,
        y: i32,
        now_ms: u64,
        drag_threshold_px: i32,
        hold_timeout_ms: u64,
    ) {
        if self.can_start() {
            self.state = State::Pending {
                trigger,
                x,
                y,
                deadline: now_ms.saturating_add(hold_timeout_ms),
                threshold: drag_threshold_px.max(0),
            };
        }
    }
    pub fn on_mouse_move(&mut self, x: i32, y: i32) -> ChordAction {
        if let State::Pending {
            trigger: InputTrigger::MouseButton { .. },
            x: initial_x,
            y: initial_y,
            threshold,
            ..
        } = &self.state
        {
            if (f64::from(x) - f64::from(*initial_x)).hypot(f64::from(y) - f64::from(*initial_y))
                > f64::from(*threshold)
            {
                return self.flush();
            }
        }
        ChordAction::None
    }
    pub fn flush(&mut self) -> ChordAction {
        if let State::Pending { trigger, .. } = &self.state {
            let trigger = trigger.clone();
            self.state = State::Passthrough(trigger.clone());
            return ChordAction::FlushHoldDown(trigger);
        }
        ChordAction::None
    }
    pub fn on_timeout(&mut self, now_ms: u64) -> ChordAction {
        if matches!(self.state, State::Pending { deadline, .. } if now_ms >= deadline) {
            return self.flush();
        }
        ChordAction::None
    }
    pub fn on_secondary_down(
        &mut self,
        trigger: &InputTrigger,
        held_triggers: &[InputTrigger],
    ) -> ChordAction {
        if let State::Pending { trigger: hold, .. } = &self.state {
            if let Some((_, _, _, id)) = self.combos.iter().find(|(primary, extra, press, _)| {
                primary.matches(hold)
                    && press.matches(trigger)
                    && extra.iter().all(|required| {
                        !required.matches(trigger)
                            && held_triggers.iter().any(|held| required.matches(held))
                    })
            }) {
                self.state = State::Consumed(hold.clone());
                return ChordAction::ExecuteCombo(id.clone());
            }
        }
        ChordAction::None
    }
    pub fn on_primary_up(&mut self, trigger: &InputTrigger) -> ChordAction {
        if !self.is_tracking(trigger) {
            return ChordAction::None;
        }
        match std::mem::take(&mut self.state) {
            State::Pending { trigger, .. } => ChordAction::ReplayTap(trigger),
            State::Consumed(_) => ChordAction::SuppressUp,
            State::Passthrough(_) => ChordAction::PassthroughUp,
            State::Idle => ChordAction::None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::model::MouseButtonId::{Left, Right};
    fn pending() -> (ChordStateMachine, InputTrigger, InputTrigger) {
        let hold = InputTrigger::MouseButton { button: Right };
        let press = InputTrigger::MouseButton { button: Left };
        let mut state = ChordStateMachine::default();
        state.set_combos(vec![(hold.clone(), vec![], press.clone(), "combo".into())]);
        state.on_primary_down(hold.clone(), 10, 10, 0, 6, 250);
        (state, hold, press)
    }
    #[test]
    fn combo_consumes_hold() {
        let (mut state, hold, press) = pending();
        assert_eq!(
            state.on_secondary_down(&press, &[]),
            ChordAction::ExecuteCombo("combo".into())
        );
        assert_eq!(state.on_primary_up(&hold), ChordAction::SuppressUp);
    }
    #[test]
    fn combo_requires_every_extra_hold_and_prefers_the_longest_match() {
        use crate::config::model::MouseButtonId::{Middle, X1};
        let (mut state, hold, press) = pending();
        let first = InputTrigger::MouseButton { button: Middle };
        let second = InputTrigger::MouseButton { button: X1 };
        let long_combo = (
            hold.clone(),
            vec![first.clone(), second.clone()],
            press.clone(),
            "multi".into(),
        );
        state.set_combos(vec![long_combo.clone()]);
        assert_eq!(
            state.on_secondary_down(&press, &[hold.clone(), first.clone()]),
            ChordAction::None
        );
        assert_eq!(
            state.on_secondary_down(&press, &[hold.clone(), second.clone()]),
            ChordAction::None
        );
        state.set_combos(vec![
            (hold.clone(), vec![], press.clone(), "short".into()),
            long_combo,
        ]);
        assert_eq!(
            state.on_secondary_down(&press, &[hold, first, second]),
            ChordAction::ExecuteCombo("multi".into())
        );
    }

    #[test]
    fn tap_replays_before_timeout() {
        let (mut state, hold, _) = pending();
        assert_eq!(state.on_timeout(249), ChordAction::None);
        assert_eq!(state.on_primary_up(&hold), ChordAction::ReplayTap(hold));
    }
    #[test]
    fn drag_flushes_past_threshold() {
        let (mut state, hold, _) = pending();
        assert_eq!(state.on_mouse_move(16, 10), ChordAction::None);
        assert_eq!(
            state.on_mouse_move(16, 11),
            ChordAction::FlushHoldDown(hold.clone())
        );
        assert_eq!(state.on_mouse_move(100, 100), ChordAction::None);
        assert_eq!(state.on_primary_up(&hold), ChordAction::PassthroughUp);
    }
    #[test]
    fn timeout_flushes_once() {
        let (mut state, hold, _) = pending();
        assert_eq!(
            state.on_timeout(250),
            ChordAction::FlushHoldDown(hold.clone())
        );
        assert_eq!(state.on_timeout(251), ChordAction::None);
        assert_eq!(state.on_primary_up(&hold), ChordAction::PassthroughUp);
    }
}
