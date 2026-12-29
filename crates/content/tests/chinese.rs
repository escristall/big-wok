//! Nobody here reads Chinese, so machines check what machines can.

use ab_glyph::{Font, FontRef};
use std::{collections::BTreeSet, fs, path::Path};
use wok_content::{Content, FILES};

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn every_character_is_in_both_fonts_and_nothing_else_is() {
    let content = Content::bundled();
    let used: BTreeSet<char> = content.characters();
    for name in ["hand", "print"] {
        let bytes = fs::read(root().join(format!("assets/fonts/{name}.ttf"))).unwrap();
        let font = FontRef::try_from_slice(&bytes).unwrap();
        let missing: String = used.iter().filter(|c| font.glyph_id(**c).0 == 0).collect();
        assert!(
            missing.is_empty(),
            "{name}.ttf lacks {missing}: run scripts/fonts.sh"
        );
        // A glyph can exist and still be blank.
        let blank: String = used
            .iter()
            .filter(|c| {
                !c.is_ascii() && !c.is_whitespace() && font.outline(font.glyph_id(**c)).is_none()
            })
            .collect();
        assert!(blank.is_empty(), "{name}.ttf draws nothing for {blank}");
        assert!(
            bytes.len() < 200_000,
            "{name}.ttf was not reduced to the characters used"
        );
    }
}

#[test]
fn every_spoken_string_has_a_clip() {
    for p in Content::bundled().all_phrases().filter(|p| p.spoken) {
        let clip = root().join(format!("assets/speech/{}.ogg", p.id));
        assert!(
            clip.exists(),
            "{} is missing: run scripts/speech.py",
            clip.display()
        );
    }
}

/// Chinese outside the data file would escape both the review and the fonts.
#[test]
fn no_chinese_in_the_code() {
    fn look(dir: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                look(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs" || e == "wesl") {
                for (n, line) in fs::read_to_string(&path).unwrap().lines().enumerate() {
                    if line.chars().any(|c| ('\u{2E80}'..='\u{9FFF}').contains(&c)) {
                        found.push(format!("{}:{}", path.display(), n + 1));
                    }
                }
            }
        }
    }
    let mut found = Vec::new();
    for krate in ["game", "sim", "perception"] {
        look(&root().join("crates").join(krate).join("src"), &mut found);
    }
    assert!(
        found.is_empty(),
        "use a string from strings.ron: {found:#?}"
    );
}

/// No menus, meters, prompts or subtitles. The easiest way is not to have any means of
/// drawing them.
#[test]
fn there_is_no_interface() {
    let manifest = fs::read_to_string(root().join("crates/game/Cargo.toml")).unwrap();
    for part in ["bevy_ui", "bevy_text", "default_font", "egui"] {
        assert!(!manifest.contains(part), "the game does not need {part}");
    }
    for p in Content::bundled().all_phrases() {
        let latin = p.text.chars().any(|c| c.is_ascii_alphabetic());
        assert!(!latin, "{} is not in Chinese: {}", p.id, p.text);
    }
}

#[test]
fn problems_are_found() {
    let break_it = |file: &str, from: &str, to: &str| {
        let result = Content::load(|name| {
            let text = fs::read_to_string(root().join("content").join(name)).unwrap();
            if name == file {
                assert!(text.contains(from), "{from} is no longer in {file}");
                Ok(text.replacen(from, to, 1))
            } else {
                Ok(text)
            }
        });
        result.expect_err("should have been refused")
    };
    assert!(break_it("dishes.ron", "(\"egg\", 1.0)", "(\"duck\", 1.0)").contains("duck"));
    assert!(break_it("dishes.ron", "(\"tomato\", 1.0)", "(\"cabbage\", 1.0)").contains("matches"));
    assert!(break_it("day.ron", "[\"egg_rice\"]", "[\"soup\"]").contains("soup"));
    assert!(break_it("day.ron", "at: (4.0, 6.0)", "at: (4.0, 900.0)").contains("impossible"));
    assert!(break_it("strings.ron", "text: \"番茄\"", "text: \"tomato\"").contains("Chinese"));
    assert!(break_it("books.ron", "Word(\"toss\", \"w_toss\"),", "").contains("cook_toss"));
    assert!(
        break_it("books.ron", "Rule(\"cook_step_1\")", "Word(\"a\", \"egg\")").contains("English")
    );
    assert!(break_it("strings.ron", "id: \"oil\"", "id: \"salt\"").contains("same id"));
    assert_eq!(FILES.len(), 5);
}
