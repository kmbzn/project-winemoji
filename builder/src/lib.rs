//! Emoji selection rules shared by the font processor and user interfaces.
use std::collections::BTreeMap;

pub fn priority(cp: u32) -> u16 {
    match cp {
        0x1f1e6..=0x1f1ff => 9999,
        0x1f600..=0x1f64f => 1000,
        0x1f900..=0x1f9ff => 990,
        0x1fa70..=0x1faff => 980,
        0x1f400..=0x1f4ff => 800,
        0x1f300..=0x1f3fa => 750,
        0x1f680..=0x1f6ff => 700,
        0x10000..=0x1ffff => 100,
        _ => 0,
    }
}

pub fn low_surrogate(cp: u32) -> u32 {
    0xdc00 + (cp & 0x3ff)
}

pub fn collision_groups(codepoints: impl IntoIterator<Item = u32>) -> BTreeMap<u32, Vec<u32>> {
    let mut groups = BTreeMap::<u32, Vec<u32>>::new();
    for cp in codepoints {
        if (0x10000..0x20000).contains(&cp) {
            groups.entry(low_surrogate(cp)).or_default().push(cp);
        }
    }
    for group in groups.values_mut() {
        group.sort_unstable();
        group.dedup();
    }
    groups
}

pub fn parse_selections(source: &str) -> Result<BTreeMap<u32, u32>, String> {
    let mut selections = BTreeMap::new();
    for (index, line) in source.lines().enumerate() {
        // Accept a single CSV field, optionally enclosed in quotes.
        let field = line
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or(line);
        if field.len() != 4 || !field.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!(
                "line {}: expected one 4-digit hex offset",
                index + 1
            ));
        }
        let offset = u32::from_str_radix(field, 16).map_err(|e| e.to_string())?;
        let low = low_surrogate(offset);
        if selections.insert(low, 0x10000 + offset).is_some() {
            return Err(format!(
                "line {}: duplicate low surrogate U+{low:04X}",
                index + 1
            ));
        }
    }
    Ok(selections)
}

pub fn load_selections() -> Result<BTreeMap<u32, u32>, String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/emoji-selections.csv");
    let source = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse_selections(&source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_take_priority_over_colliding_emoji() {
        assert_eq!(low_surrogate(0x1f1e6), low_surrogate(0x1f5e6));
        assert!(priority(0x1f1e6) > priority(0x1f5e6));
        assert_eq!(priority(0xffff), 0);
        assert_eq!(priority(0x20000), 0);
    }

    #[test]
    fn selections_reject_collisions_and_malformed_rows() {
        assert!(parse_selections("F1E6\nF5E6\n").is_err());
        for input in ["", "FFFF\n"] {
            assert!(parse_selections(input).is_ok());
        }
        for input in ["FFF", "GGGG", "FFFF,AAAA", "\n"] {
            assert!(parse_selections(input).is_err());
        }
        assert!(!load_selections().unwrap().is_empty());
    }
}

pub mod processor;
