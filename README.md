# render-rust

A Rust client for the [Render public API](https://api-docs.render.com).

> **Unofficial.** This project is not made, endorsed or supported by Render. For Render's official
> SDKs (currently TypeScript and Python), see [render-oss/sdk](https://github.com/render-oss/sdk).

The client is generated from Render's OpenAPI spec with
[progenitor](https://github.com/oxidecomputer/progenitor). Every operation is a method on
`Client` that returns a request builder, and every schema is a type in `render_api::types`. A thin
hand-written layer adds bearer-token setup.

## Requirements

- Rust 1.85 or later
- An async runtime such as Tokio

## Installation

The crate isn't on crates.io yet. Depend on it from Git:

```toml
[dependencies]
render-api = { git = "https://github.com/amalgamated-tools/render-rust" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Usage

```rust
let client = render_api::Client::with_api_key("rnd_…")?;

let services = client.list_services().limit(20).send().await?;
for entry in services.iter() {
    println!("{}", entry.service.name);
}
```

Errors the spec declares come back as `render_api::Error::ErrorResponse` with a typed body.
A status the spec doesn't declare comes back as `Error::UnexpectedResponse`.

`examples/list_services.rs` walks every page of services. It's read-only:

```sh
RENDER_API_KEY=rnd_… cargo run --example list_services
```

## What isn't covered

The client is generated from `openapi-rust.json`, a variant of the spec that progenitor can read.
It leaves out the operations progenitor can't generate:

- uploading a Blueprint (a `multipart/form-data` body)
- task-run events (server-sent events)
- live log tailing (a WebSocket)

It also keeps only one success response and one error response for each operation. See
[render-openapi's README](https://github.com/amalgamated-tools/render-openapi#using-it) for the full
list of differences. None of these have hand-written replacements here yet.

## How the client is generated

Render's spec doesn't always match what the live API sends. The fixes live in
[render-openapi](https://github.com/amalgamated-tools/render-openapi), which patches the spec and
publishes it as dated releases shared by every SDK. This repo pins one release in
`render-openapi.version`. `Scripts/generate-api.sh` downloads that release's `openapi-rust.json`
and generates `src/generated.rs` from it. The spec and the generated code are both committed, so
an update shows up as a reviewable diff.

Regenerating needs the pinned `cargo-progenitor` and a nightly `rustfmt`:

```sh
cargo install cargo-progenitor --version "$(cat Scripts/PROGENITOR_VERSION)" --locked
rustup toolchain install nightly --profile minimal --component rustfmt

Scripts/generate-api.sh               # pinned release
Scripts/generate-api.sh 2026.12.20    # a specific release; updates the pin
cargo test
```

A scheduled workflow checks for a newer render-openapi release every day and, if there is one,
opens a pull request with the new operations listed and the test results.

## License

[MIT](LICENSE)
