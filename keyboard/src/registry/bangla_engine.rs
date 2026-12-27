pub use super::bangla_phonetic::{phonetic_skeleton, transliterate};
pub use super::word_dict::UserDictEntry;
use super::word_dict::{match_ascii_casing, normalize_bangla, WordDict};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Entry tracking how often and how recently a user typed or picked a word.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentWord {
    pub word: String,
    pub count: u32,
    pub last_seq: u64,
}

const MAX_RECENT_WORDS: usize = 64;
const MAX_TYPING_SUGGESTIONS: usize = 18;

/// Open-source Avro / OpenBangla Phonetic inspired engine managing composing buffer,
/// live atomic diffing, recent most-used history, and unified BN/EN/user dictionary ranking.
/// Mirrors `src/simulation/registry/banglaEngine.ts` 1:1.
pub struct BanglaEngine {
    buffer: String,
    emitted: String,
    dict: WordDict,
    recent: Vec<RecentWord>,
    seq: u64,
}

impl BanglaEngine {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            emitted: String::new(),
            dict: WordDict::load(),
            recent: Vec::new(),
            seq: 0,
        }
    }

    pub fn push_latin(&mut self, ch: &str) {
        self.buffer.push_str(ch);
    }

    /// Live on-the-fly push: appends Latin input and returns minimal (backspaces, insert) diff.
    pub fn push_latin_live(&mut self, ch: &str) -> (usize, String) {
        self.buffer.push_str(ch);
        let next = self.preview();
        let (backspaces, insert) = compute_live_diff(&self.emitted, &next);
        let insert_owned = insert.to_string();
        self.emitted = next;
        (backspaces, insert_owned)
    }

    pub fn pop(&mut self) -> bool {
        self.buffer.pop().is_some()
    }

    /// Live on-the-fly pop: removes one Latin char and returns diff or None if buffer was empty.
    pub fn pop_live(&mut self) -> Option<(usize, String)> {
        self.buffer.pop()?;
        let next = self.preview();
        let (backspaces, insert) = compute_live_diff(&self.emitted, &next);
        let insert_owned = insert.to_string();
        self.emitted = next;
        Some((backspaces, insert_owned))
    }

    /// Replaces the currently emitted live word with the picked suggestion plus a single trailing space.
    pub fn pick_live(&mut self, word: &str) -> (usize, String) {
        let clean = word.trim();
        if clean.is_empty() {
            self.buffer.clear();
            self.emitted.clear();
            return (0, String::new());
        }
        let target = format!("{clean} ");
        let (backspaces, insert) = compute_live_diff(&self.emitted, &target);
        let insert_owned = insert.to_string();
        self.buffer.clear();
        self.emitted.clear();
        self.record_word(clean);
        (backspaces, insert_owned)
    }

    /// Finalizes the active live word without re-sending it.
    pub fn finalize_live(&mut self) -> String {
        let word = if !self.emitted.is_empty() {
            std::mem::take(&mut self.emitted)
        } else {
            self.preview()
        };
        self.buffer.clear();
        self.record_word(&word);
        word
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
        self.emitted.clear();
    }

    pub fn raw_buffer(&self) -> &str {
        &self.buffer
    }

    pub fn preview(&self) -> String {
        transliterate(&self.buffer)
    }

    pub fn commit(&mut self) -> String {
        let out = self.preview();
        self.buffer.clear();
        self.emitted.clear();
        self.record_word(&out);
        out
    }

    pub fn restore_recent(&mut self, mut entries: Vec<RecentWord>) {
        if entries.len() > MAX_RECENT_WORDS {
            entries.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| b.last_seq.cmp(&a.last_seq)));
            entries.truncate(MAX_RECENT_WORDS);
        }
        self.seq = entries.iter().map(|r| r.last_seq).max().unwrap_or(0);
        self.recent = entries;
    }

    pub fn export_recent(&self) -> Vec<RecentWord> {
        self.recent.clone()
    }

    pub fn restore_user_dict(&mut self, entries: Vec<UserDictEntry>) {
        self.dict.restore_user(entries);
    }

    pub fn export_user_dict(&self) -> Vec<UserDictEntry> {
        self.dict.export_user()
    }

    pub fn is_in_dictionary(&self, word: &str) -> bool {
        self.dict.contains(word)
    }

    pub fn add_user_word(&mut self, raw_latin: &str, raw_word: &str) -> bool {
        let added = self.dict.add_user(raw_latin, raw_word);
        if added {
            self.record_word(raw_word);
        }
        added
    }

    /// Record a committed or picked word for recent most-used ranking (case-insensitive for ASCII).
    pub fn record_word(&mut self, raw: &str) {
        let word = raw.trim().trim_matches(|c: char| {
            !c.is_alphanumeric() && !('\u{0980}'..='\u{09FF}').contains(&c)
        });
        if word.chars().count() < 2 {
            return;
        }
        let is_ascii = word.is_ascii();
        let lower = if is_ascii { word.to_lowercase() } else { String::new() };
        self.seq += 1;
        if let Some(entry) = self.recent.iter_mut().find(|r| {
            if is_ascii && r.word.is_ascii() {
                r.word.to_lowercase() == lower
            } else {
                r.word == word
            }
        }) {
            entry.count += 1;
            entry.last_seq = self.seq;
            entry.word = word.to_string();
        } else {
            self.recent.push(RecentWord {
                word: word.to_string(),
                count: 1,
                last_seq: self.seq,
            });
            if self.recent.len() > MAX_RECENT_WORDS {
                if let Some((idx, _)) = self
                    .recent
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, r)| (r.count, r.last_seq))
                {
                    self.recent.remove(idx);
                }
            }
        }
    }

    fn recent_ranked(&self) -> Vec<&RecentWord> {
        let mut ranked: Vec<&RecentWord> = self.recent.iter().collect();
        ranked.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| b.last_seq.cmp(&a.last_seq)));
        ranked
    }

    fn push_unique(results: &mut Vec<String>, candidate: String, is_ascii_query: bool) -> bool {
        let dup = results.iter().any(|r| {
            if is_ascii_query && r.is_ascii() && candidate.is_ascii() {
                r.eq_ignore_ascii_case(&candidate)
            } else {
                r == &candidate
            }
        });
        if !dup {
            results.push(candidate);
        }
        results.len() >= MAX_TYPING_SUGGESTIONS
    }

    /// Suggestions for Fixed Bangla (`bn-fixed`) and English (`en-qwerty`) while typing `plain_word`.
    /// Stays empty when idle (Gboard behavior); strictly matches language script of the active layout.
    pub fn suggestions_for_plain(&self, plain_word: &str, layout: &str) -> Vec<String> {
        if plain_word.is_empty() {
            return Vec::new();
        }
        let is_ascii = plain_word.is_ascii();
        let lower = plain_word.to_lowercase();
        let norm_plain = if is_ascii { String::new() } else { normalize_bangla(plain_word) };
        let mut results: Vec<String> = Vec::new();

        match layout {
            "en-qwerty" if is_ascii => {
                for entry in self.recent_ranked() {
                    if entry.word.is_ascii()
                        && entry.word.to_lowercase().starts_with(&lower)
                        && Self::push_unique(&mut results, match_ascii_casing(plain_word, &entry.word), true)
                    {
                        return results;
                    }
                }
                for entry in self.dict.iter_user() {
                    if entry.word.is_ascii()
                        && entry.word.to_lowercase().starts_with(&lower)
                        && Self::push_unique(&mut results, match_ascii_casing(plain_word, &entry.word), true)
                    {
                        return results;
                    }
                }
                for en in self.dict.iter_en_prefix(&lower) {
                    if Self::push_unique(&mut results, match_ascii_casing(plain_word, en), true) {
                        break;
                    }
                }
            }
            "bn-fixed" if !is_ascii && !norm_plain.is_empty() => {
                for entry in self.recent_ranked() {
                    if is_bangla_word(&entry.word)
                        && normalize_bangla(&entry.word).starts_with(&norm_plain)
                        && Self::push_unique(&mut results, entry.word.clone(), false)
                    {
                        return results;
                    }
                }
                for entry in self.dict.iter_user() {
                    if is_bangla_word(&entry.word)
                        && normalize_bangla(&entry.word).starts_with(&norm_plain)
                        && Self::push_unique(&mut results, entry.word.clone(), false)
                    {
                        return results;
                    }
                }
                for bn in self.dict.iter_bn_prefix(&norm_plain) {
                    if Self::push_unique(&mut results, bn.to_string(), false) {
                        break;
                    }
                }
            }
            _ => {}
        }
        results
    }

    /// Suggestions for Avro (`bn-phonetic`). Stays empty when idle until typing begins (Gboard behavior).
    pub fn suggestions(&self) -> Vec<String> {
        if self.buffer.is_empty() {
            return Vec::new();
        }
        let lower = self.buffer.to_lowercase();
        let skel = phonetic_skeleton(&lower);
        let primary = self.preview();
        let mut results = vec![primary.clone()];

        // Single pass over precomputed Avro entries (avoids O(recent * dict) nested scans & repeated skeletons)
        let mut exact_latin: Vec<&str> = Vec::new();
        let mut exact_skel: Vec<&str> = Vec::new();
        let mut prefix_pair: Vec<&str> = Vec::new();
        let mut skel_prefix: Vec<&str> = Vec::new();
        let mut matched_bn: HashSet<&str> = HashSet::new();
        let skel_ge2 = skel.len() >= 2;
        let skel_nonempty = !skel.is_empty();

        for entry in self.dict.iter_avro_entries() {
            let bn = entry.word.as_str();
            if !is_bangla_word(bn) {
                continue;
            }
            let latin = entry.latin.as_str();
            let has_latin = !latin.is_empty();
            let bn_prefix = bn.starts_with(&primary);
            if has_latin && latin == lower {
                exact_latin.push(bn);
                matched_bn.insert(bn);
            } else if has_latin && skel_nonempty && entry.skel == skel {
                exact_skel.push(bn);
                matched_bn.insert(bn);
            } else if (has_latin && latin.starts_with(&lower)) || bn_prefix {
                prefix_pair.push(bn);
                matched_bn.insert(bn);
            } else if skel_ge2 && has_latin && entry.skel.starts_with(&skel) {
                skel_prefix.push(bn);
                matched_bn.insert(bn);
            }
        }

        // 1. Most-used recent Bangla words matching prefix OR matched via O(1) matched_bn lookup
        for entry in self.recent_ranked() {
            if !is_bangla_word(&entry.word) {
                continue;
            }
            let matches_recent = entry.word.starts_with(&primary)
                || matched_bn.contains(entry.word.as_str());
            if matches_recent && Self::push_unique(&mut results, entry.word.clone(), false) {
                return results;
            }
        }

        // 2-4. Ranked single-pass Avro buckets
        for bucket in [exact_latin, exact_skel, prefix_pair] {
            for bn in bucket {
                if Self::push_unique(&mut results, bn.to_string(), false) {
                    return results;
                }
            }
        }

        // 5. Smart phonetic-skeleton matches across ALL 34,093 Bangla words (e.g. dors -> দর্শন/দর্শক, tomar -> তোমার)
        for bn in self.dict.ranked_bn_phonetic(&primary, &lower, MAX_TYPING_SUGGESTIONS) {
            if Self::push_unique(&mut results, bn.to_string(), false) {
                return results;
            }
        }

        // 6. First-character indexed exact prefix hits across Bangla dictionary
        for bn in self.dict.iter_bn_prefix(&primary) {
            if Self::push_unique(&mut results, bn.to_string(), false) {
                return results;
            }
        }

        // 7. Relaxed phonetic-skeleton prefix variants from curated Avro pairs
        for bn in skel_prefix {
            if Self::push_unique(&mut results, bn.to_string(), false) {
                break;
            }
        }
        results
    }
}

