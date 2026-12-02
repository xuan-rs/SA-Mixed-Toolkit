mod assets;
mod attributes;
mod chaos;
mod flags;
mod health;
mod location;
mod player;
mod prompts;
mod skills;
mod wanted;

pub use assets::{displayed_wealth, set_displayed_wealth, set_wealth, wealth};
pub use attributes::{
    gambling, muscle, prestige, set_gambling, set_muscle, set_prestige, set_sex_appeal, sex_appeal,
};
pub use chaos::{max_chaos, set_max_chaos};
pub use flags::{prostitute_pays_player, set_prostitute_pays_player, set_taxi_nitro, taxi_nitro};
pub use health::{
    armor, fat, health, max_health, set_armor, set_fat, set_health, set_max_health, set_stamina,
    stamina,
};
pub use location::{
    current_interior_id, current_island, current_position, set_current_interior_id,
    set_current_island, set_current_position,
};
pub use prompts::{car_theft_help_shown, set_car_theft_help_shown};
pub use skills::{
    bicycle, driving, flying, lung_capacity, motorcycle, set_bicycle, set_driving, set_flying,
    set_lung_capacity, set_motorcycle,
};
pub use wanted::{max_wanted_level, set_max_wanted_level};

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
