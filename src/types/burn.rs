use crate::{
    constants,
    types::timers::{Tick, Timer},
};

#[derive(Debug, Clone, PartialEq)]
pub struct Burn {
    timer: Timer,
    stacks: Vec<Timer>,
}

impl Default for Burn {
    fn default() -> Self {
        Self {
            timer: Timer::repeating(constants::BURN_INTERVAL),
            stacks: vec![],
        }
    }
}

impl Burn {
    // Inflicts a burn stack. Returns whether the burn is "fresh" (i.e., no pre-existing burn stacks).
    pub fn inflict(&mut self, now: Tick, duration: u32) -> bool {
        let mut stack = Timer::once(duration);
        stack.start(now);

        self.stacks.retain(|s| s.is_active(now));
        if self.stacks.len() >= 5 {
            return false;
        }
        self.stacks.push(stack);

        let fresh = !self.timer.is_active(now);
        if fresh {
            self.timer.start(now);
        }

        fresh
    }

    // Processes existing burn stacks and returns the burn damage
    pub fn process(&mut self, now: Tick) -> u32 {
        if !self.timer.poll(now) {
            return 0;
        }

        self.stacks.retain(|s| s.is_active(now));
        if self.stacks.is_empty() {
            self.timer.stop();
        }

        self.stacks.len() as u32
    }
}
