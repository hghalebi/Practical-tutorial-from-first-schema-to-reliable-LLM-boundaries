//! Teaching crate for contract validation with LLMs in Rust using Rig.
//!
//! Rig already provides extractor retries through
//! [`rig::extractor::ExtractorBuilder::retries`]. This crate intentionally keeps
//! a manual repair loop because seeing the control flow makes it easier to
//! understand how schema violations turn into corrective prompts.

pub mod contract;
pub mod manual_retry;

use std::sync::Once;

use tracing_subscriber::{EnvFilter, fmt, prelude::*};

pub use contract::{
    ALTERNATE_DEMO_INPUTS, DEFAULT_DEMO_INPUT, DEFAULT_MODEL, Skill, StakeholderType,
    VolunteerIntent,
};
pub use manual_retry::{
    ContractDemoError, DEFAULT_MANUAL_REPAIR_ATTEMPTS, PEDAGOGICAL_RETRY_NOTE,
    build_native_retry_extractor, build_repair_prompt, build_volunteer_intent_extractor,
    extract_with_manual_repair,
};

static TRACING: Once = Once::new();

/// Initialize tracing once so examples can be rerun without subscriber panics.
pub fn init_tracing() {
    TRACING.call_once(|| {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer())
            .init();
    });
}
