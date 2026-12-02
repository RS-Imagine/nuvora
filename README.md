# Nuvora · 云境

*A quiet space for your thoughts.*

Nuvora is a Rust-first personal publishing system. Write articles and field notes in Dioxus Studio, then publish complete static pages for readers. One Cloudflare Worker and a private R2 bucket hold drafts, images, accounts, and releases.

- Reader renders complete HTML with Markdown, MathML, code highlighting, search, reading preferences, RSS, Sitemap, and canonical links.
- Studio supports drafts, live preview, image upload, selective publishing, address redirects, and backup and restore.
- Nuvora UI is a standalone Dioxus crate with HCT themes, design tokens, form controls, navigation, and overlays. It has an independent Gallery.

## Run locally

Install the pinned Rust and build tools and create a local setup secret, then run the shared Cargo command. [Development guide](docs/DEVELOPMENT.md)

```sh
npm ci
cargo xtask dev
```

Open `http://127.0.0.1:8787/` for Reader and `http://127.0.0.1:8787/studio/` for Studio. Start the independent Gallery with `cargo xtask ui`.

[中文说明](README.zh-CN.md) · [Architecture](docs/ARCHITECTURE.md) · [Design system](docs/DESIGN-SYSTEM.md) · [Deployment](docs/DEPLOYMENT.md) · [Security](docs/SECURITY.md) · [CloudInk migration](docs/MIGRATION.md) · [Tests and limitations](docs/TESTING.md)

Source code is released under the [MIT license](LICENSE). Reference and dependency credits are in [Third-party notices](docs/THIRD-PARTY.md).
