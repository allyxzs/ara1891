use ara1891::grafico::chart_svg;
use ara1891::json::parse_input;
use ara1891::nucleo::{demo_matches, plan, summary_json, travel_min};
use ara1891::web::PAGE;

#[test]
fn travel_time_and_departure() {
    assert_eq!(travel_min(320.0), 240 + 45);
    let s = plan(&demo_matches(), 4).unwrap();
    // North City: kickoff 19:45, fan zone 17:45, depart 17:45-4:45=13:00
    assert_eq!(s.items[0].depart, "13:00");
    assert_eq!(s.items[0].fan_zone, "17:45");
    assert_eq!(s.items[0].cost, 113.0);
    assert_eq!(s.items[0].group_total, 452.0);
}

#[test]
fn overnight_and_risk() {
    let s = plan(&demo_matches(), 4).unwrap();
    // Mountain Rovers 21:00 + 520 km -> home after 02:00, overnight
    assert!(s.items[2].overnight);
    assert!(!s.items[1].overnight);
    assert_eq!(s.riskiest, "Capital FC");
    assert_eq!(s.items[3].risk, "sell-out likely");
    assert!(summary_json(&s).contains("\"items\""));
}

#[test]
fn parse_example_shape() {
    let raw = std::fs::read_to_string("exemplo/matches.json").unwrap();
    let (m, g) = parse_input(&raw).unwrap();
    assert_eq!(m.len(), 4);
    assert_eq!(g, 4);
    assert!(parse_input("{\"matches\":[]}").is_err());
    assert!(plan(&[], 4).is_err());
    assert!(plan(&demo_matches(), 0).is_err());
}

#[test]
fn chart_deterministic() {
    let s = plan(&demo_matches(), 4).unwrap();
    assert_eq!(chart_svg(&s), chart_svg(&s));
    assert!(chart_svg(&s).contains("North City"));
}

fn keys(block: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    let mut rest = block;
    while let Some(i) = rest.find("\"") {
        let after = &rest[i + 1..];
        if let Some(j) = after.find("\":") {
            let k = &after[..j];
            if k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !k.is_empty() {
                out.insert(k.to_string());
            }
            rest = &after[j + 2..];
        } else {
            break;
        }
    }
    out
}

#[test]
fn i18n_parity_and_readmes() {
    let mut blocks = Vec::new();
    for lang in ["en", "pt", "es"] {
        let pat = format!("\"{}\": {{", lang);
        let i = PAGE.find(&pat).unwrap_or_else(|| panic!("missing {}", lang)) + pat.len();
        let j = PAGE[i..].find('}').unwrap();
        blocks.push(keys(&PAGE[i..i + j]));
    }
    assert_eq!(blocks[0], blocks[1]);
    assert_eq!(blocks[0], blocks[2]);
    assert!(PAGE.contains("localStorage") && PAGE.contains("data-lang=\"pt\""));
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for o in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(t.contains(o), "{} links {}", f, o);
        }
    }
}
