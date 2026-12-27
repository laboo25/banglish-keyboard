/// Pure Avro / OpenBangla Phonetic transliteration rules and fuzzy phonetic skeleton normalizer.
/// Mirrors `src/simulation/registry/banglaEngine.ts` 1:1.

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Consonant,
    Vowel,
    Other,
}

/// Normalizes common English/Bangla phonetic spelling variants (e.g. `aap`/`app` -> `ap`,
/// `dhonnobad`/`dhonobad` -> `donobad`, `bhasha`/`bhasa` -> `vasa`) so suggestions feel smart.
pub fn phonetic_skeleton(input: &str) -> String {
    let lower = input.to_lowercase();
    let replaced = lower
        .replace("ph", "f")
        .replace("bh", "v")
        .replace("sh", "s")
        .replace("kh", "k")
        .replace("gh", "g")
        .replace("th", "t")
        .replace("dh", "d")
        .replace("ch", "c")
        .replace("ck", "k")
        .replace("ee", "i")
        .replace("oo", "u")
        .replace("aa", "a")
        .replace('q', "k")
        .replace('z', "j")
        .replace('w', "u");
    let mut out = String::with_capacity(replaced.len());
    let mut last: Option<char> = None;
    for ch in replaced.chars() {
        if last != Some(ch) {
            out.push(ch);
            last = Some(ch);
        }
    }
    out
}

fn push_dedup(out: &mut String, ch: char) {
    if out.as_bytes().last() != Some(&(ch as u8)) {
        out.push(ch);
    }
}

/// Canonical consonant-class skeleton for Bangla words (strips vowels except initial vowel class,
/// hasant, chandrabindu, nukta, and post-hasant y-phala `্য` so `ধন্যবাদ` matches `dhonnobad`).
pub fn bn_word_skeleton(word: &str) -> String {
    let mut out = String::with_capacity(word.len() / 2);
    let mut chars = word.chars().peekable();
    while let Some(ch) = chars.next() {
        // Normalize deprecated precomposed nukta chars on the fly.
        let ch = match ch {
            '\u{09DC}' => 'ড',
            '\u{09DD}' => 'ঢ',
            '\u{09DF}' => 'য',
            other => other,
        };
        if ch == '্' && chars.peek() == Some(&'য') {
            chars.next();
            continue;
        }
        if matches!(ch, '্' | 'ঁ' | 'ঃ' | '়' | 'া' | 'ি' | 'ী' | 'ু' | 'ূ' | 'ৃ' | 'ে' | 'ৈ' | 'ো' | 'ৌ') {
            continue;
        }
        if let Some(v) = match ch {
            'অ' | 'আ' | 'ও' => Some('a'),
            'ই' | 'ঈ' => Some('i'),
            'উ' | 'ঊ' => Some('u'),
            'এ' | 'ঐ' | 'ঔ' | 'ঋ' => Some('e'),
            _ => None,
        } {
            if out.is_empty() {
                out.push(v);
            }
            continue;
        }
        let mapped = match ch {
            'শ' | 'ষ' | 'স' => Some('s'),
            'জ' | 'য' | 'ঝ' => Some('j'),
            'ন' | 'ণ' | 'ঞ' => Some('n'),
            'ঙ' | 'ং' => Some('N'),
            'ত' | 'ৎ' | 'ট' | 'থ' | 'ঠ' => Some('t'),
            'দ' | 'ড' | 'ধ' | 'ঢ' => Some('d'),
            'ক' | 'খ' => Some('k'),
            'গ' | 'ঘ' => Some('g'),
            'চ' | 'ছ' => Some('c'),
            'প' | 'ফ' => Some('p'),
            'ব' | 'ভ' => Some('b'),
            'ম' => Some('m'),
            'র' => Some('r'),
            'ল' => Some('l'),
            'হ' => Some('h'),
            _ => None,
        };
        if let Some(m) = mapped {
            push_dedup(&mut out, m);
        }
    }
    out
}

/// Maps Latin Avro input to the exact same canonical consonant-class skeleton as `bn_word_skeleton`.
pub fn latin_word_skeleton(input: &str) -> String {
    let mut s = input.to_lowercase().replace('`', "");
    for (from, to) in [
        ("kkh", "k"), ("ksh", "k"), ("chh", "c"), ("ng", "N"),
        ("ph", "p"), ("bh", "b"), ("kh", "k"), ("gh", "g"),
        ("th", "t"), ("dh", "d"), ("ch", "c"), ("jh", "j"),
        ("sh", "s"), ("rr", "r"), ("rh", "r"), ("rri", "r"),
    ] {
        s = s.replace(from, to);
    }
    let mut out = String::with_capacity(s.len());
    for (i, ch) in s.chars().enumerate() {
        if matches!(ch, 'a' | 'e' | 'i' | 'o' | 'u') {
            if i == 0 {
                out.push(match ch {
                    'a' | 'o' => 'a',
                    'i' => 'i',
                    'u' => 'u',
                    _ => 'e',
                });
            }
            continue;
        }
        match ch {
            'q' | 'k' => push_dedup(&mut out, 'k'),
            'z' | 'y' | 'j' => push_dedup(&mut out, 'j'),
            'f' | 'p' => push_dedup(&mut out, 'p'),
            'v' | 'w' | 'b' => push_dedup(&mut out, 'b'),
            'x' => { push_dedup(&mut out, 'k'); push_dedup(&mut out, 's'); }
            't' | 'd' | 'g' | 'c' | 'm' | 'n' | 'r' | 'l' | 's' | 'h' | 'N' => push_dedup(&mut out, ch),
            _ => {}
        }
    }
    out
}

