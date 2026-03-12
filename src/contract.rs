//! Contract types used throughout the tutorial.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Default model used by the examples in this repository.
pub const DEFAULT_MODEL: &str = "openai/gpt-4o-mini";

/// Default demo input so the first run is reproducible.
pub const DEFAULT_DEMO_INPUT: &str =
    "من یک برنامه نویس هستم از پاریس و می توانم برای هماهنگی داوطلبان کمک کنم.";

/// Alternate prompts that exercise translation, normalization, and classification.
pub const ALTERNATE_DEMO_INPUTS: [&str; 3] = [
    "I am a journalist in Rabat and can help with photography.",
    "Estoy en Madrid y puedo organizar la logística del evento.",
    "Je suis benevole a Montreal et je peux aider avec la traduction.",
];

/// Distinguishes which downstream workflow should receive the extracted request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StakeholderType {
    Volunteer,
    Organizer,
    Journalist,
    Unknown,
}

/// Normalized skill labels used by the lesson's contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Skill {
    Photography,
    Translation,
    Logistics,
    SoftwareDevelopment,
    Fundraising,
    Other,
}

/// Structured intake contract produced by the extractor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VolunteerIntent {
    /// The role inferred from the user message.
    pub stakeholder_type: StakeholderType,
    /// City is optional because some messages do not contain a location.
    pub city: Option<String>,
    /// Skills are normalized into a controlled vocabulary.
    pub skills: Vec<Skill>,
}

#[cfg(test)]
mod tests {
    use super::{Skill, StakeholderType, VolunteerIntent};

    #[test]
    fn contract_serialization_uses_stable_machine_values() {
        let contract = VolunteerIntent {
            stakeholder_type: StakeholderType::Volunteer,
            city: Some("Paris".to_owned()),
            skills: vec![Skill::SoftwareDevelopment, Skill::Logistics],
        };

        let json = serde_json::to_string(&contract).expect("contract serialization should succeed");

        assert!(json.contains("\"stakeholder_type\":\"volunteer\""));
        assert!(json.contains("\"skills\":[\"software_development\",\"logistics\"]"));
    }
}
