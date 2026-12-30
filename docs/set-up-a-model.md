# Set up a model

The app needs an AI model that can listen to audio. You connect it once, with an API key. A key is like a password that lets the app use your account with the provider.

**We recommend the latest Gemini.** It listens to the song directly, handles long songs, and can improve lyrics when you ask.

## Connect Gemini

The app shows these steps the first time you open it.

1. Choose **Google Gemini**, the provider marked with a star.
2. Open [Google AI Studio](https://aistudio.google.com/apikey), sign in, and create an API key.
3. Copy the key and paste it into the app.
4. Pick the latest Gemini from the list of models.
5. Wait for the test. When it passes, you can [add your first song](transcribe.md).

You can skip this and come back later from **Settings**, the gear at the bottom left.

!!! warning "Keep your key private"

    Anyone who has your key can use your account. Do not share it or show it in screenshots.

## Use another provider

| Provider | What it is good for | Get a key |
| --- | --- | --- |
| Google Gemini | Our recommendation | [Google AI Studio](https://aistudio.google.com/apikey) |
| OpenRouter | Many models with one key, including Gemini | [OpenRouter keys](https://openrouter.ai/settings/keys) |
| OpenAI Audio Chat | OpenAI models that listen and can refine lyrics | [OpenAI keys](https://platform.openai.com/api-keys) |
| OpenAI Transcription | Whisper speech to text | [OpenAI keys](https://platform.openai.com/api-keys) |
| Groq Whisper | Whisper speech to text | [Groq keys](https://console.groq.com/keys) |
| Custom | Your own server, or another service that works like OpenAI or Gemini | From that service |

Whisper models write lyrics once. They cannot [refine them with AI](edit-and-sync.md#ask-ai-to-refine) afterwards.

## What it costs

Your provider sets the price and sends the bill. The app adds nothing.

With OpenRouter, the model list shows prices for one million tokens. Tokens are the small pieces a model reads and writes. Google does not include prices in its list, so see [Gemini pricing](https://ai.google.dev/gemini-api/docs/pricing).

Start with one song and look at your provider's usage page before you run a large batch.

## Thinking effort

Some models can think longer before they answer. This may help with difficult songs, but it takes more time and can cost more.

The setting appears only when the app knows that your model supports it. **Model default** is a good place to start.

## Custom servers

Choose the custom option that matches your server, then enter its base URL and model. Web addresses must use `https://`. A server on your own computer can use `http://`, and may not need a key.
