use lyrics_core::song_queue::{GenerationTranscriptBlock, GenerationTranscriptBlockKind};

const TRANSCRIPT_BLOCK_TARGET_BYTES: usize = 16 * 1024;

pub(super) fn append_transcript_chunk(
    transcript: &mut Vec<GenerationTranscriptBlock>,
    chunk: GenerationTranscriptBlock,
) {
    match transcript.last_mut() {
        Some(last)
            if last.clip_index == chunk.clip_index
                && last.kind == chunk.kind
                && last.reasoning_summary == chunk.reasoning_summary
                && last.text.len() + chunk.text.len() <= TRANSCRIPT_BLOCK_TARGET_BYTES =>
        {
            last.text.push_str(&chunk.text)
        }
        _ => transcript.push(chunk),
    }
}

pub(crate) fn reasoning_text(transcript: &[GenerationTranscriptBlock]) -> Vec<&str> {
    texts_of_kind(transcript, |kind| {
        kind == GenerationTranscriptBlockKind::ProviderReasoning
    })
}

pub(crate) fn answer_text(transcript: &[GenerationTranscriptBlock]) -> Vec<&str> {
    texts_of_kind(transcript, |kind| {
        kind != GenerationTranscriptBlockKind::ProviderReasoning
    })
}

fn texts_of_kind(
    transcript: &[GenerationTranscriptBlock],
    matches_kind: impl Fn(GenerationTranscriptBlockKind) -> bool,
) -> Vec<&str> {
    transcript
        .iter()
        .filter(|block| matches_kind(block.kind))
        .map(|block| block.text.as_str())
        .filter(|text| !text.trim().is_empty())
        .collect()
}
