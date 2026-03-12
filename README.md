# Rig Contract Validation Guide

This repository teaches one idea that sits at the center of reliable LLM systems:

- people should be allowed to write naturally,
- code should only trust data that matches an explicit contract.

In this project, that contract is a Rust type, and Rig is the tool that asks a model to produce a
value that matches that type.

## The Problem This Repository Solves

Large language models are very good at producing plausible text.
Production systems do not need plausible text.
They need data they can route, store, validate, and act on safely.

That creates a tension:

- users speak in flexible natural language,
- software needs precise structure.

Here is the practical failure mode this repository is trying to prevent.

A user writes:

> "Estoy en Madrid y puedo ayudar con la logistica."

If your system stores only the prose, your program must keep guessing:

- Is this person a volunteer or an organizer?
- Is the city really Madrid?
- Does "logistica" map to a supported skill?
- Did the model infer something that was not actually said?

That guessing is where fragile LLM systems usually begin.

The remedy is to move the boundary:

- input stays natural,
- output becomes typed,
- validation happens at the contract boundary.

Core mental model:
Natural language is for people.
Contracts are for programs.

Common mistake:
Thinking "the answer sounds right" is the same as "the answer is safe to use in code."

Advanced perspective:
This is not only useful for extraction.
The same boundary discipline is what keeps tool-calling agents, workflow engines, and RAG systems
from drifting into unreliable hidden formats.

## How To Read This Guide

This guide is organized in the same order an expert would learn the topic:

1. understand the problem,
2. inspect the smallest working example,
3. study the contract type,
4. verify the schema before calling a model,
5. add Rig extraction,
6. study failure and retry behavior,
7. connect the idea to larger agent systems.

If you are reading this for the first time, resist the urge to jump straight to the provider-backed
examples.
The fastest way to understand this topic is to first understand the contract without any model
involved.

## Part 1: Intuition Before Terminology

Suppose you want to classify volunteer intake messages for a civic workflow.

The system should end up with a value like this:

```rust
VolunteerIntent {
    stakeholder_type: StakeholderType::Volunteer,
    city: Some("Madrid".to_owned()),
    skills: vec![Skill::Logistics],
}
```

That value is useful because it is:

- explicit,
- typed,
- easy to test,
- easy to store,
- easy to route to downstream code.

This is the first important shift:

- the model is not being asked to "write a good answer",
- it is being asked to fill a contract.

Core mental model:
The model is a translator from free text into structured program data.

Common mistake:
Thinking the JSON itself is the contract.
The real contract in this repository is the Rust type.

Advanced perspective:
Once you treat a Rust type as the contract, JSON becomes only one serialized view of that contract.
That makes refactoring and validation far easier than maintaining separate mental models for prose,
JSON, and code.

## Part 2: The Formal Model

Now that the intuition is clear, we can introduce the formal vocabulary.

### Contract

A contract is the exact shape of data your program is willing to trust.

In this repository, the contract is:

```rust
pub struct VolunteerIntent {
    pub stakeholder_type: StakeholderType,
    pub city: Option<String>,
    pub skills: Vec<Skill>,
}
```

### Schema

A schema is the machine-readable description of that contract.

Humans usually read the Rust type.
Tools can read the generated JSON Schema.

### Extractor

An extractor in Rig is the component that says:

"Take free-form text and try to return a value of this Rust type."

### Validation

Validation means the returned data matches the contract shape.

It does not mean:

- the model sounded persuasive,
- the prose looked polished,
- the answer seems roughly acceptable.

It means the data can be accepted as an instance of the contract.

### Retry

A retry is a second or third extraction attempt after validation fails.

This project shows two forms:

- native Rig retry with `.retries(...)`,
- manual retry with a repair prompt.

### Agent

In Rig, an agent is usually a broader model-driven workflow that may include instructions, tools,
memory, and multi-step behavior.

