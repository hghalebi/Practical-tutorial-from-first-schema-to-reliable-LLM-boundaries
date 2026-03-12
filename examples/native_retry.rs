use std::env;

use dotenvy::dotenv;
use rig::providers::openrouter;
use rust_llm_contract_verification_guide::{
    DEFAULT_DEMO_INPUT, DEFAULT_MODEL, build_native_retry_extractor, init_tracing,
};

const NATIVE_RETRIES: u64 = 2;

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
    let extractor = build_native_retry_extractor(&client, &model, NATIVE_RETRIES);
    let contract = extractor.extract(input).await?;

    println!("native_contract_retry: success");
    println!("Rig native retry example with {NATIVE_RETRIES} configured retries.");
    println!("{contract:#?}");

    Ok(())
}
