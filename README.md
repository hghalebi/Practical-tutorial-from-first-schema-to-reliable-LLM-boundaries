# Rig Contract Validation Guide

Learn how to turn messy natural language into Rust data your program can safely use.

This repository teaches one core idea:

- People should be free to write naturally.
- Your code should only trust data that matches a Rust type.

That boundary is the heart of contract validation.

If you later build larger LLM systems with Rig, including agent-style workflows, this same idea
is what keeps the rest of your application stable.

## What This Repository Teaches

By the end of this guide, you will be able to:

1. Define a Rust type that acts as a contract for LLM output.
2. Generate a JSON Schema from that type with `schemars`.
3. Use Rig to extract structured data into that type.
4. Understand what it means when extraction succeeds or fails.
5. Compare two retry styles:
   - Rig's built-in retry
   - a manual retry-and-repair loop

The examples in this repo are grounded in a small intake workflow:

- a user sends a message in natural language,
- the model extracts a structured `VolunteerIntent`,
- the rest of the Rust program works with that typed value instead of raw prose.

## The Big Idea In One Minute

Suppose a user writes:

> "Estoy en Madrid y puedo ayudar con la logistica."

Your program does not want to guess forever about what that means.
It wants a value like this:

```rust
VolunteerIntent {
    stakeholder_type: StakeholderType::Volunteer,
    city: Some("Madrid".to_owned()),
    skills: vec![Skill::Logistics],
}
```

That shift matters:

- prose is flexible,
- contracts are precise,
- code becomes easier to test, route, log, and trust.

In this repository, Rig is used to fill the contract, and Rust is used to enforce the shape of the
result.

## The Mental Model

Think of the flow like this:

```text
user message
   ->
Rig extractor
   ->
Rust contract + schema
   ->
either:
  - a valid VolunteerIntent
  - or a clear extraction error
```

That means the program does not ask, "Did the model say something that sounds useful?"

It asks, "Did the model produce data that matches the contract?"

## Important Words, Explained Clearly

### Contract

A contract is the exact shape of data your program is willing to trust.

In this repo, the contract is a Rust type:

```rust
pub struct VolunteerIntent {
    pub stakeholder_type: StakeholderType,
    pub city: Option<String>,
    pub skills: Vec<Skill>,
}
```

### Schema

A schema is the machine-readable description of that contract.

Humans read the Rust type.
Tools and models can work from the generated schema.

This repository uses `schemars` to derive the schema from the Rust type, so there is one source of
truth instead of two separate definitions.

### Extractor

An extractor is Rig's way of saying:

"Take free-form text and return a value of this Rust type."

That is why the extractor in this repo targets `VolunteerIntent`.

### Validation

Validation means the output matches the contract shape.

This is not the same as "the model sounded confident."

Validation asks:

- Did we get the fields we need?
- Are enum values valid?
- Is the result shaped like the Rust type?

### Retry

A retry means trying extraction again after failure.

This repo shows two ways to do that:

- native Rig retry with `.retries(...)`
- a manual retry loop that builds a repair prompt after failure

### Agent

In Rig, an agent is usually a larger workflow built around a model, instructions, and sometimes
tools or memory.

This repository does not build a full multi-tool agent.
It teaches a smaller but essential building block: structured extraction.

Why that still matters for agents:

- agents often need structured tool inputs,
- agents often need structured tool results,
- contract validation is one of the main ways to keep agent workflows reliable.

So even though the examples here use an extractor instead of a full agent loop, the lesson applies
directly to agent design.

## Repository Tour

These are the most important files:

- `src/contract.rs`
  The Rust contract types used throughout the tutorial.
- `src/main.rs`
  The smallest offline example. No model call required.
- `examples/schema_smoke.rs`
  Proves the schema can be generated.
- `examples/openrouter_contract_basic.rs`
  Smallest provider-backed extraction example.
- `src/manual_retry.rs`
  The manual retry-and-repair teaching example.
