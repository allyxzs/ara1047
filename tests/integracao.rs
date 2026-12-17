use ara1047::core::{filter_sources, parse_filter, quality_band, result_json, summarize, Filter, SOURCES};
use ara1047::grafico::grafico_svg;
use ara1047::i18n::{EN, ES, PT};
use ara1047::web::page_html;

#[test]
fn demo_has_ten_sources() {
    assert_eq!(SOURCES.len(), 10);
    let all = filter_sources(&Filter::default());
    let s = summarize(&all);
    assert_eq!(s.count, 10);
    assert_eq!(s.good + s.fair + s.poor, 10);
    assert_eq!(s.best_id, Some("s01"));
}

#[test]
fn filter_by_kind_and_quality() {
    let f = Filter { kind: Some("spring".into()), min_quality: 90 };
    let list = filter_sources(&f);
    assert_eq!(list.len(), 2);
    assert!(list.iter().all(|s| s.kind == "spring" && s.quality >= 90));
}

#[test]
fn bands() {
    assert_eq!(quality_band(90), "good");
    assert_eq!(quality_band(70), "fair");
    assert_eq!(quality_band(40), "poor");
}

#[test]
fn parse_filter_json() {
    let f = parse_filter("{\"kind\":\"well\",\"min_quality\":80}").unwrap();
    assert_eq!(f.kind.as_deref(), Some("well"));
    assert_eq!(f.min_quality, 80);
    assert!(parse_filter("{\"kind\":\"moon\"}").is_err());
    assert!(parse_filter("{\"min_quality\":101}").is_err());
}

#[test]
fn result_json_shape() {
    let j = result_json(&Filter::default());
    assert!(j.contains("\"count\":10"));
    assert!(j.contains("Fonte da Serra"));
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("ARA 1047"));
}

#[test]
fn i18n_same_keys_and_page() {
    let keys: Vec<&str> = EN.iter().map(|(k, _)| *k).collect();
    for dict in [PT, ES] {
        let other: Vec<&str> = dict.iter().map(|(k, _)| *k).collect();
        assert_eq!(other, keys);
    }
    let page = page_html();
    for want in ["localStorage", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "Atlas de Água", "Atlas de Agua"] {
        assert!(page.contains(want), "page missing {}", want);
    }
}

#[test]
fn readmes_trilingual() {
    let root = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{}/README.md", root)).unwrap();
    for f in ["README.pt-BR.md", "README.es.md"] {
        assert!(std::path::Path::new(&format!("{}/{}", root, f)).exists());
        assert!(en.contains(f));
    }
}
