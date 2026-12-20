use kenrori_localize::read_font;
use std::fs;
#[test]
fn refuse_invalid_font_containers() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["invalid.ttf", "bad.otf", "no.woff", "fake.json"] {
        let file = dir.path().join(name);
        fs::write(&file, b"not a font").unwrap();
        assert!(read_font(&file).is_err());
    }
}
#[test]
fn inspect_real_system_font() {
    let file = if cfg!(windows) {
        std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap()).join("Fonts/arial.ttf")
    } else {
        std::path::PathBuf::from("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    };
    let font = read_font(&file).unwrap();
    assert!(font.ranges.iter().any(|&(a, b)| a <= 65 && b >= 65));
    assert!(font.ranges.windows(2).all(|ab| ab[0].1 + 1 < ab[1].0));
    assert!(!font
        .ranges
        .iter()
        .any(|&(a, b)| a <= 0x10ffff && b >= 0x10ffff));
}
