use localize_core::{shipped, Shipped::*};

#[test]
fn a_language_version_may_differ_in_style_but_not_in_values() {
    for (source, other, found) in [
        ("ＨＰを５０回復する", "Restores 50 HP.", Usable),
        ("\\C[2]鍵\\C[0]を\n手に入れた。", "Got the key.", Usable),
        ("\\N[1]は%1のダメージ！", "%1 damage to \\N[1]!", Usable),
        ("二人で行こう。", "Let the 2 of us go.", Usable),
        ("1,000Ｇだ。", "That is 1000 G.", Usable),
        ("５０Ｇだ。", "That is 60 G.", Differs),
        ("\\N[1]、行こう。", "Let's go, \\N[2].", Differs),
        ("{0}枚の金貨", "Some coins", Differs),
        // The game left the source in this language.
        ("ナオルビーンズ", "ナオルビーンズ", Untranslated),
        ("回復薬", "回復薬", Untranslated),
        ("豆菓子を食べる。", "豆菓子を食べた。", Untranslated),
        ("HP", "HP", Usable),
        ("アキラ", "Akira (アキラ)", Usable),
    ] {
        assert_eq!(shipped("", "en", source, other), found, "{other}");
    }
    assert_eq!(shipped("", "zh-CN", "回復薬", "回復薬"), Usable);
    assert_eq!(shipped("", "ko", "はい", "はい"), Untranslated);
    assert_eq!(shipped("", "ja", "Yes", "はい"), Usable);
    let line = "Hi [name]{w}, wait.";
    assert_eq!(
        shipped("renpy", "fr", line, "Salut [name], attends."),
        Usable
    );
    assert_eq!(shipped("renpy", "fr", line, "Salut, attends."), Differs);
}
