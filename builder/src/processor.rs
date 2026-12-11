use fontoxide_merge::{Merger, Options};
use fontoxide_ttlib::{
    tables::{cmap::CmapSubtable, glyf::Glyph, name::NameString},
    tables::{Cmap, Glyf, Head, Hhea, Hmtx, Name, Os2, Post},
    Font, GlyphSet, ReadOptions, Tag, WriteOptions,
};
use std::{collections::BTreeMap, path::Path, sync::Arc};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn read(path: &Path) -> Result<Font> {
    Ok(Font::read(std::fs::read(path)?, ReadOptions::default())?)
}
fn ensure_truetype(font: &mut Font) -> Result<()> {
    if font.contains(Tag::new(b"glyf")) {
        return Ok(());
    }
    if !font.contains(Tag::new(b"CFF ")) || font.contains(Tag::new(b"fvar")) {
        return Err("Unsupported outline format: use a static TTF or CFF OTF font.".into());
    }
    let error = font.require::<Head>()?.units_per_em as f64 / 1000.;
    let order = font.glyph_order()?;
    let mut glyphs = indexmap::IndexMap::new();
    {
        let set = GlyphSet::new(font)?;
        for name in set.keys() {
            let mut pen = fontoxide_ttlib::pens::TtGlyphPen::new(Some(&set));
            {
                let mut convert = fontoxide::cu2qu::pens::Cu2QuPen::new(&mut pen, error, false);
                set.draw(name, &mut convert)?;
            }
            glyphs.insert(name.clone(), pen.glyph(&order)?);
        }
    }
    font.remove(Tag::new(b"CFF "));
    font.sfnt_version = Tag::new(b"\0\x01\0\0");
    let mut builder = fontoxide::font_builder::FontBuilder::from_font(std::mem::take(font), false);
    builder.is_ttf = true;
    builder.setup_glyf(glyphs, true)?;
    builder.setup_maxp()?;
    let post = builder.font.require::<Post>()?;
    post.format_type = 2.;
    post.extra_names = Some(Vec::new());
    post.mapping = Some(BTreeMap::new());
    *font = builder.font;
    Ok(())
}
pub fn build_winemoji(
    base_path: &Path,
    emoji_path: &Path,
    output: &Path,
    mut progress: impl FnMut(&str),
) -> Result<()> {
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temp = tempfile::Builder::new()
        .prefix(".winemoji-")
        .tempdir_in(parent)?;
    progress("[1/4] Reading base and emoji fonts...");
    let mut base = read(base_path)?;
    let mut emoji = read(emoji_path)?;
    ensure_truetype(&mut base)?;
    ensure_truetype(&mut emoji)?;
    let cmap = emoji
        .get_best_cmap(&fontoxide_ttlib::tables::cmap::DEFAULT_CMAP_PREFERENCES)?
        .filter(|c| !c.is_empty())
        .ok_or("Emoji font does not have a valid cmap table.")?;
    let base_cmap = base
        .get_best_cmap(&fontoxide_ttlib::tables::cmap::DEFAULT_CMAP_PREFERENCES)?
        .unwrap_or_default();
    let mut plan = [None::<(u16, u32)>; 1024];
    for (&cp, &gid) in &cmap {
        if (0x10000..0x20000).contains(&cp) {
            let slot = &mut plan[(cp & 0x3ff) as usize];
            let priority = crate::priority(cp);
            if slot.is_none_or(|p| priority > p.0) {
                *slot = Some((priority, gid));
            }
        }
    }
    for (low, cp) in crate::load_selections()? {
        if let Some(&gid) = cmap.get(&cp) {
            plan[(low - 0xdc00) as usize] = Some((crate::priority(cp), gid));
        }
    }
    progress(&format!(
        "[2/4] Remapping {} emojis to Low Surrogate area...",
        plan.iter().flatten().count()
    ));
    let mut mapped = BTreeMap::new();
    for (&cp, &gid) in &cmap {
        if (((0xa0..0xd800).contains(&cp) || (0xe000..=0xffff).contains(&cp))
            && !base_cmap.contains_key(&cp))
            || (0x10000..0x20000).contains(&cp)
        {
            mapped.insert(cp, gid);
        }
    }
    for (slot, entry) in plan.into_iter().enumerate() {
        if let Some((_, gid)) = entry {
            mapped.insert(0xdc00 + slot as u32, gid);
        }
    }
    let order = emoji.glyph_order()?;
    let mut names = order.names().to_vec();
    let zero = if let Some(i) = names.iter().position(|n| n == "zerowidth") {
        i as u32
    } else {
        let i = names.len() as u32;
        names.push("zerowidth".into());
        emoji.set_glyph_order(names);
        emoji.require::<Glyf>()?.glyphs.insert(i, Glyph::default());
        emoji.require::<Hmtx>()?.set(i, (0, 0));
        i
    };
    if let Some(gdef) = emoji.get::<fontoxide_ttlib::tables::otl::Gdef>()? {
        if let Some(classes) = gdef.glyph_class_def.as_mut() {
            classes.class_defs.insert(zero, 3);
        }
    }
    for cp in 0xd800..0xdc00 {
        mapped.insert(cp, zero);
    }
    let bmp = mapped
        .range(..=0xffff)
        .map(|(&cp, &gid)| (cp, gid))
        .collect();
    let mut tables = Vec::with_capacity(2);
    for (format, encoding, mapping) in [(4, 1, bmp), (12, 10, mapped)] {
        let mut table = CmapSubtable::new(format);
        table.platform_id = 3;
        table.plat_enc_id = encoding;
        table.language = Some(0);
        table.cmap = Arc::new(mapping);
        tables.push(table);
    }
    emoji.require::<Cmap>()?.tables = tables;
    for cp in 0x1f1e6..0x1f200 {
        if let Some(gid) = cmap.get(&cp) {
            let mut advance = None;
            if let Some(g) = emoji.require::<Glyf>()?.glyphs.get_mut(gid) {
                if !g.coordinates.is_empty() {
                    g.data = None;
                    for (x, y) in &mut g.coordinates {
                        *x = (*x * 0.6).trunc();
                        *y = (*y * 0.6).trunc();
                    }
                    let min = g
                        .coordinates
                        .iter()
                        .map(|p| p.0)
                        .fold(f64::INFINITY, f64::min);
                    let max = g
                        .coordinates
                        .iter()
                        .map(|p| p.0)
                        .fold(f64::NEG_INFINITY, f64::max);
                    for p in &mut g.coordinates {
                        p.0 += 30. - min;
                    }
                    advance = Some((max - min + 60.) as u16);
                }
            }
            if let Some(a) = advance {
                emoji.require::<Hmtx>()?.set(*gid, (a, 30));
            }
        }
    }
    let keep = [
        "cmap", "glyf", "loca", "hmtx", "hhea", "maxp", "head", "OS/2", "post", "name", "CFF ",
        "CFF2", "cvt ", "fpgm", "prep", "GSUB", "GDEF",
    ];
    for tag in emoji.tags() {
        if !keep.contains(&tag.as_string().as_str()) {
            emoji.remove(tag);
        }
    }
    let upem = base.require::<Head>()?.units_per_em;
    if emoji.require::<Head>()?.units_per_em != upem {
        fontoxide_ttlib::scale_upem::scale_upem(&mut emoji, upem)?;
    }
    let base_bytes = base.write(&WriteOptions::default())?;
    let options = Options {
        drop_tables: [
            "gasp", "vhea", "vmtx", "LTSH", "VDMX", "hdmx", "DSIG", "HVAR", "STAT", "VVAR", "fvar",
            "gvar", "cvar", "BASE", "meta",
        ]
        .iter()
        .map(|s| (*s).into())
        .collect(),
        ..Default::default()
    };
    progress("[3/4] Merging fonts and auto-scaling glyphs...");
    let bytes = emoji.write(&WriteOptions::default())?;
    let mut merged = match Merger::new(options.clone()).merge(&[&base_bytes, &bytes]) {
        Ok(f) => f,
        Err(e) => {
            progress(&format!("GSUB merge conflict detected with this font ({e}). Retrying without emoji ligatures..."));
            emoji.remove(Tag::new(b"GSUB"));
            emoji.remove(Tag::new(b"GDEF"));
            let bytes = emoji.write(&WriteOptions::default())?;
            Merger::new(options).merge(&[&base_bytes, &bytes])?
        }
    };
    if let Some(table) = base.get::<Hhea>()? {
        merged.insert(Box::new(table.clone()));
    }
    if let Some(table) = base.get::<Os2>()? {
        merged.insert(Box::new(table.clone()));
    }
    if let Some(table) = merged.get::<Os2>()? {
        table.ul_code_page_range1 |= 1 | (1 << 19);
    }
    if let Some(table) = merged.get::<Name>()? {
        for record in &mut table.names {
            if let Ok(s) = record.to_unicode() {
                if !s.contains("Winemoji") {
                    let next = match record.name_id {
                        0 => Some(format!("{s} | Emoji patched by Winemoji (SIL OFL 1.1)")),
                        6 => Some(format!("{s}Winemoji").replace(' ', "")),
                        1 | 3 | 4 | 16 | 18 | 21 => Some(format!("{s} Winemoji")),
                        _ => None,
                    };
                    if let Some(next) = next {
                        record.string = NameString::Text(next);
                    }
                }
            }
        }
    }
    progress("[4/4] Optimizing and subsetting final font...");
    let mut opts = fontoxide_subset::Options::default();
    opts.layout_features = vec!["*".into()];
    opts.glyph_names = true;
    opts.symbol_cmap = true;
    opts.legacy_cmap = true;
    opts.notdef_outline = true;
    opts.recommended_glyphs = true;
    opts.name_ids = vec!["*".into()];
    opts.name_legacy = true;
    opts.name_languages = vec!["*".into()];
    let unicodes = merged
        .get_best_cmap(&fontoxide_ttlib::tables::cmap::DEFAULT_CMAP_PREFERENCES)?
        .unwrap_or_default()
        .keys()
        .copied()
        .collect::<Vec<_>>();
    let mut subset = fontoxide_subset::Subsetter::new(opts);
    subset.populate(&[], &[], &unicodes, "");
    subset.subset(&mut merged)?;
    if let Some(table) = merged.get::<Os2>()? {
        table.ul_code_page_range1 |= 1 | (1 << 19);
    }
    let bytes = merged.write(&WriteOptions::default())?;
    let staged = temp.path().join("output.ttf");
    std::fs::write(&staged, &bytes)?;
    read(&staged)?.ensure_decompiled()?;
    std::fs::rename(staged, output)?;
    progress(&format!(
        "Build completed successfully: {}",
        output.display()
    ));
    Ok(())
}
