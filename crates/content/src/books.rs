//! What lies on the coffee table the night before the first day.

use crate::Content;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub under: Option<String>,
    /// On the cover, for the primer.
    #[serde(default)]
    pub english: Option<String>,
    pub look: Look,
    /// Two to a spread.
    pub pages: Vec<Vec<Item>>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
pub enum Look {
    Primer,
    Cookbook,
    Newspaper,
}

/// One thing on a page, from the top down. Strings are ids, except where it says English.
#[derive(Clone, Debug, Deserialize)]
pub enum Item {
    /// Its number, and its name in English.
    Lesson(String, String),
    Heading(String),
    /// English, and what it means.
    Word(String, String),
    Sentence(String, String),
    /// Keys to press together, and what for.
    Key(Vec<String>, String, Does),
    /// Key, what for, and what it does.
    Grid(Vec<(String, String, String)>),
    /// Something to know about working or smoking.
    Rule(String),
    Masthead(String, Vec<String>),
    Headline(String),
    /// Nothing that the player needs.
    Text(String),
    /// The packet, and what it says beside it.
    Packet(String),
}

/// What a key does, as `game/src/input.rs` calls it.
pub type Does = String;

impl Item {
    /// The ids of everything Chinese in it.
    pub fn chinese(&self) -> Vec<&str> {
        match self {
            Self::Lesson(id, _)
            | Self::Heading(id)
            | Self::Word(_, id)
            | Self::Sentence(_, id)
            | Self::Key(_, id, _)
            | Self::Rule(id)
            | Self::Headline(id)
            | Self::Text(id)
            | Self::Packet(id) => vec![id],
            Self::Grid(all) => all.iter().map(|(_, id, _)| id.as_str()).collect(),
            Self::Masthead(id, more) => [id].into_iter().chain(more).map(String::as_str).collect(),
        }
    }

    pub fn english(&self) -> Option<&str> {
        match self {
            Self::Lesson(_, e) | Self::Word(e, _) | Self::Sentence(e, _) => Some(e),
            _ => None,
        }
    }

    /// Each key it explains, and what that key does. Of keys pressed together, the last.
    pub fn keys(&self) -> Vec<(&str, &str)> {
        match self {
            Self::Key(keys, _, does) => keys.last().map(|k| (k.as_str(), does.as_str())),
            Self::Grid(all) => {
                return all
                    .iter()
                    .map(|(k, _, d)| (k.as_str(), d.as_str()))
                    .collect();
            }
            _ => None,
        }
        .into_iter()
        .collect()
    }

    fn is_instruction(&self) -> bool {
        matches!(self, Self::Key(..) | Self::Grid(_) | Self::Rule(_))
    }
}

/// Characters that need no lesson: numbers, and the one that says that something has happened.
const FREE: &str = "一二三四五六七八九了，。、：？！?!";

/// Whether a text can be cut up into these words, with nothing left over.
fn is_made_of(text: &str, words: &[&str]) -> bool {
    let mut reached = vec![false; text.len() + 1];
    reached[0] = true;
    for (i, c) in text.char_indices() {
        if !reached[i] {
            continue;
        }
        if FREE.contains(c) {
            reached[i + c.len_utf8()] = true;
        }
        for w in words.iter().filter(|w| text[i..].starts_with(**w)) {
            reached[i + w.len()] = true;
        }
    }
    reached[text.len()]
}

impl Content {
    pub fn book(&self, look: Look) -> usize {
        self.books
            .iter()
            .position(|b| b.look == look)
            .expect("checked on load")
    }

    /// Everything printed in the books that is not Chinese.
    pub fn latin(&self) -> impl Iterator<Item = &str> {
        self.books.iter().flat_map(|b| {
            let items = b.pages.iter().flatten();
            let printed = items.flat_map(|i| {
                let keys: Vec<&str> = match i {
                    Item::Key(keys, ..) => keys.iter().map(String::as_str).collect(),
                    Item::Grid(all) => all.iter().map(|(k, ..)| k.as_str()).collect(),
                    _ => Vec::new(),
                };
                i.english().into_iter().chain(keys)
            });
            b.english.as_deref().into_iter().chain(printed)
        })
    }

    pub(crate) fn problems_with_books(&self) -> Vec<String> {
        let mut out = Vec::new();
        let text = |id: &str| self.phrases.get(id).map(|p| p.text.as_str());
        for look in [Look::Primer, Look::Cookbook, Look::Newspaper] {
            if self.books.iter().filter(|b| b.look == look).count() != 1 {
                out.push(format!("books.ron: there has to be one {look:?}"));
            }
        }
        let taught: Vec<&str> = self
            .books
            .iter()
            .filter(|b| b.look == Look::Primer)
            .flat_map(|b| b.pages.iter().flatten())
            .filter(|i| i.english().is_some())
            .flat_map(Item::chinese)
            .filter_map(text)
            .map(|t| t.trim_end_matches(['。', '？']))
            .collect();
        for b in &self.books {
            if b.pages.is_empty() || b.pages.len() % 2 != 0 {
                out.push(format!("{}: pages come in pairs", b.id));
            }
            let covers = [Some(&b.title), b.under.as_ref()];
            let ids = covers.into_iter().flatten().map(String::as_str);
            for id in ids.chain(b.pages.iter().flatten().flat_map(Item::chinese)) {
                if text(id).is_none() {
                    out.push(format!("{}: no string called {id}", b.id));
                }
            }
            for item in b.pages.iter().flatten() {
                if b.look != Look::Primer && item.english().is_some() {
                    out.push(format!("{}: only the primer is in English", b.id));
                }
                for id in item.chinese() {
                    let known = text(id).is_none_or(|t| is_made_of(t, &taught));
                    if item.is_instruction() && !known {
                        out.push(format!("{}: the primer does not teach all of {id}", b.id));
                    }
                }
            }
        }
        out
    }
}
