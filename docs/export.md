# Export

## Save your songs with lyrics

1. Choose **Export** at the top right.
2. Check the songs in the list. Songs with lyrics that you have not exported yet are selected. If you change the lyrics of an exported song, it is selected again.
3. Export, then choose a folder.

The app writes a copy of each song, with the lyrics inside, to that folder. Your original files do not change. The next time, the folder picker opens at the same place.

If a file with the same name is already there, the new copy gets a number, such as `Song-2.mp3`.

![The export panel beside the lyrics, with two songs selected](images/export-panel.png)

## Choose what to save

**Inside the song**
:   Lyrics are stored inside the song file. Many music players can show them. MP3, WAV and AIFF files get timed lyrics in the standard format for these files, as well as the text. Other formats get the timed text in their lyrics tag.

**`.lrc` file**
:   A small text file with the same name as the song. Choose this if your player does not read lyrics inside songs. It is off until you turn it on.

You can choose both. Players differ, so try one song before you export a whole collection.

## Change your original files

Choose **Edit originals in place** if you do not want copies. The app then adds the lyrics to the files you added and does not ask for a folder. It replaces lyrics already in the file, and an `.lrc` file of the same name beside it if you save those too.

Each song is written to a temporary file and checked before it replaces the original. To keep the old files as well, turn on the `.bak` backup. It covers the song and an `.lrc` file that is replaced.

If two songs in one export differ only in their ending, such as `Song.mp3` and `Song.flac`, the second `.lrc` file is named `Song.flac.lrc`.

## Name the copies

Copies keep the name of the original. To change that, edit the file name pattern. The preview shows the result as you type.

| Write | To get |
| --- | --- |
| `{filename}` | The original file name |
| `{title}` | The song title |
| `{artist}` | The artist |
| `{album}` | The album |

For example, `{artist} - {title}` gives `Aria North - Paper Boats.mp3`. The file ending is added for you.
