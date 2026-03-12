# Rig Contract Verification Guide (OpenRouter): Practical tutorial from first schema to reliable LLM boundaries

This repository is part of the **Rust LLM guide series**.

Its companion project, [rust-llm-observability-guide](https://github.com/hghalebi/rust-llm-observability-guide),
teaches how to observe LLM workflows once they are running. This guide comes earlier in the stack:
it teaches how to make the LLM output **safe enough to trust in code** by treating a Rust type as a
contract boundary.

This guide is written for engineers learning how to use **Rig** for structured extraction in Rust.
It starts with the basic mental model, moves into runnable examples, and then compares two retry
strategies:

1. Rig's built-in extractor retry.
2. A manual retry-and-repair loop kept intentionally for pedagogy.

It is based on the working examples in this repo:

- `src/main.rs`
- `examples/schema_smoke.rs`
- `examples/openrouter_contract_basic.rs`
- `examples/manual_contract_repair.rs`
- `examples/native_retry.rs`

You will learn how to:

1. Define a contract as a Rust type instead of parsing free-form prose.
2. Generate a schema from that type with `schemars`.
3. Use Rig extractors to fill that contract from multilingual user text.
4. Distinguish successful extraction from contract-verification failure.
5. Turn extractor failures into better repair prompts.
6. Compare native Rig retry with a manual pedagogical reimplementation.
7. Prepare the ground for deeper telemetry work in the observability guide.

---

## 0) The mindset shift: prose is not a contract

LLM applications become brittle when downstream code depends on ad hoc prose parsing.

Example:

- A model says: "Looks like a volunteer from Paris who can probably help with logistics."
- Your application now has to guess:
  - Is the role definitely `volunteer`?
  - Is `Paris` reliable enough to route by city?
  - Is `logistics` a supported skill or just descriptive language?

That guessing layer is where many LLM systems become unstable.

The remedy is to move the boundary:

- input remains natural language,
- output becomes a **typed Rust contract**,
- verification happens at the schema boundary.

In this repository, the contract is `VolunteerIntent`.

---

## 1) What problem this solves (in plain language)

For each user message, you want to know:

- what structured meaning the application accepted,
- whether the output satisfied the schema,
- what failed when it did not,
- how retries behave,
- whether the application is depending on a real contract or just polite prose.

If the LLM is free to return anything, your system is fragile.

If the LLM must satisfy a contract like this:

```rust
pub struct VolunteerIntent {
    pub stakeholder_type: StakeholderType,
    pub city: Option<String>,
    pub skills: Vec<Skill>,
}
```

then the rest of your Rust code can behave like ordinary software again.

## 1.1) Fast start for this tutorial

### What you need before you begin

- Rust and Cargo (`rustup`, `cargo`; Rust 1.85+ recommended).
- A valid `OPENROUTER_API_KEY` for OpenRouter-backed examples.
- Network access for provider calls.
- A `.env` file if you want local environment loading.

### Where to look first

From the `rust-llm-contract-verification-guide` folder:

- Core guide: `README.md`
- Simplest offline example: `src/main.rs`
- Contract types: `src/contract.rs`
- Manual retry lesson: `src/manual_retry.rs`
- Smoke example: `examples/schema_smoke.rs`
- OpenRouter examples:
  - `examples/openrouter_contract_basic.rs`
  - `examples/manual_contract_repair.rs`
  - `examples/native_retry.rs`
- Automation scripts:
  - `scripts/run-contract-smoke-check.sh`
  - `scripts/run-contract-examples.sh`

### Recommended first run sequence

1. Read these files in this order:
   - `src/main.rs`
   - `src/contract.rs`
   - `examples/schema_smoke.rs`
   - `src/manual_retry.rs`
2. Run the simplest offline example:

```bash
cd rust-llm-contract-verification-guide
cargo run
```

3. Run the offline smoke example:

```bash
cd rust-llm-contract-verification-guide
./scripts/run-contract-smoke-check.sh
```

4. Run all runnable examples:

```bash
cd rust-llm-contract-verification-guide
./scripts/run-contract-examples.sh
```

If `OPENROUTER_API_KEY` is missing, the scripts keep the offline example and clearly mark the
provider-backed ones as skipped.

### Practical checks to expect

- `simple_contract_example: success`
- `contract_schema_generated: true`
- `schema_contains_stakeholder_type: true`
- `schema_contains_skills: true`

### License and support

This tutorial is published under **MIT License**.
The intended use is educational first, then as a foundation for production patterns.

---

## 2) Contract verification vocabulary for practical start-up

### 2.1 Contract

A **contract** is the exact output shape your code is willing to trust.

In this repository, the contract is not a JSON string. It is a Rust type.

### 2.2 Schema

A **schema** is the machine-readable representation of that contract.

Rig uses the schema derived from your Rust type to constrain structured extraction.

### 2.3 Extraction

**Extraction** means asking the model to transform free-form text into a valid instance of the
contract type.

### 2.4 Verification failure

A **verification failure** means the model did not produce data the extractor could accept.

This usually means one of these:

- no valid tool call,
- malformed structured data,
- output that does not deserialize into the Rust type.

### 2.5 Repair prompt

A **repair prompt** is the follow-up instruction sent after a failure.

It usually contains:

- the original user request,
- the last extraction error,
- a reminder to satisfy the schema exactly,
- a warning not to invent facts.

---

## 3) Series map: where this guide fits

This repository is one piece of a broader progression:

1. **Contract verification**: make model outputs structurally trustworthy.
2. **Observability**: inspect what the LLM system is doing under real workloads.
3. Later guides can add tools, orchestration, evaluation, and production hardening.

That is why this repo intentionally focuses on schema boundaries before performance or telemetry
optimization.

Companion guide:

- [rust-llm-observability-guide](https://github.com/hghalebi/rust-llm-observability-guide)

The two guides fit together:

- this repo teaches how to make outputs valid,
- the observability repo teaches how to see what happened during a run.

---

## 4) Before coding: predict the contract flow first

Before running anything, write down the expected control flow.

### Example: `manual_contract_repair` expected shape

```text
user_message
└─ extractor attempt 1
   ├─ success -> validated VolunteerIntent
   └─ failure -> build repair prompt
      └─ extractor attempt 2
         ├─ success -> validated VolunteerIntent
         └─ failure -> continue until max attempts
```

If the control flow in your head is vague, the implementation will usually be vague too.

---

## 5) The contract used in this repository

The guide uses a deliberately small contract:

- `StakeholderType`
- `Skill`
- `VolunteerIntent`

Why this shape works well pedagogically:

- it is realistic enough to feel useful,
- it contains enums, optional fields, and vectors,
- it forces normalization instead of raw copying,
- it is easy to extend in exercises.

The central type lives in `src/contract.rs`.

Important idea:

> the contract is not for the model's convenience; it is for the application's safety.

### Code snapshot: the smallest possible walkthrough

`cargo run` now executes the easiest example in the repository. It stays fully offline and shows
the whole contract idea in one place:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract = VolunteerIntent {
        stakeholder_type: StakeholderType::Volunteer,
        city: Some("Paris".to_owned()),
        skills: vec![Skill::SoftwareDevelopment, Skill::Logistics],
    };

    let contract_json = serde_json::to_string_pretty(&contract)?;
    let round_trip: VolunteerIntent = serde_json::from_str(&contract_json)?;
    let schema = schema_for!(VolunteerIntent);

    println!("simple_contract_example: success");
    println!("{contract:#?}");
    println!("{contract_json}");
    println!("{round_trip:#?}");
    println!("{}", serde_json::to_string_pretty(&schema)?);

    Ok(())
}
```

This is the right first step for beginners because it proves four things before any model call:

- the contract is a normal Rust value,
- it serializes into machine-readable JSON,
- it deserializes back into the same type,
- it can generate a formal schema for extraction.

### Code snapshot: the contract itself

This is the core shape learners should keep in mind while reading the rest of the tutorial:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StakeholderType {
    Volunteer,
    Organizer,
    Journalist,
    Unknown,
}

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VolunteerIntent {
    pub stakeholder_type: StakeholderType,
    pub city: Option<String>,
    pub skills: Vec<Skill>,
}
```

What to notice:

- enums force normalization into machine-safe labels,
- `Option<String>` allows missing location without lying,
- `Vec<Skill>` allows multiple capabilities without free-form drift.

---

## 6) Start with the smoke example

Run:

```bash
cargo run --example schema_smoke
```

This example does not require network access or API keys.

Its job is to prove the first non-negotiable property of the repo:

- the contract can be turned into a schema,
- the schema contains the expected fields,
- the tutorial can start from deterministic output before model variability enters.

This is the same teaching move used in good systems work:
start with a stable boundary before introducing distributed uncertainty.

### Code snapshot: proving the schema exists before any model call

`schema_smoke` is intentionally tiny:

```rust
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
    println!("schema_contains_skills: {}", schema_json.contains("\"skills\""));

    Ok(())
}
```

Pedagogical reason:

- students first verify the contract mechanically,
- only then do they add LLM behavior on top of that stable surface.

---

## 7) Move to basic structured extraction

Run:

```bash
cargo run --example openrouter_contract_basic -- "Estoy en Madrid y puedo ayudar con la logistica."
```

This example shows the simplest provider-backed path:

1. load OpenRouter credentials,
2. build a Rig extractor,
3. pass multilingual text,
4. receive a typed `VolunteerIntent`.

This is the first point where readers should notice the value of contract verification:

- the input can stay flexible,
- the output is normalized and typed.

### Code snapshot: the smallest useful Rig extraction path

This is the teaching baseline for provider-backed extraction:

```rust
let client: openrouter::Client = openrouter::Client::new(&api_key)?;

let extractor = client
    .extractor::<VolunteerIntent>(&model)
    .preamble(
        "Extract a contract for a civic-engagement intake workflow. \
         Translate values to English and map skills to the closest enum variant."
    )
    .context(
        "Stakeholder types are volunteer, organizer, journalist, and unknown. \
         Do not invent missing facts."
    )
    .build();

let contract = extractor.extract(input).await?;
println!("{contract:#?}");
```

What this teaches:

- the Rust type becomes the extraction target,
- prompt instructions shape normalization rules,
- success means you received a typed `VolunteerIntent`, not just plausible prose.

---

## 8) Why this repo keeps a manual retry loop

Rig already supports extractor retry through `ExtractorBuilder::retries(...)`.

That means a compact production path can look like this:

```rust
let extractor = client
    .extractor::<VolunteerIntent>(model)
    .retries(2)
    .build();
```

So why keep a manual retry loop at all?

Because this guide is educational.

The manual reimplementation in `src/manual_retry.rs` exposes what learners need to see:

1. the exact error returned by extraction,
2. the repair prompt generated after failure,
3. the attempt boundaries,
4. the difference between retrying blindly and retrying with more context.

This is the reason the manual loop stays, even though Rig already supports native retry.

### Code snapshot: the repair prompt

The educational part is not only "retry again." It is "retry again with an explanation."

```rust
pub fn build_repair_prompt(original_input: &str, error: &ExtractionError) -> String {
    format!(
        "The previous extraction attempt failed contract validation.\n\
Return valid structured data that matches the schema exactly.\n\
Translate values to English, preserve the user's meaning, and do not invent facts.\n\n\
Original request:\n{original_input}\n\n\
Last extraction error:\n{error}"
    )
}
```

That is the key teaching move in the repo:

- preserve the original request,
- make the failure visible,
- ask for a corrected contract instance instead of hoping the next attempt is better by chance.

### Code snapshot: the manual retry-and-repair loop

```rust
pub async fn extract_with_manual_repair<M>(
    extractor: &Extractor<M, VolunteerIntent>,
    input: &str,
    max_attempts: u64,
) -> Result<VolunteerIntent, ContractDemoError>
where
    M: CompletionModel,
{
    let mut prompt = input.to_owned();
    let mut last_error = None;

    for attempt in 1..=max_attempts {
        match extractor.extract(prompt.clone()).await {
            Ok(contract) => return Ok(contract),
            Err(error) => {
                last_error = Some(error);
                if attempt < max_attempts {
                    prompt = build_repair_prompt(input, last_error.as_ref().unwrap());
                }
            }
        }
    }

    Err(ContractDemoError::MaxRetries {
        attempts: max_attempts,
        last_error: last_error.expect("retry loop records the last error"),
    })
}
```

This makes the recovery logic explicit enough to teach:

1. attempt extraction,
2. inspect failure,
3. rewrite the prompt,
4. retry with a bounded limit.

---

## 9) Compare the two retry strategies

### Manual pedagogical retry

Run:

```bash
cargo run --example manual_contract_repair
```

Best for:

- teaching,
- debugging,
- understanding recovery flow,
- adding explicit tracing around attempts.

### Native Rig retry

Run:

```bash
cargo run --example native_retry
```

Best for:

- simpler application code,
- production defaults when you do not need custom repair logic,
- reducing boilerplate after the team understands the mechanism.

### The key tradeoff

| Approach | Best for | What becomes visible |
| --- | --- | --- |
| Manual retry-and-repair | teaching and debugging | repair prompt, error handling, explicit control flow |
| Rig native `.retries(...)` | simpler application code | concise configuration, fewer moving parts |

This repository is intentionally biased toward the first for teaching value.

### Code snapshot: native Rig retry

Once the mechanism is understood, the production path can be much smaller:

```rust
let extractor = client
    .extractor::<VolunteerIntent>(&model)
    .preamble("Extract a contract for a civic-engagement intake workflow.")
    .context("Do not invent missing facts.")
    .retries(2)
    .build();

let contract = extractor.extract(input).await?;
```

Read this as:

- one initial extraction attempt,
- then up to two built-in retries,
- with far less application code than the pedagogical loop.

---

## 10) Environment setup

Create a local environment file:

```bash
cp .env.example .env
```

Then fill in values:

```dotenv
OPENROUTER_API_KEY=your_key_here
OPENROUTER_MODEL=openai/gpt-4o-mini
RUST_LOG=info
```

If `OPENROUTER_MODEL` is omitted, the examples use the guide default.

---

## 11) Scripts

### Smoke check

```bash
./scripts/run-contract-smoke-check.sh
```

This runs `schema_smoke` and verifies the expected markers appear in the output.

### Example suite

```bash
./scripts/run-contract-examples.sh
```

This runs:

- `schema_smoke`
- `openrouter_contract_basic`
- `manual_contract_repair`
- `native_retry`

Provider-backed examples are skipped when `OPENROUTER_API_KEY` is not present.

---

## 12) Suggested teaching sequence

If you are teaching from this repo, this order works well:

1. Explain why free-form prose is a weak integration surface.
2. Read `src/contract.rs` and justify every field.
3. Run `schema_smoke` and inspect the generated schema.
4. Run `openrouter_contract_basic` and compare input language to output structure.
5. Step through `extract_with_manual_repair(...)`.
6. Replace the manual loop mentally with `.retries(...)`.
7. Continue into the observability guide once the contract boundary is clear.

---

## 13) Exercises

1. Add a `confidence: Option<String>` field and argue whether it belongs inside the contract.
2. Add a second contract for organizer-specific intake and compare the schemas.
3. Replace `Skill::Other` with a richer structure and discuss tradeoffs.
4. Add a validation layer after extraction and compare "schema valid" versus "business valid".
5. Instrument the manual retry loop further, then map it to the observability guide.

---

## 14) Quality checks

Run the standard Rust checks before publishing changes:

```bash
cargo fmt
cargo clippy --all-targets --all-features
cargo test
```

---

## 15) Key takeaway

The pedagogical message of this repository is:

- use Rust types as the contract,
- use Rig to enforce that contract during extraction,
- understand verification failures explicitly,
- learn the manual repair loop before hiding it behind convenience APIs,
- then carry that mental model into deeper guides like observability.

---

## 16) External reading list (official and practical)

This section is intentionally split into two groups:

- official sources for exact APIs and semantics,
- practical sources for broader implementation intuition.

### Official

- Rig extractor docs: <https://docs.rs/rig-core/latest/rig/extractor/index.html>
  Why it matters: this is the exact extractor API the tutorial builds on, including the typed extraction model and `ExtractionError`.

- Rig crate docs: <https://docs.rs/rig-core/latest/rig/index.html>
  Why it matters: useful when you want the broader Rig mental model beyond extractors, including clients, agents, tools, and provider abstractions.

- Schemars docs: <https://docs.rs/schemars/latest/schemars/>
  Why it matters: explains how `JsonSchema` derivation works and how Rust types become machine-readable schemas.

- Schemars derive reference: <https://docs.rs/schemars/latest/schemars/derive.JsonSchema.html>
  Why it matters: especially useful once you start customizing enum and field shape with serde attributes.

- Serde derive guide: <https://serde.rs/derive.html>
  Why it matters: this is the core reference for `Serialize` and `Deserialize`, which Rig extractors require for typed contracts.

- Serde attributes overview: <https://serde.rs/attributes.html>
  Why it matters: gives the full map of container, variant, and field attributes used to control the contract boundary.

- Serde container attributes: <https://serde.rs/container-attrs>
  Why it matters: relevant for patterns like `#[serde(rename_all = "snake_case")]`, which this repo uses to stabilize enum values.

- Serde field attributes: <https://serde.rs/field-attrs.html>
  Why it matters: useful when you later extend contracts with aliases, defaults, or renamed fields.

- OpenRouter structured outputs docs: <https://openrouter.ai/docs/features/structured-outputs>
  Why it matters: covers schema-constrained responses, strict mode, and model support for structured output use cases.

- OpenRouter API reference: <https://openrouter.ai/docs/api-reference/overview>
  Why it matters: useful for understanding how OpenRouter exposes structured output and related request parameters at the API level.

- OpenRouter tool calling guide: <https://openrouter.ai/docs/guides/features/tool-calling>
  Why it matters: Rig extractors rely on tool-style structured interactions under the hood, so this clarifies the provider-side mental model.

### Practical

- Companion series repo, rust-llm-observability-guide: <https://github.com/hghalebi/rust-llm-observability-guide>
  Why it matters: this tutorial teaches trustworthy outputs; the companion guide teaches how to observe the workflow once it is running.

- Rig source documentation on docs.rs examples: <https://docs.rs/rig-core/latest/rig/extractor/index.html#example>
  Why it matters: the small extractor example is a good reference point when reducing your own code to the minimal working case.

- OpenRouter structured outputs best practices: <https://openrouter.ai/docs/features/structured-outputs>
  Why it matters: the sections on descriptions, strict mode, and error handling map directly to the contract-design choices in this repo.

- Serde rename example: <https://serde.rs/attr-rename.html>
  Why it matters: this is a concise practical example of how naming strategy affects serialized shape, which in turn affects your contract schema.
