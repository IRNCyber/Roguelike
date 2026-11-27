//! RON content schemas and validation helpers.
use serde::Deserialize;
use thiserror::Error;

/// Data definition for a monster archetype.
#[derive(Clone, Debug, Deserialize)]
pub struct MonsterDefinition {
    /// Stable identifier used by saves and content references.
    pub id: String,
    /// Name displayed to the player.
    pub name: String,
    /// Hit points at spawn.
    pub health: u32,
    /// Scheduler speed; 100 is the baseline.
    pub speed: u32,
}

/// Errors produced while loading content.
#[derive(Debug, Error)]
pub enum ContentError {
    /// RON parser rejected a definition.
    #[error("invalid RON content: {0}")]
    Parse(#[from] ron::error::SpannedError),
    /// A definition has a missing or invalid required field.
    #[error("invalid monster definition: {0}")]
    Invalid(String),
}

/// Parses and validates one monster definition from RON text.
pub fn load_monster(source: &str) -> Result<MonsterDefinition, ContentError> {
    let definition: MonsterDefinition = ron::from_str(source)?;
    if definition.id.trim().is_empty()
        || definition.name.trim().is_empty()
        || definition.health == 0
        || definition.speed == 0
    {
        return Err(ContentError::Invalid(
            "id, name, health, and speed must be non-empty/non-zero".into(),
        ));
    }
    Ok(definition)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_valid_monster_content() {
        let monster = load_monster("(id: \"rat\", name: \"Cave Rat\", health: 4, speed: 110)")
            .expect("valid fixture");
        assert_eq!(monster.id, "rat");
        assert_eq!(monster.speed, 110);
    }
}
