//! What the kitchen is made of: data types, loading and checking. No rules, and no Bevy.

mod books;
mod types;
mod validate;

pub use books::*;
pub use types::*;

use serde::de::DeserializeOwned;
use std::collections::{BTreeMap, BTreeSet};

/// The files in `content/`, as they were when this was built.
const BUNDLED: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/content.rs"));

/// The names of the files that make up the content.
pub const FILES: [&str; 5] = [
    "ingredients.ron",
    "dishes.ron",
    "day.ron",
    "strings.ron",
    "books.ron",
];

impl Content {
    pub fn bundled() -> Self {
        Self::load(|name| {
            BUNDLED
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, text)| (*text).to_owned())
                .ok_or_else(|| "missing".to_owned())
        })
        .expect("the bundled content was checked by the tests")
    }

    /// From a directory such as `./content`.
    pub fn from_dir(dir: &std::path::Path) -> Result<Self, String> {
        Self::load(|name| std::fs::read_to_string(dir.join(name)).map_err(|e| e.to_string()))
    }

    /// Reads and checks. The error lists every problem found.
    pub fn load(read: impl Fn(&str) -> Result<String, String>) -> Result<Self, String> {
        fn parse<T: DeserializeOwned>(
            read: &impl Fn(&str) -> Result<String, String>,
            name: &str,
        ) -> Result<T, String> {
            let text = read(name).map_err(|e| format!("{name}: {e}"))?;
            let options = ron::Options::default()
                .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
            options.from_str(&text).map_err(|e| format!("{name}: {e}"))
        }
        let [ingredients, dishes, day, strings, books] = FILES;
        let list: Vec<Phrase> = parse(&read, strings)?;
        let content = Self {
            ingredients: parse(&read, ingredients)?,
            dishes: parse(&read, dishes)?,
            day: parse(&read, day)?,
            books: parse(&read, books)?,
            order: list.iter().map(|p| p.id.clone()).collect(),
            phrases: list
                .iter()
                .map(|p| (p.id.clone(), p.clone()))
                .collect::<BTreeMap<_, _>>(),
        };
        let mut problems = content.problems();
        if content.order.len() != content.phrases.len() {
            problems.push("strings.ron: two strings have the same id".into());
        }
        if problems.is_empty() {
            Ok(content)
        } else {
            Err(problems.join("\n"))
        }
    }

    /// The Chinese for an id. Asking for one that does not exist is a bug.
    pub fn text(&self, id: &str) -> &str {
        match self.phrases.get(id) {
            Some(p) => &p.text,
            None => panic!("no string called {id} in strings.ron"),
        }
    }

    pub fn dish(&self, id: &str) -> usize {
        self.dishes
            .iter()
            .position(|d| d.id == id)
            .expect("checked on load")
    }

    pub fn ingredient(&self, id: &str) -> usize {
        self.ingredients
            .iter()
            .position(|i| i.id == id)
            .expect("checked on load")
    }

    /// Every character that is ever drawn.
    pub fn characters(&self) -> BTreeSet<char> {
        let chinese = self.all_phrases().map(|p| p.text.as_str());
        chinese.chain(self.latin()).flat_map(str::chars).collect()
    }

    /// Every string in the order of the file.
    pub fn all_phrases(&self) -> impl Iterator<Item = &Phrase> {
        self.order.iter().map(|id| &self.phrases[id])
    }
}
