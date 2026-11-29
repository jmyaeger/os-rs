use crate::{
    constants,
    error::SimulationError,
    simulation::{TickCtx, entity::NpcIndex},
    types::{
        food::{Food, FoodType},
        player::{Player, SwitchType},
    },
};

/// Actions the player can take during the "client input" part of a tick.
#[derive(Debug, Clone)]
pub enum PlayerInput {
    Equip(SwitchType),
    ActivateSpec,
    Attack(NpcIndex),
    Eat(Food),
}

impl PlayerInput {
    pub fn apply(
        &self,
        player: &mut Player,
        tick: u32,
        ctx: &mut TickCtx,
    ) -> Result<(), SimulationError> {
        match self {
            Self::Equip(s) => {
                let previous_had_lb = player.is_wearing("Lightbearer", None);
                player.switch(s)?;
                let new_has_lb = player.is_wearing("Lightbearer", None);

                match (previous_had_lb, new_has_lb) {
                    (true, false) => player
                        .timers
                        .spec_regen
                        .restart(tick, constants::SPEC_REGEN_TICKS),
                    (false, true) => player
                        .timers
                        .spec_regen
                        .restart(tick, constants::SPEC_REGEN_TICKS_LB),
                    _ => {}
                }

                Ok(())
            }
            Self::ActivateSpec => {
                player.state.spec_enabled = true;
                Ok(())
            }
            Self::Attack(idx) => {
                player.state.target = Some(*idx);
                Ok(())
            }
            Self::Eat(food) => {
                match food.food_type {
                    FoodType::Normal => {
                        let overheal = food.max_overheal(player);
                        player.heal(food.heal_amount, overheal);
                        player.state.next_attack_tick += food.attack_delay;
                        player.state.next_eat_tick = tick + food.eat_delay;
                        ctx.stats.food_eaten += 1;
                    }
                    FoodType::Combo => {
                        todo!()
                    }
                    FoodType::DelayedHeal => {
                        todo!()
                    }
                    FoodType::MultiBite => {
                        todo!()
                    }
                    FoodType::Potion => {
                        todo!()
                    }
                }

                Ok(())
            }
        }
    }
}
