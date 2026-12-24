use std::fmt::Write;
use wok_content::{Content, Sure};

/// Everything a fluent reader needs to check the game in one sitting.
pub fn write(content: &Content) -> String {
    let mut out = String::from(
        "# Chinese in Big Wok\n\n\
         Generated from `content/strings.ron` by `cargo run -p cli -- review`. Do not edit.\n\n\
         Nobody who made this reads Chinese. The game is set in a small restaurant in an unnamed\n\
         mainland city in the 1990s, and none of this is translated in the game, so a mistake here\n\
         will not be caught anywhere else. Please say if anything is wrong, unnatural, from the\n\
         wrong region or the wrong decade. The doubtful ones come first.\n",
    );
    let doubtful: Vec<_> = content
        .all_phrases()
        .filter(|p| p.sure < Sure::High)
        .collect();
    let _ = write!(
        out,
        "\n## Please look at these first ({})\n\n",
        doubtful.len()
    );
    table(&mut out, &doubtful);
    let others: Vec<_> = content
        .all_phrases()
        .filter(|p| p.sure == Sure::High)
        .collect();
    let _ = write!(out, "\n## The rest ({})\n\n", others.len());
    table(&mut out, &others);
    out.push_str(
        "\n## Also worth knowing\n\n\
         - Quantities on tickets are the first strokes of 正: one stroke for one plate, two for two.\n\
         - Spoken lines are synthetic speech. Tones and pace deserve an ear as well as the text.\n\
         - When the cook's craving is at its worst, the characters of a dish on a ticket trade\n  \
           places for a few seconds. That is meant to be nonsense, made only of the characters above.\n",
    );
    out
}

fn table(out: &mut String, phrases: &[&wok_content::Phrase]) {
    out.push_str("| Text | Pinyin | Literally | Meant | Where | Spoken | Sure | Note |\n");
    out.push_str("|---|---|---|---|---|---|---|---|\n");
    for p in phrases {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {:?} | {} |",
            p.text,
            p.pinyin,
            p.literal,
            p.meaning,
            p.place,
            if p.spoken { "yes" } else { "" },
            p.sure,
            p.note.as_deref().unwrap_or("")
        );
    }
}
