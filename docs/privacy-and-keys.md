# Privacy and keys

The app has no account and no server of its own. It talks to the AI provider you choose, and to GitHub to look for updates.

## What is sent to your provider

When you generate or refine lyrics, the app sends:

- the audio of the song
- its title and artist, unless you turn that off
- your reference lyrics and language choice, if you added them
- the current lyrics and your request, when you refine
- in some cases the file name

For large files, Gemini needs the song uploaded first. The app asks Google to delete that upload when the request ends.

What the provider does with your data is up to its own terms. Read them before you send anything private, such as an unreleased song. For Gemini, see the [Gemini API terms](https://ai.google.dev/gemini-api/terms).

## Where your key is kept

| How you use the app | Where the key is |
| --- | --- |
| Installed on Windows or macOS | In the password store of your system: Windows Credential Manager or macOS Keychain |
| Installed on Linux, or no password store is available | In an encrypted file in the settings folder |
| Portable | In an encrypted file in the `data` folder |
| **Keep key** set to **Until the app closes** | In memory, until you close the app |

The key that opens the encrypted file is in the same folder. This hides your key from a quick look, not from someone who can copy the whole folder. **Do not share your portable folder after you add a key.**

The app does not write keys to its settings or logs, and it does not send them over an unprotected connection. The only exception is a server on your own computer.

To remove a key, choose the bin beside it in **Settings**. If you think someone has seen it, also delete it on your provider's website.

## What stays on your computer

- **Settings,** including your providers and export choices.
- **Logs,** with each start of the app and any errors. An error message can include file names or a reply from the provider. Read a log before you share it.
- **Cache,** with prepared audio and downloaded updates. You can clear it in **Settings**.

**Settings** also has buttons that open these folders.

## Keys from your system

This is for people who already keep API keys in environment variables. If no key is saved in the app, it looks for these:

| Provider | Names, in order |
| --- | --- |
| Google Gemini and custom Gemini | `GEMINI_API_KEY`, `GOOGLE_API_KEY`, `LYRICS_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY`, `LYRICS_API_KEY` |
| OpenAI and custom servers that work like OpenAI | `OPENAI_API_KEY`, `LYRICS_API_KEY` |
| Groq | `GROQ_API_KEY`, `LYRICS_API_KEY` |
