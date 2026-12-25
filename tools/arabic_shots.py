import os
def edit(path, old, new):
    text = open(path, encoding="utf-8").read()
    assert old in text, (path, old)
    open(path, "w", encoding="utf-8", newline="").write(text.replace(old, new, 1))
edit("crates/story-render/Cargo.toml", "[dependencies]\n", '[dependencies]\nwaraq-host = { path = "../host" }\nwaraq-i18n = { path = "../i18n" }\n')
edit("crates/story-render/src/main.rs", ".record_paint();\n    fixture\n}", """.record_paint();
    if options.rtl {
        let dir = std::env::var("ARABIC").expect("the catalogs");
        let read = |file: &str| std::fs::read_to_string(format!("{dir}/{file}")).expect("a catalog");
        let (i18n, _) = waraq_i18n::I18n::from_owned([("ar".to_owned(), read("common.tsv"), read("wordwaraq.tsv"))], &["ar"]);
        let lang = i18n.from_code("ar").expect("Arabic");
        let app = waraq_host::AppInfo { id: "shots", name: "Shots", version: "0" };
        fixture.host(std::sync::Arc::new(waraq_host::Host::builder(app).i18n(std::sync::Arc::new(i18n)).lang(lang).build()));
        fixture.idle(2);
        let plex = include_bytes!("../../infographics/tests/fonts/IBMPlexSansArabic-400.ttf");
        UiFonts::new(&I18nScripts)
            .ui_language("ar")
            .app_scripts(&["Latn", "Arab"])
            .app_face("plex-arabic", egui::FontData::from_static(plex), &[waraq_ui::fonts::FontRef::proportional()])
            .install(fixture.ctx());
    }
    fixture
}""")
