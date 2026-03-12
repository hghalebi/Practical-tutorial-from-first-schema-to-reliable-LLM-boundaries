use schemars::schema_for;

use rust_llm_contract_verification_guide::VolunteerIntent;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let schema = schema_for!(VolunteerIntent);
    let schema_json = serde_json::to_string_pretty(&schema)?;

    println!("contract_schema_generated: true");
    println!(
        "schema_contains_stakeholder_type: {}",
        schema_json.contains("stakeholder_type")
    );
    println!(
        "schema_contains_skills: {}",
        schema_json.contains("\"skills\"")
    );
    println!();
    println!("{schema_json}");

    Ok(())
}
