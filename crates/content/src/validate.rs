use crate::{Content, INGREDIENTS};

impl Content {
    /// Everything wrong with the content, as a list for a person to read.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut need = |id: &str, by: &str| {
            if !self.phrases.contains_key(id) {
                out.push(format!("{by}: no string called {id}"));
            }
        };
        for i in &self.ingredients {
            need(&i.label, &i.id);
        }
        for d in &self.dishes {
            need(&d.name, &d.id);
            for n in 1..=2 {
                need(&format!("say_{}_{n}", d.id), &d.id);
            }
        }
        for t in 1..=self.day.tables {
            need(&format!("table_{t}"), "day.ron");
        }

        if self.ingredients.len() != INGREDIENTS {
            out.push(format!(
                "ingredients.ron: there have to be {INGREDIENTS}, one for each key"
            ));
        }
        for i in &self.ingredients {
            if i.seconds <= 0.0 {
                out.push(format!("{}: has to take some time to cook", i.id));
            }
        }
        for d in &self.dishes {
            for (part, amount) in &d.parts {
                if !self.ingredients.iter().any(|i| i.id == *part) {
                    out.push(format!("{}: no ingredient called {part}", d.id));
                }
                if *amount <= 0.0 {
                    out.push(format!("{}: no {part} to speak of", d.id));
                }
            }
            if d.parts.is_empty() {
                out.push(format!("{}: made of nothing", d.id));
            }
            // The rule that makes the puzzle solvable: a dish shares characters with
            // the labels of its main ingredients.
            for (part, _) in d.parts.iter().take(2) {
                let label = self.ingredients.iter().find(|i| i.id == *part);
                let label = label.and_then(|i| self.phrases.get(&i.label));
                let name = self.phrases.get(&d.name);
                if let (Some(label), Some(name)) = (label, name)
                    && !label.text.chars().any(|c| name.text.contains(c))
                {
                    out.push(format!("{}: nothing in its name matches {part}", d.id));
                }
            }
        }
        for (n, o) in self.day.tickets.iter().enumerate() {
            let by = format!("day.ron, ticket {}", n + 1);
            for d in &o.dish {
                if !self.dishes.iter().any(|x| x.id == *d) {
                    out.push(format!("{by}: no dish called {d}"));
                }
            }
            if o.dish.is_empty() {
                out.push(format!("{by}: orders nothing"));
            }
            if o.at.0 > o.at.1 || o.at.0 < 0.0 || o.at.1 >= self.day.seconds {
                out.push(format!("{by}: comes at an impossible time"));
            }
            if o.plates.0 < 1 || o.plates.0 > o.plates.1 || o.plates.1 > 2 {
                out.push(format!("{by}: has to be for one or two plates"));
            }
        }
        for p in self.phrases.values() {
            for (what, field) in [
                ("text", &p.text),
                ("pinyin", &p.pinyin),
                ("literal", &p.literal),
                ("meaning", &p.meaning),
                ("place", &p.place),
            ] {
                if field.trim().is_empty() {
                    out.push(format!("{}: {what} is empty", p.id));
                }
            }
            if p.text.chars().any(|c| c.is_ascii_alphanumeric()) {
                out.push(format!("{}: only Chinese is allowed in the game", p.id));
            }
        }
        if self.day.tables < 1 || self.day.seconds < 60.0 {
            out.push("day.ron: too few tables or too little time".into());
        }
        out.extend(self.problems_with_books());
        out
    }
}
