use anyhow::{bail, Context, Result};
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::id3::v2::{
    BinaryFrame, Frame, FrameId, Id3v2Tag, SyncTextContentType, SynchronizedTextFrame,
    TimestampFormat,
};
use lofty::probe::Probe;
use lofty::tag::{ItemKey, Tag, TagExt, TagType};
use lofty::TextEncoding;
use lyrics_core::output_file_naming::render_output_file_stem;
use lyrics_core::song_metadata::{AudioFileFormat, SongMetadata};
use lyrics_core::song_queue::{AudioEmbeddingTarget, ExportPreferences};
use lyrics_core::synced_lyrics::{format_lrc, SyncedLyrics};
use lyrics_storage::atomic_file::{
    replace_file_atomically, temporary_neighbor_path, write_bytes_atomically,
};
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct LyricExportResult {
    pub embedded_audio_path: Option<PathBuf>,
    pub backup_path: Option<PathBuf>,
    pub lrc_path: Option<PathBuf>,
    pub lrc_backup_path: Option<PathBuf>,
}

pub fn export_song_lyrics(
    source_path: &Path,
    metadata: &SongMetadata,
    lyrics: &SyncedLyrics,
    preferences: &ExportPreferences,
    lrc_paths_of_other_songs: &[PathBuf],
) -> Result<LyricExportResult> {
    preferences
        .validate()
        .map_err(|message| anyhow::anyhow!(message))?;
    if lyrics.lines.is_empty() {
        bail!("cannot export an empty lyric set");
    }
    let targets =
        lyric_export_targets(source_path, metadata, preferences, lrc_paths_of_other_songs)?;
    let back_up_replaced_file = |path: Option<&PathBuf>| {
        path.filter(|path| {
            preferences.audio_embedding_target == AudioEmbeddingTarget::EmbedInPlace
                && preferences.create_backup_before_in_place_edit
                && path.exists()
        })
        .map(|path| create_backup(path))
        .transpose()
    };
    let backup_path = back_up_replaced_file(targets.audio_path.as_ref())?;
    let lrc_backup_path = back_up_replaced_file(targets.lrc_path.as_ref())?;
    if let Some(audio_path) = &targets.audio_path {
        embed_into_audio_target(source_path, &path_behind_link(audio_path)?, lyrics)?;
    }
    if let Some(lrc_path) = &targets.lrc_path {
        write_bytes_atomically(lrc_path, format_lrc(lyrics, None).as_bytes())?;
    }
    Ok(LyricExportResult {
        embedded_audio_path: targets.audio_path,
        backup_path,
        lrc_path: targets.lrc_path,
        lrc_backup_path,
    })
}

fn path_behind_link(path: &Path) -> Result<PathBuf> {
    if path.is_symlink() {
        path.canonicalize()
            .with_context(|| format!("failed to follow the link {}", path.display()))
    } else {
        Ok(path.to_path_buf())
    }
}

struct LyricExportTargets {
    audio_path: Option<PathBuf>,
    lrc_path: Option<PathBuf>,
}

fn lyric_export_targets(
    source_path: &Path,
    metadata: &SongMetadata,
    preferences: &ExportPreferences,
    lrc_paths_of_other_songs: &[PathBuf],
) -> Result<LyricExportTargets> {
    match preferences.audio_embedding_target {
        AudioEmbeddingTarget::EmbedInPlace => Ok(LyricExportTargets {
            audio_path: preferences
                .embed_into_audio
                .then(|| source_path.to_path_buf()),
            lrc_path: preferences
                .write_lrc_files
                .then(|| lrc_path_beside_song(source_path, lrc_paths_of_other_songs)),
        }),
        AudioEmbeddingTarget::WriteCopyToDirectory => {
            let directory = preferences
                .output_directory
                .as_ref()
                .context("no output directory configured")?;
            std::fs::create_dir_all(directory).with_context(|| {
                format!("failed to create output directory {}", directory.display())
            })?;
            let audio_extension = preferences.embed_into_audio.then(|| {
                source_path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .unwrap_or_default()
            });
            let lrc_extension = preferences.write_lrc_files.then_some("lrc");
            let stem = unused_output_file_stem(
                directory,
                &render_output_file_stem(
                    &preferences.output_file_name_pattern,
                    metadata,
                    source_path,
                ),
                &[audio_extension, lrc_extension]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>(),
            );
            let output_path = |extension| directory.join(format!("{stem}.{extension}"));
            Ok(LyricExportTargets {
                audio_path: audio_extension.map(output_path),
                lrc_path: lrc_extension.map(output_path),
            })
        }
    }
}

fn lrc_path_beside_song(source_path: &Path, lrc_paths_of_other_songs: &[PathBuf]) -> PathBuf {
    let same_name = source_path.with_extension("lrc");
    let name_is_taken = lrc_paths_of_other_songs
        .iter()
        .any(|path| path.as_os_str().eq_ignore_ascii_case(same_name.as_os_str()));
    if !name_is_taken {
        return same_name;
    }
    let mut full_name = source_path.as_os_str().to_os_string();
    full_name.push(".lrc");
    PathBuf::from(full_name)
}

