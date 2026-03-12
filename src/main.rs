use rust_llm_contract_verification_guide::{Skill, StakeholderType, VolunteerIntent};
use schemars::schema_for;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract = VolunteerIntent {
        stakeholder_type: StakeholderType::Volunteer,
        city: Some("Paris".to_owned()),
        skills: vec![Skill::SoftwareDevelopment, Skill::Logistics],
    };

    let contract_json = serde_json::to_string_pretty(&contract)?;
    let round_trip: VolunteerIntent = serde_json::from_str(&contract_json)?;
    let schema = schema_for!(VolunteerIntent);
    let schema_json = serde_json::to_string_pretty(&schema)?;

    println!("simple_contract_example: success");
    println!("This is the smallest contract verification example in the repository.");
    println!();
    println!("1. A typed Rust value:");
    println!("{contract:#?}");
    println!();
    println!("2. The same value as JSON:");
    println!("{contract_json}");
    println!();
    println!("3. Round-trip deserialization succeeded:");
    println!("{round_trip:#?}");
    println!();
    println!("4. The generated JSON Schema for the contract:");
    println!("{schema_json}");

    Ok(())
}
