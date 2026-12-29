use serde::Deserialize;
use std::collections::BTreeMap;

pub type Rgb = (u8, u8, u8);

/// The keys, the rack and the sim's arrays all have this many places.
pub const INGREDIENTS: usize = 8;

#[derive(Clone, Debug)]
pub struct Content {
    pub ingredients: Vec<Ingredient>,
    pub dishes: Vec<Dish>,
    pub day: Day,
    pub books: Vec<crate::Book>,
    pub phrases: BTreeMap<String, Phrase>,
    /// Ids in the order of the file, for the review document.
    pub order: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ingredient {
    pub id: String,
    /// The string on its container.
    pub label: String,
    /// Seconds over a full flame until done.
    pub seconds: f32,
    pub raw: Rgb,
    pub done: Rgb,
    pub shape: Shape,
}

/// What a piece looks like in the wok.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Shape {
    Wedge,
    Curd,
    Grain,
    Ring,
    Strip,
    Leaf,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dish {
    pub id: String,
    pub name: String,
    /// In jiao.
    pub price: u32,
    /// Ingredient, and handfuls in one plate.
    pub parts: Vec<(String, f32)>,
    pub seasoning: Seasoning,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Seasoning {
    Salt,
    Soy,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Day {
    /// Length of the working day.
    pub seconds: f32,
    /// Hours on the wall clock at the start and at the end.
    pub clock: (f32, f32),
    pub tables: u32,
    pub tickets: Vec<Order>,
    pub pay: Pay,
}

/// A ticket to come. The seed picks from the ranges.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    pub at: (f32, f32),
    pub dish: Vec<String>,
    pub plates: (u32, u32),
    pub note: Option<Note>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Note {
    NoScallion,
    Hurry,
}

/// In jiao, except `share` (of the price of a dish) and `patience` (seconds).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pay {
    /// Even the worst day earns this.
    pub least: u32,
    pub share: f32,
    /// For turning up, as long as anything edible left the kitchen.
    pub steady: u32,
    pub patience: f32,
    pub wrong: u32,
    pub filth: u32,
    pub broken_plate: u32,
    pub lighter: u32,
    pub unserved: u32,
}

/// One piece of Chinese, with what a developer who cannot read it needs to know.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phrase {
    pub id: String,
    pub text: String,
    pub pinyin: String,
    pub literal: String,
    pub meaning: String,
    pub place: String,
    pub sure: Sure,
    #[serde(default)]
    pub spoken: bool,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sure {
    Low,
    Medium,
    High,
}
