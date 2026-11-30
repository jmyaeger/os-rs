use std::ops::ControlFlow;

use crate::{
    simulation::{
        Fight, FightOutcome, TickCtx,
        entity::{EntityIndex, Npc, NpcIndex, PlayerIndex},
        input::PlayerInput,
        queue::OutgoingAction,
    },
    types::player::Player,
};

#[derive(Debug, Clone)]
pub struct World {
    pub players: Vec<Player>,
    pub npcs: Vec<Npc>,
    pub tick: u32,
    input_buffer: Vec<(PlayerIndex, PlayerInput)>,
    out_buffer: Vec<OutgoingAction>,
}

impl World {
    pub fn player(&self, idx: PlayerIndex) -> &Player {
        &self.players[idx.0 as usize]
    }

    pub fn player_mut(&mut self, idx: PlayerIndex) -> &mut Player {
        &mut self.players[idx.0 as usize]
    }

    pub fn npc(&self, idx: NpcIndex) -> &Npc {
        &self.npcs[idx.0 as usize]
    }

    pub fn npc_mut(&mut self, idx: NpcIndex) -> &mut Npc {
        &mut self.npcs[idx.0 as usize]
    }

    pub fn player_and_npc_mut(&mut self, p: PlayerIndex, n: NpcIndex) -> (&mut Player, &mut Npc) {
        (
            &mut self.players[p.0 as usize],
            &mut self.npcs[n.0 as usize],
        )
    }

    pub fn tick<F: Fight>(
        &mut self,
        fight: &F,
        state: &mut F::State,
        ctx: &mut TickCtx,
    ) -> ControlFlow<FightOutcome> {
        self.check(fight, state)?;

        let mut input_buffer = std::mem::take(&mut self.input_buffer);
        let mut out_buffer = std::mem::take(&mut self.out_buffer);
        let now = self.tick;

        // Player client input
        let inputs: Vec<Vec<PlayerInput>> = (0..(self.players.len()))
            .map(|i| fight.player_input(PlayerIndex(i as u16), self, state, &mut input_buffer))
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

        self.input_buffer = input_buffer;

        // NPC processing
        // - regen stats
        // - process timers
        // - process the queue
        // - perform whatever actions are specified by the NPC's Fight-specific script
        for i in 0..self.npcs.len() {
            let idx = NpcIndex(i as u16);
            match self.npc_mut(idx) {
                Npc::Monster(m) => {
                    if m.stats.hitpoints.current == 0 {
                        continue;
                    }

                    m.process_timers(now, ctx);
                }
                Npc::Thrall(t) => {
                    if now >= t.next_attack_tick {
                        fight.thrall_script(idx, self, ctx);
                    }
                    continue;
                }
            }

            fight.npc_timers(idx, self, state, ctx);

            if let Npc::Monster(m) = self.npc_mut(idx) {
                m.process_queue(&mut out_buffer, ctx);
                self.deliver(&mut out_buffer);
            }

            fight.npc_script(idx, self, state, ctx);
        }

        // Player processing
        // - process the queue
        // - process timers
        // - perform whatever actions are specified in the Fight-specific player script
        for i in 0..self.players.len() {
            let idx = PlayerIndex(i as u16);
            let player = self.player_mut(idx);
            let next_attack_tick = player.state.next_attack_tick;
            player.process_queue(idx, now, &mut out_buffer, ctx);
            player.process_timers(now, ctx);
            self.deliver(&mut out_buffer);
            fight.player_timers(idx, self, state, ctx);

            if now >= next_attack_tick {
                fight.player_script(idx, self, state, ctx);
            }
        }

        self.tick += 1;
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

    fn deliver(&mut self, out: &mut Vec<OutgoingAction>) {
        for action in out.drain(..) {
            match action.target {
                EntityIndex::Npc(idx) => {
                    if let Npc::Monster(m) = self.npc_mut(idx) {
                        m.queue.push(action.entry);
                    }
                }
                EntityIndex::Player(idx) => self.player_mut(idx).queue.push(action.entry),
            }
        }
    }
}
