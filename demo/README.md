# Feluqa Console Demo

A minimal standalone console application with two independently declared
commands. The build script discovers command files automatically; the
entrypoint declares the profile and runs the console.

```sh
cargo run -- --help
cargo run -- hello Yassine
cargo run -- hi
cargo run -- add 12 30
cargo run -- help add
NO_COLOR=1 cargo run -- steps
NO_COLOR=1 cargo run -- steps --fail
NO_COLOR=1 cargo run -- steps --cancel
cargo run -- --interactive
```

No shell scripts, application-specific dependencies or configuration are
required. The demo depends only on the Console library, which re-exports
its companion procedural macros.
