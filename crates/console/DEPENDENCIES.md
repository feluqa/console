# Dependencies

| Package | Purpose |
| --- | --- |
| `inventory` | Register and discover compiled command and host descriptors. |
| `feluqa-console-macros` | Declarative command and profile attributes. |
| `crossterm` | Cross-platform terminal interaction. |
| `signal-hook` | Signal-aware terminal restoration. |
| `syn` | Optional build-time Rust source discovery. |

The companion macro crate uses `proc-macro2`, `quote`, `syn`, and
`proc-macro-crate` to resolve the consumer's dependency name. No private
registry or Feluqa platform dependency is required.
