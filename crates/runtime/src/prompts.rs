use lyrics_core::refinement::{LyricRefinementTurn, RefinementRole};
use lyrics_core::song_metadata::SongMetadata;
use lyrics_core::song_queue::SongGenerationHints;
use lyrics_core::synced_lyrics::format_lrc;
use lyrics_core::synced_lyrics::SyncedLyrics;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkWindowContext {
    pub chunk_index: usize,
    pub total_chunks: usize,
    pub window_start_milliseconds: u64,
    pub window_duration_milliseconds: u64,
    pub prior_context_lines: Vec<String>,
}

pub fn transcription_system_prompt() -> String {
    [
        "Listen carefully to the attached audio track and transcribe every sung or spoken vocal line as canonical synchronized LRC.".to_string(),
        "Return only timestamped LRC lines in the form [mm:ss.xx]lyric line, one natural sung or spoken phrase per line, strictly chronological.".to_string(),
        "Do not output explanation, markdown, code fences, metadata, blank instrumental placeholder lines, or translation.".to_string(),
        "When an explicit output language or script requirement is given in the user prompt, strictly obey it for that language while keeping naturally code-switched words from other languages in their native scripts.".to_string(),
        "When no output language or script requirement is given, transcribe in the original sung language and script without translating.".to_string(),
        "Treat track metadata and reference lyrics as reference material only; never let their script, wording, or formatting override explicit output requirements or what is actually sung in the audio.".to_string(),
        "Align each timestamp to when each sung or spoken vocal phrase actually begins in the audio rather than spacing lines evenly, preserve chorus repetitions with their own timestamps, skip purely instrumental intros, outros, solos, silence, and other non-lyric audio, and never invent lyrics.".to_string(),
    ]
    .join("\n")
}