pub fn bn_vowel_sig(word: &str) -> String {
    let mut out = String::new();
    for ch in word.chars() {
        match ch {
            'আ' | 'া' => out.push('a'),
            'ই' | 'ঈ' | 'ি' | 'ী' => out.push('i'),
            'উ' | 'ঊ' | 'ু' | 'ূ' => out.push('u'),
            'এ' | 'ে' => out.push('e'),
            'ও' | 'ো' => out.push('o'),
            'ঐ' | 'ৈ' => out.push_str("oi"),
            'ঔ' | 'ৌ' => out.push_str("ou"),
            _ => {}
        }
    }
    out
}

pub fn latin_vowel_sig(input: &str) -> String {
    let s = input
        .to_lowercase()
        .replace("aa", "a")
        .replace("ee", "i")
        .replace("ii", "i")
        .replace("oo", "u")
        .replace("uu", "u");
    s.chars().filter(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')).collect()
}

fn first_base_char(word: &str) -> Option<char> {
    word.chars().find(|c| !matches!(c, '্' | 'ঁ' | 'ঃ' | '়' | 'া' | 'ি' | 'ী' | 'ু' | 'ূ' | 'ৃ' | 'ে' | 'ৈ' | 'ো' | 'ৌ'))
}

/// Scores a Bangla dictionary candidate against the Avro preview, Latin vowel profile, and word frequency.
pub fn score_bn_candidate(cand: &str, rank_idx: usize, primary: &str, lat_vowels: &str, exact_sk: bool) -> f32 {
    let mut s = 0.0_f32;
    if cand == primary {
        s += 100.0;
    } else if cand.starts_with(primary) {
        s += 55.0;
    }
    if first_base_char(primary).is_some() && first_base_char(primary) == first_base_char(cand) {
        s += 14.0;
    }
    let shared = primary.chars().zip(cand.chars()).take_while(|(a, b)| a == b).count();
    s += (shared as f32) * 8.0;
    if exact_sk {
        s += 26.0;
    }
    if !lat_vowels.is_empty() {
        let cv = bn_vowel_sig(cand);
        if cv == lat_vowels {
            s += 26.0;
        } else if cv.starts_with(lat_vowels) {
            s += 14.0;
        } else if !cv.is_empty() && lat_vowels.starts_with(&cv) {
            s += 6.0;
        }
    }
    s -= (rank_idx as f32) * 0.0014;
    let cand_len = cand.chars().count();
    let pri_len = primary.chars().count();
    if cand_len > pri_len + 4 {
        s -= ((cand_len - pri_len - 4) as f32) * 2.5;
    }
    s
}

/// Core Avro-compatible phonetic converter with:
/// - Multi-char patterns (`rri`, `kkh`, `ksh`, `chh`, `Sh`, `Th`, `Dh`, `NG`, `Ng`, `ng`)
/// - Long vowels (`aa`/`Aa`/`AA`, `ee`, `ii`, `oo`, `uu`) and y-phala (`aZa`/`aZ`/`oZ`)
/// - Automatic Hasant (`্`) conjunct joining (`kt` -> `ক্ত`, `gr` -> `গ্র`, `ty` -> `ত্য`, `shw` -> `শ্ব`)
/// - Explicit separator `` ` `` (breaks unwanted conjuncts) and `t`` (`ৎ`), `^` (`ঁ`), `:` (`ঃ`)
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
        ("aZa", "্যা", "অ্যা", TokenKind::Vowel, false),
        ("AZa", "্যা", "অ্যা", TokenKind::Vowel, false),
        ("aZ", "্যা", "অ্যা", TokenKind::Vowel, false),
        ("AZ", "্যা", "অ্যা", TokenKind::Vowel, false),
        ("oZ", "্য", "অ্য", TokenKind::Vowel, false),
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
        ("aa", "া", "আ", TokenKind::Vowel, false),
        ("Aa", "া", "আ", TokenKind::Vowel, false),
        ("AA", "া", "আ", TokenKind::Vowel, false),
        ("ee", "ী", "ঈ", TokenKind::Vowel, false),
        ("ii", "ী", "ঈ", TokenKind::Vowel, false),
        ("oo", "ু", "উ", TokenKind::Vowel, false),
        ("uu", "ূ", "ঊ", TokenKind::Vowel, false),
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
        'w' | 'W' => (
            if after_cons { "ব" } else { "ও" },
            if after_cons { TokenKind::Consonant } else { TokenKind::Vowel },
            after_cons,
        ),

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