- `examples/manual_contract_repair.rs`
  Runs the manual retry flow.
- `examples/native_retry.rs`
  Shows Rig's built-in retry.
- `scripts/run-contract-smoke-check.sh`
  Runs the deterministic smoke example.
- `scripts/run-contract-examples.sh`
  Runs the example suite and skips provider-backed examples when the API key is missing.

## Start Here: The Offline Example

The first run should be fully local and deterministic.

Run:

```bash
cargo run
```

This executes [`src/main.rs`](src/main.rs).

That example proves four important things before any LLM is involved:

1. `VolunteerIntent` is just a normal Rust value.
2. It can be serialized into JSON.
3. It can be deserialized back into the same Rust type.
4. A JSON Schema can be generated from it.

In other words, the contract is useful even before you call a model.

### What `src/main.rs` Is Teaching

The example creates this value:

```rust
let contract = VolunteerIntent {
    stakeholder_type: StakeholderType::Volunteer,
    city: Some("Paris".to_owned()),
    skills: vec![Skill::SoftwareDevelopment, Skill::Logistics],
};
```

Then it performs three useful checks:

- JSON serialization
- JSON deserialization
- schema generation

That is a strong teaching move because it separates two different ideas:

- Rust contract design
- model behavior

First you understand the contract.
Then you let the model try to satisfy it.

### Code Snapshot: `src/main.rs`

This is the real offline example:

```rust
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
```

## Read The Contract Slowly

Open [`src/contract.rs`](src/contract.rs).

The core types are:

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

Here is why this shape is a good teaching contract:

- `StakeholderType` is an enum, so the result must be one of a known set of roles.
- `Skill` is an enum, so free-form phrases become normalized labels.
- `Option<String>` for `city` means "city may be present, but it does not have to be."
- `Vec<Skill>` means one user can have multiple skills.

### Why The Derives Matter

If you are new to these traits and macros, here is the practical meaning:

- `Serialize`
  Turns the Rust value into JSON.
- `Deserialize`
  Builds the Rust value from JSON.
- `JsonSchema`
  Lets `schemars` derive the schema Rig can use for structured extraction.
- `Debug`
  Makes the value easy to print while learning and debugging.
- `Clone`, `PartialEq`, `Eq`
  Standard utility traits that help with tests and ordinary Rust ergonomics.

### Why `snake_case` Shows Up

This attribute appears on the enums:

```rust
#[serde(rename_all = "snake_case")]
```

It means enum variants like `SoftwareDevelopment` become JSON values like
`"software_development"`.

That helps in two ways:

- the machine format is stable,
- the contract becomes easier to inspect and compare in logs or tests.

## Run The Schema Smoke Example

Now run:

```bash
cargo run --example schema_smoke
```

This example does not call a provider.
It only checks that the contract can produce a schema with the expected fields.

You should see markers like:

```text
contract_schema_generated: true
schema_contains_stakeholder_type: true
schema_contains_skills: true
```

This example is important because it proves the contract boundary exists before any prompt or API
call enters the picture.

That is a strong engineering habit:

- first verify the stable part,
- then add the probabilistic part.

### Code Snapshot: `examples/schema_smoke.rs`

