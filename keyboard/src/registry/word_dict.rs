use super::bangla_phonetic::{
    bn_word_skeleton, latin_vowel_sig, latin_word_skeleton, phonetic_skeleton, score_bn_candidate,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// User-saved custom word entry persisted in `%APPDATA%\BornoBoard\state.json`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserDictEntry {
    pub latin: String,
    pub word: String,
}

/// Precomputed Avro phonetic pair so keystrokes never recompute `phonetic_skeleton`.
pub struct AvroEntry {
    pub latin: String,
    pub skel: String,
    pub word: String,
}

const EMBEDDED_BN_DICT_JSON: &str = include_str!("../../config/bangla_dict.json");
const EMBEDDED_BN_WORDS_TXT: &str = include_str!("../../config/bangla_words.txt");
const EMBEDDED_EN_WORDS_TXT: &str = include_str!("../../config/english_words.txt");
const MAX_USER_DICT: usize = 500;

/// Normalizes precomposed Bengali nukta letters (`ড়`/`ঢ়`/`য়`) to canonical Avro/BornoBoard forms.
pub fn normalize_bangla(input: &str) -> String {
    if !input.chars().any(|c| matches!(c, '\u{09DC}' | '\u{09DD}' | '\u{09DF}')) {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\u{09DC}' => out.push_str("\u{09A1}\u{09BC}"), // ড়
            '\u{09DD}' => out.push_str("\u{09A2}\u{09BC}"), // ঢ়
            '\u{09DF}' => out.push_str("\u{09AF}\u{09BC}"), // য়
            other => out.push(other),
        }
    }
    out
}

fn user_key(word: &str) -> String {
    if word.is_ascii() {
        word.to_lowercase()
    } else {
        normalize_bangla(word)
    }
}

fn build_first_char_index(words: &[String]) -> HashMap<char, Vec<u32>> {
    let mut index: HashMap<char, Vec<u32>> = HashMap::with_capacity(64);
    for (idx, word) in words.iter().enumerate() {
        if let Some(first) = word.chars().next() {
            index.entry(first).or_default().push(idx as u32);
        }
    }
    index
}

/// Optimized offline dictionary store combining:
/// - precomputed Avro phonetic pairs (`bangla_dict.json`, 793 entries)
/// - frequency-ordered Bangla vocabulary (`bangla_words.txt`, 34,093 words) with first-char index
/// - frequency-ordered English vocabulary (`english_words.txt`, 12,061 words) with first-char index
/// - user-saved custom words with O(1) `user_set` lookup and precomputed phonetic skeletons
fn prefix2_key(skel: &str) -> Option<u16> {
    let b = skel.as_bytes();
    if b.len() >= 2 { Some(((b[0] as u16) << 8) | (b[1] as u16)) } else { None }
}

pub struct WordDict {
    bangla_pairs: Vec<AvroEntry>,
    bangla_words: Vec<String>,
    bangla_index: HashMap<char, Vec<u32>>,
    bn_skel_exact: HashMap<String, Vec<u32>>,
    bn_skel_prefix2: HashMap<u16, Vec<u32>>,
    bangla_set: HashSet<String>,
    english_words: Vec<String>,
    english_index: HashMap<char, Vec<u32>>,
    english_set: HashSet<String>,
    user: Vec<AvroEntry>,
    user_set: HashSet<String>,
}

impl WordDict {
    pub fn load() -> Self {
        let raw_pairs: Vec<(String, String)> =
            serde_json::from_str(EMBEDDED_BN_DICT_JSON).unwrap_or_default();
        let bangla_pairs: Vec<AvroEntry> = raw_pairs
            .into_iter()
            .map(|(l, w)| {
                let latin = l.to_lowercase();
                let skel = phonetic_skeleton(&latin);
                AvroEntry { latin, skel, word: normalize_bangla(&w) }
            })
            .collect();

        let mut bangla_words = Vec::with_capacity(35_000);
        let mut bangla_set = HashSet::with_capacity(36_000);
        for line in EMBEDDED_BN_WORDS_TXT.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let norm = normalize_bangla(trimmed);
            if bangla_set.insert(norm.clone()) {
                bangla_words.push(norm);
            }
        }
        for pair in &bangla_pairs {
            bangla_set.insert(pair.word.clone());
        }
        let bangla_index = build_first_char_index(&bangla_words);
        let mut bn_skel_exact: HashMap<String, Vec<u32>> = HashMap::with_capacity(24_000);
        let mut bn_skel_prefix2: HashMap<u16, Vec<u32>> = HashMap::with_capacity(600);
        for (i, word) in bangla_words.iter().enumerate() {
            let sk = bn_word_skeleton(word);
            if sk.is_empty() {
                continue;
            }
            if let Some(p2) = prefix2_key(&sk) {
                bn_skel_prefix2.entry(p2).or_default().push(i as u32);
            }
            bn_skel_exact.entry(sk).or_default().push(i as u32);
        }

