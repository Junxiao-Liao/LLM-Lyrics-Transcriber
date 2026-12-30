# LLM Lyrics Transcriber

A desktop app that turns your songs into timed lyrics. An AI model listens to each song and writes the lyrics; you check them against the music, then save them inside the audio or as `.lrc` files. For Windows, macOS and Linux.

- **[Download](https://github.com/Junxiao-Liao/LLM-Lyrics-Transcriber/releases/latest)**
- **[Read the guide](https://junxiao-liao.github.io/LLM-Lyrics-Transcriber/)**

You need an API key from an AI provider. We recommend the latest Gemini.

## Build it yourself

Install the current stable [Rust](https://rustup.rs). On Linux, also install the packages listed under "Install Linux GUI dependencies" in the [CI workflow](.github/workflows/ci.yml).

```sh
cargo run -p llm-lyrics-transcriber
```

Before you send a change:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --no-deps -- -D warnings
cargo test --workspace --locked
```

| Folder | What it holds |
| --- | --- |
| `crates/app` | The desktop interface |
| `crates/runtime` | AI provider connections, batch work and updates |
| `crates/audio` | Reading, preparing and playing audio, and writing lyrics into it |
| `crates/storage` | Settings, API keys, logs and translations |
| `crates/core` | Shared types and logic for songs, lyrics and providers |
| `docs` | The guide, published to GitHub Pages |

To preview the guide, install [uv](https://docs.astral.sh/uv/) and run `uvx zensical==0.1.8 serve`.

## License

[BSD 3-Clause](LICENSE)
