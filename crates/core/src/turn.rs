use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Stable identity for an actor in the deterministic scheduler.
pub type ActorId = u32;

/// Energy an actor spends to perform an action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActionCost(pub u32);

/// Priority queue that schedules actors according to speed and action cost.
#[derive(Clone, Debug, Default)]
pub struct TurnQueue {
    ready: BinaryHeap<Reverse<(u64, ActorId)>>,
    clock: u64,
}

impl TurnQueue {
    /// Schedules an actor for its next turn. Higher speed reduces elapsed time.
    pub fn schedule(&mut self, actor: ActorId, speed: u32, cost: ActionCost) {
        let delay = u64::from(cost.0.max(1)).saturating_mul(100) / u64::from(speed.max(1));
        self.ready
            .push(Reverse((self.clock.saturating_add(delay.max(1)), actor)));
    }
    /// Removes and returns the next actor to act.
    pub fn pop_next(&mut self) -> Option<ActorId> {
        let Reverse((ready_at, actor)) = self.ready.pop()?;
        self.clock = ready_at;
        Some(actor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn faster_actor_reaches_next_turn_first() {
        let mut q = TurnQueue::default();
        q.schedule(1, 100, ActionCost(100));
        q.schedule(2, 200, ActionCost(100));
        assert_eq!(q.pop_next(), Some(2));
        assert_eq!(q.pop_next(), Some(1));
    }
}
