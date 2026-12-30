# Troubleshooting

## The connection test fails

- **The key is wrong:** copy it again from your provider, with no spaces, and check that you chose the same provider in the app.
- **No credit or too many requests:** look at the usage page of your provider. A free plan can have low limits. The app tries again a few times, then stops.
- **The model cannot listen:** pick one from the list in the app. With a custom server, check that the model accepts audio.
- **No connection:** check your internet, and any VPN or company network.

## No models in the list

The list comes from your provider, so it needs a working key and connection. For a custom server, also check the address under **Server**. If you know the ID of the model, you can type it in the search field.

OpenRouter models that only work in delayed batches are left out, because the app needs the answer right away.

## A song fails

Select the song to see the reason, then try again.

- **It takes too long:** choose **Change timeout** in the message, or open **Advanced** in **Settings**, and raise the timeout. You can set up to 3600 seconds.
- **The song is too large:** use Gemini, which accepts larger uploads.
- **It has no lyrics:** some models return nothing for instrumental music, or refuse some songs. Try another model.

## A song cannot be exported

- **The folder or file cannot be changed:** choose a folder that you can write to, or close other apps that use the song.
- **The disk is full:** free some space or choose another disk.

## The words are wrong

Choose the language yourself, or add [reference lyrics](transcribe.md#get-better-lyrics), and generate again. For a few mistakes, [fix the lines](edit-and-sync.md#fix-the-words) instead.

## The times are wrong

- All lines are off by the same amount: [move all lines](edit-and-sync.md#fix-the-time-of-a-line) at once.
- Times drift further as the song plays: change the [timing option](transcribe.md#get-better-lyrics) and generate again.
- A few lines are off: [tap along](edit-and-sync.md#tap-along-with-the-song).

## Opus files

You can add Opus files and save lyrics into them, but the app cannot play them. Most models cannot transcribe them here either; Whisper on OpenAI or Groq can, up to 24 MB. For everything else, convert the song to MP3, M4A or FLAC first.

## My music player shows no lyrics

Players support different kinds of lyrics. Export an `.lrc` file as well and keep it in the same folder, with the same name as the song. If the player still shows the old version, let it scan your library again.

## macOS says the app is damaged

This can happen because the app is not signed yet. Delete it, download it again from the [release page](https://github.com/Junxiao-Liao/LLM-Lyrics-Transcriber/releases/latest), and follow the [install steps](install.md#choose-your-download). If you see the message again, please [report it](https://github.com/Junxiao-Liao/LLM-Lyrics-Transcriber/issues) with your macOS version.

## macOS asks about a saved key

After you move from an older version, macOS may ask if the new app can use a key saved by the old one. Allow it, or say no and enter your key again.

## My settings or key are gone

- **Portable version:** did you copy the [`data` folder](install.md#move-from-an-older-version) from the old folder?
- **Key kept until the app closes:** choose **On this computer** under **Advanced** in **Settings** to keep it.
- **Linux, after a restart of the computer:** older versions kept the key in a store that Linux empties. Enter it once more and it stays.
- **Damaged or unreadable settings file:** the app starts with fresh settings and keeps the old file in the settings folder, with `corrupt` in its name.

## Still stuck?

[Open an issue on GitHub](https://github.com/Junxiao-Liao/LLM-Lyrics-Transcriber/issues). Say which system, app version, provider and model you use, and what the error says. Never include your API key.
