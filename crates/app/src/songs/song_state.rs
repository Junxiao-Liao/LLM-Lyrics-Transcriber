use lyrics_core::song_queue::{SongQueueItem, SongQueueStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SongPresentationState {
    Waiting,
    Working,
    LyricsReady,
    Exported,
    Failed,
}

pub(crate) fn song_presentation_state(song: &SongQueueItem) -> SongPresentationState {
    match &song.status {
        SongQueueStatus::PreparingAudio
        | SongQueueStatus::WaitingForModel
        | SongQueueStatus::Thinking
        | SongQueueStatus::StreamingLyrics
        | SongQueueStatus::RefiningLyrics
        | SongQueueStatus::Exporting => SongPresentationState::Working,
        SongQueueStatus::Exported => SongPresentationState::Exported,
        SongQueueStatus::Failed(_) => SongPresentationState::Failed,
        SongQueueStatus::ReadyForReview => SongPresentationState::LyricsReady,
        SongQueueStatus::Queued | SongQueueStatus::Cancelled => {
            if song.editable_lyrics().is_some() {
                SongPresentationState::LyricsReady
            } else {
                SongPresentationState::Waiting
            }
        }
    }
}

pub(crate) fn song_title(song: &SongQueueItem) -> String {
    non_blank(song.metadata.title.as_deref()).unwrap_or_else(|| song_file_stem(song))
}

pub(crate) fn song_artist(song: &SongQueueItem) -> Option<String> {
    non_blank(song.metadata.artist.as_deref())
}

pub(crate) fn song_file_stem(song: &SongQueueItem) -> String {
    song.source_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(&song.file_name)
        .to_string()
}

fn non_blank(text: Option<&str>) -> Option<String> {
    text.map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned)
}
