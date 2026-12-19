use serde::{Deserialize, Serialize};

/// Entry tracking how often and how recently a user typed or picked a word.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentWord {
    pub word: String,
    pub count: u32,
    pub last_seq: u64,
}

const MAX_RECENT_WORDS: usize = 64;

/// Open-source Avro / OpenBangla Phonetic inspired Bangla transliteration engine.
/// Mirrors `src/simulation/registry/banglaEngine.ts` 1:1.
/// Reference spec: OmicronLab Avro Phonetic / OpenBangla Keyboard (MIT / MPL-2.0 open source).
pub struct BanglaEngine {
    buffer: String,
    emitted: String,
    dictionary: Vec<(&'static str, &'static str)>,
    recent: Vec<RecentWord>,
    seq: u64,
}

impl BanglaEngine {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            emitted: String::new(),
            dictionary: vec![
                ("ami", "আমি"), ("amra", "আমরা"), ("amar", "আমার"),
                ("apni", "আপনি"), ("apnar", "আপনার"), ("tumi", "তুমি"), ("tomar", "তোমার"),
                ("bangla", "বাংলা"), ("bangladesh", "বাংলাদেশ"), ("bhasha", "ভাষা"),
                ("likhi", "লিখি"), ("likhte", "লিখতে"), ("bhalo", "ভালো"),
                ("dhonnobad", "ধন্যবাদ"), ("shuvo", "শুভ"), ("shokal", "সকাল"),
                ("raat", "রাত"), ("kemon", "কেমন"), ("achen", "আছেন"), ("achi", "আছি"),
                ("kotha", "কথা"), ("boi", "বই"), ("desh", "দেশ"), ("sonar", "সোনার"),
                ("computer", "কম্পিউটার"), ("keyboard", "কীবোর্ড"), ("windows", "উইন্ডোজ"),
                ("prem", "প্রেম"), ("shanti", "শান্তি"), ("shopno", "স্বপ্ন"),
                ("manush", "মানুষ"), ("bondhu", "বন্ধু"), ("shomoy", "সময়"),
                ("shobdo", "শব্দ"), ("kintu", "কিন্তু"), ("nomoskar", "নমস্কার"),
                ("salam", "সালাম"), ("kobita", "কবিতা"), ("gaan", "গান"),
                ("jibon", "জীবন"), ("choto", "ছোট"), ("boro", "বড়"),
                ("sundor", "সুন্দর"), ("shohoz", "সহজ"), ("bishwo", "বিশ্ব"),
                ("borno", "বর্ণ"), ("gram", "গ্রাম"), ("sotyo", "সত্য"),
            ],
            recent: Vec::new(),
            seq: 0,
        }
    }

    pub fn push_latin(&mut self, ch: &str) {
        self.buffer.push_str(ch);
    }

    /// Live on-the-fly push: appends Latin input and returns minimal (backspaces, insert)
    /// diff against what is already emitted inside the target app.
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

    /// Live on-the-fly pop: removes one Latin char from the composing buffer and returns
    /// Some((backspaces, insert)) if the buffer was active, or None to pass VK_BACK through.
    pub fn pop_live(&mut self) -> Option<(usize, String)> {
        self.buffer.pop()?;
        let next = self.preview();
        let (backspaces, insert) = compute_live_diff(&self.emitted, &next);
        let insert_owned = insert.to_string();
        self.emitted = next;
        Some((backspaces, insert_owned))
    }

    /// Replaces the currently emitted live word with the picked suggestion plus a trailing space.
    pub fn pick_live(&mut self, word: &str) -> (usize, String) {
        let target = format!("{word} ");
        let (backspaces, insert) = compute_live_diff(&self.emitted, &target);
        let insert_owned = insert.to_string();
        self.buffer.clear();
        self.emitted.clear();
        self.record_word(word);
        (backspaces, insert_owned)
    }

    /// Finalizes the active live word (already visible in the target app) without re-sending it.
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

    /// Record a committed or picked word for recent most-used ranking.
    pub fn record_word(&mut self, raw: &str) {
        let word = raw.trim().trim_matches(|c: char| !c.is_alphanumeric() && !('\u{0980}'..='\u{09FF}').contains(&c));
        if word.chars().count() < 2 {
            return;
        }
        self.seq += 1;
        if let Some(entry) = self.recent.iter_mut().find(|r| r.word == word) {
            entry.count += 1;
            entry.last_seq = self.seq;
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

    /// Return recent most-used words when idle (empty before any word is used),
    /// or live transliteration + matching recent/dictionary candidates while typing.
    pub fn suggestions(&self) -> Vec<String> {
        if self.buffer.is_empty() {
            return self
                .recent_ranked()
                .into_iter()
                .take(5)
                .map(|r| r.word.clone())
                .collect();
        }
        let lower = self.buffer.to_lowercase();
        let primary = self.preview();
        let mut results = vec![primary.clone()];

        // Prioritize recent most-used words matching the current transliterated prefix
        for entry in self.recent_ranked() {
            if entry.word.starts_with(&primary) && !results.iter().any(|r| r == &entry.word) {
                results.push(entry.word.clone());
                if results.len() >= 5 {
                    return results;
                }
            }
        }

        for (latin, bn) in &self.dictionary {
            if latin.starts_with(&lower) && !results.iter().any(|r| r == bn) {
                results.push((*bn).to_string());
                if results.len() >= 5 {
                    break;
                }
            }
        }
        results
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Consonant,
    Vowel,
    Other,
}

/// Core Avro-compatible phonetic converter with:
/// - Multi-char patterns (`rri`, `kkh`, `ksh`, `chh`, `Sh`, `Th`, `Dh`, `NG`, `Ng`, `ng`)
/// - Automatic Hasant (`্`) conjunct joining (`kt` -> `ক্ত`, `gr` -> `গ্র`, `ty` -> `ত্য`, `shw` -> `শ্ব`)
/// - Explicit separator `` ` `` (breaks unwanted conjuncts) and `t`` (`ৎ`), `^^`/`^` (`ঁ`), `:` (`ঃ`)
/// - Independent vowels vs dependent vowel kars (`a` -> `আ`/`া`, `oi` -> `ঐ`/`ৈ`, `ou` -> `ঔ`/`ৌ`)
/// - Exact Bangla danda (`।` for `.`) and digits (`০`..=`৯`)
pub fn transliterate(input: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    let mut prev = TokenKind::Other;
    let mut prev_was_hasant_ready = false;

    while i < input.len() {
        let rem = &input[i..];

        // Explicit backtick separator breaks conjuncts cleanly (Avro convention).
        if rem.starts_with('`') {
            prev = TokenKind::Other;
            prev_was_hasant_ready = false;
            i += 1;
            continue;
        }

        if let Some((consumed, glyph, kind, joins_prev)) = match_token(rem, prev) {
            if joins_prev && prev_was_hasant_ready {
                out.push('্');
            }
            out.push_str(glyph);
            prev = kind;
            prev_was_hasant_ready = kind == TokenKind::Consonant
                && !matches!(glyph, "ং" | "ঃ" | "ঁ" | "ৎ" | "ড়" | "ঢ়" | "য়");
            i += consumed;
        } else {
            let ch = rem.chars().next().unwrap();
            out.push(ch);
            prev = TokenKind::Other;
            prev_was_hasant_ready = false;
            i += ch.len_utf8();
        }
    }
    out
}

fn match_token(rem: &str, prev: TokenKind) -> Option<(usize, &'static str, TokenKind, bool)> {
    let after_cons = prev == TokenKind::Consonant;

    // 1. Ordered longest-match multi-character patterns (Avro specification)
    const SPECIAL: &[(&str, &str, &str, TokenKind, bool)] = &[
        // (pattern, after_consonant, standalone, kind, joins_prev_consonant)
        ("rri", "ৃ", "ঋ", TokenKind::Vowel, false),
        ("kkh", "ক্ষ", "ক্ষ", TokenKind::Consonant, true),
        ("ksh", "ক্ষ", "ক্ষ", TokenKind::Consonant, true),
        ("chh", "ছ", "ছ", TokenKind::Consonant, true),
        ("t`", "ৎ", "ৎ", TokenKind::Other, false),
        ("NG", "ঙ", "ঙ", TokenKind::Consonant, true),
        ("Ng", "ঞ", "ঞ", TokenKind::Consonant, true),
        ("ng", "ং", "ং", TokenKind::Other, false),
        ("kh", "খ", "খ", TokenKind::Consonant, true),
        ("gh", "ঘ", "ঘ", TokenKind::Consonant, true),
        ("ch", "চ", "চ", TokenKind::Consonant, true),
        ("Ch", "ছ", "ছ", TokenKind::Consonant, true),
        ("jh", "ঝ", "ঝ", TokenKind::Consonant, true),
        ("th", "থ", "থ", TokenKind::Consonant, true),
        ("Th", "ঠ", "ঠ", TokenKind::Consonant, true),
        ("dh", "ধ", "ধ", TokenKind::Consonant, true),
        ("Dh", "ঢ", "ঢ", TokenKind::Consonant, true),
        ("ph", "ফ", "ফ", TokenKind::Consonant, true),
        ("bh", "ভ", "ভ", TokenKind::Consonant, true),
        ("sh", "শ", "শ", TokenKind::Consonant, true),
        ("Sh", "ষ", "ষ", TokenKind::Consonant, true),
        ("rr", "ড়", "ড়", TokenKind::Consonant, false),
        ("Rh", "ঢ়", "ঢ়", TokenKind::Consonant, false),
        ("oi", "ৈ", "ঐ", TokenKind::Vowel, false),
        ("OI", "ৈ", "ঐ", TokenKind::Vowel, false),
        ("ou", "ৌ", "ঔ", TokenKind::Vowel, false),
        ("OU", "ৌ", "ঔ", TokenKind::Vowel, false),
        ("OO", "ঊ", "ঊ", TokenKind::Vowel, false),
        ("II", "ঈ", "ঈ", TokenKind::Vowel, false),
        ("..", "..", "..", TokenKind::Other, false),
        (",,", "্", "্", TokenKind::Other, false),
    ];

    for &(pat, dep, indep, kind, joins) in SPECIAL {
        if rem.starts_with(pat) {
            let glyph = if after_cons { dep } else { indep };
            return Some((pat.len(), glyph, kind, after_cons && joins));
        }
    }

    // 2. Single-character rules
    let ch = rem.chars().next()?;
    let (glyph, kind, joins) = match ch {
        // Vowels & kars
        'a' | 'A' => (if after_cons { "া" } else { "আ" }, TokenKind::Vowel, false),
        'i' => (if after_cons { "ি" } else { "ই" }, TokenKind::Vowel, false),
        'I' => (if after_cons { "ী" } else { "ঈ" }, TokenKind::Vowel, false),
        'u' => (if after_cons { "ু" } else { "উ" }, TokenKind::Vowel, false),
        'U' => (if after_cons { "ূ" } else { "ঊ" }, TokenKind::Vowel, false),
        'e' | 'E' => (if after_cons { "ে" } else { "এ" }, TokenKind::Vowel, false),
        'o' => (if after_cons { "" } else { "অ" }, TokenKind::Vowel, false),
        'O' => (if after_cons { "ো" } else { "ও" }, TokenKind::Vowel, false),

        // Contextual semivowels (Avro y-fola & w/b-fola rules)
        'y' => (if after_cons { "য" } else { "য়" }, TokenKind::Consonant, after_cons),
        'Y' => ("য়", TokenKind::Consonant, false),
        'w' | 'W' => (if after_cons { "ব" } else { "ও" }, if after_cons { TokenKind::Consonant } else { TokenKind::Vowel }, after_cons),

        // Consonants
        'k' | 'K' | 'q' | 'Q' => ("ক", TokenKind::Consonant, after_cons),
        'g' | 'G' => ("গ", TokenKind::Consonant, after_cons),
        'c' | 'C' => ("চ", TokenKind::Consonant, after_cons),
        'j' | 'J' => ("জ", TokenKind::Consonant, after_cons),
        't' => ("ত", TokenKind::Consonant, after_cons),
        'T' => ("ট", TokenKind::Consonant, after_cons),
        'd' => ("দ", TokenKind::Consonant, after_cons),
        'D' => ("ড", TokenKind::Consonant, after_cons),
        'n' => ("ন", TokenKind::Consonant, after_cons),
        'N' => ("ণ", TokenKind::Consonant, after_cons),
        'p' | 'P' => ("প", TokenKind::Consonant, after_cons),
        'f' | 'F' => ("ফ", TokenKind::Consonant, after_cons),
        'b' | 'B' => ("ব", TokenKind::Consonant, after_cons),
        'v' | 'V' => ("ভ", TokenKind::Consonant, after_cons),
        'm' | 'M' => ("ম", TokenKind::Consonant, after_cons),
        'z' | 'Z' => ("য", TokenKind::Consonant, after_cons),
        'r' => ("র", TokenKind::Consonant, after_cons),
        'R' => ("ড়", TokenKind::Consonant, false),
        'l' | 'L' => ("ল", TokenKind::Consonant, after_cons),
        's' => ("স", TokenKind::Consonant, after_cons),
        'S' => ("শ", TokenKind::Consonant, after_cons),
        'h' | 'H' => ("হ", TokenKind::Consonant, after_cons),
        'x' | 'X' => ("ক্স", TokenKind::Consonant, after_cons),

        // Punctuation & Bangla digits
        '.' => ("।", TokenKind::Other, false),
        '^' => ("ঁ", TokenKind::Other, false),
        ':' => ("ঃ", TokenKind::Other, false),
        '$' => ("৳", TokenKind::Other, false),
        '0' => ("০", TokenKind::Other, false),
        '1' => ("১", TokenKind::Other, false),
        '2' => ("২", TokenKind::Other, false),
        '3' => ("৩", TokenKind::Other, false),
        '4' => ("৪", TokenKind::Other, false),
        '5' => ("৫", TokenKind::Other, false),
        '6' => ("৬", TokenKind::Other, false),
        '7' => ("৭", TokenKind::Other, false),
        '8' => ("৮", TokenKind::Other, false),
        '9' => ("৯", TokenKind::Other, false),
        _ => return None,
    };

    Some((ch.len_utf8(), glyph, kind, joins))
}

/// Computes minimal (backspaces, suffix_to_insert) diff by Unicode scalar value
/// so live phonetic typing only edits the changed tail of a word.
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
    let prev_len = prev.chars().count();
    (prev_len - matched, &next[byte_offset..])
}

#[cfg(test)]
mod tests {
    use super::{compute_live_diff, transliterate, BanglaEngine};

    #[test]
    fn computes_live_phonetic_diffs() {
        assert_eq!(compute_live_diff("", "আ"), (0, "আ"));
        assert_eq!(compute_live_diff("আ", "আম"), (0, "ম"));
        assert_eq!(compute_live_diff("ক", "খ"), (1, "খ"));
        assert_eq!(compute_live_diff("ক", "ক্ত"), (0, "্ত"));
        assert_eq!(compute_live_diff("ক্ত", "ক্ত"), (0, ""));
        assert_eq!(compute_live_diff("খ", "ক"), (1, "ক"));
        assert_eq!(compute_live_diff("বাংল", "বাংলাদেশ "), (0, "াদেশ "));

        let mut engine = BanglaEngine::new();
        assert_eq!(engine.push_latin_live("k"), (0, "ক".to_string()));
        assert_eq!(engine.push_latin_live("h"), (1, "খ".to_string()));
        assert_eq!(engine.pop_live(), Some((1, "ক".to_string())));
        assert_eq!(engine.pop_live(), Some((1, "".to_string())));
        assert_eq!(engine.pop_live(), None);
        assert_eq!(engine.push_latin_live("b"), (0, "ব".to_string()));
        assert_eq!(engine.push_latin_live("a"), (0, "া".to_string()));
        assert_eq!(engine.pick_live("বাংলা"), (0, "ংলা ".to_string()));
        assert_eq!(engine.finalize_live(), "");
    }

    #[test]
    fn tracks_recent_most_used_words() {
        let mut engine = BanglaEngine::new();
        assert!(engine.suggestions().is_empty());

        engine.push_latin("am");
        assert!(!engine.suggestions().is_empty());
        assert_eq!(engine.suggestions()[0], "আম");
        engine.clear();

        engine.record_word("!");
        assert!(engine.suggestions().is_empty());

        engine.record_word("ধন্যবাদ");
        engine.record_word("বাংলা");
        engine.record_word("ধন্যবাদ");
        engine.record_word("Hello");

        let top = engine.suggestions();
        assert_eq!(top, vec!["ধন্যবাদ", "Hello", "বাংলা"]);
    }

    #[test]
    fn converts_basic_and_conjunct_bangla() {
        assert_eq!(transliterate("ami"), "আমি");
        assert_eq!(transliterate("bangla"), "বাংলা");
        assert_eq!(transliterate("bangladesh"), "বাংলাদেশ");
        assert_eq!(transliterate("bhasha"), "ভাশা");
        assert_eq!(transliterate("bhaSha"), "ভাষা");
        assert_eq!(transliterate("gram"), "গ্রাম");
        assert_eq!(transliterate("kto"), "ক্ত");
        assert_eq!(transliterate("k`to"), "কত");
        assert_eq!(transliterate("prem"), "প্রেম");
        assert_eq!(transliterate("ntro"), "ন্ত্র");
        assert_eq!(transliterate("borNo"), "বর্ণ");
        assert_eq!(transliterate("bishwo"), "বিশ্ব");
        assert_eq!(transliterate("sotyo"), "সত্য");
        assert_eq!(transliterate("rri"), "ঋ");
        assert_eq!(transliterate("krri"), "কৃ");
        assert_eq!(transliterate("t`"), "ৎ");
        assert_eq!(transliterate("kkh"), "ক্ষ");
        assert_eq!(transliterate("chh"), "ছ");
        assert_eq!(transliterate("NG"), "ঙ");
        assert_eq!(transliterate("dhonnobad"), "ধন্নবাদ");
        assert_eq!(transliterate("2026."), "২০২৬।");
    }
}
