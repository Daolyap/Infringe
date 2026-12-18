//! The credits roll: `data/credits.txt`, then the music, sound and font credits read straight
//! from `docs/CREDITS.md`, so the roll always matches what ships.

/// A line of the roll: a heading, a name, or a gap.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Head(String),
    Name(String),
    Gap,
}

const HEADER: &str = include_str!("../../data/credits.txt");
const CREDITS_MD: &str = include_str!("../../docs/CREDITS.md");

fn cells(row: &str) -> Vec<String> {
    row.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect()
}

/// Drop a trailing "(`file`)" or "(Second-Hand cut)" from a title.
fn tidy(title: &str) -> String {
    let mut t = title.to_string();
    if let Some(i) = t.find(" (`") {
        t.truncate(i);
    }
    t = t.replace(" (Second-Hand cut)", "");
    t.trim_start_matches("Sounds: ").to_string()
}

pub fn lines() -> Vec<Line> {
    let mut out = Vec::new();
    for l in HEADER.lines() {
        if l.starts_with('#') && !l.starts_with("## ") {
            continue;
        }
        if let Some(h) = l.strip_prefix("## ") {
            out.push(Line::Head(h.to_string()));
        } else if l.trim().is_empty() {
            out.push(Line::Gap);
        } else {
            out.push(Line::Name(l.to_string()));
        }
    }
    // The two tables in CREDITS.md: music first, then sound effects.
    let mut music: Vec<String> = Vec::new();
    let mut sound: Vec<String> = Vec::new();
    let mut table = 0;
    let mut in_table = false;
    for l in CREDITS_MD.lines() {
        if l.starts_with('|') {
            if !in_table {
                in_table = true;
                table += 1;
                continue; // header row
            }
            let c = cells(l);
            if c.len() < 3 || c[0].starts_with("---") {
                continue;
            }
            let (what, author) = (tidy(&c[0]), c[2].clone());
            if table == 1 {
                music.push(format!("{}  -  {}", what, author));
            } else if !sound.iter().any(|s| s == &author) {
                sound.push(author);
            }
        } else {
            in_table = false;
        }
    }
    out.push(Line::Gap);
    out.push(Line::Head("MUSIC".into()));
    out.extend(music.into_iter().map(Line::Name));
    out.push(Line::Gap);
    out.push(Line::Head("SOUND".into()));
    sound.sort();
    out.extend(sound.into_iter().map(Line::Name));
    out.push(Line::Name("and sounds synthesised in the game".into()));
    for (head, name) in [
        ("TYPE", "Barlow Condensed by Jeremy Tribby (SIL Open Font License)"),
        ("BUILT WITH", "Rust, macroquad, image, serde, lewton and hound"),
        ("ART", "Every pixel is drawn by the game"),
    ] {
        out.push(Line::Gap);
        out.push(Line::Head(head.into()));
        out.push(Line::Name(name.into()));
    }
    out.push(Line::Gap);
    out.push(Line::Name("All music and sound effects are CC0: thank you for giving them away.".into()));
    out.push(Line::Gap);
    out.push(Line::Gap);
    out.push(Line::Head("THANK YOU FOR PLAYING".into()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roll_credits_every_track_and_sound_author() {
        let l = lines();
        let names: Vec<&str> = l.iter().filter_map(|x| if let Line::Name(n) = x { Some(n.as_str()) } else { None }).collect();
        assert!(names.iter().any(|n| n.contains("Juhani Junkala")), "a music author is missing");
        assert!(names.iter().any(|n| *n == "qubodup"), "a sound author is missing");
        assert!(!names.iter().any(|n| n.contains('`') || n.contains("Second-Hand")), "untidy titles in the roll");
        assert!(l.contains(&Line::Head("MUSIC".into())) && l.contains(&Line::Head("SOUND".into())));
    }
}
