use fontoxide_ttlib::{
    tables::cmap::DEFAULT_CMAP_PREFERENCES,
    tables::{Glyf, Head, Hhea, Hmtx, Name, Os2},
    Font, ReadOptions,
};
use std::path::{Path, PathBuf};
fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/NotoEmoji.ttf")
}
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}
fn font(p: &Path) -> Font {
    Font::read(std::fs::read(p).unwrap(), ReadOptions::default()).unwrap()
}
#[test]
fn concurrent_builds_preserve_mappings_metrics_and_scaling() {
    std::thread::scope(|scope| {
        for upem in [1000, 2048] {
            scope.spawn(move || {
                let temp = tempfile::tempdir().unwrap();
                let output = temp.path().join("same.ttf");
                winemoji::processor::build_winemoji(
                    &fixture(&format!("base-{upem}.ttf")),
                    &assets(),
                    &output,
                    |_| {},
                )
                .unwrap();
                let mut f = font(&output);
                f.ensure_decompiled().unwrap();
                let cmap = f.get_best_cmap(&DEFAULT_CMAP_PREFERENCES).unwrap().unwrap();
                for (low, cp) in winemoji::load_selections().unwrap() {
                    assert_eq!(cmap[&low], cmap[&cp]);
                }
                assert!(cmap.contains_key(&0x2764));
                assert_eq!(f.require::<Head>().unwrap().units_per_em, upem);
                assert_eq!(f.require::<Hhea>().unwrap().ascent, 800);
                assert_eq!(
                    f.require::<Os2>().unwrap().ul_code_page_range1 & 0x80001,
                    0x80001
                );
                for id in [1, 4, 6, 16] {
                    assert!(f
                        .require::<Name>()
                        .unwrap()
                        .get_debug_name(id)
                        .unwrap()
                        .contains("Winemoji"));
                }
                for cp in 0xd800..0xdc00 {
                    assert_eq!(f.require::<Hmtx>().unwrap().get(cmap[&cp]).unwrap(), (0, 0));
                }
                let mut source = font(&assets());
                let source_cmap = source
                    .get_best_cmap(&DEFAULT_CMAP_PREFERENCES)
                    .unwrap()
                    .unwrap();
                let ratio = upem as f64 / source.require::<Head>().unwrap().units_per_em as f64;
                let reference =
                    source.require::<Glyf>().unwrap().glyphs[&source_cmap[&0x1f46a]].clone();
                let actual = &f.require::<Glyf>().unwrap().glyphs[&cmap[&0x1f46a]];
                assert!(
                    ((actual.x_max - actual.x_min) as f64
                        - (reference.x_max - reference.x_min) as f64 * ratio)
                        .abs()
                        <= 3.
                );
                for (a, b) in actual.components.iter().zip(&reference.components) {
                    assert!(
                        (fontoxide_ttlib::tables::glyf::Glyph::component_info(a)
                            .unwrap()
                            .1
                            .dx
                            - fontoxide_ttlib::tables::glyf::Glyph::component_info(b)
                                .unwrap()
                                .1
                                .dx
                                * ratio)
                            .abs()
                            <= 1.
                    );
                }
                assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
            });
        }
    });
}
#[test]
fn static_cff_converts() {
    let temp = tempfile::tempdir().unwrap();
    let output = temp.path().join("output.ttf");
    winemoji::processor::build_winemoji(&fixture("base-cff.otf"), &assets(), &output, |_| {})
        .unwrap();
    let mut f = font(&output);
    assert!(!f.contains(fontoxide_ttlib::Tag::new(b"CFF ")));
    let cmap = f.get_best_cmap(&DEFAULT_CMAP_PREFERENCES).unwrap().unwrap();
    let g = &f.require::<Glyf>().unwrap().glyphs[&cmap[&65]];
    assert!(g.number_of_contours > 0);
    assert!(g.flags.iter().any(|flag| flag & 1 == 0));
}
#[test]
fn failure_preserves_output() {
    let temp = tempfile::tempdir().unwrap();
    let output = temp.path().join("output.ttf");
    std::fs::write(&output, b"previous output").unwrap();
    assert!(winemoji::processor::build_winemoji(
        &fixture("base-1000.ttf"),
        Path::new("/nonexistent/emoji.ttf"),
        &output,
        |_| {}
    )
    .is_err());
    assert_eq!(std::fs::read(&output).unwrap(), b"previous output");
    assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
}