fn is_bangla_word(word: &str) -> bool {
    word.chars().any(|c| ('\u{0980}'..='\u{09FF}').contains(&c))
}

/// Computes minimal (backspaces, suffix_to_insert) diff by Unicode scalar value.
pub fn compute_live_diff<'a>(prev: &str, next: &'a str) -> (usize, &'a str) {
    let mut prev_chars = prev.chars();
    let mut next_chars = next.chars();
    let mut byte_offset = 0;
    let mut matched = 0;
    loop {
        match (prev_chars.next(), next_chars.next()) {
            (Some(a), Some(b)) if a == b => {
                matched += 1;
                byte_offset += b.len_utf8();
            }
            _ => break,
        }
    }
    (prev.chars().count() - matched, &next[byte_offset..])
}

#[cfg(test)]
mod tests {
    use super::{compute_live_diff, transliterate, BanglaEngine};

    #[test]
    fn computes_live_phonetic_diffs() {
        assert_eq!(compute_live_diff("", "আ"), (0, "আ"));
        assert_eq!(compute_live_diff("আ", "আম"), (0, "ম"));
        assert_eq!(compute_live_diff("ক", "খ"), (1, "খ"));
        assert_eq!(compute_live_diff("বাংল", "বাংলাদেশ "), (0, "াদেশ "));
    }

