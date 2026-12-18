
use ara1587::{analyze, chart_svg, demo_items, parse, PAGE};
#[test] fn demo_count() { assert_eq!(analyze(&demo_items()).count, demo_items().len()); }
#[test] fn demo_totals() { let r = analyze(&demo_items()); assert!(r.total > 0.0 && r.stake >= 0.0); }
#[test] fn score_range() { let s = analyze(&demo_items()).score; assert!((0.0..=100.0).contains(&s)); }
#[test] fn chart_deterministic() { assert_eq!(chart_svg(), chart_svg()); assert!(chart_svg().contains("#60a5fa")); }
#[test] fn json_roundtrip() { assert!(analyze(&demo_items()).to_json().contains("\"count\"")); }

#[test] fn withdrawal_refund_math() {
    let v = parse(r#"{"courses":[{"label":"x","monthly":100,"months":10,"enrollment_fee":0,"material_fee":0,"months_attended":4,"refund_percent":50,"auto_renew":false,"late_fee_percent":2}]}"#).unwrap();
    assert_eq!(analyze(&v.arr("courses")).stake, 300.0); }
#[test] fn high_late_fee_flagged() {
    assert!(analyze(&demo_items()).items.iter().any(|i| i.notes.contains(&"high_late_fee".to_string()))); }
#[test] fn total_cost_includes_fees() {
    let v = parse(r#"{"courses":[{"label":"x","monthly":100,"months":10,"enrollment_fee":50,"material_fee":30,"months_attended":0,"refund_percent":50,"auto_renew":false,"late_fee_percent":2}]}"#).unwrap();
    assert_eq!(analyze(&v.arr("courses")).total, 1080.0); }

#[test] fn trilingual_page() {
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1587-lang", "not legal advice"] {
        assert!(PAGE.contains(s), "{}", s); }
    for k in ["subtitle", "disclaimer", "analyze", "total", "stake"] {
        assert_eq!(PAGE.matches(&format!("\"{}\":", k)).count(), 3, "{}", k); } }
#[test] fn readmes_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for o in ["README.md", "README.pt-BR.md", "README.es.md"] { assert!(t.contains(o), "{} {}", f, o); } } }