This is the smallest schema-only example:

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
    println!(
        "schema_contains_skills: {}",
        schema_json.contains("\"skills\"")
    );
    println!();
    println!("{schema_json}");

    Ok(())
}
```

## Move To Provider-Backed Extraction

Once the offline path makes sense, move to a real model-backed example.

### 1. Create Your Environment File

Run:

```bash
cp .env.example .env
```

Then fill in:

```dotenv
OPENROUTER_API_KEY=your_key_here
OPENROUTER_MODEL=openai/gpt-4o-mini
RUST_LOG=info
```

`OPENROUTER_MODEL` is optional in practice because the examples fall back to the repository's
default model constant.

### 2. Run The Basic Extraction Example

Run:

```bash
cargo run --example openrouter_contract_basic -- "Estoy en Madrid y puedo ayudar con la logistica."
```

This example lives in [`examples/openrouter_contract_basic.rs`](examples/openrouter_contract_basic.rs).

It does four things:

1. loads environment variables,
2. creates an OpenRouter client,
3. builds a Rig extractor for `VolunteerIntent`,
4. asks the extractor to turn natural language into structured Rust data.

### The Rig Part, In Plain Language

The important line is this:

```rust
let extractor = build_volunteer_intent_extractor(&client, &model);
```

That helper is defined in [`src/manual_retry.rs`](src/manual_retry.rs), and the builder looks like
this:

```rust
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
```

Read that builder as:

- "The target Rust type is `VolunteerIntent`."
- "Here are the normalization rules."
- "Stay faithful to the original message."
- "Do not invent data."

When extraction succeeds, you get a real `VolunteerIntent`, not a paragraph you still need to
parse.

### Code Snapshot: `examples/openrouter_contract_basic.rs`

This is the full basic extraction example:

```rust
use std::env;

use dotenvy::dotenv;
use rig::providers::openrouter;
use rust_llm_contract_verification_guide::{
    DEFAULT_DEMO_INPUT, DEFAULT_MODEL, build_volunteer_intent_extractor, init_tracing,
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
    let contract = extractor.extract(input).await?;

    println!("basic_contract_extraction: success");
    println!("{contract:#?}");

    Ok(())
}
```

## What Success And Failure Mean

This distinction is worth learning early.

### Success

Success means Rig returned a value of type `VolunteerIntent`.

That means the output was good enough to deserialize into the contract.

### Failure

Failure means Rig could not accept the output as a valid contract instance.

In practical terms, that can mean:

- the response did not produce usable structured data,
- the response shape did not match the schema,
- the data could not be deserialized into the Rust type.

This is one of the healthiest ideas in LLM work:

failure is not "the model disappointed us."
Failure is "the contract was not satisfied."

That makes the next engineering decision much clearer.

## Why This Matters For Rig Agents

If you later build a full agent with Rig, you will often compose pieces like:

- system instructions,
- tools,
- memory or context,
- structured intermediate data,
- retries and recovery behavior.

This repository focuses on one of those pieces:
the structured boundary between language and code.

That boundary matters in agent systems because agents regularly need to:

- choose valid tool arguments,
- pass structured data between steps,
- avoid hidden format drift,
- recover cleanly when a step fails validation.

So this project is not "less than" agent work.
It is one of the best places to learn the part that keeps agent pipelines dependable.

## Two Retry Strategies In This Repo

This repository teaches two different retry styles.

### 1. Native Rig Retry

Rig already supports extractor retry:

```rust
let extractor = client
    .extractor::<VolunteerIntent>(model)
    .retries(2)
    .build();
