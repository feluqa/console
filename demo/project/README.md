# Project Manager Demo

A consumer of Feluqa Console. Each command is declared in its own Rust file;
the build script discovers them from the profile and generates registration.
The demo delegates operations to an existing `project.sh` in the working
directory (or `PROJECT_ROOT`), without duplicating its process or build logic.

```sh
cargo run -- --help
PROJECT_ROOT=/path/to/project cargo run -- list
PROJECT_ROOT=/path/to/project cargo run -- status
```

The `build`, `update`, `deploy`, `start` and `stop` commands execute the real
local project operations when explicitly selected. The demo is not published.
