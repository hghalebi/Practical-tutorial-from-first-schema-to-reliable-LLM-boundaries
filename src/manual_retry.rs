//! Manual repair loop used to teach contract validation.
//!
//! Rig already supports native extractor retries with
//! [`rig::extractor::ExtractorBuilder::retries`]. This module keeps a
//! reimplementation because it makes the repair prompt explicit, which is
//! useful when teaching how structured extraction actually recovers from schema
//! violations.

use rig::{
    client::CompletionClient,
    completion::CompletionModel,
    extractor::{ExtractionError, Extractor, ExtractorBuilder},
};
use thiserror::Error;
use tracing::{error, info, info_span, instrument, warn};

use crate::contract::VolunteerIntent;

/// Three total attempts is enough to show the pattern without hiding failures.
pub const DEFAULT_MANUAL_REPAIR_ATTEMPTS: u64 = 3;

/// The note surfaced in the CLI and README to explain why this loop exists.
pub const PEDAGOGICAL_RETRY_NOTE: &str = "Rig already supports extractor retry through \
ExtractorBuilder::retries(...). This repository keeps a manual retry-and-repair loop on \
purpose so learners can see how schema errors become better follow-up prompts.";

/// Errors surfaced by the pedagogical contract-validation flow.
#[derive(Debug, Error)]
pub enum ContractDemoError {
    #[error("manual retry requires at least one attempt")]
    ZeroAttempts,
    #[error("extractor failed after {attempts} attempts")]
    MaxRetries {
        attempts: u64,
        #[source]
        last_error: ExtractionError,
    },
}

fn volunteer_intent_extractor_builder<C>(
    client: &C,
    model: &str,
) -> ExtractorBuilder<C::CompletionModel, VolunteerIntent>
where
    C: CompletionClient,
{
    client
        .extractor::<VolunteerIntent>(model)
        .preamble(
            "Extract a contract for a civic-engagement intake workflow. Translate values to \
             English, normalize city names to their common English form, and map skills to the \
             closest enum variant. Use `other` only when none of the listed skills fit.",
        )
        .context(
            "Stakeholder types are volunteer, organizer, journalist, and unknown. The contract \
             must stay faithful to the user message and must not invent missing facts.",
        )
}

/// Build the extractor used by the manual repair lesson.
pub fn build_volunteer_intent_extractor<C>(
    client: &C,
    model: &str,
) -> Extractor<C::CompletionModel, VolunteerIntent>
where
    C: CompletionClient,
{
    volunteer_intent_extractor_builder(client, model).build()
}

/// Build the equivalent native Rig retry example.
pub fn build_native_retry_extractor<C>(
    client: &C,
    model: &str,
    retries: u64,
) -> Extractor<C::CompletionModel, VolunteerIntent>
where
    C: CompletionClient,
{
    volunteer_intent_extractor_builder(client, model)
        .retries(retries)
        .build()
}

/// Build the follow-up prompt used after a schema or tool-call failure.
pub fn build_repair_prompt(original_input: &str, error: &ExtractionError) -> String {
    format!(
        "The previous extraction attempt failed contract validation.\n\
Return valid structured data that matches the schema exactly.\n\
Translate values to English, preserve the user's meaning, and do not invent facts.\n\n\
Original request:\n{original_input}\n\n\
Last extraction error:\n{error}"
    )
}

/// Run a manual retry-and-repair loop so students can inspect each recovery step.
#[instrument(
    name = "llm.manual_contract_repair",
    skip(extractor),
    fields(input_len = input.len(), max_attempts = max_attempts)
)]
pub async fn extract_with_manual_repair<M>(
    extractor: &Extractor<M, VolunteerIntent>,
    input: &str,
    max_attempts: u64,
) -> Result<VolunteerIntent, ContractDemoError>
where
    M: CompletionModel,
{
    if max_attempts == 0 {
        return Err(ContractDemoError::ZeroAttempts);
    }

    let mut prompt = input.to_owned();
    let mut last_error = None;

    for attempt in 1..=max_attempts {
        let attempt_span = info_span!("llm.extract_attempt", attempt);
        let _attempt_guard = attempt_span.enter();

        info!("calling extractor");
        match extractor.extract(prompt.clone()).await {
            Ok(contract) => {
                info!(
                    stakeholder_type = ?contract.stakeholder_type,
                    city = ?contract.city,
                    skill_count = contract.skills.len(),
                    "contract satisfied"
                );
                return Ok(contract);
            }
            Err(error) => {
                warn!(%error, "contract validation failed");

                let repair_prompt = if attempt < max_attempts {
                    Some(build_repair_prompt(input, &error))
                } else {
                    None
                };

                last_error = Some(error);

                if let Some(repair_prompt) = repair_prompt {
                    prompt = repair_prompt;
                }
            }
        }
    }

    match last_error {
        Some(last_error) => {
            error!("maximum manual repair attempts reached");
            Err(ContractDemoError::MaxRetries {
                attempts: max_attempts,
                last_error,
            })
        }
        None => unreachable!("the retry loop always records the final extraction error"),
    }
}

#[cfg(test)]
mod tests {
    use rig::extractor::ExtractionError;

    use super::build_repair_prompt;

    #[test]
    fn repair_prompt_keeps_the_original_request_visible() {
        let prompt = build_repair_prompt("Volunteer in Paris", &ExtractionError::NoData);

        assert!(prompt.contains("Original request:\nVolunteer in Paris"));
        assert!(prompt.contains("Last extraction error:\nNo data extracted"));
    }
}
