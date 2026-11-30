//! The monospaced fonts installed on the system, for the code font setting.

use serde::Serialize;
use std::collections::BTreeMap;
use ttf_parser::Tag;

#[derive(Debug, Serialize)]
pub struct SystemFont {
    family: String,
    /// Whether it draws pairs like != as one symbol, so the ligatures option is worth showing.
    ligatures: bool,
}

/// What cbit needs to know about one font file: None if it can't show code (emoji, math symbols).
fn inspect(data: &[u8], index: u32) -> Option<bool> {
    let face = ttf_parser::Face::parse(data, index).ok()?;
    if !"az{};".chars().all(|c| face.glyph_index(c).is_some()) {
        return None;
    }
    // Code fonts put their ligatures in "calt"; "liga" is usually the typographic fi and fl.
    let calt = Tag::from_bytes(b"calt");
    Some(face.tables().gsub.is_some_and(|gsub| gsub.features.into_iter().any(|feature| feature.tag == calt)))
}

fn monospaced_fonts() -> Vec<SystemFont> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    // One entry per family; it has ligatures if any of its styles does.
    let mut families: BTreeMap<String, bool> = BTreeMap::new();
    for face in db.faces().filter(|face| face.monospaced) {
        let Some((family, _)) = face.families.first() else { continue };
        let Some(Some(ligatures)) = db.with_face_data(face.id, inspect) else { continue };
        *families.entry(family.clone()).or_default() |= ligatures;
    }
    families.into_iter().map(|(family, ligatures)| SystemFont { family, ligatures }).collect()
}

#[tauri::command]
pub async fn system_fonts() -> Vec<SystemFont> {
    // Reading every installed font takes a moment; keep it off the async runtime's threads.
    tauri::async_runtime::spawn_blocking(monospaced_fonts).await.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_installed_monospaced_fonts() {
        let fonts = monospaced_fonts();
        println!("{fonts:#?}");
        let mut families: Vec<&str> = fonts.iter().map(|font| font.family.as_str()).collect();
        families.dedup();
        assert_eq!(families.len(), fonts.len(), "one entry per family");
    }
}