```

This is the shorter production-style approach.

Run the example:

```bash
cargo run --example native_retry
```

### Code Snapshot: `examples/native_retry.rs`

This is the runnable native retry example:

```rust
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
```

### 2. Manual Retry And Repair

This repo also keeps a manual retry loop on purpose.

Run:

```bash
cargo run --example manual_contract_repair
```

The manual loop is implemented in [`src/manual_retry.rs`](src/manual_retry.rs).

It is useful because it makes the recovery logic visible:

1. try extraction,
2. inspect the error,
3. build a repair prompt,
4. retry with a bounded attempt limit.

### The Repair Prompt

The repair prompt builder is:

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

This is worth studying because it teaches a strong retry pattern:

- keep the original user message visible,
- make the failure explicit,
- ask for correction against the contract,
- do not silently mutate the task.

### Code Snapshot: `examples/manual_contract_repair.rs`

This is the runnable manual retry example:

```rust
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
```

### Which Retry Style Should You Prefer?

Use manual retry when you want to understand or teach the mechanism.

Use native Rig retry when:

- the team already understands the recovery model,
- you want less boilerplate,
- you do not need a custom repair prompt.

That is the main tradeoff:

| Approach | Best when | What you can see clearly |
| --- | --- | --- |
| Manual retry-and-repair | learning, debugging, custom recovery | errors, repair prompts, exact control flow |
| Native `.retries(...)` | simpler production code | concise setup with fewer moving parts |

## Validation Is Not The Same As Business Rules

This repo mainly teaches schema-level validation.

That answers:

- Is the data shaped correctly?
- Does it fit the Rust type?

But you may still need business validation after extraction.

Example:

- schema-valid result: `skills = [Other]`
- business question: "Do we allow this request into the logistics workflow?"

So a useful mental split is:

- contract validation checks shape,
- business validation checks policy.

Both matter, but they solve different problems.

## Recommended Learning Path

If you want the smoothest path through the repo, use this order:

1. Run `cargo run`.
   Learn the contract without any model call.
2. Open [`src/contract.rs`](src/contract.rs).
   Make sure every field and enum variant feels justified.
3. Run `cargo run --example schema_smoke`.
   Confirm the schema exists and contains the expected fields.
4. Run `cargo run --example openrouter_contract_basic -- "<your text>"`.
   Watch Rig turn natural language into a typed value.
5. Read [`src/manual_retry.rs`](src/manual_retry.rs).
   Study how failure becomes a repair prompt.
6. Run `cargo run --example manual_contract_repair`.
   See the explicit recovery path.
7. Run `cargo run --example native_retry`.
   Compare the built-in Rig version.

## Helpful Scripts

### Smoke Check

Run:

```bash
./scripts/run-contract-smoke-check.sh
```

This runs the deterministic schema example and confirms the expected markers are present.

### Example Suite

Run:

```bash
./scripts/run-contract-examples.sh
```

This script runs:

- `schema_smoke`
- `openrouter_contract_basic`
- `manual_contract_repair`
- `native_retry`

If `OPENROUTER_API_KEY` is missing, the provider-backed examples are skipped and the offline example
still runs.

## Exercises

Try these in order if you want to extend the lesson:

1. Add a new skill variant and watch how the schema changes.
2. Add a second contract for organizer intake and compare the two shapes.
3. Add post-extraction business validation and decide which errors belong at which layer.
4. Change the retry limit and observe how the flow changes.
5. Replace the manual retry example with the native Rig retry path and explain what visibility you
   gain and lose.

## Commands To Run Before Sharing Changes

```bash
cargo fmt
cargo clippy --all-targets --all-features
cargo test
```

## Final Takeaway

The most important lesson in this repository is simple:

- natural language is flexible,
- Rust types are precise,
- Rig can bridge the two,
- contract validation is what makes that bridge dependable.

Once this idea feels natural, you are in a much stronger position to build larger Rig workflows,
including agent systems, without letting the rest of your code depend on fragile prose.

## Additional Related Resources

If you want to go deeper after finishing this repository, these are the most useful external
references.

### Contract Validation First

- [JSON Schema specification overview](https://json-schema.org/specification)
  The official entry point for the JSON Schema standard that sits underneath structured contract
  validation.
- [JSON Schema Validation vocabulary (Draft 2020-12)](https://json-schema.org/draft/2020-12/json-schema-validation)
  The official validation spec describing the assertion rules that make schemas enforceable.
- [JSON Schema Draft 2020-12 overview](https://json-schema.org/draft/2020-12)
  Useful when you want the current high-level model of how modern JSON Schema works.
- [JSON Schema enum and const reference](https://json-schema.org/understanding-json-schema/reference/generic)
  Especially relevant for contracts like this project, where enums constrain acceptable values.
- [Schemars `JsonSchema` derive docs](https://docs.rs/schemars/latest/schemars/derive.JsonSchema.html)
  The most relevant Schemars page for Rust contract validation because it shows how Rust types
  become JSON Schema.
- [Serde container attributes](https://serde.rs/container-attrs)
  Important when you want stricter contracts with options like `#[serde(deny_unknown_fields)]`.