    #[test]
    fn loads_bn_and_en_dictionaries_and_ranks_correctly() {
        let mut engine = BanglaEngine::new();
        assert!(engine.dict.bn_pair_len() >= 700);
        assert!(engine.dict.bn_word_len() >= 30_000);
        assert!(engine.dict.en_word_len() >= 10_000);
        assert!(engine.is_in_dictionary("অ্যাপ"));
        assert!(engine.is_in_dictionary("স্বাধীনতা"));
        assert!(engine.is_in_dictionary("hello"));
        assert!(engine.is_in_dictionary("Hello"));
        assert!(!engine.is_in_dictionary("টেস্টবোর্ড"));
        assert!(!engine.is_in_dictionary("qwxyz"));

        let en = engine.suggestions_for_plain("He", "en-qwerty");
        assert!(en.iter().any(|w| w == "Hello"));
        assert!(en.iter().any(|w| w == "Help"));

        let bn_fixed = engine.suggestions_for_plain("বাং", "bn-fixed");
        assert!(bn_fixed.iter().any(|w| w == "বাংলা"));
        assert!(bn_fixed.iter().any(|w| w == "বাংলাদেশ"));

        engine.push_latin("aap");
        assert!(engine.suggestions().iter().any(|w| w == "অ্যাপ"));
    }

