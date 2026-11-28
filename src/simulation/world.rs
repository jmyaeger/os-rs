use std::ops::ControlFlow;

use crate::{
    simulation::{
        Fight, FightOutcome, TickCtx,
        entity::{Npc, PlayerIndex},
        input::PlayerInput,
    },
    types::player::Player,
};

#[derive(Debug, Clone)]
pub struct World {
    pub players: Vec<Player>,
    pub npcs: Vec<Npc>,
    pub tick: u32,
    input_buffer: Vec<(PlayerIndex, PlayerInput)>,
}

impl World {
    pub fn tick<F: Fight>(
        &mut self,
        fight: &F,
        state: &mut F::State,
        ctx: &mut TickCtx,
    ) -> ControlFlow<FightOutcome> {
        self.check(fight, state)?;

        let mut input_buffer = std::mem::take(&mut self.input_buffer);

        // Player client input
        let inputs: Vec<Vec<PlayerInput>> = self
            .players
            .iter()
            .map(|p| fight.player_input(p.index, self, state, &mut input_buffer))
            .collect();

        for (i, player_inputs) in inputs.into_iter().enumerate() {
            let player = &mut self.players[i];
            for input in player_inputs {
                match input.apply(player, self.tick, ctx) {
                    Ok(()) => {}
                    Err(e) => return ControlFlow::Break(FightOutcome::Error(e)),
                };
            }
        }

        std::mem::replace(&mut self.input_buffer, input_buffer);

        ControlFlow::Continue(())
    }

    pub fn all_monsters_dead(&self) -> bool {
        for npc in &self.npcs {
            if let Npc::Monster(m) = npc
                && m.stats.hitpoints.current != 0
            {
                return false;
            }
        }
        true
    }

    pub fn n_players_dead(&self, n: usize) -> bool {
        self.players
            .iter()
            .filter(|p| p.stats.hitpoints.current == 0)
            .count()
            >= n
    }

    pub fn all_players_dead(&self) -> bool {
        self.players.iter().all(|p| p.stats.hitpoints.current == 0)
    }

    fn check<F: Fight>(&self, fight: &F, state: &F::State) -> ControlFlow<FightOutcome> {
        if fight.is_complete(self, state) {
            return ControlFlow::Break(FightOutcome::Success);
        }

        if fight.is_failure(self, state) {
            return ControlFlow::Break(FightOutcome::Failure);
        }

        ControlFlow::Continue(())
    }
}