This repository focuses on extraction instead of a full agent loop.
That is intentional.
Extraction is one of the cleanest places to learn the contract boundary that larger agent systems
also depend on.

Core mental model:
Contract, schema, extractor, and validation are different layers of the same idea.

Common mistake:
Blending these terms together and losing the architecture.
The contract is the Rust type.
The schema describes it.
The extractor targets it.
Validation checks whether it was satisfied.

Advanced perspective:
Strong systems design often comes from keeping these layers separate even when the library makes
them feel automatic.

## Part 3: The Smallest Working Example

Before any model call, this repository proves the contract is already useful.

Run:

```bash
cargo run
```

This executes `src/main.rs`.

Here is the full example:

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

### What This Example Is Proving

This tiny program proves four things:

1. the contract is a normal Rust value,
2. it serializes into JSON,
3. it deserializes back into the same type,
4. it generates a schema.

Step by step, the execution is:

1. create a `VolunteerIntent`,
2. serialize it,
3. deserialize it,
4. derive a schema from the same Rust type,
5. print each representation.

This is a very strong teaching move because it separates:

- Rust contract design,
- model behavior.

Core mental model:
If the contract is not solid before the model call, the model layer will not fix that weakness.

Common mistake:
Starting with prompt engineering before designing the contract.

Expert extension:
In larger systems, this same offline-first pattern becomes schema tests, golden serialization
tests, and compatibility checks between versions of a contract.

## Part 4: Designing The Contract

Now read `src/contract.rs`.

The contract types are:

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

### Why This Shape Works

Each piece solves a different problem:

- `StakeholderType` prevents role values from drifting into arbitrary strings.
- `Skill` forces normalization into a controlled vocabulary.
- `Option<String>` for `city` allows missing location without inventing one.
- `Vec<Skill>` allows multiple skills without packing them into one string.

### Why The Derives Matter

If these macros are new to you, here is the practical meaning:

- `Serialize`
  Turns a Rust value into JSON.
- `Deserialize`
  Builds a Rust value from JSON.
- `JsonSchema`
  Lets `schemars` generate a schema from the type.
- `Debug`
  Makes inspection easier during learning and debugging.
- `Clone`, `PartialEq`, `Eq`
  Support ordinary Rust ergonomics and tests.

### Why `snake_case` Matters

This attribute appears on the enums:

```rust
#[serde(rename_all = "snake_case")]
```

It means a variant like `SoftwareDevelopment` becomes:

```json
"software_development"
```

That matters because machine values should be:

- stable,
- predictable,
- easy to compare across logs, tests, and schemas.

Core mental model:
Good contract design is about reducing ambiguity before any model is involved.

Common mistakes:
- using free-form strings where an enum should exist,
- forcing a field to be required when the source message often omits it,
- confusing "unknown" with "missing".

Expert extension:
In production systems, contract design becomes an exercise in balancing strictness and resilience.
Too loose and downstream code becomes fragile.
Too strict and real user inputs become hard to represent faithfully.

## Part 5: Verifying The Schema Before Calling A Model

The next problem is this:
How do we know the contract is being turned into a real machine-readable schema before we involve a
probabilistic model?

That is what `examples/schema_smoke.rs` is for.

Run:

```bash
cargo run --example schema_smoke
```

You should see:

```text
contract_schema_generated: true
schema_contains_stakeholder_type: true
schema_contains_skills: true
```

Here is the example:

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

### Why This Example Exists

It proves the stable part of the system before introducing uncertainty.

Experts do this constantly:

- verify the deterministic boundary,
- then add the probabilistic or distributed component.

Core mental model:
Schema generation is the bridge between the Rust type and the extractor.

Common mistake:
Treating schema generation as incidental library magic instead of part of the contract boundary.

Expert extension:
In bigger systems, this step becomes schema snapshots, versioning, compatibility review, and API
change control.

## Part 6: How Rig Extraction Works

Now we can answer the central programming question:
How does natural language become a `VolunteerIntent`?

### Intuition

