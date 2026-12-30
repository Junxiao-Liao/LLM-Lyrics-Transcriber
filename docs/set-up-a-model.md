# Set up a model

The app needs an AI model that can listen to audio. You connect it once, with an API key. A key is like a password that lets the app use your account with the provider.

**We recommend the latest Gemini.** It listens to the song directly, handles long songs, and can improve lyrics when you ask.

## Connect Gemini

The app shows these steps the first time you open it.

1. Choose **Google Gemini**, the provider marked with a star.
2. Choose **Get a key** to open [Google AI Studio](https://aistudio.google.com/apikey). Sign in and create an API key.
3. Copy the key, paste it into the app and press ++enter++.
4. Pick a model with a star. Stars mark the latest Gemini, at the top of the list.
5. Wait for the test. When it passes, you can [add your first song](transcribe.md).

You can choose **Skip** and come back later. To change anything, open **Settings** with the gear at the bottom left. Changes are saved as you make them.

![The settings screen, with OpenRouter chosen, the price of the model and its thinking effort](images/settings.png)

!!! warning "Keep your key private"

    Anyone who has your key can use your account. Do not share it or show it in screenshots.

## Use another provider

| Provider | What it is good for | Get a key |
| --- | --- | --- |
| Google Gemini | Our recommendation | [Google AI Studio](https://aistudio.google.com/apikey) |
| OpenRouter | Many models with one key, including Gemini | [OpenRouter keys](https://openrouter.ai/settings/keys) |
| OpenAI, **Audio chat** | OpenAI models that listen and can refine lyrics | [OpenAI keys](https://platform.openai.com/api-keys) |
| OpenAI, **Whisper** | Whisper speech to text | [OpenAI keys](https://platform.openai.com/api-keys) |
| Groq | Whisper speech to text | [Groq keys](https://console.groq.com/keys) |
| Custom | Your own server, or another service that works like OpenAI or Gemini | From that service |

Whisper models write lyrics once. They cannot [refine them with AI](edit-and-sync.md#ask-ai-to-refine) afterwards.

## What it costs

Your provider sets the price and sends the bill. The app adds nothing.

With OpenRouter, the model list shows prices for one million tokens. Tokens are the small pieces a model reads and writes. Google, OpenAI and Groq do not include prices in their lists, so choose **Prices** to open their price page.

Start with one song and look at your provider's usage page before you run a large batch.

## Thinking effort

Some models can think longer before they answer. This may help with difficult songs, but it takes more time and can cost more.

Choose a bar in **Settings**: a taller bar means more thinking. The bars appear only when the app knows that your model supports them. **Model default** is a good place to start, and the arrow beside the bars brings it back.

## Custom servers

Choose **Custom**, then **Audio chat**, **Whisper** or **Gemini** to match how your server works. Enter its address under **Server** and pick or type a model. Web addresses must use `https://`. A server on your own computer can use `http://`, and may not need a key.