        let mut english_words = Vec::with_capacity(12_500);
        let mut english_set = HashSet::with_capacity(12_500);
        for line in EMBEDDED_EN_WORDS_TXT.lines() {
            let lower = line.trim().to_lowercase();
            if !lower.is_empty() && english_set.insert(lower.clone()) {
                english_words.push(lower);
            }
        }
        let english_index = build_first_char_index(&english_words);

        Self {
            bangla_pairs,
            bangla_words,
            bangla_index,
            bn_skel_exact,
            bn_skel_prefix2,
            bangla_set,
            english_words,
            english_index,
            english_set,
            user: Vec::new(),
            user_set: HashSet::new(),
        }
    }

    #[cfg(test)]
    pub fn bn_pair_len(&self) -> usize {
        self.bangla_pairs.len()
    }

    #[cfg(test)]
    pub fn bn_word_len(&self) -> usize {
        self.bangla_words.len()
    }

    #[cfg(test)]
    pub fn en_word_len(&self) -> usize {
        self.english_words.len()
    }

    pub fn restore_user(&mut self, mut entries: Vec<UserDictEntry>) {
        if entries.len() > MAX_USER_DICT {
            entries.truncate(MAX_USER_DICT);
        }
        self.user_set.clear();
        self.user = entries
            .into_iter()
            .map(|e| {
                let latin = e.latin.trim().to_lowercase();
                let word = if e.word.is_ascii() { e.word.trim().to_string() } else { normalize_bangla(e.word.trim()) };
                self.user_set.insert(user_key(&word));
                let skel = phonetic_skeleton(&latin);
                AvroEntry { latin, skel, word }
            })
            .collect();
    }

    pub fn export_user(&self) -> Vec<UserDictEntry> {
        self.user
            .iter()
            .map(|e| UserDictEntry { latin: e.latin.clone(), word: e.word.clone() })
            .collect()
    }

    pub fn iter_user(&self) -> impl Iterator<Item = &AvroEntry> {
        self.user.iter()
    }

    /// Iterates frequency-ordered Bangla words matching `prefix` using the first-char index.
    pub fn iter_bn_prefix<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        let bucket = prefix
            .chars()
            .next()
            .and_then(|c| self.bangla_index.get(&c))
            .map(|v| v.as_slice())
            .unwrap_or(&[]);
        bucket
            .iter()
            .map(move |&idx| self.bangla_words[idx as usize].as_str())
            .filter(move |w| w.starts_with(prefix))
    }

    /// Iterates frequency-ordered English words matching lowercased `prefix` using the first-char index.
    pub fn iter_en_prefix<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        let bucket = prefix
            .chars()
            .next()
            .and_then(|c| self.english_index.get(&c))
            .map(|v| v.as_slice())
            .unwrap_or(&[]);
        bucket
            .iter()
            .map(move |&idx| self.english_words[idx as usize].as_str())
            .filter(move |w| w.starts_with(prefix))
    }

    /// Iterates precomputed user entries followed by curated Avro phonetic pairs.
    pub fn iter_avro_entries(&self) -> impl Iterator<Item = &AvroEntry> {
        self.user.iter().chain(self.bangla_pairs.iter())
    }

    /// Returns smart phonetically-ranked Bangla words across the full 34k dictionary for Avro `latin`.
    pub fn ranked_bn_phonetic(&self, primary: &str, latin: &str, limit: usize) -> Vec<&str> {
        let sk = latin_word_skeleton(latin);
        if sk.is_empty() {
            return Vec::new();
        }
        let mut seen: HashSet<u32> = HashSet::with_capacity(64);
        let mut scored: Vec<(f32, u32)> = Vec::with_capacity(64);
        let lat_vowels = latin_vowel_sig(latin);

        if let Some(exact) = self.bn_skel_exact.get(&sk) {
            for &idx in exact.iter().take(28) {
                if seen.insert(idx) {
                    let s = score_bn_candidate(&self.bangla_words[idx as usize], idx as usize, primary, &lat_vowels, true);
                    scored.push((s, idx));
                }
            }
        }
        if sk.len() >= 2 {
            if let Some(p2) = prefix2_key(&sk).and_then(|k| self.bn_skel_prefix2.get(&k)) {
                for &idx in p2 {
                    if seen.contains(&idx) {
                        continue;
                    }
                    let word = &self.bangla_words[idx as usize];
                    let wsk = bn_word_skeleton(word);
                    if wsk.starts_with(&sk) && wsk.len() <= sk.len() + 2 {
                        seen.insert(idx);
                        let s = score_bn_candidate(word, idx as usize, primary, &lat_vowels, false);
                        scored.push((s, idx));
                        if scored.len() >= 96 {
                            break;
                        }
                    }
                }
            }
        }
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        scored.into_iter().take(limit).map(|(_, idx)| self.bangla_words[idx as usize].as_str()).collect()
    }

    /// True O(1) dictionary membership check across Bangla, English, and custom user words.
    pub fn contains(&self, word: &str) -> bool {
        let trimmed = word.trim();
        if trimmed.is_empty() {
            return true;
        }
        if trimmed.is_ascii() {
            let lower = trimmed.to_lowercase();
            return self.english_set.contains(&lower) || self.user_set.contains(&lower);
        }
        if !trimmed.chars().any(|c| matches!(c, '\u{09DC}' | '\u{09DD}' | '\u{09DF}')) {
            return self.bangla_set.contains(trimmed) || self.user_set.contains(trimmed);
        }
        let norm = normalize_bangla(trimmed);
        self.bangla_set.contains(&norm) || self.user_set.contains(&norm)
    }

    /// Adds a custom word (and optional Avro Latin key) to the user dictionary.
    pub fn add_user(&mut self, raw_latin: &str, raw_word: &str) -> bool {
        let word = if raw_word.is_ascii() {
            raw_word.trim().to_string()
        } else {
            normalize_bangla(raw_word.trim())
        };
        if word.chars().count() < 2 {
            return false;
        }
        let latin = raw_latin.trim().to_lowercase();
        let key = user_key(&word);
        let exists = self.user.iter().any(|e| {
            let same_word = if word.is_ascii() && e.word.is_ascii() {
                e.word.eq_ignore_ascii_case(&word)
            } else {
                e.word == word
            };
            same_word && (latin.is_empty() || e.latin == latin)
        });
        if exists {
            return false;
        }
        let skel = phonetic_skeleton(&latin);
        self.user_set.insert(key);
        self.user.push(AvroEntry { latin, skel, word });
        if self.user.len() > MAX_USER_DICT {
            let removed = self.user.remove(0);
            let removed_key = user_key(&removed.word);
            if !self.user.iter().any(|e| user_key(&e.word) == removed_key) {
                self.user_set.remove(&removed_key);
            }
        }
        true
    }
}

/// Applies leading uppercase or ALL-CAPS casing from `typed` to an ASCII suggestion.
pub fn match_ascii_casing(typed: &str, candidate: &str) -> String {
    if !typed.is_ascii() || !candidate.is_ascii() {
        return candidate.to_string();
    }
    let Some(first) = typed.chars().next() else {
        return candidate.to_string();
    };
    if typed.chars().count() >= 2
        && typed.chars().all(|c| !c.is_ascii_lowercase())
        && typed.chars().any(|c| c.is_ascii_uppercase())
    {
        return candidate.to_uppercase();
    }
    if first.is_ascii_uppercase() {
        let mut c_chars = candidate.chars();
        if let Some(cf) = c_chars.next() {
            return format!("{}{}", cf.to_ascii_uppercase(), c_chars.as_str());
        }
    }
    candidate.to_string()
}
