mod removal;
mod sidebar_view;
mod song_import;
mod song_state;

pub(crate) use removal::RemovedSongs;
pub(crate) use sidebar_view::sidebar_width;
pub(crate) use song_import::AudioPathScan;
pub(crate) use song_state::{
    song_artist, song_file_stem, song_presentation_state, song_title, SongPresentationState,
};

use crate::application::LyricsTranscriberApp;
use gpui::{point, px, Context};
use lyrics_core::song_queue::SongQueueItem;
use uuid::Uuid;

impl LyricsTranscriberApp {
    pub(crate) fn song(&self, song_id: Uuid) -> Option<&SongQueueItem> {
        self.songs.iter().find(|song| song.id == song_id)
    }

    pub(crate) fn song_mut(&mut self, song_id: Uuid) -> Option<&mut SongQueueItem> {
        self.songs.iter_mut().find(|song| song.id == song_id)
    }

    pub(crate) fn selected_song(&self) -> Option<&SongQueueItem> {
        self.selected_song_id.and_then(|id| self.song(id))
    }

    pub(crate) fn selected_song_mut(&mut self) -> Option<&mut SongQueueItem> {
        self.selected_song_id.and_then(|id| self.song_mut(id))
    }

    pub(crate) fn select_song(&mut self, song_id: Uuid, cx: &mut Context<Self>) {
        if self.selected_song_id == Some(song_id) {
            return;
        }
        self.commit_lyric_line_edit(cx);
        self.selected_song_id = Some(song_id);
        self.selected_line_index = None;
        self.tap_to_sync_active = false;
        self.open_menu = None;
        self.last_followed_line = None;
        self.lyrics_scroll_handle
            .set_offset(point(px(0.0), px(0.0)));
        self.load_song_for_playback(song_id);
        self.sync_reference_lyrics_text(cx);
        cx.notify();
    }
}
