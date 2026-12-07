//! Fragmentación de texto respetando límites de caracteres UTF-8 y palabras.

pub const DEFAULT_CHUNK_CHARS: usize = 800;
pub const DEFAULT_OVERLAP_CHARS: usize = 120;

/// Divide el texto de una página en fragmentos de aproximadamente `max_chars` caracteres
/// con un solapamiento de `overlap_chars`, respetando siempre límites UTF-8 y cortes de palabra.
pub fn split_into_chunks(text: &str, max_chars: usize, overlap_chars: usize) -> Vec<String> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let trimmed = normalized.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let effective_max = max_chars.max(64);
    let effective_overlap = overlap_chars.min(effective_max / 2);

    let chars: Vec<char> = trimmed.chars().collect();
    let total_len = chars.len();

    if total_len <= effective_max {
        return vec![trimmed.to_string()];
    }

    let mut chunks = Vec::new();
    let mut start = 0;

    while start < total_len {
        let hard_end = (start + effective_max).min(total_len);

        let end = if hard_end == total_len {
            total_len
        } else {
            find_clean_break(&chars, start, hard_end)
        };

        let slice: String = chars[start..end].iter().collect();
        let clean_chunk = slice.trim();
        if !clean_chunk.is_empty() {
            chunks.push(clean_chunk.to_string());
        }

        if end >= total_len {
            break;
        }

        let raw_next_start = end.saturating_sub(effective_overlap);
        let mut next_start = if raw_next_start <= start {
            start + 1
        } else {
            align_to_word_start(&chars, raw_next_start, end)
        };

        if next_start <= start {
            next_start = end;
        }
        start = next_start;
    }

    chunks
}

fn find_clean_break(chars: &[char], start: usize, hard_end: usize) -> usize {
    let min_search = start + (hard_end - start) / 2;

    // Priorizar saltos de párrafo/línea en la segunda mitad de la ventana.
    for idx in (min_search..hard_end).rev() {
        if chars[idx] == '\n' {
            return idx + 1;
        }
    }

    // Si no hay salto de línea, cortar en el último espacio en blanco disponible.
    for idx in (min_search..hard_end).rev() {
        if chars[idx].is_whitespace() {
            return idx + 1;
        }
    }

    hard_end
}

fn align_to_word_start(chars: &[char], candidate: usize, limit: usize) -> usize {
    if candidate == 0 || chars[candidate - 1].is_whitespace() {
        return skip_whitespace(chars, candidate, limit);
    }

    let mut idx = candidate;
    while idx < limit && !chars[idx].is_whitespace() {
        idx += 1;
    }
    let aligned = skip_whitespace(chars, idx, limit);
    if aligned < limit { aligned } else { candidate }
}

fn skip_whitespace(chars: &[char], mut idx: usize, limit: usize) -> usize {
    while idx < limit && chars[idx].is_whitespace() {
        idx += 1;
    }
    idx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_spanish_utf8_text_with_overlap_without_panicking() {
        let sentence = "La potabilización térmica mediante ebullición continua elimina patógenos críticos en situaciones de supervivencia. ";
        let long_text = sentence.repeat(18);

        let chunks = split_into_chunks(&long_text, 800, 120);
        assert!(chunks.len() >= 3);
        for chunk in &chunks {
            assert!(chunk.chars().count() <= 800);
            assert!(!chunk.is_empty());
        }
    }
}