    #[test]
    fn prioritizes_most_used_and_user_dict_across_all_layouts() {
        let mut engine = BanglaEngine::new();
        engine.record_word("help");
        engine.record_word("help");
        assert!(engine.suggestions().is_empty());
        assert!(engine.suggestions_for_plain("", "en-qwerty").is_empty());
        let en = engine.suggestions_for_plain("he", "en-qwerty");
        assert_eq!(en[0], "help");
        assert!(en.iter().any(|w| w == "hello"));

        engine.record_word("বাংলাদেশ");
        engine.record_word("বাংলাদেশ");
        assert_eq!(engine.suggestions_for_plain("বাং", "bn-fixed")[0], "বাংলাদেশ");

        engine.record_word("অ্যাপ");
        engine.record_word("অ্যাপ");
        engine.push_latin("aap");
        let avro = engine.suggestions();
        assert_eq!(avro[0], "আপ");
        assert_eq!(avro[1], "অ্যাপ");
        engine.clear();

        assert!(engine.add_user_word("testboard", "টেস্টবোর্ড"));
        assert!(engine.is_in_dictionary("টেস্টবোর্ড"));
        engine.push_latin("testboard");
        assert!(engine.suggestions().iter().any(|w| w == "টেস্টবোর্ড"));
        assert_eq!(transliterate("aZap"), "অ্যাপ");
    }

    #[test]
    fn isolates_english_and_bangla_suggestions_by_layout() {
        let mut engine = BanglaEngine::new();
        engine.record_word("ট্রাশ");
        engine.record_word("অ্যাপ");
        engine.record_word("আপ");
        engine.record_word("appreciate");
        engine.add_user_word("", "ট্রাশ");
        engine.add_user_word("", "appcustom");

        let en = engine.suggestions_for_plain("app", "en-qwerty");
        assert!(en.iter().all(|w| w.is_ascii()), "EN leaked non-ASCII: {en:?}");
        assert!(en.iter().any(|w| w == "appreciate"));
        assert!(en.iter().any(|w| w == "appcustom"));

        let bn_fixed = engine.suggestions_for_plain("বাং", "bn-fixed");
        assert!(bn_fixed.iter().all(|w| !w.is_ascii()), "BN fixed leaked ASCII: {bn_fixed:?}");

        engine.push_latin("app");
        let avro = engine.suggestions();
        assert!(avro.iter().all(|w| !w.is_ascii()), "Avro leaked ASCII: {avro:?}");
    }

    #[test]
    fn gives_smart_avro_phonetic_suggestions_from_full_dict() {
        let mut engine = BanglaEngine::new();
        for (latin, expected) in [
            ("dors", "দর্শন"),
            ("dorshon", "দর্শন"),
            ("dhonnobad", "ধন্যবাদ"),
            ("korbo", "করবো"),
            ("tomar", "তোমার"),
            ("bhalo", "ভালো"),
            ("kemon", "কেমন"),
            ("sundor", "সুন্দর"),
            ("amader", "আমাদের"),
            ("bangla", "বাংলা"),
            ("shobai", "সবাই"),
            ("jabo", "যাবো"),
        ] {
            engine.clear();
            engine.push_latin(latin);
            let res = engine.suggestions();
            assert!(
                res.iter().any(|w| w == expected),
                "Avro '{latin}' missed '{expected}'; got {res:?}"
            );
        }
    }
}
