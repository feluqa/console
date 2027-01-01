# Feluqa Console

A declarative Rust framework for command-line applications.

- Compiled command registration through `#[command]`.
- Recursive source discovery and profile-specific command registries.
- Argument dispatch, aliases, contextual help and product-defined hosts.
- Terminal presentation and interactive prompts.
- Nested progress steps with ASCII status indicators.

## Packages

The `feluqa-console` library re-exports the attributes implemented by its
companion `feluqa-console-macros` package. Procedural macros require a separate
Rust crate; callers depend on the console library alone.

```toml
[dependencies]
console = { package = "feluqa-console", version = "0.1.1" }

[build-dependencies]
console = { package = "feluqa-console", version = "0.1.1", features = ["build"] }
```

Declare commands in the profile's command source directory:

```rust
use console::{CommandContext, CommandResult};

#[console::command(
    name = "hello",
    description = "Print a greeting.",
    aliases = ["hi"]
)]
fn hello(_: &mut CommandContext<'_>) -> CommandResult {
    console::info("Hello!");
    Ok(())
}
```

Use `console::build::compile_profiles_from_source` in the consumer's
build script and `#[console::profile::registry]` on its `PROFILES` constant.
The equivalent attributes can be re-exported by a host facade under
`feluqa::console`. The generic library does not depend on that facade or on
private platform definitions.

## Features

- `build`: Rust source discovery and generated command modules.

## Verification

```sh
cargo test --manifest-path crates/Cargo.toml --workspace --all-features
```

## Terminal conventions

Command data and explicitly requested help are written to stdout. Status
messages, prompts and diagnostics are written to stderr. The command returns
a typed `Error` on failure (exit 1), usage error (exit 2) or cancellation
(exit 130). Successful commands exit 0.

The stepper supports nested operations, aligned start / end markers and
root summaries. CI and `NO_COLOR` disable colors. Help is derived from the
command registry, including optional arguments, options and examples.
A profile may supply a `header: Some(|| ...)` renderer in its own entrypoint
using `console::paint` for application-specific colors.