Rig is not being asked to return vague prose.
It is being asked to return data that fits a target Rust type.

### Formal Concept

The extractor is parameterized by the contract type:

```rust
client.extractor::<VolunteerIntent>(model)
```

That means the extraction target is not inferred from the prompt.
It is declared explicitly in code.

### Mechanism

This repository uses a helper builder in `src/manual_retry.rs`:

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

Read this builder as:

- the target type is `VolunteerIntent`,
- the model should normalize values into the contract vocabulary,
- the model should stay faithful to the original message,
- missing facts must stay missing.

### Before You Run The Provider-Backed Example

Create your local environment file:

```bash
cp .env.example .env
```

Then fill in:

```dotenv
OPENROUTER_API_KEY=your_key_here
OPENROUTER_MODEL=openai/gpt-4o-mini
RUST_LOG=info
```

`OPENROUTER_MODEL` is optional because the examples fall back to the repository default when it is
not set.

### Practical Implementation

Run:

```bash
cargo run --example openrouter_contract_basic -- "Estoy en Madrid y puedo ayudar con la logistica."
```

This example lives in `examples/openrouter_contract_basic.rs`:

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

### Step-By-Step Execution

This program does exactly five important things:

1. load environment variables,
2. build an OpenRouter client,
3. build an extractor for `VolunteerIntent`,
4. call `extract(input).await`,
5. print the validated contract.

Core mental model:
The extractor is a typed boundary, not a text-generation convenience wrapper.

Common mistakes:
- thinking the prompt alone defines the structure,
- assuming the model should invent missing values,
- forgetting that normalization rules belong in the extractor instructions.

Expert extension:
As systems grow, teams often separate three concerns:

- contract shape,
- extraction instructions,
- business validation after extraction.

That separation keeps the codebase readable and the failures diagnosable.

## Part 7: What Success And Failure Mean

Now we need a precise definition of success.

### Success

Success means Rig returned a value of type `VolunteerIntent`.

That is stronger than:

- "the answer looked reasonable",
- "the JSON looked valid",
- "the user probably meant this."

It means the extractor accepted the result as a valid instance of the contract.

### Failure

Failure means the extractor could not accept the result as a valid contract instance.

In practical terms, that can happen when:

- no usable structured data is produced,
- the shape does not match the schema,
- the data cannot deserialize into the Rust type.

This is one of the healthiest mental shifts in LLM engineering:

- failure is not embarrassment,
- failure is information.

It tells you the contract boundary was not satisfied.

### Contract Validation Versus Business Validation

This distinction matters a lot.

Contract validation asks:

- Is the shape valid?
- Are the fields compatible with the Rust type?

Business validation asks:

- Is this data acceptable for the workflow?
- Should this value be allowed downstream?

Example:

- contract-valid result: `skills = [Other]`
- business question: should that be allowed into the logistics pipeline?

Core mental model:
Schema-valid and business-valid are related, but they are not the same layer.

Common mistake:
Trying to put every business rule into the extraction schema.

Expert extension:
Stronger systems usually separate:

- extraction contract,
- business policy,
- persistence model.

That separation reduces accidental coupling.

## Part 8: Retry And Repair

The next problem is this:
What should the system do when extraction fails?

This repository teaches two answers.

### Strategy 1: Native Rig Retry

Rig already supports built-in retry:

```rust
let extractor = client
    .extractor::<VolunteerIntent>(model)
    .retries(2)
    .build();
```

Run:

```bash
cargo run --example native_retry
```

Here is the full example:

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

This approach is good when you want:

- less boilerplate,
- a cleaner production path,
- default retry behavior.

### Strategy 2: Manual Retry And Repair

This repository also keeps a manual retry loop for teaching purposes.

Run:

```bash
cargo run --example manual_contract_repair
```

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

Here is the full runnable example:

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

This approach is good when you want:

- to understand the failure path,
- to inspect each attempt,
- to customize the repair prompt,
- to teach or debug the mechanism.