fn unused_output_file_stem(directory: &Path, stem: &str, extensions: &[&str]) -> String {
    let is_unused = |candidate: &String| {
        extensions.iter().all(|extension| {
            directory
                .join(format!("{candidate}.{extension}"))
                .symlink_metadata()
                .is_err()
        })
    };
    std::iter::once(stem.to_string())
        .chain((2..=9999).map(|index| format!("{stem}-{index}")))
        .find(is_unused)
        .unwrap_or_else(|| format!("{stem}-{}", Uuid::new_v4()))
}

fn embed_into_audio_target(
    source_path: &Path,
    target_path: &Path,
    lyrics: &SyncedLyrics,
) -> Result<()> {
    if !AudioFileFormat::from_path(source_path).supports_tag_embedding() {
        bail!(
            "{} does not support standard embedded lyric tags",
            source_path.display()
        );
    }
    let temporary_path = temporary_neighbor_path(target_path, "lyrics");
    let result = (|| -> Result<()> {
        std::fs::copy(source_path, &temporary_path).with_context(|| {
            format!(
                "failed to copy {} to staging file {}",
                source_path.display(),
                temporary_path.display()
            )
        })?;
        write_lyrics_to_file(&temporary_path, source_path, lyrics)?;
        crate::audio_integrity::verify_embedding_integrity(source_path, &temporary_path, lyrics)?;
        replace_file_atomically(&temporary_path, target_path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary_path);
    }
    result
}

fn write_lyrics_to_file(
    staged_path: &Path,
    source_path: &Path,
    lyrics: &SyncedLyrics,
) -> Result<()> {
    let mut tagged_file = Probe::open(staged_path)
        .with_context(|| format!("failed to open staged audio {}", staged_path.display()))?
        .guess_file_type()
        .context("failed to detect staged audio file type")?
        .read()
        .context("failed to parse staged audio")?;
    let primary_tag_type = tagged_file.primary_tag_type();
    if tagged_file.primary_tag().is_none() {
        tagged_file.insert_tag(Tag::new(primary_tag_type));
    }
    let embedded_lyrics_text = format_lrc(lyrics, None);
    {
        let tag = tagged_file
            .primary_tag_mut()
            .context("audio file does not expose a primary writable tag")?;
        let plain_lyrics_key = if matches!(primary_tag_type, TagType::Id3v2) {
            ItemKey::UnsyncLyrics
        } else {
            ItemKey::Lyrics
        };
        tag.remove_key(ItemKey::Lyrics);
        tag.remove_key(ItemKey::UnsyncLyrics);
        if !tag.insert_text(plain_lyrics_key, embedded_lyrics_text.clone()) {
            bail!("audio container does not support a plain lyrics tag");
        }
    }
    if matches!(primary_tag_type, TagType::Id3v2) {
        let tag = tagged_file
            .primary_tag()
            .context("missing ID3v2 tag after preparation")?
            .clone();
        let mut id3 = Id3v2Tag::from(tag);
        let synchronized_frame = synchronized_text_frame(lyrics)?;
        let sylt_id = FrameId::Valid(Cow::Borrowed("SYLT"));
        let _ = id3.remove(&sylt_id).collect::<Vec<_>>();
        id3.insert(Frame::Binary(BinaryFrame::new(
            sylt_id,
            synchronized_frame.as_bytes(WriteOptions::default())?,
        )));
        id3.save_to_path(staged_path, WriteOptions::default())
            .with_context(|| {
                format!("failed to write ID3v2 lyrics to {}", staged_path.display())
            })?;
    } else {
        tagged_file
            .save_to_path(staged_path, WriteOptions::default())
            .with_context(|| format!("failed to write lyrics to {}", staged_path.display()))?;
    }
    if AudioFileFormat::from_path(source_path) == AudioFileFormat::Unsupported {
        bail!("unsupported audio container");
    }
    Ok(())
}

fn synchronized_text_frame(lyrics: &SyncedLyrics) -> Result<SynchronizedTextFrame<'static>> {
    let mut lines = lyrics.lines.clone();
    lines.sort_by_key(|line| line.start_milliseconds);
    let content = lines
        .into_iter()
        .map(|line| {
            (
                u32::try_from(line.start_milliseconds).unwrap_or(u32::MAX),
                line.text.trim().to_string(),
            )
        })
        .collect::<Vec<_>>();
    Ok(SynchronizedTextFrame::new(
        TextEncoding::UTF8,
        *b"und",
        TimestampFormat::MS,
        SyncTextContentType::Lyrics,
        None,
        content,
    ))
}

fn create_backup(source_path: &Path) -> Result<PathBuf> {
    let file_name = source_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("audio");
    let mut backup_path = source_path.with_file_name(format!("{file_name}.bak"));
    if backup_path.exists() {
        backup_path = source_path.with_file_name(format!("{file_name}.{}.bak", Uuid::new_v4()));
    }
    std::fs::copy(source_path, &backup_path).with_context(|| {
        format!(
            "failed to create backup {} from {}",
            backup_path.display(),
            source_path.display()
        )
    })?;
    Ok(backup_path)
}
