use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyKind {
    Char,
    Shift,
    Backspace,
    Space,
    Enter,
    ModeSwitch,
    LangSwitch,
    EmojiSwitch,
    Hasanta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyDef {
    pub label: String,
    pub output: String,
    pub hint: String,
    pub kind: KeyKind,
    pub weight: f32,
}

impl KeyDef {
    pub fn ch(label: &str, hint: &str) -> Self {
        Self {
            label: label.to_string(),
            output: label.to_string(),
            hint: hint.to_string(),
            kind: KeyKind::Char,
            weight: 1.0,
        }
    }

    pub fn action(label: &str, kind: KeyKind, weight: f32) -> Self {
        Self {
            label: label.to_string(),
            output: String::new(),
            hint: String::new(),
            kind,
            weight,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutDef {
    pub id: String,
    pub label: String,
    pub short_label: String,
    pub rows: Vec<Vec<KeyDef>>,
}

pub struct LayoutRegistry {
    layouts: Vec<LayoutDef>,
}

impl LayoutRegistry {
    pub fn with_defaults() -> Self {
        Self {
            layouts: vec![
                Self::phonetic_bangla(),
                Self::fixed_bangla(),
                Self::english_qwerty(),
                Self::symbols_bangla(),
            ],
        }
    }

    pub fn find(&self, id: &str) -> Option<&LayoutDef> {
        self.layouts.iter().find(|l| l.id == id)
    }

    pub fn all(&self) -> &[LayoutDef] {
        &self.layouts
    }

    fn phonetic_bangla() -> LayoutDef {
        let r = |chars: &[(&str, &str)]| {
            chars.iter().map(|(l, h)| KeyDef::ch(l, h)).collect::<Vec<_>>()
        };
        LayoutDef {
            id: "bn-phonetic".into(),
            label: "বাংলা ফোনেটিক".into(),
            short_label: "অভ্র".into(),
            rows: vec![
                r(&[("q","ক"),("w","ও"),("e","ে"),("r","র"),("t","ত"),("y","য়"),("u","ু"),("i","ি"),("o","ো"),("p","প")]),
                r(&[("a","া"),("s","স"),("d","দ"),("f","ফ"),("g","গ"),("h","হ"),("j","জ"),("k","ক"),("l","ল")]),
                vec![
                    KeyDef::action("⇧", KeyKind::Shift, 1.35),
                    KeyDef::ch("z","য"), KeyDef::ch("x","ক্স"), KeyDef::ch("c","চ"),
                    KeyDef::ch("v","ভ"), KeyDef::ch("b","ব"), KeyDef::ch("n","ন"), KeyDef::ch("m","ম"),
                    KeyDef::action("⌫", KeyKind::Backspace, 1.45),
                ],
                vec![
                    KeyDef::action("?১২৩", KeyKind::ModeSwitch, 1.35),
                    KeyDef::action("😊", KeyKind::EmojiSwitch, 0.95),
                    KeyDef::action("বাংলা (অভ্র)", KeyKind::Space, 4.4),
                    KeyDef::ch("।","."),
                    KeyDef::action("↵", KeyKind::Enter, 1.45),
                ],
            ],
        }
    }

    fn fixed_bangla() -> LayoutDef {
        let c = |items: &[(&str, &str)]| {
            items.iter().map(|(l, h)| KeyDef::ch(l, h)).collect::<Vec<_>>()
        };
        LayoutDef {
            id: "bn-fixed".into(),
            label: "বাংলা বোর্ড".into(),
            short_label: "কখ".into(),
            rows: vec![
                c(&[("ক","খ"),("খ","ক্ষ"),("গ","ঘ"),("ঘ","ঙ"),("চ","ছ"),("জ","ঝ"),("ট","ঠ"),("ড","ঢ"),("ত","থ"),("দ","ধ")]),
                c(&[("প","ফ"),("ব","ভ"),("ম","ং"),("য","য়"),("র","ড়"),("ল","ঃ"),("শ","ষ"),("স","হ"),("ন","ণ")]),
                vec![
                    KeyDef::action("⇧", KeyKind::Shift, 1.25),
                    KeyDef::ch("া","আ"), KeyDef::ch("ি","ই"), KeyDef::ch("ী","ঈ"),
                    KeyDef::ch("ু","উ"), KeyDef::ch("ে","এ"), KeyDef::ch("ো","ও"),
                    KeyDef::ch("্","হসন্ত"),
                    KeyDef::action("⌫", KeyKind::Backspace, 1.35),
                ],
                vec![
                    KeyDef::action("?১২৩", KeyKind::ModeSwitch, 1.35),
                    KeyDef::action("😊", KeyKind::EmojiSwitch, 0.95),
                    KeyDef::action("বাংলা (কখ)", KeyKind::Space, 4.4),
                    KeyDef::ch("।","."),
                    KeyDef::action("↵", KeyKind::Enter, 1.45),
                ],
            ],
        }
    }

    fn english_qwerty() -> LayoutDef {
        let r = |chars: &str| {
            chars.chars().map(|ch| KeyDef::ch(&ch.to_string(), "")).collect::<Vec<_>>()
        };
        LayoutDef {
            id: "en-qwerty".into(),
            label: "English".into(),
            short_label: "EN".into(),
            rows: vec![
                r("qwertyuiop"),
                r("asdfghjkl"),
                vec![
                    KeyDef::action("⇧", KeyKind::Shift, 1.35),
                    KeyDef::ch("z",""), KeyDef::ch("x",""), KeyDef::ch("c",""),
                    KeyDef::ch("v",""), KeyDef::ch("b",""), KeyDef::ch("n",""), KeyDef::ch("m",""),
                    KeyDef::action("⌫", KeyKind::Backspace, 1.45),
                ],
                vec![
                    KeyDef::action("?123", KeyKind::ModeSwitch, 1.35),
                    KeyDef::action("😊", KeyKind::EmojiSwitch, 0.95),
                    KeyDef::action("English", KeyKind::Space, 4.4),
                    KeyDef::ch(".",","),
                    KeyDef::action("↵", KeyKind::Enter, 1.45),
                ],
            ],
        }
    }

    fn symbols_bangla() -> LayoutDef {
        let c = |items: &[&str]| items.iter().map(|s| KeyDef::ch(s, "")).collect::<Vec<_>>();
        LayoutDef {
            id: "bn-symbols".into(),
            label: "সংখ্যা ও চিহ্ন".into(),
            short_label: "?১২৩".into(),
            rows: vec![
                c(&["১","২","৩","৪","৫","৬","৭","৮","৯","০"]),
                c(&["@","#","৳","%","&","-","+","(",")","/"]),
                vec![
                    KeyDef::action("ABC", KeyKind::LangSwitch, 1.35),
                    KeyDef::ch("*",""), KeyDef::ch("\"",""), KeyDef::ch("'",""),
                    KeyDef::ch(":",""), KeyDef::ch(";",""), KeyDef::ch("!",""), KeyDef::ch("?",""),
                    KeyDef::action("⌫", KeyKind::Backspace, 1.45),
                ],
                vec![
                    KeyDef::action("কখ", KeyKind::LangSwitch, 1.35),
                    KeyDef::ch(",",""),
                    KeyDef::action("স্পেস", KeyKind::Space, 4.4),
                    KeyDef::ch("।","."),
                    KeyDef::action("↵", KeyKind::Enter, 1.45),
                ],
            ],
        }
    }
}