pub fn transcription_user_prompt(
    duration_milliseconds: Option<u64>,
    hints: Option<&SongGenerationHints>,
    metadata: Option<&SongMetadata>,
    chunk_window: Option<&ChunkWindowContext>,
) -> String {
    [
        "Transcribe the attached audio according to the system instructions and return only the synchronized LRC.".to_string(),
        separated_transcription_sections(duration_milliseconds, hints, metadata, chunk_window),
    ]
    .into_iter()
    .filter(|part| !part.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n\n")
}

pub fn transcription_prompt(
    duration_milliseconds: Option<u64>,
    hints: Option<&SongGenerationHints>,
    metadata: Option<&SongMetadata>,
    chunk_window: Option<&ChunkWindowContext>,
) -> String {
    [
        transcription_system_prompt(),
        separated_transcription_sections(duration_milliseconds, hints, metadata, chunk_window),
    ]
    .into_iter()
    .filter(|part| !part.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n\n")
}

fn separated_transcription_sections(
    duration_milliseconds: Option<u64>,
    hints: Option<&SongGenerationHints>,
    metadata: Option<&SongMetadata>,
    chunk_window: Option<&ChunkWindowContext>,
) -> String {
    [
        output_requirements_section(duration_milliseconds, hints, chunk_window),
        reference_material_section(hints, metadata, chunk_window),
        final_output_check_section(hints),
    ]
    .into_iter()
    .filter(|part| !part.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n\n")
}

fn output_requirements_section(
    duration_milliseconds: Option<u64>,
    hints: Option<&SongGenerationHints>,
    chunk_window: Option<&ChunkWindowContext>,
) -> String {
    let mut requirements = Vec::new();
    if let Some(chunk_window) = chunk_window {
        requirements.push(format!(
            "Window {}/{}: this request contains one clip from a longer track.",
            chunk_window.chunk_index + 1,
            chunk_window.total_chunks
        ));
        requirements.push(format!(
            "Emit timestamps relative to the start of THIS audio clip, from [00:00.00] through {}; never emit absolute track timestamps. The runtime adds the exact segment start offset deterministically.",
            format_clock_timestamp(chunk_window.window_duration_milliseconds)
        ));
        requirements.push(
            "Transcribe only vocals actually audible inside this clip; return no timestamped lines if this clip is purely instrumental.".to_string(),
        );
    } else {
        requirements.push(duration_instruction(duration_milliseconds));
    }
    if let Some(hints) = hints {
        if let Some(language_requirement) = hints.language_hint.output_requirement_instruction() {
            requirements.push(language_requirement.to_string());
            if hints
                .reference_lyrics
                .as_deref()
                .is_some_and(|lyrics| !lyrics.trim().is_empty())
            {
                requirements.push(
                    "This output language and script requirement takes strict precedence over the script used in the reference lyrics below. Convert any reference wording into the required script when writing the output LRC.".to_string(),
                );
            }
            requirements.push(
                "Keep naturally code-switched foreign words and phrases in their native scripts unless they belong to the required language.".to_string(),
            );
        }
    }
    format!(
        "OUTPUT REQUIREMENTS (MUST FOLLOW):\n{}",
        requirements
            .into_iter()
            .map(|requirement| format!("- {requirement}"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

fn reference_material_section(
    hints: Option<&SongGenerationHints>,
    metadata: Option<&SongMetadata>,
    chunk_window: Option<&ChunkWindowContext>,
) -> String {
    let mut sections = Vec::new();
    if let Some(hints) = hints {
        if hints.include_track_metadata {
            if let Some(metadata_instruction) = metadata.and_then(track_metadata_instruction) {
                sections.push(metadata_instruction);
            }
        }
    }
    if let Some(chunk_window) = chunk_window {
        if !chunk_window.prior_context_lines.is_empty() {
            sections.push(format!(
                "PRIOR LYRIC WORDS — ALREADY TRANSCRIBED (REFERENCE ONLY):\n{}",
                chunk_window.prior_context_lines.join("\n")
            ));
        }
    }
    if let Some(reference_lyrics) = hints
        .and_then(|hints| hints.reference_lyrics.as_deref())
        .map(str::trim)
        .filter(|lyrics| !lyrics.is_empty())
    {
        sections.push(format!(
            "The following text is full-song reference lyrics only. Use it to help recognize sung words, preserve its natural phrase spacing when it matches what is sung, and align each [mm:ss.xx] timestamp to the actual vocal onset in the audio; when transcribing a chunked clip, match only the lines actually sung inside that clip. Trust the audio for repeated choruses, omitted lines, or differing words, skip non-lyric background audio or noise, and follow OUTPUT REQUIREMENTS above for the required output script.\n--- BEGIN REFERENCE LYRICS ---\n{reference_lyrics}\n--- END REFERENCE LYRICS ---"
        ));
    }
    if sections.is_empty() {
        return String::new();
    }
    format!(
        "REFERENCE MATERIAL (REFERENCE ONLY — NOT OUTPUT FORMATTING RULES):\n{}",
        sections.join("\n\n")
    )
}

fn final_output_check_section(hints: Option<&SongGenerationHints>) -> String {
    let Some(hints) = hints else {
        return String::new();
    };
    let has_reference_lyrics = hints
        .reference_lyrics
        .as_deref()
        .is_some_and(|lyrics| !lyrics.trim().is_empty());
    let language_requirement = hints.language_hint.output_requirement_instruction();
    if language_requirement.is_none() && !has_reference_lyrics {
        return String::new();
    }
    let mut checks = vec![
        "Return only [mm:ss.xx]lyric lines; do not output prose, explanations, markdown, code fences, metadata, or blank placeholder lines.".to_string(),
        "Align each timestamp to the actual vocal onset rather than uniform spacing, and preserve natural phrase spacing within each lyric line.".to_string(),
    ];
    if let Some(language_requirement) = language_requirement {
        let reference_scope = if has_reference_lyrics {
            ", including any wording taken from reference lyrics,"
        } else {
            ""
        };
        checks.push(format!(
            "Language requirement: {language_requirement} Convert every word and character{reference_scope} into the required standard script consistently, with no leftover mixed or nonstandard variant characters."
        ));
    }
    format!(
        "FINAL CHECK (MUST FOLLOW):\n{}",
        checks
            .into_iter()
            .map(|check| format!("- {check}"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

fn track_metadata_instruction(metadata: &SongMetadata) -> Option<String> {
    let details = [
        metadata
            .title
            .as_deref()
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .map(|title| format!("title={title}")),
        metadata
            .artist
            .as_deref()
            .map(str::trim)
            .filter(|artist| !artist.is_empty())
            .map(|artist| format!("artist={artist}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    (!details.is_empty()).then(|| {
        format!(
            "Track metadata context (reference material only; trust the audio if they differ): {}.",
            details.join(", ")
        )
    })
}

fn duration_instruction(duration_milliseconds: Option<u64>) -> String {
    duration_milliseconds
        .map(|duration| {
            let total_seconds = duration.div_ceil(1_000);
            format!(
                "The audio duration is {:02}:{:02}; never emit timestamps beyond that duration.",
                total_seconds / 60,
                total_seconds % 60
            )
        })
        .unwrap_or_else(|| "Never emit timestamps beyond the actual audio duration.".to_string())
}

fn format_clock_timestamp(milliseconds: u64) -> String {
    let total_centiseconds = (milliseconds + 5) / 10;
    let minutes = total_centiseconds / 6000;
    let seconds = (total_centiseconds % 6000) / 100;
    let centiseconds = total_centiseconds % 100;
    format!("{minutes:02}:{seconds:02}.{centiseconds:02}")
}

pub fn refinement_prompt(
    lyrics: &SyncedLyrics,
    critique: &str,
    refinement_history: &[LyricRefinementTurn],
    duration_milliseconds: Option<u64>,
    hints: Option<&SongGenerationHints>,
    metadata: Option<&SongMetadata>,
) -> String {
    format!(
        "{}\n\n{}",
        transcription_system_prompt(),
        refinement_user_prompt(
            lyrics,
            critique,
            refinement_history,
            duration_milliseconds,
            hints,
            metadata
        )
    )
}

pub fn refinement_user_prompt(
    lyrics: &SyncedLyrics,
    critique: &str,
    refinement_history: &[LyricRefinementTurn],
    duration_milliseconds: Option<u64>,
    hints: Option<&SongGenerationHints>,
    metadata: Option<&SongMetadata>,
) -> String {
    let current_lrc = format_lrc(lyrics, None);
    let history = if refinement_history.is_empty() {
        "No prior refinement history.".to_string()
    } else {
        refinement_history
            .iter()
            .enumerate()
            .map(|(index, turn)| {
                let role = match turn.role {
                    RefinementRole::User => "User",
                    RefinementRole::Assistant => "Assistant",
                };
                format!("{}. {}: {}", index + 1, role, turn.message)
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let separated_sections =
        separated_transcription_sections(duration_milliseconds, hints, metadata, None);
    format!(
        "Current canonical LRC, including all manual edits:\n{}\n\nPrior refinement history:\n{}\n\nNew user critique:\n{}\n\n{}\n\nReturn the complete revised LRC only. Preserve unaffected lines, apply the requested corrections, obey OUTPUT REQUIREMENTS, treat REFERENCE MATERIAL as reference only, and do not explain changes.",
        current_lrc,
        history,
        critique.trim(),
        separated_sections
    )
}
