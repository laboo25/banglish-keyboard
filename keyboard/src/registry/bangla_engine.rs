/// Lightweight, zero-dependency Bangla phonetic transliteration & suggestion engine.
/// Mirrors `src/simulation/registry/banglaEngine.ts` so desktop and simulator match 1:1.
pub struct BanglaEngine {
    buffer: String,
    dictionary: Vec<(&'static str, &'static str)>,
}

impl BanglaEngine {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            dictionary: vec![
                ("ami", "আমি"), ("amra", "আমরা"), ("apni", "আপনি"), ("tumi", "তুমি"),
                ("bangla", "বাংলা"), ("bangladesh", "বাংলাদেশ"), ("bhasha", "ভাষা"),
                ("likhi", "লিখি"), ("bhalo", "ভালো"), ("dhonnobad", "ধন্যবাদ"),
                ("shuvo", "শুভ"), ("shokal", "সকাল"), ("raat", "রাত"),
                ("kemon", "কেমন"), ("achen", "আছেন"), ("achi", "আছি"),
                ("kotha", "কথা"), ("boi", "বই"), ("desh", "দেশ"),
                ("computer", "কম্পিউটার"), ("keyboard", "কীবোর্ড"), ("windows", "উইন্ডোজ"),
                ("prem", "প্রেম"), ("shanti", "শান্তি"), ("shopno", "স্বপ্ন"),
                ("manush", "মানুষ"), ("bondhu", "বন্ধু"), ("shomoy", "সময়"),
            ],
        }
    }

    pub fn push_latin(&mut self, ch: &str) {
        self.buffer.push_str(ch);
    }

    pub fn pop(&mut self) -> bool {
        self.buffer.pop().is_some()
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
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
        out
    }

    pub fn suggestions(&self) -> Vec<String> {
        if self.buffer.is_empty() {
            return vec![
                "আমি".into(),
                "বাংলা".into(),
                "ধন্যবাদ".into(),
                "ভালো".into(),
                "কেমন".into(),
            ];
        }
        let lower = self.buffer.to_lowercase();
        let mut results = vec![self.preview()];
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

/// Core Avro-inspired phonetic converter supporting digraphs, conjuncts, and kars.
pub fn transliterate(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut after_consonant = false;

    while i < chars.len() {
        let rem: String = chars[i..].iter().collect();
        if let Some((consumed, glyph, is_cons)) = match_token(&rem, after_consonant) {
            out.push_str(glyph);
            after_consonant = is_cons;
            i += consumed;
        } else {
            out.push(chars[i]);
            after_consonant = false;
            i += 1;
        }
    }
    out
}

fn match_token(rem: &str, after_cons: bool) -> Option<(usize, &'static str, bool)> {
    const DIGRAPHS: &[(&str, &str)] = &[
        ("ksh", "ক্ষ"), ("ng", "ং"), ("kh", "খ"), ("gh", "ঘ"), ("ch", "চ"),
        ("jh", "ঝ"), ("th", "থ"), ("dh", "ধ"), ("ph", "ফ"), ("bh", "ভ"),
        ("sh", "শ"), ("Sh", "ষ"), ("Th", "ঠ"), ("Dh", "ঢ"), ("Ch", "ছ"),
        ("Ng", "ঙ"), ("rr", "ড়"), ("Rh", "ঢ়"), ("oi", "ৈ"), ("ou", "ৌ"),
        ("OO", "ঊ"), ("II", "ঈ"),
    ];
    for (pat, bn) in DIGRAPHS {
        if rem.starts_with(pat) {
            let is_v = matches!(*pat, "oi" | "ou" | "OO" | "II");
            if is_v && !after_cons {
                let indep = match *pat {
                    "oi" => "ঐ", "ou" => "ঔ", "OO" => "ঊ", _ => "ঈ",
                };
                return Some((pat.len(), indep, false));
            }
            return Some((pat.len(), bn, !is_v));
        }
    }
    let ch = rem.chars().next()?;
    let (bn, is_cons) = match ch {
        'a' => (if after_cons { "া" } else { "আ" }, false),
        'i' => (if after_cons { "ি" } else { "ই" }, false),
        'I' => (if after_cons { "ী" } else { "ঈ" }, false),
        'u' => (if after_cons { "ু" } else { "উ" }, false),
        'U' => (if after_cons { "ূ" } else { "ঊ" }, false),
        'e' => (if after_cons { "ে" } else { "এ" }, false),
        'o' => (if after_cons { "" } else { "অ" }, false),
        'O' => (if after_cons { "ো" } else { "ও" }, false),
        'k' | 'K' => ("ক", true), 'g' | 'G' => ("গ", true),
        'c' | 'C' => ("চ", true), 'j' | 'J' => ("জ", true),
        't' => ("ত", true), 'T' => ("ট", true),
        'd' => ("দ", true), 'D' => ("ড", true),
        'n' => ("ন", true), 'N' => ("ণ", true),
        'p' | 'P' => ("প", true), 'f' | 'F' => ("ফ", true),
        'b' | 'B' => ("ব", true), 'v' | 'V' => ("ভ", true),
        'm' | 'M' => ("ম", true), 'z' | 'Z' => ("য", true),
        'r' => ("র", true), 'R' => ("ড়", true),
        'l' | 'L' => ("ল", true), 's' => ("স", true),
        'S' => ("শ", true), 'h' | 'H' => ("হ", true),
        'y' | 'Y' => ("য়", true), 'w' | 'W' => ("ও", false),
        'x' | 'X' => ("ক্স", true), 'q' | 'Q' => ("ক", true),
        '.' => ("।", false), '^' => ("ঁ", false), ':' => ("ঃ", false),
        _ => return None,
    };
    Some((ch.len_utf8(), bn, is_cons))
}
