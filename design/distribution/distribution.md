---
id: fd-f44774
title: "Distribution"
status: draft
summary: "Where the code is stored and how people install the tool before and after 1.0."
---

# Distribution

- The source repo, `dawson-design/manifestdocs`, is public. Tests run against mock projects.
- `dist` (cargo-dist) builds releases for macOS ARM, Linux x86 and Linux ARM, and publishes each one on the source repo, starting with 0.x releases before 1.0. Each release updates the formula in the `dawson-design/homebrew-tap` tap.
- Homebrew is the main install path, on macOS and Linux alike: `brew install dawson-design/tap/manifestdocs` for people, in CI and in factory images. dist's shell installer is the fallback for a machine or image without Homebrew. Contributors build from a clone with `cargo install --path crates/manifestdocs`. Every path installs `manifestdocs` and its short name `mfd`. There's no `gh` extension, because the plugin's skills and hooks look for `manifestdocs` on PATH.
- The plugin installs from the marketplace in the source repo, with `claude plugin marketplace add dawson-design/manifestdocs`.
- Releasing needs one Actions secret on the source repo, `HOMEBREW_TAP_TOKEN`, which can push to the tap.