### The Trade-Off

| Approach | Best when | What you can see clearly |
| --- | --- | --- |
| Manual retry-and-repair | learning, debugging, custom recovery | repair prompts, attempt boundaries, exact recovery logic |
| Native `.retries(...)` | simpler production code | concise configuration and less boilerplate |

Core mental model:
Native retry is smaller.
Manual retry is more visible.

Common mistake:
Thinking a retry is just "ask again."
A good retry changes the context of the next attempt.

Expert extension:
In production systems, retries are often paired with tracing, metrics, fallback policies, and
human-review triggers when repeated validation failure occurs.

## Part 9: Why This Matters For Rig Agents

This repository does not build a full agent loop, but the lesson transfers directly.

Agent systems often need to:

- produce valid tool arguments,
- move structured state between steps,
- recover from partial failures,
- preserve explicit interfaces between components.

Contract validation is one of the cleanest ways to keep that system disciplined.

If an agent calls a tool with vague prose instead of a typed contract, the same fragility returns.

Core mental model:
Structured extraction is not separate from agent design.
It is one of the foundations of agent reliability.

Common mistake:
Thinking agent systems only fail because of reasoning quality.
Many failures are interface failures.

Expert extension:
As workflows become more complex, teams often add typed internal contracts not only at the edge of
the system, but also between agent steps, tool layers, and storage layers.

## Repository Tour

These are the most important files:

- `src/contract.rs`
  The contract types used throughout the tutorial.
- `src/main.rs`
  The smallest offline example.
- `examples/schema_smoke.rs`
  Verifies that the schema can be generated.
- `examples/openrouter_contract_basic.rs`
  The smallest provider-backed extraction example.
- `src/manual_retry.rs`
  The teaching implementation of retry and repair.
- `examples/manual_contract_repair.rs`
  Runs the manual retry path.
- `examples/native_retry.rs`
  Runs Rig's built-in retry.
- `scripts/run-contract-smoke-check.sh`
  Runs the deterministic smoke check.
- `scripts/run-contract-examples.sh`
  Runs the example suite and skips provider-backed examples when the API key is missing.

## Recommended Learning Path

If you want the smoothest path through the project, use this order:

1. Run `cargo run`.
   Learn the contract without involving a model.
2. Read `src/contract.rs`.
   Understand why each field and enum exists.
3. Run `cargo run --example schema_smoke`.
   Verify the schema boundary.
4. Run `cargo run --example openrouter_contract_basic -- "<your text>"`.
   Watch natural language turn into typed data.
5. Read `src/manual_retry.rs`.
   Study how validation failure becomes a repair prompt.
6. Run `cargo run --example manual_contract_repair`.
   Watch the explicit recovery path.
7. Run `cargo run --example native_retry`.
   Compare the production-style shortcut.

## Helpful Scripts

### Smoke Check

Run:

```bash
./scripts/run-contract-smoke-check.sh
```

This runs the deterministic schema example and checks for the expected markers.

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

If `OPENROUTER_API_KEY` is missing, provider-backed examples are skipped and the offline example
still runs.

## Exercises

If you want to deepen the lesson, try these in order:

1. Add a new skill variant and inspect how the schema changes.
2. Add a second contract for organizer intake and compare the contract shapes.
3. Add business validation after extraction and separate schema errors from policy errors.
4. Change the retry limit and explain the effect on control flow.
5. Replace the manual retry example with the native retry path and explain what visibility you gain
   and lose.

## Commands To Run Before Sharing Changes

```bash
cargo fmt
cargo clippy --all-targets --all-features
cargo test
```

## Final Takeaway

The deepest lesson in this repository is simple:

- natural language is flexible,
- software is not,
- Rust types give software a trustworthy boundary,
- Rig helps models cross that boundary,
- validation is what keeps the crossing safe.

If this mental model feels clear, you are already thinking about structured extraction the way
experienced engineers do.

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