- [Serde enum representations](https://serde.rs/enum-representations.html)
  Helpful when your contract design depends on how enums are encoded and validated.
- [Serde attributes reference](https://serde.rs/attributes.html)
  A broader reference for shaping strict, explicit serialized contracts in Rust.

### Rig And Project Context

- [Rig official documentation](https://docs.rig.rs/)
  Best next stop for the broader Rig mental model beyond this repository.
- [Rig extractor API docs](https://docs.rs/rig-core/latest/rig/extractor/index.html)
  The exact extractor module this project builds on, including `Extractor`, `ExtractorBuilder`,
  and `ExtractionError`.
- [Rig OpenRouter provider docs](https://docs.rs/rig-core/latest/rig/providers/openrouter/index.html)
  Useful when you want to understand the provider client used in the examples.
- [Schemars docs](https://docs.rs/schemars/latest/schemars/)
  Explains how `JsonSchema` works and how Rust types become JSON Schema.
- [Serde derive guide](https://serde.rs/derive.html)
  The clearest reference for `Serialize` and `Deserialize`, which are required by Rig extractors.
- [OpenRouter structured outputs docs](https://openrouter.ai/docs/features/structured-outputs)
  Explains the provider-side model for schema-constrained outputs, which is closely related to the
  extraction pattern used here.
- [Tokio Hello Tokio tutorial](https://tokio.rs/tokio/tutorial/hello-tokio)
  A good companion if you want a clearer understanding of the async runtime used by the examples.

## Books, Papers, And Videos

If you want a stronger study path after working through this repository, these are the highest-value
resources to continue with.

### Books And Course-Style Material

- [Understanding JSON Schema](https://json.camelstack.com/UnderstandingJSONSchema.pdf)
  The best free book-length reference for learning JSON Schema as a validation language.
- [A Tour of JSON Schema](https://tour.json-schema.org/)
  A good interactive way to practice schema design step by step.
- [Rust for Rustaceans](https://nostarch.com/rust-rustaceans)
  A strong Rust book for designing reliable program boundaries, types, errors, and async systems.
- [Master JSON Schema for OpenAPI](https://www.sourcemeta.com/courses/jsonschema-for-openapi/)
  An advanced schema course taught by a JSON Schema Technical Steering Committee member.

### Academic Papers

- [Validation of Modern JSON Schema: Formalization and Complexity](https://arxiv.org/abs/2307.10034)
  A rigorous paper on how modern JSON Schema validation actually works.
- [JSONSchemaBench: A Rigorous Benchmark of Structured Outputs for Language Models](https://arxiv.org/abs/2501.10868)
  A strong paper for understanding structured-output reliability in language models.
- [Learning to Generate Structured Output with Schema Reinforcement Learning](https://aclanthology.org/2025.acl-long.243/)
  Useful if you want to understand current research directions for schema-constrained generation.

### Video And Lecture Material

- [Introduction to JSON Schema](https://pyvideo.org/pycon-se-2016/introduction-to-json-schema.html)
  A high-quality introductory talk for the validation side of this topic.
- [Decrusting the serde crate](https://www.youtube.com/watch?v=BI_bHCGRgMY)
  One of the best Rust talks for understanding serialization, deserialization, and how Rust types
  become structured data boundaries.
- [Validation of Modern JSON Schema: Formalization and Complexity (POPL 2024)](https://www.classcentral.com/course/youtube-popl-24-validation-of-modern-json-schema-formalization-and-complexity-348002)
  A good video version of the JSON Schema validation paper above.
- [W3C Introduction to JSON Schema](https://w3c.github.io/wot-cg/tutorials/whatiswot/docs/preliminary/json-schema/intro)
  A standards-oriented introduction with embedded video content.
