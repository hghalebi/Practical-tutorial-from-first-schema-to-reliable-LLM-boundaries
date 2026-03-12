use std::env;

use dotenvy::dotenv;
use rig::providers::openrouter;
use rust_llm_contract_verification_guide::{
    DEFAULT_DEMO_INPUT, DEFAULT_MANUAL_REPAIR_ATTEMPTS, DEFAULT_MODEL, PEDAGOGICAL_RETRY_NOTE,
    build_volunteer_intent_extractor, extract_with_manual_repair, init_tracing,
};

fn input_from_cli() -> String {
    let args = env::args().skip(1).collect::<Vec<_>>();

    if args.is_empty() {
        DEFAULT_DEMO_INPUT.to_owned()
    } else {
        args.join(" ")
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    init_tracing();

    let input = input_from_cli();
    let api_key = env::var("OPENROUTER_API_KEY")?;
    let model = env::var("OPENROUTER_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_owned());
    let client: openrouter::Client = openrouter::Client::new(&api_key)?;
    let extractor = build_volunteer_intent_extractor(&client, &model);
    let contract =
        extract_with_manual_repair(&extractor, &input, DEFAULT_MANUAL_REPAIR_ATTEMPTS).await?;

    println!("{PEDAGOGICAL_RETRY_NOTE}");
    println!("manual_contract_repair: success");
    println!("{contract:#?}");

    Ok(())
}
