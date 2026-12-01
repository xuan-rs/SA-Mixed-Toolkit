mod assets;
mod attributes;
mod health;
mod location;
mod player;
mod skills;

pub use assets::{displayed_wealth, set_displayed_wealth, set_wealth, wealth};
pub use attributes::{
    gambling, muscle, prestige, set_gambling, set_muscle, set_prestige, set_sex_appeal, sex_appeal,
};
pub use health::{
    armor, fat, health, max_health, set_armor, set_fat, set_health, set_max_health, set_stamina,
    stamina,
};
pub use location::{current_island, set_current_island};
pub use skills::{
    bicycle, driving, flying, lung_capacity, motorcycle, set_bicycle, set_driving, set_flying,
    set_lung_capacity, set_motorcycle,
};

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
